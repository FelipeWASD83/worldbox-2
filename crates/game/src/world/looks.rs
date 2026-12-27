//! Colours of the ground by biome, and the noise every surface is made of.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Look {
    lush: [f32; 4],
    dry: [f32; 4],
    /// Grass, sand, rock, heat. Heat below zero is water.
    mix: [f32; 4],
}

pub fn linear(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| {
        let v = ((hex >> s) & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}

const WATER: [f32; 4] = [0.0, 0.0, 0.0, -1.0];
const GRASS: [f32; 4] = [1.0, 0.0, 0.0, 0.0];

/// Green, dry and what it is made of, in the order of the registry of the simulation.
const TABLE: [(u32, u32, [f32; 4]); 25] = [
    (0x1f6ca8, 0x1f6ca8, WATER),
    (0x2580b4, 0x2580b4, WATER),
    (0x3fb8bd, 0x3fb8bd, WATER),
    (0x3aa6b8, 0x3aa6b8, WATER),
    (0x3093ae, 0x3093ae, WATER),
    (0xefd69a, 0xe8c985, [0.0, 1.0, 0.0, 0.0]),
    (0xe8bd72, 0xe2ae62, [0.0, 1.0, 0.0, 0.0]),
    (0xb9ab54, 0xc9a65c, [0.9, 0.15, 0.0, 0.0]),
    (0x7fb04a, 0xa9ac58, GRASS),
    (0x5f9c40, 0x8d9d4b, GRASS),
    (0x3f8b43, 0x6b8f45, GRASS),
    (0x687f4a, 0x77754a, [0.8, 0.0, 0.0, 0.0]),
    (0x6d9a6e, 0x8b9c74, [0.85, 0.0, 0.05, 0.0]),
    (0xa3ab84, 0xb0a688, [0.5, 0.0, 0.3, 0.0]),
    (0xe6eef6, 0xdde7f1, [0.0, 0.25, 0.0, 0.0]),
    (0x9d9490, 0x968b87, [0.0, 0.0, 1.0, 0.0]),
    (0xf0f4fa, 0xe4ebf5, [0.0, 0.0, 0.35, 0.0]),
    (0x5a2a20, 0x5a2a20, [0.0, 0.0, 0.4, 1.0]),
    (0x5d504c, 0x4a403f, [0.0, 0.2, 0.2, 0.0]),
    (0x72ad42, 0x98ae50, GRASS),
    (0x547a50, 0x6d7a50, [0.8, 0.0, 0.0, 0.0]),
    (0x66ad58, 0x93b062, GRASS),
    (0xc68d5c, 0xbd8050, [0.0, 0.5, 0.5, 0.0]),
    (0xd8eaf5, 0xcfe4f2, [0.0, 0.0, 0.25, 0.0]),
    (0x6f5650, 0x634b47, [0.0, 0.0, 1.0, 0.0]),
];

/// One flat colour for the small map.
pub fn flat(biome: usize, plants: f32) -> [u8; 3] {
    let (lush, dry, _) = TABLE[biome.min(TABLE.len() - 1)];
    [16, 8, 0].map(|s| {
        let of = |c: u32| ((c >> s) & 255) as f32;
        (of(dry) + (of(lush) - of(dry)) * plants) as u8
    })
}

pub fn looks() -> Vec<Look> {
    let four = |h| {
        let [r, g, b] = linear(h);
        [r, g, b, 1.0]
    };
    TABLE.iter().map(|&(lush, dry, mix)| Look { lush: four(lush), dry: four(dry), mix }).collect()
}

pub const NOISE: usize = 512;

/// Four noises that repeat without a seam: broad and soft, another broad one, fine grain, and cells.
pub fn noise() -> Vec<Vec<[u8; 4]>> {
    let hash = |x: i32, y: i32, s: u32| {
        let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ s.wrapping_mul(2_246_822_519);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        h ^= h >> 16;
        (h & 0xffff) as f32 / 65535.0
    };
    let value = |x: f32, y: f32, period: i32, s: u32| {
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let q = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let (u, v) = (q(fx), q(fy));
        let at = |dx: i32, dy: i32| hash((ix + dx).rem_euclid(period), (iy + dy).rem_euclid(period), s);
        let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
    };
    let fbm = |x: f32, y: f32, period: i32, octaves: i32, s: u32| {
        let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
        for o in 0..octaves {
            let k = 1 << o;
            sum += value(x * k as f32, y * k as f32, period * k, s + o as u32) * amp;
            total += amp;
            amp *= 0.55;
        }
        sum / total
    };
    let cells = |x: f32, y: f32, period: i32, s: u32| {
        let (ix, iy) = (x.floor() as i32, y.floor() as i32);
        let mut best = 9.0f32;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (cx, cy) = ((ix + dx).rem_euclid(period), (iy + dy).rem_euclid(period));
                let (px, py) = ((ix + dx) as f32 + hash(cx, cy, s), (iy + dy) as f32 + hash(cx, cy, s + 99));
                best = best.min((px - x).powi(2) + (py - y).powi(2));
            }
        }
        best.sqrt()
    };
    let n = NOISE as f32;
    let mut raw: Vec<[f32; 4]> = (0..NOISE * NOISE)
        .map(|i| {
            let (x, y) = ((i % NOISE) as f32 / n, (i / NOISE) as f32 / n);
            [fbm(x * 6.0, y * 6.0, 6, 5, 1), fbm(x * 9.0, y * 9.0, 9, 5, 40), fbm(x * 90.0, y * 90.0, 90, 2, 80), cells(x * 14.0, y * 14.0, 14, 120) * 0.62 + fbm(x * 28.0, y * 28.0, 28, 3, 160) * 0.38]
        })
        .collect();
    // every channel uses the whole range, with its middle at one half
    for k in 0..4 {
        let mut v: Vec<f32> = raw.iter().map(|p| p[k]).collect();
        v.sort_by(f32::total_cmp);
        let (lo, mid, hi) = (v[v.len() / 200], v[v.len() / 2], v[v.len() * 199 / 200]);
        for p in &mut raw {
            p[k] = if p[k] < mid { 0.5 * (p[k] - lo) / (mid - lo) } else { 0.5 + 0.5 * (p[k] - mid) / (hi - mid) }.clamp(0.0, 1.0);
        }
    }
    let mut side = NOISE;
    let mut out = Vec::new();
    loop {
        out.push(raw.iter().map(|p| p.map(|v| (v * 255.0 + 0.5) as u8)).collect());
        if side == 1 {
            return out;
        }
        let half = side / 2;
        raw = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                std::array::from_fn(|k| (raw[y * side + x][k] + raw[y * side + x + 1][k] + raw[(y + 1) * side + x][k] + raw[(y + 1) * side + x + 1][k]) / 4.0)
            })
            .collect();
        side = half;
    }
}
