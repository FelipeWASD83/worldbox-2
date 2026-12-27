// Everything that stands on the ground or floats over it, on the same grid of pixels as the ground. Colours are linear and multiplied by alpha, so a
// thing that only adds light has alpha zero.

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
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var noise: texture_2d<f32>;
@group(0) @binding(3) var soft: sampler;
@group(0) @binding(4) var wrap: sampler;

struct In {
    @location(0) pos: vec2f,
    @location(1) size: vec2f,
    @location(2) uv: vec4f,
    @location(3) colour: vec4f,
    @location(4) kind: u32,
    @location(5) param: vec2f,
};
struct Out {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
    @location(1) box: vec2f,
    @location(2) colour: vec4f,
    @location(3) @interpolate(flat) kind: u32,
    @location(4) @interpolate(flat) param: vec2f,
    @location(5) ground: vec2f,
    @location(6) @interpolate(flat) frame: vec4f,
};

// pixels of a drawing in a tile, the same as WORLD_PX
const PX = 20.0;
const MARK = 0.9608;
const SPRITE = 0u; const CLOUD = 1u; const RAIN = 2u; const SNOWFALL = 3u; const GLOW = 4u; const SMOKE = 5u; const DOT = 6u; const RING = 7u; const SPIN = 8u; const BOLT = 9u;

fn corner(i: u32) -> vec2f { return vec2f(f32(i & 1u), f32(i >> 1u)); }

// The squares of the pixel art grid.
fn snap(p: vec2f) -> vec2f { return (floor(p * g.grid) + 0.5) / g.grid; }
fn dither(p: vec2f) -> f32 {
    let q = vec2u(vec2i(floor(p * g.grid)) & vec2i(3));
    let x = q.x ^ q.y;
    let v = ((x & 1u) << 3u) | ((q.y & 1u) << 2u) | (x & 2u) | ((q.y & 2u) >> 1u);
    return (f32(v) + 0.5) / 16.0;
}
fn hash(p: vec2f) -> vec3f {
    var q = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.xxy + q.yzz) * q.zyx);
}
// The corner of a picture falls on a whole square, or its pixels would not match the others.
fn seat(pos: vec2f, size: vec2f) -> vec2f {
    let corner_ = round((pos - vec2f(size.x * 0.5, size.y)) * PX) / PX;
    return corner_ + vec2f(size.x * 0.5, size.y);
}
// Whole pixels, with a soft seam only when a pixel of the picture is not a whole number on the screen.
fn picture(uv: vec2f) -> vec4f {
    if g.scale < PX * 0.99 { return textureSample(atlas, soft, uv); }
    let t = uv * 4096.0;
    let s = floor(t + 0.5);
    let q = s + clamp((t - s) * g.scale / PX, vec2f(-0.5), vec2f(0.5));
    return textureSampleLevel(atlas, soft, q / 4096.0, 0.0);
}
// How many pixels the wind moves this row, always a whole number.
fn sway(param: vec2f, up: f32) -> f32 {
    if param.x == 0.0 { return 0.0; }
    let a = sin(g.time * 1.35 + param.y) + 0.45 * sin(g.time * 3.1 + param.y * 2.3);
    return round(a * up * up * param.x * 90.0);
}

// The light of the day, less over what burns.
fn unless_hot(c: vec3f) -> vec3f { return mix(g.sun.rgb, vec3f(1.0), clamp((c.r - c.b * 1.6) * 2.0 - 0.3, 0.0, 1.0)); }

fn project(p: vec2f) -> vec4f {
    let s = ((p - g.cam - g.shake) * g.scale) / (g.size * 0.5);
    return vec4f(s.x, -s.y, 0.0, 1.0);
}

