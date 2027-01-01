#!/usr/bin/env python3
"""Generate the Noto app icon (.icns + 1024px preview).

The icon follows the app's visual language: a warm paper tile, ink-colored
"N", and an amber caret. Requires Pillow and macOS iconutil.
"""
from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
S = 4  # supersampling factor
SIZE = 1024
W = SIZE * S


def sc(*values: float) -> tuple[int, ...]:
    return tuple(round(v * S) for v in values)


def vertical_gradient(top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    image = Image.new("RGB", (W, W))
    draw = ImageDraw.Draw(image)
    for y in range(W):
        t = y / (W - 1)
        color = tuple(round(top[i] + (bottom[i] - top[i]) * t) for i in range(3))
        draw.line([(0, y), (W, y)], fill=color)
    return image.convert("RGBA")


def rounded_mask(box: tuple[int, int, int, int], radius: float) -> Image.Image:
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=sc(radius)[0], fill=255)
    return mask


def rounded_gradient_mask(
    box: tuple[float, float, float, float],
    radius: float,
    top: tuple[int, int, int],
    bottom: tuple[int, int, int],
) -> Image.Image:
    gradient = vertical_gradient(top, bottom)
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).rounded_rectangle(sc(*box), radius=sc(radius)[0], fill=255)
    image = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    image.paste(gradient, (0, 0), mask)
    return image


def main() -> int:
    ASSETS.mkdir(parents=True, exist_ok=True)
    # Soft physical shadow under the tile.
    shadow = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    ImageDraw.Draw(shadow).rounded_rectangle(
        sc(100, 116, 924, 940), radius=sc(188)[0], fill=(40, 28, 12, 92)
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(sc(26)[0]))

    # Warm paper tile.
    tile_box = (100, 100, 924, 924)
    mask = rounded_mask(sc(*tile_box), 188)
    paper = vertical_gradient((252, 247, 236), (234, 222, 200))
    tile = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    tile.paste(paper, (0, 0), mask)

    # Fine paper grain, kept subtle.
    grain = Image.effect_noise((W, W), 7).convert("L")
    grain_rgba = Image.merge(
        "RGBA",
        (
            grain.point(lambda v: 120),
            grain.point(lambda v: 108),
            grain.point(lambda v: 86),
            grain.point(lambda v: 14),
        ),
    )
    tile = Image.alpha_composite(tile, Image.composite(grain_rgba, Image.new("RGBA", (W, W), (0, 0, 0, 0)), mask))

    # Light top edge and a soft inner border give the tile some depth.
    edge = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    edge_draw = ImageDraw.Draw(edge)
    edge_draw.rounded_rectangle(sc(*tile_box), radius=sc(188)[0], outline=(255, 255, 255, 130), width=sc(4)[0])
    edge = Image.composite(edge, Image.new("RGBA", (W, W), (0, 0, 0, 0)), mask)

    # Ink "N": two stems plus a diagonal with round caps.
    ink = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    draw = ImageDraw.Draw(ink)
    color = (32, 29, 24, 255)
    stroke = 92
    left_x, right_x = 306.0, 640.0
    top_y, bottom_y = 318.0, 710.0
    draw.line(sc(left_x, top_y, left_x, bottom_y), fill=color, width=sc(stroke)[0])
    draw.line(sc(right_x, top_y, right_x, bottom_y), fill=color, width=sc(stroke)[0])
    draw.line(sc(left_x, top_y, right_x, bottom_y), fill=color, width=sc(stroke)[0])
    cap_radius = stroke / 2
    for x, y in (
        (left_x, top_y),
        (left_x, bottom_y),
        (right_x, top_y),
        (right_x, bottom_y),
    ):
        draw.ellipse(sc(x - cap_radius, y - cap_radius, x + cap_radius, y + cap_radius), fill=color)

    # Amber caret, the editor's brand accent.
    caret = rounded_gradient_mask((746, 320, 794, 706), 24, (232, 164, 62), (212, 130, 22))
    caret_highlight = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    ImageDraw.Draw(caret_highlight).rounded_rectangle(
        sc(758, 334, 768, 692), radius=sc(5)[0], fill=(255, 240, 200, 60)
    )

    master = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    master = Image.alpha_composite(master, shadow)
    master = Image.alpha_composite(master, tile)
    master = Image.alpha_composite(master, edge)
    master = Image.alpha_composite(master, ink)
    master = Image.alpha_composite(master, caret)
    master = Image.alpha_composite(master, caret_highlight)

    icon_1024 = master.resize((SIZE, SIZE), Image.LANCZOS)
    preview = ASSETS / "app-icon.png"
    icon_1024.save(preview, "PNG")

    # Build the Apple iconset from the 1024 master.
    iconset = Path(tempfile.mkdtemp(prefix="noto-iconset-")) / "AppIcon.iconset"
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
    for name, px in entries:
        icon_1024.resize((px, px), Image.LANCZOS).save(iconset / name, "PNG")

    icns = ASSETS / "AppIcon.icns"
    try:
        subprocess.run(
            ["iconutil", "-c", "icns", str(iconset), "-o", str(icns)],
            check=True,
        )
    finally:
        shutil.rmtree(iconset.parent, ignore_errors=True)

    print(f"wrote {icns} ({icns.stat().st_size} bytes)")
    print(f"wrote {preview} ({preview.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
