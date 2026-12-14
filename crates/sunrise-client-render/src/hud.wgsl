struct Hud {
    size: vec4<f32>,
    // Blend::EndPortal: atlas rects (u0, v0, width, height) of end_sky.png and
    // end_portal.png, then vanilla's GameTime in x.
    end_portal: array<vec4<f32>, 3>,
    // The live walls' clock travels per vertex (HudVertex::wall -> @location(6)), not here:
    // one frame can hold several walls on different scenes (see the live-wall section below).
}
@group(0) @binding(0) var<uniform> hud: Hud;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;
// enchanted_glint_item on its own repeating texture (vanilla's GlintSampler).
@group(0) @binding(3) var glint_tex: texture_2d<f32>;
@group(0) @binding(4) var glint_sampler: sampler;
@group(0) @binding(5) var linear_sampler: sampler;
// enchanted_glint_armor, the armour layers' GlintSampler (entity.wgsl's glint_armor_tex).
@group(0) @binding(6) var glint_armor_tex: texture_2d<f32>;
// The frame's 16x16 lightmap, sampled when a HUD item vertex carries explicit packed light.
@group(0) @binding(7) var lightmap: texture_2d<f32>;
struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    // projection_from_position(gl_Position): the End portal's texProj0.
    @location(2) proj: vec4<f32>,
    @location(3) glint_uv: vec2<f32>,
    // Packed explicit light flags & byte lanes:
    // bit 24: sample lightmap (bits 0..8 = block, bits 8..16 = sky);
    // bit 25: explicit item alpha cutoff 0.1 (`ITEM_CUTOUT` / `ITEM_TRANSLUCENT`).
    @location(4) @interpolate(flat) light: u32,
}
@vertex fn vs_main(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>, @location(3) depth: f32, @location(4) glint_uv: vec2<f32>, @location(5) light: u32) -> Out {
    let pixels = pos * hud.size.z;
    var out: Out;
    out.clip = vec4(pixels.x / hud.size.x * 2.0 - 1.0, 1.0 - pixels.y / hud.size.y * 2.0, depth, 1.0);
    out.uv = uv;
    out.color = color;
    out.proj = vec4(out.clip.xy * 0.5 + 0.5, out.clip.zw);
    out.glint_uv = glint_uv;
    out.light = light;
    return out;
}
@fragment fn fs_main(in: Out) -> @location(0) vec4<f32> {
    // u >= 2: the GLINT_TEXTURING sample over the item, masked by the item's
    // texture alpha (item.fsh's ALPHA_CUTOUT and GLINT path). u >= 4: the same
    // over a GUI model's armour, from enchanted_glint_armor (ARMOR_ENTITY_GLINT).
    if in.uv.x >= 2.0 {
        let armor = in.uv.x >= 4.0;
        let offset = select(2.0, 4.0, armor);
        let mask = textureSample(atlas, atlas_sampler, in.uv - vec2(offset, 0.0)).a;
        let item_sample = textureSample(glint_tex, glint_sampler, in.glint_uv);
        let armor_sample = textureSample(glint_armor_tex, glint_sampler, in.glint_uv);
        if mask < 0.1 { discard; }
        let glint = hud.size.w * select(item_sample, armor_sample, armor);
        // The vertex colour multiplies the glint as it does the item under it: white (every
        // glint the game draws) leaves it; a mod's tinted item (`GuiCanvas::item_tinted`) fades
        // and colours it with the item.
        return vec4(glint.rgb * glint.rgb * in.color.rgb * in.color.a, mask * in.color.a);
    }
    return textured(in);
}
// The bound texture, tinted: what `fs_main` draws below its glint markers.
fn textured(in: Out) -> vec4<f32> {
    // Map tiles in their own pages (map_tiles.wgsl) carry U far below zero. The atlas is
    // still sampled first, where the derivatives are uniform.
    var texel = textureSample(atlas, atlas_sampler, in.uv);
    if in.uv.x < -8192.0 { texel = separate_map_texel(in.uv); }
    var c = texel * in.color;
    let cutoff = select(0.004, 0.1, (in.light & 0x02000000u) != 0u);
    if c.a < cutoff { discard; }
    if (in.light & 0x01000000u) != 0u {
        let block_l = f32(in.light & 0xFFu);
        let sky_l = f32((in.light >> 8u) & 0xFFu);
        let lm_uv = clamp(vec2(block_l, sky_l) / 256.0 + 0.5 / 16.0, vec2(0.5 / 16.0), vec2(15.5 / 16.0));
        let lm = textureSampleLevel(lightmap, linear_sampler, lm_uv, 0.0);
        c = vec4(c.rgb * lm.rgb, c.a);
    }
    return c;
}
// A standalone picture (hud/pictures.rs) with its own texture and sampler bound as `atlas`:
// every UV is the picture's, unclamped (`innerBlit`), so a repeating picture at u >= 2 is not
// read as a glint marker.
@fragment fn fs_picture(in: Out) -> @location(0) vec4<f32> {
    return textured(in);
}
// OptiFine CIT glint layers (hud/cit_glint.rs): every rule's texture in one array, the slot in
// the vertex colour's red and the layer's intensity in its alpha. Masked by the item's texture
// as the vanilla glint is, then blended by the pipeline the rule's `blend` asks for.
struct CitSlot {
    rgba: vec4<f32>,
    // x: linear filtering (`blur`).
    blur: vec4<f32>,
}
struct CitSlots {
    slots: array<CitSlot, 256>,
}
// The glint array is bound twice, once per sampler: naga's GLSL writer pairs each image with one
// sampler, so one image sampled through both cannot run on OpenGL (#2386).
@group(1) @binding(0) var cit_tex: texture_2d_array<f32>;
@group(1) @binding(1) var cit_blur: sampler;
@group(1) @binding(2) var cit_nearest: sampler;
@group(1) @binding(3) var<uniform> cit: CitSlots;
@group(1) @binding(4) var cit_tex_sharp: texture_2d_array<f32>;
@fragment fn fs_cit_glint(in: Out) -> @location(0) vec4<f32> {
    let mask = textureSample(atlas, atlas_sampler, in.uv).a;
    let index = u32(round(in.color.r * 255.0));
    let slot = cit.slots[index];
    let blurred = textureSampleLevel(cit_tex, cit_blur, in.glint_uv, index, 0.0);
    let sharp = textureSampleLevel(cit_tex_sharp, cit_nearest, in.glint_uv, index, 0.0);
    if mask < 0.1 { discard; }
    // The layer's colour times its intensity (the glint strength option included) in alpha,
    // cut where vanilla's glint shader cuts, which CIT Resewn draws through.
    var t = select(sharp, blurred, slot.blur.x > 0.5) * slot.rgba;
    t.a *= in.color.a;
    if t.a < 0.1 { discard; }
    return t;
}
// A non-negative IEEE half (`quad_tiled`'s extent halves) in the low 16 bits of `bits`, decoded
// with integer and `exp2` arithmetic only: GLSL 330, which the OpenGL backend runs, has no
// `unpackHalf2x16`.
fn half_bits(bits: u32) -> f32 {
    let exponent = (bits >> 10u) & 0x1Fu;
    let mantissa = f32(bits & 0x3FFu);
    if exponent == 0u {
        return mantissa * exp2(-24.0);
    }
    return (1.0 + mantissa / 1024.0) * exp2(f32(exponent) - 15.0);
}
// Blend::Tiled (HudBatch::quad_tiled): `uv` is the place on a grid repeating the sprite whose
// atlas origin is `glint_uv` and whose atlas extent is the two halves of `light`. Each pixel
// samples the texel its centre's place falls on, at level 0 of the atlas (its only one) through
// the atlas sampler, so the wrap's jump at a repeat's edge never picks a level.
@fragment fn fs_tiled(in: Out) -> @location(0) vec4<f32> {
    let extent = vec2(half_bits(in.light & 0xFFFFu), half_bits(in.light >> 16u));
    let uv = in.glint_uv + fract(in.uv) * extent;
    let c = textureSampleLevel(atlas, atlas_sampler, uv, 0.0) * in.color;
    if c.a < 0.004 { discard; }
    return c;
}
@fragment fn fs_crosshair(in: Out) -> @location(0) vec4<f32> {
    let c = textureSample(atlas, atlas_sampler, in.uv) * in.color;
    if c.a == 0.0 { discard; }
    return c;
}
// RenderPipelines.VIGNETTE (WinScreen's credits vignette): bilinear sample of
// credits_vignette.png (which has blur: true in its .mcmeta and a wrapped border in the atlas).
@fragment fn fs_vignette(in: Out) -> @location(0) vec4<f32> {
    let c = textureSample(atlas, linear_sampler, in.uv) * in.color;
    return vec4(c.rgb, 1.0);
}
// rendertype_end_portal.fsh (entity.wgsl has the same for portal blocks).
const PORTAL_COLORS = array<vec3<f32>, 16>(
    vec3(0.022087, 0.098399, 0.110818),
    vec3(0.011892, 0.095924, 0.089485),
    vec3(0.027636, 0.101689, 0.100326),
    vec3(0.046564, 0.109883, 0.114838),
    vec3(0.064901, 0.117696, 0.097189),
    vec3(0.063761, 0.086895, 0.123646),
    vec3(0.084817, 0.111994, 0.166380),
    vec3(0.097489, 0.154120, 0.091064),
    vec3(0.106152, 0.131144, 0.195191),
    vec3(0.097721, 0.110188, 0.187229),
    vec3(0.133516, 0.138278, 0.148582),
    vec3(0.070006, 0.243332, 0.235792),
    vec3(0.196766, 0.142899, 0.214696),
    vec3(0.047281, 0.315338, 0.321970),
    vec3(0.204675, 0.390010, 0.302066),
    vec3(0.080955, 0.314821, 0.661491),
);
fn portal_sample(rect: vec4<f32>, p: vec4<f32>) -> vec3<f32> {
    let st = fract(p.xy / p.w);
    return textureSampleLevel(atlas, atlas_sampler, rect.xy + st * rect.zw, 0.0).rgb;
}
fn portal_layer(p: vec4<f32>, layer: f32) -> vec4<f32> {
    let a = radians((layer * layer * 4321.0 + layer * 9.0) * 2.0);
    let c = cos(a);
    let s = sin(a);
    let k = (4.5 - layer / 4.0) * 2.0;
    var v = vec4(k * (c * p.x - s * p.y), k * (s * p.x + c * p.y), p.z, p.w);
    v = vec4(v.x + 17.0 / layer * v.w, v.y + (2.0 + layer / 1.5) * (hud.end_portal[2].x * 1.5) * v.w, v.z, v.w);
    return vec4(0.5 * v.x + 0.25 * v.w, 0.5 * v.y + 0.25 * v.w, v.z, v.w);
}
// RenderPipelines.END_PORTAL (WinScreen's poem background): end_sky and 15
// layers of end_portal.png.
@fragment fn fs_end_portal(in: Out) -> @location(0) vec4<f32> {
    var c = portal_sample(hud.end_portal[0], in.proj) * PORTAL_COLORS[0];
    for (var i = 0; i < 15; i++) {
        c += portal_sample(hud.end_portal[1], portal_layer(in.proj, f32(i + 1))) * PORTAL_COLORS[i];
    }
    return vec4(c, 1.0);
}