@vertex
fn vs(@builtin(vertex_index) i: u32, v: In) -> Out {
    let c = corner(i);
    var o: Out;
    o.uv = mix(v.uv.xy, v.uv.zw, vec2f(c.x, c.y));
    o.box = c;
    o.colour = v.colour;
    o.kind = v.kind;
    o.param = v.param;
    var p = v.pos;
    if v.kind == SPRITE {
        // the foot of the thing is at `pos`; the fragment bends the top with the wind
        let up = 1.0 - c.y;
        p = seat(p, v.size) + vec2f((c.x - 0.5) * v.size.x, -up * v.size.y);
    } else if v.kind == SPIN {
        p = seat(p + vec2f(0.0, v.size.y * 0.5), v.size) + vec2f((c.x - 0.5) * v.size.x, (c.y - 1.0) * v.size.y);
    } else {
        p += (c - 0.5) * v.size;
    }
    o.ground = p;
    o.frame = v.uv;
    o.at = project(p);
    return o;
}

@fragment
fn fs(o: Out) -> @location(0) vec4f {
    // for what is not a picture, everything is decided at the middle of a square of the grid
    let w = snap(o.ground);
    let per = max(abs(dpdx(o.box.x)), 1e-6) * g.scale;
    let q = (o.box + (w - o.ground) * vec2f(per, max(abs(dpdy(o.box.y)), 1e-6) * g.scale)) * 2.0 - 1.0;
    let r = length(q);
    let k = dither(o.ground);
    let t = floor(g.time * 8.0) / 8.0;
    switch o.kind {
        case 0u, 8u: {
            var uv = o.uv;
            if o.kind == SPIN && o.param.x != 0.0 {
                // turned in steps, each pixel taken whole from the picture
                let a = floor(o.param.x * 5.0) / 5.0;
                let half_ = (o.frame.zw - o.frame.xy) * 0.5;
                let m = (floor((uv - o.frame.xy) * 4096.0) + 0.5) / 4096.0 - half_;
                uv = o.frame.xy + half_ + vec2f(m.x * cos(a) + m.y * sin(a), -m.x * sin(a) + m.y * cos(a));
                if any(uv < o.frame.xy) || any(uv > o.frame.zw) { discard; }
                uv = (floor(uv * 4096.0) + 0.5) / 4096.0;
            }
            uv.x -= sway(o.param, 1.0 - o.box.y) * sign(o.frame.z - o.frame.x) / 4096.0 * f32(o.kind == SPRITE);
            let c = picture(uv);
            if c.a < 0.02 { discard; }
            var rgb = c.rgb * o.colour.rgb;
            // what has a light of its own is marked by an alpha a little short of whole
            if abs(c.a - MARK) < 0.006 {
                // each house lights up at its own time
                let on = o.param.x != 0.0 || g.sun.w > 0.25 + 0.6 * fract(o.param.y * 0.618);
                return vec4f(select(rgb * g.sun.rgb, rgb * (1.0 + 1.3 * g.sun.w), on), 1.0);
            }
            // snow lies on what faces up: the first pixels under each dark line, more of them the more it snowed
            if o.kind == SPRITE && o.colour.a < 0.99 {
                let deep = (1.0 - o.colour.a) * 6.0;
                let lum = dot(c.rgb / max(c.a, 0.01), vec3f(0.3, 0.6, 0.1));
                let at = vec2i(floor(uv * 4096.0));
                // the line around the picture stays
                if textureLoad(atlas, at - vec2i(0, 1), 0).a < 0.5 { return vec4f(rgb * g.sun.rgb, c.a); }
                var up = 1;
                for (; up < 7; up++) {
                    let b = textureLoad(atlas, at - vec2i(0, up), 0);
                    if b.a < 0.5 || dot(b.rgb, vec3f(0.3, 0.6, 0.1)) < min(0.022, lum * 0.5) { break; }
                }
                let lie = deep - f32(up) + 0.5;
                rgb = mix(rgb, vec3f(dot(rgb, vec3f(0.3, 0.6, 0.1))) * vec3f(0.86, 1.02, 1.30), 0.35 * (1.0 - o.colour.a));
                if lie > 0.0 && lum > 0.022 { rgb = select(vec3f(0.90, 0.95, 1.0), vec3f(0.56, 0.69, 0.90), lie < 1.0) * c.a; }
            }
            return vec4f(rgb * g.sun.rgb, c.a);
        }
        case 1u: {
            // a cloud: round heaps in three tones, lit from the upper left
            let u = q * vec2f(0.17, 0.12) + o.param;
            let a = textureSampleLevel(noise, wrap, u, 1.0).r;
            let b = textureSampleLevel(noise, wrap, u * 2.7 + 0.3 + t * 0.0007, 1.0).r;
            let d = (1.0 - r * r) * 1.2 + (a - 0.5) * 1.3 + (b - 0.5) * 0.45 - 0.36;
            if d < 0.0 || r > 1.0 { discard; }
            let s = textureSampleLevel(noise, wrap, u - vec2f(0.014, 0.016), 1.0).r * 1.5 + textureSampleLevel(noise, wrap, u * 2.7 + 0.3 - vec2f(0.02, 0.024), 1.0).r * 0.6;
            let lit = 0.60 + (a * 1.5 + b * 0.6 - s) * 1.6 - (q.x + q.y) * 0.18 + (k - 0.5) * 0.16;
            var c = o.colour.rgb;
            if lit < 0.34 { c *= vec3f(0.56, 0.64, 0.80); } else if lit < 0.62 { c *= vec3f(0.78, 0.84, 0.94); }
            let alpha = o.colour.a * select(0.72, 1.0, d > 0.13);
            return vec4f(c * alpha * g.sun.rgb, alpha);
        }
        case 2u: {
            // rain: streaks two pixels wide and six tall, falling a little to the side
            let fall = floor(vec2f(w.x * PX + w.y * 5.0, w.y * PX - t * 230.0));
            let cell = floor(fall / vec2f(7.0, 22.0));
            let h = hash(cell);
            let m = fall - cell * vec2f(7.0, 22.0) - floor(h.yz * vec2f(6.0, 14.0));
            if h.x > 0.62 || m.x != 0.0 || m.y < 0.0 || m.y > 6.0 || r > 0.98 - h.y * 0.2 { discard; }
            return vec4f(o.colour.rgb * mix(vec3f(1.0), g.sun.rgb, 0.6), 1.0) * o.colour.a;
        }
        case 3u: {
            let fall = floor(vec2f(w.x * PX + sin(t * 0.9 + w.y * 0.5) * 5.0, w.y * PX - t * 26.0));
            let cell = floor(fall / 9.0);
            let h = hash(cell);
            let m = fall - cell * 9.0 - floor(h.yz * 7.0);
            if h.x > 0.55 || any(m < vec2f(0.0)) || any(m > vec2f(1.0)) || r > 0.96 { discard; }
            return vec4f(mix(vec3f(1.0), g.sun.rgb, 0.7), 1.0) * o.colour.a;
        }
        case 4u: {
            // light in rings of one tone each
            let m = floor(clamp(1.0 - r, 0.0, 1.0) * 5.0 + k * 0.8) / 5.0;
            return vec4f(o.colour.rgb * m * m * o.colour.a, 0.0);
        }
        case 5u: {
            let from_ = w * 0.05 + o.param + vec2f(0.0, t * 0.01);
            let a = textureSampleLevel(noise, wrap, from_, 1.0).r;
            let lump = textureSampleLevel(noise, wrap, from_ * 3.1, 1.0).r;
            let edge = 0.74 + (a - 0.5) * 0.36 + (lump - 0.5) * 0.44;
            let left = clamp(o.colour.a * 1.9, 0.0, 1.0);
            // it opens in holes and goes away from the rim to the middle, by whole patches
            let tear = textureSampleLevel(noise, wrap, from_ * 3.7 + 0.37, 1.0).g;
            if r > edge * (0.55 + 0.45 * left) || tear > left * 1.5 + 0.12 - r * 0.25 { discard; }
            // three tones, lit from the upper left, with the lumps in relief
            let up = sqrt(max(edge * edge - r * r, 0.0)) / edge;
            let lit = dot(vec3f(q / edge, up), vec3f(-0.42, -0.66, 0.62)) + (lump - 0.5) * 0.9 + (k - 0.5) * 0.10;
            var tone = 1.0;
            if lit < 0.10 { tone = 0.55; } else if lit < 0.50 { tone = 0.78; } else if lit > 0.92 { tone = 1.28; }
            return vec4f(o.colour.rgb * tone * unless_hot(o.colour.rgb), 1.0);
        }
        case 6u: {
            let e = max(abs(o.box.x * 2.0 - 1.0), abs(o.box.y * 2.0 - 1.0));
            let inside = e < 0.62 || o.param.x > 0.5;
            return vec4f(select(o.colour.rgb * 0.18, o.colour.rgb, inside) * unless_hot(o.colour.rgb), 1.0);
        }
        case 7u: {
            // a ring two squares thick; param is the radius in tiles and the number of dashes
            let size = abs(o.param.x);
            let step_ = max(1.0 / g.grid, 1.0 / g.scale);
            // the number of dashes below zero makes it a square
            let radius = select(r, max(abs(q.x), abs(q.y)), o.param.y < 0.0) * size;
            let from_edge = size - radius;
            if from_edge < 0.0 || from_edge > step_ * 3.0 { discard; }
            if o.param.y > 0.0 && fract((atan2(q.y, q.x) / 6.2831853 + 0.5) * o.param.y + t * 0.35) > 0.6 { discard; }
            return vec4f(select(o.colour.rgb, vec3f(0.03, 0.02, 0.05), from_edge > step_ * 2.0), 1.0) * o.colour.a;
        }
        case 9u: {
            // a stretch of lightning, from one end to the other of `frame`; param is half of its thickness
            // and whether the inside has the colour too
            let line = o.frame.zw - o.frame.xy;
            let along = clamp(dot(w - o.frame.xy, line) / max(dot(line, line), 1e-6), 0.0, 1.0);
            let far = length(w - o.frame.xy - line * along);
            let step_ = max(1.0 / g.grid, 1.0 / g.scale);
            let half_ = max(o.param.x, step_ * 0.8);
            if far > half_ + step_ * 1.2 { discard; }
            return vec4f(select(o.colour.rgb, mix(vec3f(1.0), o.colour.rgb, o.param.y), far <= half_), 1.0);
        }
        default: { discard; }
    }
    return vec4f(0.0);
}

