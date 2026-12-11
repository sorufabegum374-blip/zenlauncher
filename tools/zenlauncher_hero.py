"""Bakes the app icon into `crates/sunrise-client/src/ha_launcher/zen_hero.rs`.

The launcher draws its hero with `Ui::image`, which takes raw RGBA, and decoding a PNG at
startup would spend the one frame a phone cannot spare. Run this after changing the icon:

    python tools/zenlauncher_hero.py
"""
import pathlib
from PIL import Image

ICON = pathlib.Path("packaging/icons/hicolor/128x128/apps/zenlauncher.png")
OUT = pathlib.Path("crates/sunrise-client/src/ha_launcher/zen_hero.rs")

img = Image.open(ICON).convert("RGBA")
w, h = img.size
data = img.tobytes()
lines = [
    "//! ZenLauncher's icon, for the launcher's own hero: the same art as the app icon, as raw",
    "//! RGBA bytes so the launcher draws it with no decoder at startup (a phone's first frame is",
    "//! the one that matters, and `Ui::image` takes exactly this). Generated once by",
    "//! `tools/zenlauncher_hero.py`; change the icon and run it again.",
    "",
    "/// Width of [`HERO_RGBA`], in pixels.",
    f"pub const HERO_W: u32 = {w};",
    "/// Height of [`HERO_RGBA`], in pixels.",
    f"pub const HERO_H: u32 = {h};",
    "/// The icon: `HERO_W * HERO_H` RGBA8 pixels, row by row.",
    "pub const HERO_RGBA: &[u8] = &[",
]
for i in range(0, len(data), 20):
    lines.append("    " + ", ".join(str(b) for b in data[i : i + 20]) + ",")
lines.append("];")
OUT.write_text("\n".join(lines) + "\n")
print(f"wrote {OUT} ({w}x{h})")
