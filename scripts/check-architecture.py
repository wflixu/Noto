#!/usr/bin/env python3
"""Check Noto's package dependency rules from moon.pkg manifests.

The rules and their rationale live in docs/noto-2.0/08-engineering.md.
Run from anywhere: python3 scripts/check-architecture.py
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULE = "wflixu/noto"

SKIP_PARTS = {
    ".git",
    ".mooncakes",
    "_build",
    "target",
    "artifacts",
    "dist",
    "design",
    "docs",
    "assets",
}

# Top-level directory -> layer.
DIR_LAYERS = {
    "app": "app",
    "core": "core",
    "editor": "editor",
    "infrastructure": "infra",
    "cmd": "cli",
    "macos_skia": "entry",
}

# Layer -> layers it may import inside this module.
ALLOWED_LAYERS = {
    "core": {"core"},
    "infra": {"core", "infra"},
    "editor": {"core", "editor"},
    "app": {"app", "core", "infra", "editor"},
    "cli": {"core", "infra", "cli"},
    "entry": {"app"},
}

# Layers that must stay headless and free of UI / window packages.
FORBIDDEN_EXTERNAL_PREFIXES = {
    "core": ("wzzc-dev/moui", "wzzc-dev/window"),
    "cli": ("wzzc-dev/moui", "wzzc-dev/window"),
}

IMPORT_BLOCK = re.compile(r"(?ms)^\s*(?:test-)?import\s*\{(.*?)\}")
QUOTED = re.compile(r'"([^"]+)"')


def package_layer(package):
    if package == MODULE or not package.startswith(MODULE + "/"):
        return None
    rest = package[len(MODULE) + 1 :]
    return DIR_LAYERS.get(rest.split("/", 1)[0])


def imports_in(manifest):
    text = manifest.read_text(encoding="utf-8")
    imports = []
    for block in IMPORT_BLOCK.findall(text):
        imports.extend(QUOTED.findall(block))
    return imports


def find_manifests():
    manifests = []
    for path in sorted(ROOT.rglob("moon.pkg")):
        parts = path.relative_to(ROOT).parts
        if any(part in SKIP_PARTS or part.startswith(".") for part in parts):
            continue
        manifests.append(path)
    return manifests


def main():
    violations = []
    checked = 0

    for manifest in find_manifests():
        rel_dir = manifest.parent.relative_to(ROOT)
        rel_manifest = manifest.relative_to(ROOT).as_posix()
        top = rel_dir.parts[0] if rel_dir.parts else ""
        layer = DIR_LAYERS.get(top)

        if layer is None:
            violations.append(
                f'{rel_manifest}: unmapped package directory "{top or "."}"; '
                "add it to DIR_LAYERS and docs/noto-2.0/08-engineering.md"
            )
            continue
        if layer == "cli" and top != "cmd":
            violations.append(f'{rel_manifest}: unexpected CLI package location "{rel_dir}"')
        checked += 1

        for imported in imports_in(manifest):
            target_layer = package_layer(imported)
            if target_layer is not None:
                if target_layer not in ALLOWED_LAYERS[layer]:
                    violations.append(
                        f'{rel_manifest}: {layer} package may not import '
                        f'{target_layer} package "{imported}"'
                    )
            elif imported == MODULE or imported.startswith(MODULE + "/"):
                violations.append(
                    f'{rel_manifest}: cannot classify internal import "{imported}"'
                )
            else:
                for prefix in FORBIDDEN_EXTERNAL_PREFIXES.get(layer, ()):
                    if imported.startswith(prefix):
                        violations.append(
                            f'{rel_manifest}: {layer} package must not depend on "{imported}"'
                        )

    if violations:
        print("Package boundary check failed:", file=sys.stderr)
        for violation in violations:
            print(f"  - {violation}", file=sys.stderr)
        return 1

    print(f"Package boundaries ok ({checked} packages checked).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
