// The ground, in pixel art: every pixel of the screen first finds its square in a grid of 20 to a tile, and all
// that is decided is decided for that square. Tones are counted, borders are hard, water moves in steps.

struct Globals {
    cam: vec2f,
    size: vec2f,
    world: vec2f,
    scale: f32,
    time: f32,
    season: vec4f,
    snow: f32,
    realms: f32,
    grid: f32,
    quality: f32,
    wind: vec2f,
    shake: vec2f,
    // the colour of the light, and how dark the night is
    sun: vec4f,
};
struct Look { lush: vec4f, dry: vec4f, mix: vec4f };

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var base: texture_2d<u32>;
@group(0) @binding(2) var extra: texture_2d<u32>;
@group(0) @binding(3) var relief: texture_2d<f32>;
@group(0) @binding(4) var owner: texture_2d<u32>;
@group(0) @binding(5) var noise: texture_2d<f32>;
@group(0) @binding(6) var wrap: sampler;
@group(0) @binding(7) var edge: sampler;
@group(0) @binding(8) var<storage, read> looks: array<Look>;
@group(0) @binding(9) var<storage, read> colours: array<vec4f>;
@group(0) @binding(10) var shadows: texture_2d<f32>;

const SEA = 96.0;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

fn hash(p: vec2f) -> vec3f {
    var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx);
}

// `k` is how many times the noise repeats in a tile: what is finer than the grid is averaged.
fn n(p: vec2f, k: f32) -> vec4f {
    return textureSampleLevel(noise, wrap, p * k, clamp(log2(k * 512.0 / g.grid), 0.0, 6.0));
}
fn height(p: vec2f) -> f32 { return textureSampleLevel(relief, edge, p / g.world, 0.0).r; }

// Threshold of the 4 by 4 pattern that mixes two tones.
fn dither(c: vec2f) -> f32 {
    let q = vec2u(vec2i(c) & vec2i(3));
    let x = q.x ^ q.y;
    let v = ((x & 1u) << 3u) | ((q.y & 1u) << 2u) | (x & 2u) | ((q.y & 2u) >> 1u);
    return (f32(v) + 0.5) / 16.0;
}
// Rounds to a number of tones, mixing the pattern only near the change.
fn tones(v: f32, count: f32, d: f32) -> f32 {
    let x = clamp(v, 0.0, 1.0) * (count - 1.0);
    return floor(x + 0.5 + (d - 0.5) * 0.24) / (count - 1.0);
}

// A small drawing of up to 5 by 5 pixels somewhere in a square of 8: 0 nothing, 1 ink.
fn stamp(c: vec2f, chance: f32, salt: f32, a: u32, b: u32) -> vec2f {
    let cell = floor(c / 8.0);
    let r = hash(cell + salt);
    if r.x > chance { return vec2f(0.0); }
    let o = c - cell * 8.0 - floor(r.yz * 4.0);
    if any(o < vec2f(0.0)) || any(o > vec2f(4.0)) { return vec2f(0.0); }
    let bits = select(a, b, r.y > 0.5);
    let i = u32(o.y) * 5u + u32(o.x);
    return vec2f(f32((bits >> i) & 1u), r.z);
}

// rows from the top, the first pixel in the lowest bit
const TUFT_A = 0x003A2u; const TUFT_B = 0x00295u;
const PEBBLE_A = 0x000E6u; const PEBBLE_B = 0x00063u;
const FLOWER = 0x00042u;
const WAVE_A = 0x0024Eu; const WAVE_B = 0x0000Fu;
const CRACK_A = 0x08C62u; const CRACK_B = 0x11988u;

// Two inks: the drawing and its light, a pixel up and to the left. 0 nothing, 1 dark, 2 light.
fn tuft(c: vec2f, chance: f32, salt: f32) -> f32 {
    let cell = floor(c / 9.0);
    let r = hash(cell + salt);
    if r.x > chance { return 0.0; }
    let o = c - cell * 9.0 - floor(r.yz * 4.0);
    if any(o < vec2f(0.0)) || any(o > vec2f(4.0)) { return 0.0; }
    // blades that open from the foot
    let kind = u32(r.y * 3.99);
    var dark = array<u32, 4>(0x0E44Au, 0x04E40u, 0x0E640u, 0x04520u);
    var tips = array<u32, 4>(0x00211u, 0x00015u, 0x00009u, 0x0000Au);
    let i = u32(o.y) * 5u + u32(o.x);
    if ((tips[kind] >> i) & 1u) == 1u { return 2.0; }
    return f32((dark[kind] >> i) & 1u);
}

