#!/usr/bin/env python3
"""Derive the app icon assets from the canonical assets/icon.svg.

assets/icon.svg is the single source of truth. This script rasterizes it to
assets/app-icon.png via macOS sips, then builds assets/AppIcon.icns from that
PNG with Pillow and iconutil. Requires macOS.
"""
from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
SOURCE = ASSETS / "icon.svg"
PREVIEW = ASSETS / "app-icon.png"
CRISP = ASSETS / "app-icon-40.png"
ICNS = ASSETS / "AppIcon.icns"


def run(command: list[str]) -> None:
    subprocess.run(command, check=True, stdout=subprocess.DEVNULL)


def main() -> int:
    if not SOURCE.exists():
        print(f"missing canonical icon: {SOURCE}", file=sys.stderr)
        return 1
    run(["sips", "-s", "format", "png", str(SOURCE), "--out", str(PREVIEW)])

    with Image.open(PREVIEW) as source:
        icon = source.convert("RGBA")
    if icon.size != (1024, 1024):
        icon = icon.resize((1024, 1024), Image.LANCZOS)
    icon.resize((40, 40), Image.LANCZOS).save(CRISP, "PNG")

    workdir = Path(tempfile.mkdtemp(prefix="noto-iconset-"))
    iconset = workdir / "AppIcon.iconset"
    iconset.mkdir()
    entries = [
        ("icon_16x16.png", 16),
        ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32),
        ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128),
        ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256),
        ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512),
        ("icon_512x512@2x.png", 1024),
    ]
    try:
        for name, px in entries:
            icon.resize((px, px), Image.LANCZOS).save(iconset / name, "PNG")
        run(["iconutil", "-c", "icns", str(iconset), "-o", str(ICNS)])
    finally:
        shutil.rmtree(workdir, ignore_errors=True)

    print(f"source {SOURCE}")
    print(f"wrote {PREVIEW} ({PREVIEW.stat().st_size} bytes)")
    print(f"wrote {CRISP} ({CRISP.stat().st_size} bytes)")
    print(f"wrote {ICNS} ({ICNS.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