struct ShadowOut {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
    @location(1) box: vec2f,
    @location(2) @interpolate(flat) kind: u32,
    @location(3) strength: f32,
    @location(4) @interpolate(flat) param: vec2f,
    @location(5) ground: vec2f,
};

// The same pictures laid on the ground away from the sun.
@vertex
fn shadow_vs(@builtin(vertex_index) i: u32, v: In) -> ShadowOut {
    let c = corner(i);
    var o: ShadowOut;
    o.uv = mix(v.uv.xy, v.uv.zw, c);
    o.box = c;
    o.kind = v.kind;
    o.param = v.param;
    var p = v.pos;
    let up = 1.0 - c.y;
    if v.kind == SPRITE {
        p = seat(p, v.size) + vec2f((c.x - 0.5) * v.size.x + up * v.size.y * 0.62, up * v.size.y * 0.30 - 0.06 * v.size.y);
        o.strength = 1.0;
    } else if v.kind == CLOUD {
        p += (c - 0.5) * v.size + vec2f(v.size.x * 0.10 + 3.0, v.size.y * 0.24 + 5.0);
        o.strength = 0.5 * v.colour.a;
    } else {
        p = vec2f(-1e6);
        o.strength = 0.0;
    }
    o.ground = p - select(vec2f(0.0), vec2f(v.size.x * 0.10 + 3.0, v.size.y * 0.24 + 5.0), v.kind == CLOUD);
    o.at = project(p);
    return o;
}

@fragment
fn shadow_fs(o: ShadowOut) -> @location(0) vec4f {
    if o.kind == CLOUD {
        let r = length(o.box * 2.0 - 1.0);
        let u = (o.box * 2.0 - 1.0) * vec2f(0.17, 0.12) + o.param;
        let a = textureSampleLevel(noise, wrap, u, 1.0).r;
        let b = textureSampleLevel(noise, wrap, u * 2.7 + 0.3, 1.0).r;
        let d = (1.0 - r * r) * 1.2 + (a - 0.5) * 1.3 + (b - 0.5) * 0.45 - 0.36;
        return vec4f(select(0.0, o.strength, d > 0.0 && r < 1.0));
    }
    return vec4f(step(0.4, textureSample(atlas, soft, o.uv).a) * o.strength);
}
