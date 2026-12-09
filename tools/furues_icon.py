#!/usr/bin/env python3
"""Generate FURUES' original glass F launcher icon at the Android/desktop sizes.

Requires Pillow. The PNGs are the shipped assets; this script is their editable source.
"""
from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "packaging/icons/hicolor"
S = 1024


def rounded_mask(box: tuple[int, int, int, int], radius: int) -> Image.Image:
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle(box, radius=radius, fill=255)
    return mask


def vertical_gradient(top: tuple[int, int, int], bottom: tuple[int, int, int]) -> Image.Image:
    image = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    pixels = image.load()
    for y in range(S):
        t = y / (S - 1)
        row = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
        for x in range(S):
            pixels[x, y] = (*row, 255)
    return image


def make_icon() -> Image.Image:
    # Dark violet ground with a soft, original violet-to-cyan wash.
    bg = Image.new("RGBA", (S, S))
    px = bg.load()
    for y in range(S):
        for x in range(S):
            t = (x * 0.48 + y * 0.52) / (S - 1)
            base = [round(a + (b - a) * t) for a, b in zip((20, 12, 34), (7, 7, 15))]
            d1 = ((x - 285) ** 2 + (y - 250) ** 2) ** 0.5
            d2 = ((x - 790) ** 2 + (y - 800) ** 2) ** 0.5
            g1 = max(0.0, 1.0 - d1 / 720.0) ** 2
            g2 = max(0.0, 1.0 - d2 / 680.0) ** 2
            color = (
                min(255, round(base[0] + 37 * g1 + 8 * g2)),
                min(255, round(base[1] + 20 * g1 + 37 * g2)),
                min(255, round(base[2] + 55 * g1 + 52 * g2)),
            )
            px[x, y] = (*color, 255)

    # Glass-like F: one vertical stem and two rounded bars, visibly distinct from the old Z mark.
    mark = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(mark)
    d.rounded_rectangle((285, 232, 414, 800), radius=62, fill=255)
    d.rounded_rectangle((300, 232, 742, 365), radius=62, fill=255)
    d.rounded_rectangle((300, 430, 655, 563), radius=62, fill=255)

    # Low-cost outer glow, then the coloured glass face.
    glow = mark.filter(ImageFilter.GaussianBlur(36))
    glow_layer = Image.new("RGBA", (S, S), (118, 68, 245, 0))
    glow_layer.putalpha(glow.point(lambda a: round(a * 0.34)))
    bg.alpha_composite(glow_layer)
    face = vertical_gradient((190, 129, 255), (53, 210, 255))
    face.putalpha(mark)
    bg.alpha_composite(face)

    # A restrained white top-edge sheen and fine glass rim.
    sheen = Image.new("RGBA", (S, S), (255, 255, 255, 0))
    sd = ImageDraw.Draw(sheen)
    sd.rounded_rectangle((315, 246, 699, 273), radius=13, fill=(255, 255, 255, 92))
    sd.rounded_rectangle((316, 444, 619, 470), radius=12, fill=(255, 255, 255, 74))
    sheen.putalpha(ImageChops_multiply(sheen.getchannel("A"), mark))
    bg.alpha_composite(sheen)

    rim = Image.new("RGBA", (S, S), (255, 255, 255, 0))
    rd = ImageDraw.Draw(rim)
    rd.rounded_rectangle((285, 232, 414, 800), radius=62, outline=(255, 255, 255, 84), width=3)
    rd.rounded_rectangle((300, 232, 742, 365), radius=62, outline=(255, 255, 255, 90), width=3)
    rd.rounded_rectangle((300, 430, 655, 563), radius=62, outline=(255, 255, 255, 72), width=3)
    bg.alpha_composite(rim)

    # Rounded app tile and iridescent outline; pixels outside the tile stay transparent.
    tile = rounded_mask((8, 8, S - 9, S - 9), 174)
    bg.putalpha(tile)
    border = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    bd = ImageDraw.Draw(border)
    bd.rounded_rectangle((9, 9, S - 10, S - 10), radius=174,
                         outline=(158, 116, 255, 255), width=8)
    bd.rounded_rectangle((14, 14, S - 15, S - 15), radius=170,
                         outline=(95, 215, 255, 90), width=2)
    bg.alpha_composite(border)
    bg.putalpha(tile)
    return bg


def ImageChops_multiply(a: Image.Image, b: Image.Image) -> Image.Image:
    # Keep the highlight strictly inside the F silhouette.
    from PIL import ImageChops

    return ImageChops.multiply(a, b)


def main() -> None:
    icon = make_icon()
    for size in (48, 128, 256, 512):
        path = OUT / f"{size}x{size}/apps/zenlauncher.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        icon.resize((size, size), Image.Resampling.LANCZOS).save(path, optimize=True)
        print(path.relative_to(ROOT))


if __name__ == "__main__":
    main()