// Stones laid one against the other: x is the tone, y is 1 on the seam between two.
fn stones(c: vec2f, size: vec2f) -> vec2f {
    let u = c / size;
    let at = floor(u);
    var first = 9.0; var second = 9.0; var who = vec2f(0.0); var off = vec2f(0.0);
    for (var j = -1; j <= 1; j++) {
        for (var i = -1; i <= 1; i++) {
            let cell = at + vec2f(f32(i), f32(j));
            let h = hash(cell);
            let d = u - (cell + 0.15 + h.xy * 0.7);
            let l = dot(d, d);
            if l < first { second = first; first = l; who = h.yz; off = d; } else if l < second { second = l; }
        }
    }
    let seam = step(sqrt(second) - sqrt(first), 0.085);
    return vec2f((who.x - 0.5) * 0.5 - (off.x * 0.8 + off.y) * 0.75, seam);
}

fn water(p: vec2f, c: vec2f, h: f32, wet: f32, stream: f32, d: f32, rim: f32) -> vec3f {
    let t = floor(g.time * 6.0) / 6.0;
    let deep = clamp((SEA - h) / 66.0, 0.0, 1.0);
    let off = smoothstep(0.5, 0.98, wet);
    let big = n(p + vec2f(t * 0.10, t * 0.05), 0.019).r;
    // the deeper, the slower it darkens: the open sea never turns into a black frame around the lands
    var v = 0.66 * (1.0 - exp(-2.3 * deep)) + off * 0.10 + (big - 0.5) * 0.09;
    // and it gets shallow again where it meets the sand around the world
    let shelf = max(9.0, g.world.x * 0.012);
    let slope = n(p, 0.0077).r;
    v = min(v, 0.20 + 0.5 * smoothstep(0.0, g.world.x * 0.13, rim + (slope - 0.5) * g.world.x * 0.07));
    v = clamp(mix(0.10, v, smoothstep(0.0, shelf, rim + (big - 0.5) * shelf)), 0.0, 1.0);
    v = floor(v * 6.0 + 0.5 + (d - 0.5) * 0.6);
    var ramp = array<vec3f, 7>(
        vec3f(0.170, 0.680, 0.640), vec3f(0.075, 0.510, 0.590), vec3f(0.035, 0.345, 0.530), vec3f(0.022, 0.235, 0.455),
        vec3f(0.016, 0.160, 0.365), vec3f(0.012, 0.105, 0.275), vec3f(0.009, 0.068, 0.200));
    let i = i32(v + 0.5);
    var col = ramp[i];
    // light moving on the bottom of the shallows
    let c1 = n(p + vec2f(t * 0.30, t * 0.16), 0.105).a;
    let c2 = n(p - vec2f(t * 0.22, -t * 0.26) + 3.7, 0.12).a;
    if i <= 1 && abs(c1 - c2) < 0.030 && big > 0.52 { col = mix(col, vec3f(0.42, 0.88, 0.80), 0.42 - 0.12 * f32(i)); }
    // short crests that come and go, two pictures each
    if g.grid > 7.0 {
        let beat = floor(g.time * 1.6);
        let at = c + vec2f(floor(g.time * 2.0), 0.0);
        let cell = floor(at / vec2f(16.0, 8.0));
        let r = hash(cell);
        let o = at - cell * vec2f(16.0, 8.0) - floor(r.yz * vec2f(10.0, 6.0));
        let phase = (beat + floor(r.z * 6.0)) % 6.0;
        if r.x < 0.34 && phase < 3.0 && wet > 0.9 {
            let w = 3.0 + phase;
            let on = (o.y == 0.0 && o.x >= 1.0 && o.x < w) || (o.y == 1.0 && (o.x == 0.0 || o.x == w) && phase > 0.0);
            if on { col = mix(col, vec3f(0.62, 0.86, 0.90), select(0.55, 0.3, phase == 1.0) * (1.0 - 0.6 * stream)); }
        }
    }
    // foam: one line on the shore and one that runs to it
    let wob = n(p, 0.043).g * 5.0 + n(p, 0.11).r * 2.0;
    let run = fract(t * 0.16 + wob * 0.21);
    let line = 0.60 + (1.0 - run) * 0.30;
    let foam = vec3f(0.88, 0.97, 0.96);
    if stream < 0.5 {
        if abs(wet - line) < 0.018 + 0.012 * run && run > 0.18 && n(p + t * 0.05, 0.15).g > 0.36 { col = mix(col, foam, 0.35 + 0.5 * run); }
        if wet < 0.565 + 0.02 * sin(t * 1.1 + wob) { col = foam; }
    } else if wet < 0.545 { col = mix(col, foam, 0.45); }
    return col;
}