// Zenox live wallpapers: two scenes, computed per pixel from the loop clock.
//
// (This section used to stand in its own file, `hud/live_wall.wgsl`; it lives here because
// `HUD_SHADER` is `hud.wgsl` plus `map_tiles.wgsl`, and the live wall is part of that shader.)
//
// Both scenes are functions of (x, y, phase), where phase = 2*pi*t/15 s: ONE turn
// of the circle per 15-second loop. Every time term is a whole multiple of phase
// (sin(k*phase), k integer), so the frame at t = 15 s is the frame at t = 0 s and
// the loop has no seam. There is no video file and no decoder: the phone draws the
// scene at its own pixel resolution, every frame the launcher draws it — 1080p is
// simply the screen, 60 fps is simply the launcher's frame rate.
//
// Cost per pixel is constant (no loops over particles): every star and every ember
// is found from the pixel's own grid cell by hashing that cell. The scenes avoid
// `pow` in the hot path (a square is a multiply) because this runs on GPUs that
// have no spare cycles at 1080p.
//
// Drawn as a quad by `HudRenderer::draw_range` (`Blend::LiveWall`), positioned in GUI
// pixels like every HUD quad. `uv` spans 0..1 across the quad: the whole scene fills
// the quad, so the screen's wall fills the screen and a settings tile shows the same
// scene in miniature (any clip trims uv to the visible part).
// The clock rides on the vertices (`@location(6)`): .x = phase (radians, one turn per
// 15 s), .y = scene (0 aurora .. 1 forge, between the two during a cross-fade),
// .z = aspect (the quad's width / height: keeps stars and embers round in any shape),
// .w = fade (0..1).

