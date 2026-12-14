//! Zenox Launcher's own skin presets: characters a player can put on without
//! opening an image editor, a skin file or an account.
//!
//! Everything here is painted by this file. The pixels are a 64x64 skin laid out
//! the way Minecraft's own format lays it out (head in the top-left 8/8 block,
//! body/arms/legs across the rest), so a preset can go anywhere a player's own
//! PNG goes: the wardrobe's gallery, the 3D preview, and the game.
//!
//! Deliberately not copies: no Mojang skin, no cape art, no other launcher's
//! characters. Each preset is a Zenox design — a palette and a few shapes — and
//! the file says so in the name it is listed under.
//!
//! Adding one is a single entry in [`PRESETS`]: no image ships in the APK, which
//! is what keeps seven characters down to a few hundred bytes of code.

use image::{Rgba, RgbaImage};

/// One design in the preset strip.
pub struct Preset {
    /// Stable key: it is what the wardrobe records when the preset is applied.
    pub id: &'static str,
    /// What the player sees on the tile.
    pub title: &'static str,
    /// One line under the title.
    pub note: &'static str,
    /// Whether the character has the slim (3-pixel) arms.
    pub slim: bool,
    /// The paint.
    pub paint: fn() -> RgbaImage,
}

/// The presets, in the order the wardrobe lists them.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "zenox-ember",
        title: "Ember",
        note: "Zenox original · warm",
        slim: false,
        paint: ember,
    },
    Preset {
        id: "zenox-frost",
        title: "Frost",
        note: "Zenox original · cold",
        slim: true,
        paint: frost,
    },
    Preset {
        id: "zenox-moss",
        title: "Moss",
        note: "Zenox original · forest",
        slim: false,
        paint: moss,
    },
    Preset {
        id: "zenox-void",
        title: "Void",
        note: "Zenox original · dark",
        slim: true,
        paint: void,
    },
    Preset {
        id: "zenox-sunset",
        title: "Sunset",
        note: "Zenox original · light",
        slim: false,
        paint: sunset,
    },
    Preset {
        id: "zenox-steel",
        title: "Steel",
        note: "Zenox original · plated",
        slim: false,
        paint: steel,
    },
    Preset {
        id: "zenox-tide",
        title: "Tide",
        note: "Zenox original · sea",
        slim: true,
        paint: tide,
    },
];

/// The preset under `id`, if it is one of ours.
pub fn by_id(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.id == id)
}

/// The preset whose paint is byte-for-byte `image`'s, if the player is wearing
/// one of ours: how the wardrobe knows to show "Ember" rather than a file name.
pub fn matching(image: &RgbaImage) -> Option<&'static Preset> {
    PRESETS
        .iter()
        .find(|preset| (preset.paint)() == *image)
}

// ---- the paint ----
//
// A 64x64 skin is six faces per body part, laid out in fixed blocks. These are
// the format's own coordinates (Java Edition, 64x64):
//
//   head     block at (0,0)      body  block at (16,16)   outer layers at y+32
//   right arm block at (40,16)   left arm at (32,48)
//   right leg block at (0,16)    left leg at (16,48)
//
// and inside a 16x16 block: top (4,0,w,4), bottom (8,0,w,4), right (0,4,w,12),
// front (4,4,w,12), left (8,4,w,12), back (12,4,w,12). A preset fills the front,
// back and sides; the top and bottom of a part are filled with the same palette
// so a turned character has no holes.

fn put(im: &mut RgbaImage, x: u32, y: u32, color: [u8; 4]) {
    if x < im.width() && y < im.height() {
        im.put_pixel(x, y, Rgba(color));
    }
}

/// A filled rectangle with a two-colour checker of `size` pixels.
fn block(
    im: &mut RgbaImage,
    x0: u32,
    y0: u32,
    w: u32,
    h: u32,
    a: [u8; 4],
    b: [u8; 4],
    size: u32,
) {
    for y in 0..h {
        for x in 0..w {
            let cell = ((x / size) + (y / size)) % 2;
            put(im, x0 + x, y0 + y, if cell == 0 { a } else { b });
        }
    }
}

/// A strip of `rows` along a block's width: belts, cuffs, boot tops.
fn stripe(im: &mut RgbaImage, x0: u32, y0: u32, w: u32, rows: u32, color: [u8; 4]) {
    for y in 0..rows {
        for x in 0..w {
            put(im, x0 + x, y0 + y, color);
        }
    }
}

fn blank() -> RgbaImage {
    RgbaImage::from_pixel(64, 64, Rgba([0, 0, 0, 0]))
}

/// One body part's block: `w` wide (4 for arms and legs, 3 for slim arms).
fn limb(im: &mut RgbaImage, ox: u32, oy: u32, w: u32, a: [u8; 4], b: [u8; 4], pattern: u32) {
    block(im, ox + 4, oy + 0, w, 4, a, a, pattern); // top
    block(im, ox + 8, oy + 0, w, 4, b, b, pattern); // bottom
    block(im, ox + 0, oy + 4, w, 12, a, b, pattern); // right
    block(im, ox + 4, oy + 4, w, 12, a, b, pattern); // front
    block(im, ox + 8, oy + 4, w, 12, b, a, pattern); // left
    block(im, ox + 12, oy + 4, w, 12, b, b, pattern); // back
}

