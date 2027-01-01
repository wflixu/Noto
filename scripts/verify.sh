#!/usr/bin/env bash
# Local and CI verification gate for Noto.
# Usage: ./scripts/verify.sh
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

echo "==> Toolchain pin: .moonbit-version"
pinned="$(tr -d '[:space:]' < .moonbit-version)"
installed="$(moonc -v | awk '{print $1}')"
if [ "${installed#v}" != "$pinned" ]; then
  echo "moonc $installed does not match .moonbit-version ($pinned); install the pinned toolchain and retry." >&2
  exit 1
fi

echo "==> Package boundaries"
python3 scripts/check-architecture.py

echo "==> Formatting: moon fmt --check"
moon fmt --check

echo "==> Public interfaces: moon info"
before_dir="$(mktemp -d "${TMPDIR:-/tmp}/noto-mbti-before.XXXXXX")"
after_dir="$(mktemp -d "${TMPDIR:-/tmp}/noto-mbti-after.XXXXXX")"
trap 'rm -rf "$before_dir" "$after_dir"' EXIT
save_interfaces() {
  local dest="$1"
  find . -name 'pkg.generated.mbti' \
    -not -path './.mooncakes/*' -not -path './_build/*' -not -path './.git/*' \
    -print | while IFS= read -r file; do
    relative="${file#./}"
    mkdir -p "$dest/$(dirname "$relative")"
    cp "$file" "$dest/$relative"
  done
}
save_interfaces "$before_dir"
moon info
save_interfaces "$after_dir"
if ! diff -qr "$before_dir" "$after_dir" >/dev/null; then
  echo "Generated interface files changed; commit the updates from 'moon info':" >&2
  diff -qr "$before_dir" "$after_dir" >&2 || true
  exit 1
fi

echo "==> Type check: moon check --deny-warn"
moon check --deny-warn

echo "==> Tests: moon test --target native"
moon test --target native

echo "==> macOS build: moon build macos_skia --target native"
moon build macos_skia --target native

echo "==> CLI contract smoke"
cli_output="$(moon run cmd/noto --target native -- --version --json)"
python3 - "$cli_output" <<'PY'
import json
import sys

payload = json.loads(sys.argv[1])
assert payload.get("protocol") == 1, payload
assert payload.get("ok") is True, payload
assert payload.get("data", {}).get("name") == "noto", payload
print("CLI version contract ok:", payload["data"].get("version"))
PY

echo "All checks passed."