struct WallOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The wall's own clock, carried on the quad's vertices (HudVertex::wall): a frame may
    // hold several walls — the screen's and the settings tiles' previews — on different
    // scenes, while the HUD has one uniform per draw.
    @location(1) clock: vec4<f32>,
};

// The quad's position in GUI pixels (`vs_main`'s projection), its uv = its place on the
// screen the wall is laid out on, and its clock from the vertices.
@vertex fn vs_live_wall(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(6) clock: vec4<f32>,
) -> WallOut {
    let pixels = pos * hud.size.z;
    var out: WallOut;
    out.clip = vec4<f32>(
        pixels.x / hud.size.x * 2.0 - 1.0,
        1.0 - pixels.y / hud.size.y * 2.0,
        0.0,
        1.0,
    );
    out.uv = uv;
    out.clock = clock;
    return out;
}

fn wall_ramp(y: f32) -> vec3<f32> {
    // Vertical colour ramp for aurora: deep navy above, violet haze low.
    let a = vec3<f32>(0.010, 0.022, 0.058);
    let b = vec3<f32>(0.014, 0.036, 0.088);
    let c = vec3<f32>(0.030, 0.030, 0.095);
    let d = vec3<f32>(0.022, 0.018, 0.060);
    let e = vec3<f32>(0.008, 0.008, 0.026);
    var col = mix(a, b, smoothstep(0.0, 0.35, y));
    col = mix(col, c, smoothstep(0.35, 0.62, y));
    col = mix(col, d, smoothstep(0.62, 0.80, y));
    col = mix(col, e, smoothstep(0.80, 1.0, y));
    return col;
}