/// The head: `skin` for the face, `hair` for the crown and the back.
fn head(im: &mut RgbaImage, skin: [u8; 4], hair: [u8; 4], accent: [u8; 4]) {
    block(im, 8, 0, 8, 8, hair, hair, 8); // top
    block(im, 16, 0, 8, 8, hair, hair, 8); // bottom (under the chin)
    block(im, 0, 8, 8, 8, hair, hair, 8); // right
    block(im, 8, 8, 8, 8, skin, skin, 8); // face
    block(im, 16, 8, 8, 8, hair, hair, 8); // left
    block(im, 24, 8, 8, 8, hair, hair, 8); // back
    // hair over the forehead, and two accent eyes
    stripe(im, 8, 8, 8, 2, hair);
    put(im, 10, 11, accent);
    put(im, 13, 11, accent);
}

/// Head, body, arms and legs in one palette: the shape every preset shares.
fn figure(
    top: [u8; 4],
    bottom: [u8; 4],
    skin: [u8; 4],
    hair: [u8; 4],
    accent: [u8; 4],
    slim: bool,
) -> RgbaImage {
    let mut im = blank();
    let pattern = 4;
    head(&mut im, skin, hair, accent);
    // body: front (20,20) 8x12, back (32,20), sides (16,20) and (28,20)
    block(&mut im, 20, 16, 8, 4, top, top, pattern); // top
    block(&mut im, 28, 16, 8, 4, bottom, bottom, pattern); // bottom
    block(&mut im, 16, 20, 4, 12, top, bottom, pattern); // right
    block(&mut im, 20, 20, 8, 12, top, bottom, pattern); // front
    block(&mut im, 28, 20, 4, 12, bottom, top, pattern); // left
    block(&mut im, 32, 20, 8, 12, bottom, bottom, pattern); // back
    stripe(&mut im, 20, 28, 8, 2, accent); // belt
    let arm_w = if slim { 3 } else { 4 };
    limb(&mut im, 40, 16, arm_w, top, skin, pattern); // right arm, bare hands
    limb(&mut im, 32, 48, arm_w, top, skin, pattern); // left arm
    limb(&mut im, 0, 16, 4, bottom, bottom, pattern); // right leg
    limb(&mut im, 16, 48, 4, bottom, bottom, pattern); // left leg
    stripe(&mut im, 4, 30, 4, 2, accent); // boot tops
    stripe(&mut im, 20, 62, 4, 2, accent);
    im
}

fn ember() -> RgbaImage {
    figure(
        [196,
        74,
        42,
        255],
        [58,
        34,
        30,
        255],
        [222,
        168,
        132,
        255],
        [92,
        40,
        28,
        255],
        [255,
        196,
        96,
        255],
        false,
    )
}
fn frost() -> RgbaImage {
    figure(
        [176,
        206,
        232,
        255],
        [46,
        66,
        96,
        255],
        [228,
        206,
        190,
        255],
        [226,
        236,
        248,
        255],
        [96,
        176,
        255,
        255],
        true,
    )
}
fn moss() -> RgbaImage {
    figure(
        [74,
        122,
        74,
        255],
        [42,
        62,
        44,
        255],
        [206,
        168,
        132,
        255],
        [62,
        44,
        32,
        255],
        [178,
        232,
        120,
        255],
        false,
    )
}
fn void() -> RgbaImage {
    figure(
        [40,
        36,
        64,
        255],
        [18,
        16,
        30,
        255],
        [150,
        132,
        168,
        255],
        [26,
        22,
        40,
        255],
        [150,
        110,
        255,
        255],
        true,
    )
}
fn sunset() -> RgbaImage {
    figure(
        [240,
        156,
        108,
        255],
        [104,
        62,
        122,
        255],
        [226,
        182,
        150,
        255],
        [148,
        78,
        96,
        255],
        [255,
        226,
        150,
        255],
        false,
    )
}
fn steel() -> RgbaImage {
    figure(
        [140,
        148,
        166,
        255],
        [70,
        76,
        92,
        255],
        [212,
        176,
        148,
        255],
        [58,
        52,
        48,
        255],
        [198,
        220,
        255,
        255],
        false,
    )
}
fn tide() -> RgbaImage {
    figure(
        [52,
        116,
        158,
        255],
        [28,
        54,
        84,
        255],
        [204,
        164,
        132,
        255],
        [32,
        40,
        56,
        255],
        [120,
        240,
        226,
        255],
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_preset_is_a_64x64_skin_with_a_face() {
        for preset in PRESETS {
            let image = (preset.paint)();
            assert_eq!(image.dimensions(), (64, 64), "{}", preset.id);
            // the face block (8,8 in the format's layout) is opaque: a preset with
            // no head would show the mannequin's grey through it in the preview
            for y in 8..16 {
                for x in 8..16 {
                    assert_eq!(image.get_pixel(x, y)[3], 255, "{} face {x},{y}", preset.id);
                }
            }
        }
    }

    #[test]
    fn presets_are_distinct_and_findable() {
        let mut seen = Vec::new();
        for preset in PRESETS {
            assert!(by_id(preset.id).is_some());
            let image = (preset.paint)();
            assert!(!seen.contains(&image), "{} duplicates another preset", preset.id);
            seen.push(image.clone());
            assert_eq!(matching(&image).map(|p| p.id), Some(preset.id));
        }
        assert!(by_id("zenox-nothing").is_none());
    }

    #[test]
    fn slim_presets_have_narrow_arms() {
        for preset in PRESETS.iter().filter(|p| p.slim) {
            let image = (preset.paint)();
            // the right arm's front is 3 wide on a slim model: its fourth column
            // is untouched, which is what the game's slim arm leaves bare
            for y in 20..32 {
                assert_eq!(image.get_pixel(47, y)[3], 0, "{} arm column 4", preset.id);
            }
        }
        for preset in PRESETS.iter().filter(|p| !p.slim) {
            let image = (preset.paint)();
            assert_ne!(image.get_pixel(47, 24)[3], 0, "{} classic arm covers 4", preset.id);
        }
    }
}
