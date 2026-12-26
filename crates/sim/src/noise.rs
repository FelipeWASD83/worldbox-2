//! 2D gradient noise (Perlin) with a permutation shuffled by the seed. Used to generate the terrain.

use crate::rng::Rng;

pub struct Noise {
    perm: [u8; 512],
}

fn smooth(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Eight directions: enough for terrain and cheaper than the full gradient.
fn gradient(hash: u8, x: f64, y: f64) -> f64 {
    match hash & 7 {
        0 => x + y,
        1 => x - y,
        2 => -x + y,
        3 => -x - y,
        4 => x,
        5 => -x,
        6 => y,
        _ => -y,
    }
}

impl Noise {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::from_u32(seed);
        let mut base: [u8; 256] = std::array::from_fn(|i| i as u8);
        rng.shuffle(&mut base);
        Noise { perm: std::array::from_fn(|i| base[i & 255]) }
    }

    /// In [-1, 1].
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let (fx, fy) = (x.floor(), y.floor());
        let (xi, yi) = ((fx as i64 & 255) as usize, (fy as i64 & 255) as usize);
        let (xf, yf) = (x - fx, y - fy);
        let (u, v) = (smooth(xf), smooth(yf));
        let p = &self.perm;
        let (left, right) = (p[xi] as usize, p[xi + 1] as usize);
        let (aa, ab) = (p[left + yi], p[left + yi + 1]);
        let (ba, bb) = (p[right + yi], p[right + yi + 1]);
        let x1 = lerp(gradient(aa, xf, yf), gradient(ba, xf - 1.0, yf), u);
        let x2 = lerp(gradient(ab, xf, yf - 1.0), gradient(bb, xf - 1.0, yf - 1.0), u);
        lerp(x1, x2, v)
    }

    /// Sum of octaves, roughly in [-1, 1].
    pub fn fbm(&self, x: f64, y: f64, octaves: u32, persistence: f64, lacunarity: f64) -> f64 {
        let (mut sum, mut amplitude, mut frequency, mut norm) = (0.0, 1.0, 1.0, 0.0);
        for _ in 0..octaves {
            sum += self.at(x * frequency, y * frequency) * amplitude;
            norm += amplitude;
            amplitude *= persistence;
            frequency *= lacunarity;
        }
        sum / norm
    }

    /// Folded fbm: makes ridges, good for mountain ranges.
    pub fn ridges(&self, x: f64, y: f64, octaves: u32) -> f64 {
        let (mut sum, mut amplitude, mut frequency, mut norm) = (0.0, 1.0, 1.0, 0.0);
        for _ in 0..octaves {
            let v = 1.0 - self.at(x * frequency, y * frequency).abs();
            sum += v * v * amplitude;
            norm += amplitude;
            amplitude *= 0.5;
            frequency *= 2.0;
        }
        sum / norm
    }
}