// 0..1 hash of a grid cell
fn wall_hash(cx: f32, cy: f32, salt: f32) -> f32 {
    return fract(sin(cx * 12.9898 + cy * 78.233 + salt) * 43758.5453);
}

fn wall_aurora(x: f32, y: f32, ph: f32, aspect: f32) -> vec3<f32> {
    var img = wall_ramp(y);
    // Two curtains. base y, amp, waves across, waves per loop, width, colours, power
    for (var i = 0; i < 2; i++) {
        var base = 0.42; var amp = 0.080; var k = 1.20; var sp = 1.0; var wd = 0.110;
        var cl = vec3<f32>(0.15, 0.90, 0.66); var ch = vec3<f32>(0.30, 0.75, 0.95); var pw = 1.00;
        if (i == 1) {
            base = 0.48; amp = 0.090; k = 0.80; sp = -1.0; wd = 0.100;
            cl = vec3<f32>(0.36, 0.28, 0.98); ch = vec3<f32>(0.60, 0.30, 0.92); pw = 0.72;
        }
        let fi = f32(i);
        let arg = 6.2831853 * x;
        let yc = base + amp * sin(arg * k + ph * sp + fi * 1.7)
               + 0.4 * amp * sin(arg * k * 2.7 - ph * sp + fi * 0.9);
        let d = (y - yc) / wd;
        let dt = d + 1.15;
        let dl = d - 0.12;
        let top = exp(-(dt * dt) / 0.55) * 0.55;
        let low = exp(-(dl * dl) / 0.045);
        let body = exp(-(d * d) / 0.55) * 0.55 + top + low * 0.85;
        // vertical rays: two sines; the outer one also bends left and right as it goes
        let r1 = 0.5 + 0.5 * sin(arg * (14.0 + 5.0 * fi) + 2.0 * sin(arg * 2.0 + ph * sp) + fi * 2.1);
        let r2 = 0.5 + 0.5 * sin(arg * (23.0 + 3.0 * fi) - ph * abs(sp) * 2.0 + fi * 1.3);
        let rr = r1 * 0.65 + r2 * 0.35;
        let rays = 0.45 + 0.55 * rr * (0.55 + 0.75 * rr); // ~ rr^1.6 without pow
        let mixv = clamp(0.5 + 0.5 * sin(arg * 0.9 + ph + fi * 2.0), 0.0, 1.0);
        let col = mix(cl, ch, mixv);
        let flick = 0.86 + 0.14 * sin(ph * sp + fi * 1.9);
        img += col * (body * rays * pw * flick * 0.78);
    }
    // horizon haze, one breath per loop
    let hy = y - 0.70;
    let hz = exp(-(hy * hy) / 0.0049) * (0.55 + 0.45 * sin(ph - 1.0)) * 0.30;
    img += vec3<f32>(0.05, 0.28, 0.40) * hz;
    // stars: one per cell of a 26 x 14 grid over the upper sky, the cell hashed
    let cell = floor(vec2<f32>(x * 26.0, y * 14.0));
    let h1 = wall_hash(cell.x, cell.y, 4.1);
    let h2 = wall_hash(cell.x, cell.y, 17.3);
    let h3 = wall_hash(cell.x, cell.y, 29.7);
    let sx = (cell.x + 0.30 + 0.40 * h1) / 26.0;
    let sy = (cell.y + 0.30 + 0.40 * h2) / 14.0;
    let tw = 0.40 + 0.60 * (0.5 + 0.5 * sin(ph * (1.0 + floor(h3 * 3.0)) + h1 * 6.2831853));
    let sz = 0.35 + 0.65 * h3;
    // x is 0..1 across the screen and y 0..1 down it, but the screen is `aspect` times
    // wider than tall: scaling dx by `min(aspect, 1)` keeps a star round on a portrait
    // phone (narrow) and a landscape one (no narrower than 1), and its spacing with it.
    let dx = (x - sx) * 2.1 * min(aspect, 1.0);
    let dy = (y - sy) * 3.2;
    let star = exp(-(dx * dx + dy * dy) / (0.000020 * sz)) * tw * sz * (1.0 - smoothstep(0.40, 0.60, y));
    img += vec3<f32>(0.80, 0.90, 1.0) * (star * 0.85);
    let vx = (x - 0.5) * 1.30;
    let vy = (y - 0.5) * 1.15;
    let v2 = vx * vx + vy * vy;
    let vig = 1.0 - 0.50 * v2 * (0.55 + 0.45 * v2); // ~ v2^1.1 without pow
    img *= clamp(vig, 0.30, 1.0);
    return clamp(img, vec3<f32>(0.0), vec3<f32>(1.0));
}

