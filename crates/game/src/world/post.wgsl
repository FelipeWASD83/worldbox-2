@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var bloom: texture_2d<f32>;
@group(0) @binding(2) var soft: sampler;

struct V { @builtin(position) at: vec4f, @location(0) uv: vec2f };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> V {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return V(vec4f(p * 2.0 - 1.0, 0.0, 1.0), vec2f(p.x, 1.0 - p.y));
}

// What shines, at a quarter of the size.
@fragment
fn bright(v: V) -> @location(0) vec4f {
    let t = 1.0 / vec2f(textureDimensions(scene));
    var c = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
        let o = vec2f(f32(i & 1) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0);
        c += textureSample(scene, soft, v.uv + o * t).rgb;
    }
    c *= 0.25;
    return vec4f(max(c - vec3f(0.98), vec3f(0.0)), 1.0);
}

fn blur(uv: vec2f, dir: vec2f) -> vec4f {
    let t = dir / vec2f(textureDimensions(scene));
    var c = textureSample(scene, soft, uv).rgb * 0.16;
    var w = array<f32, 6>(0.147, 0.115, 0.077, 0.043, 0.022, 0.016);
    for (var i = 0; i < 6; i++) {
        let o = t * (f32(i) * 1.6 + 1.2);
        c += (textureSample(scene, soft, uv + o).rgb + textureSample(scene, soft, uv - o).rgb) * w[i];
    }
    return vec4f(c, 1.0);
}
@fragment
fn blur_x(v: V) -> @location(0) vec4f { return blur(v.uv, vec2f(1.0, 0.0)); }
@fragment
fn blur_y(v: V) -> @location(0) vec4f { return blur(v.uv, vec2f(0.0, 1.0)); }

@fragment
fn finish(v: V) -> @location(0) vec4f {
    var c = textureLoad(scene, vec2i(v.at.xy), 0).rgb + textureSample(bloom, soft, v.uv).rgb * 0.8;
    // only what is brighter than white is bent, the rest keeps its colour
    let over = max(c - 0.82, vec3f(0.0));
    c = min(c, vec3f(0.82)) + 0.18 * over / (over + 0.18);
    let grey = dot(c, vec3f(0.2126, 0.7152, 0.0722));
    c = max(mix(vec3f(grey), c, 1.08), vec3f(0.0));
    let s = select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c < vec3f(0.0031308));
    return vec4f(s, 1.0);
}