fn sand_outside(p: vec2f, c: vec2f, d: f32, k: f32) -> vec3f {
    let a = n(p, 0.008);
    var v = 0.5 + (a.r - 0.5) * 0.7;
    v += (sin(p.y * 1.1 + p.x * 0.35 + a.g * 18.0) * 0.5) * 0.35 * smoothstep(0.35, 0.65, a.b + a.r * 0.3);
    v = tones(v, 4.0, k);
    var col = mix(vec3f(0.62, 0.40, 0.17), vec3f(0.86, 0.64, 0.33), v);
    if stamp(c, 0.10, 5.0, PEBBLE_A, PEBBLE_B).x > 0.0 { col *= 0.72; }
    // the edge of the hole where the world was poured: a lit rim and its shade
    if d < 1.2 { col = vec3f(0.30, 0.165, 0.075); }
    else if d < 2.0 { col = vec3f(0.44, 0.26, 0.115); }
    else if d < 2.5 { col = vec3f(0.95, 0.78, 0.46); }
    return col;
}

@fragment
fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let c = floor((g.cam + g.shake + (at.xy - g.size * 0.5) / g.scale) * g.grid);
    let p0 = (c + 0.5) / g.grid;
    let one = 1.0 / g.grid;
    let k = dither(c);
    let slow = n(p0, 0.0077);
    let mid = n(p0, 0.043);
    let fine = n(p0, 0.19);
    let raw = hash(c);
    let bend = (mid.xy - 0.5) * 1.5 + (fine.xy - 0.5) * 0.9;
    let p = p0 + bend;

    // shadows are read at the middle of the square, so they fall on the same grid
    let sq = vec2i(clamp((p0 - g.cam - g.shake) * g.scale + g.size * 0.5, vec2f(0.0), g.size - 1.0));
    let sh = textureLoad(shadows, sq, 0).r;
    let dark = step(0.30, sh) * 0.62 + step(0.08, sh) * step(sh, 0.30) * step(k, sh * 3.0) * 0.45;

    let outside_v = abs(p0 - g.world * 0.5) - g.world * 0.5;
    let out_d = length(max(outside_v, vec2f(0.0))) + min(max(outside_v.x, outside_v.y), 0.0) + (mid.r - 0.5) * 2.0 + (fine.g - 0.5) * 0.8 + 0.8;
    if out_d > 0.8 {
        return vec4f(sand_outside(p0, c, out_d - 0.8, k) * mix(vec3f(1.0), vec3f(0.45, 0.45, 0.62), dark) * g.sun.rgb, 1.0);
    }

    // the coast is a smooth curve through the nine tiles around, cut hard
    let tc = floor(p);
    let f = p - tc - 0.5;
    var wx = array<f32, 3>(0.5 * (0.5 - f.x) * (0.5 - f.x), 0.75 - f.x * f.x, 0.5 * (0.5 + f.x) * (0.5 + f.x));
    var wy = array<f32, 3>(0.5 * (0.5 - f.y) * (0.5 - f.y), 0.75 - f.y * f.y, 0.5 * (0.5 + f.y) * (0.5 + f.y));
    var dy = array<f32, 3>(f.y - 0.5, -2.0 * f.y, f.y + 0.5);
    let last = vec2i(g.world) - 1;
    var wet = 0.0;
    var wet_down = 0.0;
    var stream = 0.0;
    var temp = 0.0;
    var fire = 0.0;
    var road = 0.0;
    var road_down = 0.0;
    var yard = 0.0;
    var soil = 0.0;
    var canopy = 0.0;
    var best = -1.0;
    var kind = 8u;
    var veg = 0.5;
    var ids = array<u32, 9>();
    var ws = array<f32, 9>();
    for (var j = 0; j < 3; j++) {
        for (var i = 0; i < 3; i++) {
            let q = clamp(vec2i(tc) + vec2i(i - 1, j - 1), vec2i(0), last);
            let w = wx[i] * wy[j];
            let b = textureLoad(base, q, 0);
            let e = textureLoad(extra, q, 0);
            temp += w * f32(b.a);
            fire += w * f32(e.r) / 255.0;
            let r = f32(e.g == 1u);
            yard += w * f32(e.g == 2u);
            soil += w * f32(e.g == 3u);
            road += w * r;
            road_down += wx[i] * dy[j] * r;
            canopy += w * f32(e.b) / 255.0;
            ids[j * 3 + i] = b.g;
            ws[j * 3 + i] = w;
            if looks[b.g].mix.w < 0.0 {
                wet += w;
                wet_down += wx[i] * dy[j];
                stream += w * f32(b.g == 3u || b.g == 4u);
            }
        }
    }
    // a river one tile wide still runs without breaking
    wet += stream * 0.30;
    // the biome with most weight around wins the square
    for (var a = 0; a < 9; a++) {
        if looks[ids[a]].mix.w < 0.0 { continue; }
        var s = 0.0;
        for (var b = 0; b < 9; b++) { s += select(0.0, ws[b], ids[b] == ids[a]); }
        if s > best { best = s; kind = ids[a]; }
    }
    veg = f32(textureLoad(base, clamp(vec2i(tc), vec2i(0), last), 0).b) / 255.0;
    let h = height(p0 + bend * 0.4);
    let near = g.grid > 7.0;

    var col: vec3f;
    var glow = vec3f(0.0);
    // lava shines day and night
    var burning = 0.0;
    let sea = wet > 0.5;
    if !sea {
        let look = looks[kind];
        let grass = look.mix.x; let dune = look.mix.y; let rock = look.mix.z; let hot = look.mix.w;

        // four tones between dry and lush, then light and dark patches
        let still = mix(0.5, k, 0.35);
        let tone = tones(veg * 0.9 + (mid.g - 0.5) * 0.36 + (slow.g - 0.5) * 0.3 + 0.05, 4.0, still);
        var ground = mix(look.dry.rgb, look.lush.rgb, tone);
        let patch_ = tones(0.5 + (mid.r - 0.5) * 0.75 + (slow.r - 0.5) * 0.4 + (fine.r - 0.5) * 0.12, 3.0, still);
        ground *= 0.84 + 0.22 * patch_;
        // nothing on the ground is as vivid as a flag
        ground = mix(vec3f(dot(ground, vec3f(0.3, 0.55, 0.15))), ground, 0.94);

        let green = grass * step(0.0, ground.g - ground.r * 0.7);
        ground *= mix(vec3f(1.0), vec3f(1.62, 0.96, 0.50), green * g.season.z * 0.7);
        ground *= mix(vec3f(1.0), vec3f(0.94, 1.10, 0.90), green * g.season.x);
        ground *= mix(vec3f(1.0), vec3f(1.04, 1.0, 0.86), green * g.season.y * 0.6);
        ground *= mix(vec3f(1.0), vec3f(0.94, 0.88, 0.84), green * g.season.w * 0.6);

        let cold = temp - g.snow + (fine.r - 0.5) * 9.0 + (mid.b - 0.5) * 6.0 + (k - 0.5) * 1.6;
        let is_snow = cold < 0.0 && hot < 0.5;
        let worn_at = max(yard, soil * 1.15);
        let track = road + (fine.b - 0.5) * 0.14 + (raw.x - 0.5) * 0.06;

        if near && !is_snow {
            // little drawings on the ground
            if grass > 0.4 {
                let s = tuft(c, select(0.12, 0.66, mid.b > 0.46) * step(worn_at, 0.30), 1.0);
                if s > 1.5 { ground *= vec3f(1.26, 1.24, 1.02); } else if s > 0.5 { ground *= vec3f(0.70, 0.78, 0.76); }
                if stamp(c + 5.0, 0.05, 21.0, PEBBLE_A, PEBBLE_B).x > 0.0 { ground = vec3f(0.36, 0.34, 0.33) * (0.8 + 0.5 * k); }
                let lots = 0.34 * g.season.x + 0.14 * g.season.y + 0.30 * g.season.z;
                let l = stamp(c + 3.0, lots * step(0.46, mid.b), 2.0, FLOWER, FLOWER);
                if l.x > 0.0 {
                    let spring = select(vec3f(0.95, 0.80, 0.16), select(vec3f(0.95, 0.94, 0.90), vec3f(0.90, 0.32, 0.46), l.y > 0.66), l.y > 0.33);
                    let leaf = select(vec3f(0.70, 0.20, 0.05), vec3f(0.88, 0.48, 0.08), l.y > 0.5);
                    ground = select(spring, leaf, g.season.z > 0.5);
                }
            }
            if dune > 0.1 {
                let ripple = sin((p0.y + sin(p0.x * 0.9 + mid.r * 9.0) * 0.35) * 4.2 + slow.g * 30.0);
                if ripple > 0.80 && mid.g > 0.45 { ground *= 0.88; }
                if ripple < -0.86 && mid.g > 0.45 { ground *= 1.08; }
                if stamp(c, 0.10, 3.0, PEBBLE_A, PEBBLE_B).x > 0.0 { ground *= 0.76; }
            }
            if kind == 22u && stamp(c, 0.8, 7.0, CRACK_A, CRACK_B).x > 0.0 { ground *= 0.62; }
        }
        // rock in facets
        let steep = vec2f(height(p + vec2f(0.8, 0.0)) - height(p - vec2f(0.8, 0.0)), height(p + vec2f(0.0, 0.8)) - height(p - vec2f(0.0, 0.8))) / 1.6;
        var lift = -dot(steep, vec2f(-0.65, -0.76)) * 0.055;
        if rock > 0.3 && hot < 0.5 {
            // big slabs: each side of a ridge has one tone, with a dark line where two of them meet
            let q = p0 * vec2f(1.0, 1.25);
            let a = n(q, 0.036).a * 0.75 + n(q, 0.085).a * 0.25;
            let b = n(q + vec2f(0.45, 0.55), 0.036).a * 0.75 + n(q + vec2f(0.45, 0.55), 0.085).a * 0.25;
            lift = lift * 1.2 + clamp((b - a) * 1.5, -0.12, 0.16) * rock;
            if near && !is_snow {
                let st = stones(c + floor(bend * 3.0), select(vec2f(13.0, 9.0), vec2f(21.0, 14.0), slow.b > 0.5));
                lift += st.x * 0.30 * rock;
                if st.y > 0.5 && mid.b > 0.30 { lift -= 0.17 * rock; }
            } else if a > 0.72 && b < a { lift -= 0.12; }
        }
        // the ground goes up in steps, and what faces south shows its wall
        var wall = 0.0;
        if hot < 0.5 && g.scale >= 6.0 && canopy < 0.5 {
            let jag = floor((fine.r - 0.5) * 3.0 + (mid.g - 0.5) * 6.0) * one;
            let at_ = p0 + bend * 0.4 + vec2f(0.0, jag);
            let step_h = select(17.0, 11.0, rock > 0.3);
            let here = floor((height(at_) - 122.0) / step_h);
            let tall = select(4.0, 7.0, rock > 0.3);
            if floor((height(at_ - vec2f(0.0, tall * one)) - 122.0) / step_h) > max(here, -1.0) {
                // how far below the lip
                wall = 1.0;
                for (var j = 1; j < 7; j++) { if floor((height(at_ - vec2f(0.0, f32(j) * one)) - 122.0) / step_h) > here { wall = f32(j); break; } }
            } else if floor((height(at_ + vec2f(0.0, one)) - 122.0) / step_h) < here && here >= 0.0 { wall = -1.0; }
        }
        if canopy > 0.1 {
            ground *= mix(vec3f(1.0), vec3f(0.66, 0.70, 0.64), step(k * 0.5, canopy) * 0.8);
        }
        if g.scale < 2.0 {
            let crown = mix(vec3f(0.055, 0.17, 0.05), vec3f(0.17, 0.34, 0.09), tones(fine.a, 3.0, k));
            if canopy > 0.24 + (fine.r - 0.5) * 0.3 { ground = crown * mix(vec3f(1.0), vec3f(1.9, 0.95, 0.5), g.season.z * 0.5); }
        }
        if is_snow {
            ground = mix(vec3f(0.66, 0.76, 0.90), vec3f(0.90, 0.94, 0.98), tones(0.55 + (mid.r - 0.5) * 0.9, 3.0, k));
            if cold > -0.9 { ground = vec3f(0.60, 0.70, 0.86); }
            if near && stamp(c, 0.16, 9.0, FLOWER, PEBBLE_B).x > 0.0 { ground = vec3f(0.74, 0.82, 0.94); }
        }
        if wall > 0.0 {
            let face = select(vec3f(0.30, 0.215, 0.135), vec3f(0.235, 0.215, 0.225), rock > 0.3 || is_snow);
            let crack = hash(vec2f(floor(c.x / 3.0), floor((c.y + floor(c.x / 3.0)) / 5.0))).x;
            ground = mix(ground * 0.46, face, select(0.25, 0.6, is_snow)) * (1.18 - wall * 0.11 + (crack - 0.5) * 0.5);
            lift = 0.0;
        } else if wall < 0.0 { ground *= 1.22; }
        // the earth that feet wore around the houses, and the tilled one around the crops: what was built sits on them
        let worn = max(yard, soil * 1.15) + (fine.b - 0.5) * 0.26 + (mid.b - 0.5) * 0.16;
        if worn > 0.30 && track <= 0.36 && hot < 0.5 {
            let v = tones(0.46 + (fine.g - 0.5) * 0.9, 3.0, 0.5);
            var earth = mix(vec3f(0.37, 0.245, 0.125), vec3f(0.53, 0.375, 0.205), v);
            if soil > yard { earth = mix(vec3f(0.135, 0.070, 0.042), vec3f(0.215, 0.115, 0.066), v); }
            // most of the colour of the place shows through, and the rim is a line of half worn grass
            ground = mix(ground, earth, select(0.72, 0.86, soil > yard));
            if is_snow { ground = mix(ground, vec3f(0.62, 0.70, 0.82), 0.62); }
            if worn < 0.345 { ground *= 0.80; }
            if near && stamp(c + 3.0, 0.16, 17.0, PEBBLE_A, PEBBLE_B).x > 0.0 { ground *= 1.22; }
        }
        if track > 0.36 {
            ground = mix(vec3f(0.42, 0.27, 0.135), vec3f(0.60, 0.42, 0.22), tones(0.5 + (fine.g - 0.5) * 1.2, 3.0, k));
            if is_snow { ground = mix(ground, vec3f(0.78, 0.84, 0.93), 0.35); }
            if near && stamp(c, 0.30, 11.0, PEBBLE_A, PEBBLE_B).x > 0.0 { ground *= 1.25; }
            // the grass casts a thin shade over the upper edge
            if track < 0.36 + one * 1.4 * abs(road_down) + 0.02 { ground *= select(1.12, 0.62, road_down > 0.0); }
        }

        // the beach that every shore has, then the wet line and the bank that faces south
        if hot < 0.5 && rock < 0.5 {
            let bank = select(vec3f(0.76, 0.58, 0.31), vec3f(0.30, 0.225, 0.115), stream > 0.12);
            let reach = select(0.27, 0.36, stream > 0.12);
            if wet > reach + (fine.r - 0.5) * 0.12 && !is_snow { ground = bank * (0.90 + 0.2 * tones(fine.g, 3.0, k)); }
            if wet > 0.42 && !is_snow { ground = bank * 0.74; }
        }
        if wet + wet_down * one * 3.0 > 0.5 { ground *= vec3f(0.46, 0.46, 0.56); }

        // the sun, from the upper left, in five steps
        var shade = 1.0;
        if g.quality > 0.5 {
            for (var s = 1; s <= 8; s++) {
                let far_ = f32(s) * 1.0;
                shade = min(shade, 1.0 - smoothstep(3.0, 9.0, height(p0 - vec2f(0.65, 0.75) * far_) - h - far_ * 6.6));
            }
        }
        let sun = tones(clamp(0.5 + lift, 0.0, 1.0), 6.0, k) - 0.4;
        ground *= 1.0 + sun * select(1.1, 1.35, sun > 0.25);
        if shade < 0.35 + k * 0.4 { ground *= vec3f(0.52, 0.56, 0.74); }

        if hot > 0.5 {
            let t = floor(g.time * 5.0) / 5.0;
            let flow = n(p0 + vec2f(t * 0.08, t * 0.05), 0.075);
            let heat = tones(1.0 - abs(flow.r - flow.a * 0.5 - 0.24) * 3.4 + 0.08 * sin(t * 1.3 + flow.g * 12.0), 5.0, k) * 4.0;
            var melt = array<vec3f, 5>(vec3f(0.11, 0.035, 0.035), vec3f(0.33, 0.045, 0.02), vec3f(0.86, 0.13, 0.015), vec3f(1.45, 0.42, 0.03), vec3f(1.9, 1.05, 0.22));
            ground = melt[i32(heat + 0.5)];
            burning = step(1.5, heat);
        }
        if fire > 0.04 {
            ground *= vec3f(0.42, 0.36, 0.36);
            let lick = n(p0 + vec2f(floor(g.time * 7.0) * 0.21, -floor(g.time * 7.0) * 0.33), 0.31).r;
            if lick > 0.62 - fire * 0.25 { glow = select(vec3f(0.95, 0.22, 0.02), vec3f(1.5, 0.75, 0.10), lick > 0.76 - fire * 0.2); }
        }
        col = ground;
    } else {
        col = water(p0, c, min(h, SEA - 1.0), clamp(wet, 0.5, 1.0), clamp(stream, 0.0, 1.0), k, -max(outside_v.x, outside_v.y));
        // the bank above throws a line of shade on the water
        if wet - wet_down * one * 2.0 < 0.5 && wet_down > 0.0 { col *= vec3f(0.62, 0.70, 0.80); }
    }

    // whose land it is
    if g.realms > 0.0 {
        let o = (p0 + (mid.xy - 0.5) * 2.2) / 6.0 - 0.5;
        let oc = floor(o);
        let of_ = smoothstep(vec2f(0.0), vec2f(1.0), o - oc);
        let lim = vec2i(textureDimensions(owner)) - 1;
        var who4 = array<u32, 4>(0u, 0u, 0u, 0u);
        var w4 = array<f32, 4>((1.0 - of_.x) * (1.0 - of_.y), of_.x * (1.0 - of_.y), (1.0 - of_.x) * of_.y, of_.x * of_.y);
        for (var i = 0; i < 4; i++) { who4[i] = textureLoad(owner, clamp(vec2i(oc) + vec2i(i & 1, i >> 1u), vec2i(0), lim), 0).r; }
        var top = 0.0; var second = 0.0; var who = 0u;
        for (var i = 0; i < 4; i++) {
            var s = 0.0;
            for (var j = 0; j < 4; j++) { if who4[j] == who4[i] { s += w4[j]; } }
            if s > top { if who4[i] != who { second = top; } top = s; who = who4[i]; }
            else if who4[i] != who && s > second { second = s; }
        }
        if who > 0u && (!sea || wet < 0.8) {
            let gap = (top - second) * 3.0 * g.grid;
            let tint = colours[who - 1u].rgb;
            let far = g.scale < 6.0;
            // a thin wash inside, and by the border a band of slanted lines that opens as it goes in
            if near && g.scale >= 15.0 {
                col = mix(col, tint, 0.07);
                let slant = (c.x + c.y) - floor((c.x + c.y) / 5.0) * 5.0;
                if gap < 20.0 && slant < select(1.0, 2.0, gap < 10.0) { col = mix(col, tint, 0.46); }
            } else { col = mix(col, tint, select(0.13, 0.26, gap < 11.0) + select(0.0, 0.14, far)); }
            let thick = max(2.0, 2.0 * g.grid / g.scale);
            if gap < thick { col = tint * 1.05 + 0.03; }
            else if gap < thick * 1.5 { col *= 0.62; }
        }
    }

    col *= mix(vec3f(1.0), vec3f(0.42, 0.44, 0.62), dark) * mix(g.sun.rgb, vec3f(1.0), burning);
    return vec4f(col + glow, 1.0);
}