fn wall_forge(x: f32, y: f32, ph: f32, aspect: f32) -> vec3<f32> {
    // warm dust ramp: charred above, ember-lit below (squares and a cube, no pow)
    let y2 = y * y;
    let y3 = y2 * y;
    var img = vec3<f32>(
        0.045 + 0.30 * y3,
        0.022 + 0.090 * y3,
        0.015 + 0.035 * y3
    );
    // furnace mouth, lower left, breathing once per loop
    let breath = 0.60 + 0.40 * sin(ph + 0.4) + 0.10 * sin(ph * 2.0 + 0.9);
    let gx = (x - 0.22) * 0.95;
    let gy = (y - 1.08) * 1.25;
    let g1 = exp(-(gx * gx + gy * gy) / 0.22);
    img += vec3<f32>(1.00, 0.46, 0.12) * (g1 * breath * 0.95);
    let bx = (x - 0.22) * 1.5;
    let by = (y - 1.08) * 2.2;
    img += vec3<f32>(0.80, 0.26, 0.06) * (exp(-(bx * bx + by * by) / 0.42) * breath * 0.60);
    // heat rays fanning out of the glow
    let ang = atan2((y - 1.08) * 1.25, (x - 0.22) * 0.95 + 0.00001);
    let ray = 0.74 + 0.26 * sin(ang * 13.0 + 2.0 * sin(ph + ang * 2.0)) * (0.65 + 0.35 * sin(ph * 2.0 + 0.7));
    img *= clamp(ray, 0.60, 1.0);
    // dark ridge silhouette with a hot rim
    let ridge = 0.86 + 0.045 * sin(x * 6.9115 + 0.8) + 0.022 * sin(x * 20.7345 + 2.0);
    let rr = y - ridge;
    let m = clamp(rr / 0.02, 0.0, 1.0);
    img *= 1.0 - m * 0.88;
    let rdx = (x - 0.25) / 0.5;
    let rim = exp(-(rr * rr) / 0.000484) * (0.45 + 0.55 * exp(-(rdx * rdx)));
    img += vec3<f32>(1.0, 0.48, 0.14) * (rim * 0.30);
    // smoke drifting one orbit per loop
    for (var i = 0; i < 4; i++) {
        let fi = f32(i);
        let cx = (0.20 + fi * 0.24 + 0.06 * sin(ph + fi * 1.3)) % 1.08;
        let cy = 0.50 - fi * 0.085 + 0.03 * sin(ph + fi * 0.7);
        let dx = (x - cx) * 0.95;
        let dy = (y - cy) * 1.8;
        let w = 0.045 + 0.020 * fi;
        img += vec3<f32>(0.55, 0.20, 0.07) * (exp(-(dx * dx + dy * dy) / w) * 0.22);
    }
    // embers: two lattices of 14 x 9 hashed cells. Each cell holds one ember at a fixed
    // place; it rises `sp` whole screens per loop (fract, so it is the same position at
    // t = 0 and t = 15 s) and fades in and out at the two ends where it wraps.
    let turns = ph / 6.2831853;
    for (var layer = 0; layer < 2; layer++) {
        let fl = f32(layer);
        let sp = 1.0 + fl;
        let cell = floor(vec2<f32>(x * 14.0 + fl *0.5, y * 9.0));
        let h1 = wall_hash(cell.x, cell.y, 7.7 + fl * 3.1);
        let h2 = wall_hash(cell.x, cell.y, 21.3 + fl * 5.3);
        let h3 = wall_hash(cell.x, cell.y, 39.1 + fl * 1.9);
        let sx = (cell.x - fl * 0.5 + 0.25 + 0.5 * h1) / 14.0;
        // rises from the bottom (v = 1) to the top (v = 0), `sp` spans per loop
        let v = fract((cell.y + 0.25 + 0.5 * h2) / 9.0 + turns * sp);
        let sy = 1.0 - v * 1.06 + 0.03;
        let tw = 0.40 + 0.60 * (0.5 + 0.5 * sin(ph * (2.0 + floor(h3 * 3.0)) + h1 * 6.2831853));
        let sz = 0.45 + 0.55 * h3;
        let dx = (x - sx) * 3.2 * min(aspect, 1.0);
        let dy = (y - sy) * 3.2;
        let r2 = dx * dx + dy * dy;
        let core = exp(-r2 / (0.000022 * sz)) * tw;
        let halo = exp(-r2 / (0.00055 * sz)) * tw * 0.25;
        let heat = clamp(sy * 1.25, 0.0, 1.0);
        let heat2 = heat * (0.4 + 0.6 * heat); // ~ heat^0.6..1 without pow: a softer foot
        let alive = smoothstep(0.0, 0.10, v) * (1.0 - smoothstep(0.86, 1.0, v));
        img += vec3<f32>(1.0, 0.55, 0.18) * ((core * 1.25 + halo) * (0.35 + 0.65 * heat2) * alive * (0.55 + 0.45 * fl));
    }
    let vx = (x - 0.5) * 1.28;
    let vy = (y - 0.5) * 1.12;
    let v2 = vx * vx + vy * vy;
    let vig = 1.0 - 0.44 * v2 * (0.55 + 0.45 * v2);
    img *= clamp(vig, 0.36, 1.0);
    return clamp(img, vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment fn fs_live_wall(in: WallOut) -> @location(0) vec4<f32> {
    let ph = in.clock.x;      // radians: one turn per 15 s
    let scene = in.clock.y;   // 0 aurora .. 1 forge (between: cross-fade)
    let fade = in.clock.w;    // 0..1
    // A preview card's clock carries its own aspect (the card's shape), so the card shows
    // the scene shaped for the card; the screen's wall carries the screen's.
    let aspect = max(in.clock.z, 0.05);
    let x = in.uv.x;
    let y = in.uv.y;
    var col: vec3<f32>;
    if (scene <= 0.001) {
        col = wall_aurora(x, y, ph, aspect);
    } else if (scene >= 0.999) {
        col = wall_forge(x, y, ph, aspect);
    } else {
        col = mix(wall_aurora(x, y, ph, aspect), wall_forge(x, y, ph, aspect), scene);
    }
    // The pipeline uses standard (non-premultiplied) ALPHA_BLENDING: keep the
    // scene color straight and use fade only as its alpha, or the blend would
    // apply fade twice to the color.
    return vec4<f32>(col, fade);
}
