//! Trees, bushes, rocks and ores. Leaves, bark and stone are chosen pixel by pixel from short ramps of tones.

use super::pen::{C, Pen, Ramp, Rng, grain, hex};
use sim::data::resource as r;

pub const VARIANTS: usize = 8;

/// Width and height in tiles, by resource.
pub const SIZE: [(f32, f32); 15] = [
    (2.5, 3.0), (2.8, 3.5), (1.9, 3.8), (2.5, 2.8), (1.7, 2.3), (1.2, 1.0), (2.8, 3.0), (1.1, 1.5), (1.5, 0.95),
    (1.7, 1.15), (1.7, 1.15), (1.7, 1.15), (1.7, 1.15), (1.7, 1.15), (1.7, 1.15),
];

/// What the season made of a tree.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Dress {
    Green,
    Blossom,
    Gold,
    Orange,
    Red,
    Bare,
}

const BARK: Ramp = Ramp::new([0x38231f, 0x523328, 0x6e4731, 0x8c5f3d, 0xa97b4d, 0xc79a63]);
const PALE_BARK: Ramp = Ramp::new([0x4b4650, 0x77727c, 0xa9a5a8, 0xd0ccc8, 0xe9e5dc, 0xfaf7ee]);
const GREY_BARK: Ramp = Ramp::new([0x352c30, 0x4d423f, 0x6a5b50, 0x8a7762, 0xa89378, 0xc4b092]);

const LEAVES: [Ramp; 4] = [
    Ramp::new([0x1d4438, 0x2b613b, 0x43833c, 0x67a53f, 0x95c54b, 0xc6de6e]),
    Ramp::new([0x214a34, 0x357037, 0x539238, 0x7bb23f, 0xaacf52, 0xd8e67a]),
    Ramp::new([0x173f40, 0x235c46, 0x377c49, 0x55994a, 0x81b954, 0xb3d56f]),
    Ramp::new([0x34502f, 0x507435, 0x73963b, 0x9ab546, 0xc2d15f, 0xe6e78c]),
];
const JUNGLE: [Ramp; 4] = [
    Ramp::new([0x0f3438, 0x164f42, 0x1f6e49, 0x339050, 0x5cb255, 0x98d168]),
    Ramp::new([0x12383a, 0x1a5745, 0x267848, 0x43994c, 0x71b855, 0xa9d56c]),
    Ramp::new([0x0e2f3e, 0x15494c, 0x1c6655, 0x2f865b, 0x52a75f, 0x8bc871]),
    Ramp::new([0x183b30, 0x255a38, 0x377a3d, 0x569a45, 0x84b851, 0xb7d36c]),
];
const NEEDLES: [Ramp; 4] = [
    Ramp::new([0x122c3a, 0x1a4146, 0x255a51, 0x34755b, 0x4f9266, 0x7bb07a]),
    Ramp::new([0x14303a, 0x1f4847, 0x2d6450, 0x408058, 0x5f9d63, 0x8cba78]),
    Ramp::new([0x112838, 0x173c47, 0x205355, 0x2f6d60, 0x48896b, 0x71a77d]),
    Ramp::new([0x19332f, 0x264e3a, 0x386a43, 0x52874c, 0x76a45a, 0xa2c073]),
];
const SWAMP: [Ramp; 4] = [
    Ramp::new([0x26352f, 0x394d36, 0x52683b, 0x6e8343, 0x8f9f52, 0xb4bb6c]),
    Ramp::new([0x213538, 0x314c43, 0x46664a, 0x608152, 0x829d5f, 0xa9b977]),
    Ramp::new([0x2d3529, 0x454d30, 0x626836, 0x82833f, 0xa39e50, 0xc3b96c]),
    Ramp::new([0x20313a, 0x2f4748, 0x435f51, 0x5b795a, 0x7b9468, 0xa1b07f]),
];
const DRESSED: [Ramp; 4] = [
    Ramp::new([0x7a4568, 0xa65c86, 0xd483a4, 0xf0a8bd, 0xfccdd4, 0xfff0ee]),
    Ramp::new([0x64401f, 0x8f6122, 0xbd8a28, 0xe0b035, 0xf4d154, 0xfdeb8c]),
    Ramp::new([0x592c24, 0x873d23, 0xb75724, 0xdc7a2c, 0xf2a040, 0xfbc96a]),
    Ramp::new([0x48202f, 0x702a31, 0x9c3a33, 0xc45238, 0xe07646, 0xf3a263]),
];
const STONE: Ramp = Ramp::new([0x3d3c4d, 0x5b5a69, 0x7f7c85, 0xa19d9f, 0xc3beb9, 0xe2ddd2]);

pub fn resource(kind: usize, variant: usize) -> Pen {
    dressed(kind, variant, Dress::Green, super::pen::TILE_PX)
}

/// The same drawing with another number of pixels per tile, for the buttons of the interface.
pub fn resource_at(kind: usize, variant: usize, px: f32) -> Pen {
    dressed(kind, variant, Dress::Green, px)
}

pub fn dressed(kind: usize, variant: usize, dress: Dress, px: f32) -> Pen {
    let (w, h) = SIZE[kind];
    let mut p = Pen::with_scale(w, h, px, super::pen::PAD);
    let seed = (kind * 31 + variant * 7 + 3) as u32;
    let mut rng = Rng::new(seed);
    // the even and the odd ones lean to different sides
    let side = if variant % 2 == 0 { 1.0 } else { -1.0 };
    let wear = |own: Ramp| match dress {
        Dress::Blossom => DRESSED[0],
        Dress::Gold => DRESSED[1],
        Dress::Orange => DRESSED[2],
        Dress::Red => DRESSED[3],
        _ => own,
    };
    match kind {
        r::TREE => {
            let birch = variant >= 6;
            let bark = if birch { PALE_BARK } else { BARK };
            if dress == Dress::Bare {
                bare(&mut p, side, bark);
            } else {
                let leaf = wear(LEAVES[if birch { 3 } else { variant % 3 }]);
                // heaps of leaves from the lowest to the highest: x, y and radius
                let heaps: &[(f32, f32, f32)] = match variant {
                    0 | 1 => &[(-0.62, 1.42, 0.46), (0.6, 1.36, 0.5), (0.0, 1.3, 0.5), (-0.5, 1.95, 0.54), (0.5, 1.9, 0.56), (-0.02, 2.3, 0.6)],
                    2 | 3 => &[(-0.5, 1.2, 0.42), (0.45, 1.3, 0.48), (-0.72, 1.62, 0.42), (0.7, 1.75, 0.44), (0.02, 1.72, 0.62), (0.28, 2.3, 0.5), (-0.34, 2.22, 0.52)],
                    4 | 5 => &[(0.0, 1.2, 0.5), (-0.4, 1.5, 0.48), (0.4, 1.55, 0.5), (0.02, 1.95, 0.58), (-0.16, 2.42, 0.44)],
                    _ => &[(0.24, 1.18, 0.36), (-0.3, 1.36, 0.4), (0.32, 1.66, 0.42), (-0.22, 1.94, 0.42), (0.14, 2.32, 0.42), (-0.04, 2.62, 0.3)],
                };
                trunk(&mut p, 0.0, 1.35, if birch { 0.13 } else { 0.2 }, bark, seed);
                let heaps: Vec<_> = heaps.iter().map(|&(x, y, q)| (x * side, y, q)).collect();
                leaves(&mut p, &heaps, &leaf, seed);
                if dress == Dress::Green && variant == 2 {
                    fruit(&mut p, &mut rng, &heaps, 6, [hex(0xe5484a), hex(0xffa58a)]);
                }
            }
        }
        r::JUNGLE_TREE => {
            let leaf = JUNGLE[variant % 4];
            let tall = if variant >= 4 { 0.0 } else { 0.12 };
            trunk(&mut p, 0.0, 1.9, 0.22, BARK, seed);
            for (x, y) in [(-0.62, 1.7), (0.7, 1.84)] {
                branch(&mut p, &[(0.0, 1.0), (x * 0.5 * side, 1.3), (x * side, y)], 0.1, &BARK);
            }
            let heaps: Vec<_> = [(-0.78, 1.72, 0.44), (0.82, 1.84, 0.46), (-0.32, 2.0, 0.52), (0.36, 2.06, 0.54), (-0.58, 2.42, 0.5), (0.56, 2.52, 0.5), (0.0, 2.72 + tall, 0.56)]
                .map(|(x, y, q)| (x * side, y, q))
                .to_vec();
            leaves(&mut p, &heaps, &leaf, seed);
            for (x, y, l) in [(-0.98, 1.44, 0.62), (-0.6, 1.4, 0.36), (0.66, 1.5, 0.46), (1.04, 1.56, 0.78)] {
                vine(&mut p, x * side, y, l + rng.range(-0.1, 0.1), &leaf);
            }
            if variant % 4 == 3 {
                fruit(&mut p, &mut rng, &heaps, 5, [hex(0xf0a13a), hex(0xffe08a)]);
            }
        }
        r::PINE => pine(&mut p, NEEDLES[variant % 4], variant, seed),
        r::SWAMP_TREE => {
            let leaf = SWAMP[variant % 4];
            for x in [-0.5, 0.48] {
                branch(&mut p, &[(x, 0.0), (x * 0.3, 0.34), (0.0, 0.8)], 0.12, &GREY_BARK);
            }
            trunk(&mut p, 0.0, 1.3, 0.2, GREY_BARK, seed);
            let flat = if variant >= 4 { 0.12 } else { 0.0 };
            let heaps: Vec<_> = [(-0.72, 1.56, 0.42), (0.74, 1.62, 0.42), (-0.28, 1.72, 0.5), (0.32, 1.76, 0.52), (-0.44, 2.14 - flat, 0.46), (0.3, 2.22 - flat, 0.48)]
                .map(|(x, y, q)| (x * side, y, q))
                .to_vec();
            leaves(&mut p, &heaps, &wear(leaf), seed);
            for k in 0..9 {
                let x = -0.96 + k as f32 * 0.24;
                vine(&mut p, x, 1.44 + 0.06 * (k % 3) as f32, rng.range(0.25, 0.8), &leaf);
            }
        }
        r::DEAD_TREE => {
            let c = GREY_BARK;
            let shape: &[&[(f32, f32)]] = match variant % 4 {
                0 => &[&[(0.0, 0.0), (0.04, 0.8), (-0.1, 1.5), (0.04, 2.05)], &[(0.04, 0.8), (0.4, 1.2), (0.56, 1.75)], &[(0.0, 1.05), (-0.42, 1.35), (-0.62, 1.8)], &[(0.42, 1.25), (0.7, 1.4)], &[(-0.4, 1.36), (-0.72, 1.4)]],
                1 => &[&[(0.0, 0.0), (-0.08, 0.7), (0.12, 1.3), (0.06, 1.7)], &[(-0.05, 0.65), (-0.46, 1.0), (-0.52, 1.5)], &[(0.1, 1.2), (0.5, 1.5), (0.6, 2.0)], &[(-0.48, 1.05), (-0.74, 1.24)]],
                2 => &[&[(0.0, 0.0), (0.0, 0.62), (0.05, 0.95)], &[(0.02, 0.5), (0.34, 0.86), (0.44, 1.3)], &[(0.36, 0.9), (0.66, 1.0)]],
                _ => &[&[(0.0, 0.0), (0.1, 0.9), (0.3, 1.6), (0.26, 2.1)], &[(0.08, 0.8), (-0.32, 1.3), (-0.36, 1.9)], &[(-0.3, 1.3), (-0.66, 1.5)], &[(0.26, 1.4), (0.62, 1.7)]],
            };
            for x in [-0.2, 0.2] {
                branch(&mut p, &[(x, 0.0), (x * 0.3, 0.12), (0.0, 0.3)], 0.1, &c);
            }
            for (k, line) in shape.iter().enumerate() {
                let line: Vec<_> = line.iter().map(|&(x, y)| (x * side, y)).collect();
                branch(&mut p, &line, [0.19, 0.11, 0.1, 0.06, 0.06][k], &c);
            }
        }
        r::BERRY_BUSH => {
            let heaps = [(-0.26 * side, 0.3, 0.26), (0.28 * side, 0.28, 0.25), (0.02 * side, 0.5, 0.33)];
            leaves(&mut p, &heaps, &wear(LEAVES[variant % 3]), seed);
            let berry = if variant >= 4 { [hex(0x5a63c9), hex(0xb4c4ff)] } else { [hex(0xd8344f), hex(0xffa3a0)] };
            fruit(&mut p, &mut rng, &heaps, 8, berry);
        }
        r::PALM => palm(&mut p, variant, side, seed),
        r::CACTUS => {
            const C: Ramp = Ramp::new([0x1d453f, 0x2b6248, 0x3f814e, 0x5da155, 0x88bf64, 0xb9d983]);
            match variant % 4 {
                0 | 1 => {
                    column(&mut p, 0.0, 0.0, 1.36, 0.17, &C);
                    column(&mut p, 0.38 * side, 0.52, 1.02, 0.1, &C);
                    column(&mut p, -0.36 * side, 0.4, 0.8, 0.1, &C);
                    p.block(-0.42, 0.44, 0.44, 0.55, |x, y, w, _| (x < w / 2 - 3 || x > w / 2 + 2).then(|| C.step(3 - y)));
                    column(&mut p, 0.0, 0.0, 1.36, 0.17, &C);
                }
                2 => {
                    column(&mut p, 0.0, 0.0, 1.0, 0.18, &C);
                    column(&mut p, 0.32, 0.0, 0.5, 0.12, &C);
                }
                _ => {
                    column(&mut p, -0.16, 0.0, 0.62, 0.2, &C);
                    column(&mut p, 0.22, 0.0, 0.4, 0.16, &C);
                }
            }
            if variant >= 4 {
                let top = [1.4, 1.4, 1.04, 0.66][variant % 4];
                let x = if variant % 4 == 3 { -0.16 } else { 0.0 };
                p.block(x - 0.1, top - 0.08, x + 0.1, top + 0.06, |x, y, _, _| Some(if (x + y) % 2 == 0 { hex(0xffa9c4) } else { hex(0xee5f8f) }));
            }
        }
        r::ROCK => stones(&mut p, variant, side, STONE, None, seed),
        _ => {
            let (stone, ore) = match kind {
                r::IRON => (hex(0x9a7f74), [hex(0x8e4630), hex(0xc8704a), hex(0xf0ab7c)]),
                r::COAL => (hex(0x787684), [hex(0x17151f), hex(0x2f2d3c), hex(0x6d6f88)]),
                r::COPPER => (hex(0x8f8a80), [hex(0xa3502b), hex(0xe78942), hex(0xffc98a)]),
                r::TIN => (hex(0x7d8390), [hex(0x8493a5), hex(0xcad9e4), hex(0xffffff)]),
                r::GOLD => (hex(0x94846c), [hex(0xb87a1c), hex(0xf6c433), hex(0xfff4a8)]),
                _ => (hex(0x7a7590), [hex(0x6a3fc0), hex(0xa673f5), hex(0xe9d2ff)]),
            };
            stones(&mut p, variant, side, STONE.mix(Ramp::of(stone), 0.6), Some((ore, kind == r::GEM)), seed);
        }
    }
    p.outline();
    p
}

/// A trunk with bark in streaks, wider at the roots.
fn trunk(p: &mut Pen, x: f32, h: f32, w: f32, bark: Ramp, seed: u32) {
    let (cx, foot) = p.pixel(x, 0.0);
    let (_, top) = p.pixel(x, h);
    let half = (w * p.scale() * 0.5).round().max(1.0) as i32;
    let birch = bark.0[5] == PALE_BARK.0[5];
    for y in top..foot {
        let up = foot - y;
        let flare = match up { 1 => 2, 2 | 3 => 1, _ => 0 };
        for dx in -half - flare..half + flare {
            let f = (dx + half) as f32 / (2 * half) as f32;
            let mut v = 0.78 - f * 0.62 + (grain(dx, y / 3, seed) - 0.5) * 0.3;
            // the leaves throw shade on the upper part
            if y < top + 5 {
                v -= 0.26;
            }
            if birch && grain(dx / 2, y / 2, seed + 9) > 0.86 {
                v = 0.12;
            }
            p.dot(cx + dx, y, bark.at(v));
        }
    }
}

/// A stroke that gets thinner, lit on the left.
fn branch(p: &mut Pen, line: &[(f32, f32)], w: f32, bark: &Ramp) {
    let n = 40;
    for k in 0..=n {
        let f = k as f32 / n as f32 * (line.len() - 1) as f32;
        let i = (f as usize).min(line.len() - 2);
        let t = f - i as f32;
        let (x, y) = (line[i].0 + (line[i + 1].0 - line[i].0) * t, line[i].1 + (line[i + 1].1 - line[i].1) * t);
        let thick = ((w * p.scale()) * (1.0 - 0.55 * k as f32 / n as f32)).round().max(1.0) as i32;
        let (px, py) = p.pixel(x, y);
        for d in 0..thick {
            let tone = if thick == 1 { 3 } else { 4 - d * 3 / (thick - 1).max(1) };
            p.dot(px - thick / 2 + d, py, bark.step(tone));
        }
    }
}

fn vine(p: &mut Pen, x: f32, y: f32, long: f32, leaf: &Ramp) {
    let (px, py) = p.pixel(x, y);
    let n = (long * p.scale()) as i32;
    for k in 0..n {
        let bend = if k % 6 > 3 { 1 } else { 0 };
        p.dot(px + bend, py + k, leaf.step(if k % 3 == 0 { 3 } else { 2 }));
    }
}

/// Heaps of leaves: each one is a ball lit from the upper left, broken in tufts two pixels wide.
fn leaves(p: &mut Pen, heaps: &[(f32, f32, f32)], ramp: &Ramp, seed: u32) {
    let px = p.scale();
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for &(x, y, q) in heaps {
        lo = (lo.0.min(x - q), lo.1.min(y - q));
        hi = (hi.0.max(x + q), hi.1.max(y + q));
    }
    let (mid, half) = (((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0), ((hi.0 - lo.0) / 2.0, (hi.1 - lo.1) / 2.0));
    for (h, &(x, y, q)) in heaps.iter().enumerate() {
        let (cx, cy) = p.pixel(x, y);
        let r = q * px;
        let reach = (r * 1.2).ceil() as i32;
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (ix, iy) = (cx + dx, cy + dy);
                // a tuft is two pixels wide and its rows are out of step
                let tuft = grain((ix + iy.rem_euclid(4) / 2).div_euclid(2), iy.div_euclid(2), seed + h as u32 * 13);
                let (u, v) = ((dx as f32 + 0.5) / r, (dy as f32 + 0.5) / (r * 0.9));
                let d = (u * u + v * v).sqrt();
                if d + (tuft - 0.5) * 0.34 > 1.0 {
                    continue;
                }
                let out = (1.0 - (d * d).min(1.0)).sqrt();
                let light = -u * 0.42 - v * 0.66 + out * 0.34;
                let whole = -((x - mid.0) / half.0) * 0.10 + ((y - mid.1) / half.1) * 0.20;
                let mut tone = 0.42 + light * 0.42 + whole + (tuft - 0.5) * 0.30;
                // each heap has its own dark underside, which is what tells one from the other
                if v > 0.45 && d > 0.62 {
                    tone -= 0.16;
                }
                p.dot(ix, iy, ramp.at(tone.clamp(0.0, 0.999)));
            }
        }
    }
}

fn fruit(p: &mut Pen, rng: &mut Rng, heaps: &[(f32, f32, f32)], count: usize, c: [C; 2]) {
    for k in 0..count {
        let (x, y, q) = heaps[k % heaps.len()];
        let a = rng.f() * std::f32::consts::TAU;
        let d = rng.f().sqrt() * q * 0.7;
        let (ix, iy) = p.pixel(x + a.cos() * d, y + a.sin() * d * 0.8);
        if p.is_empty(ix, iy) || p.is_empty(ix + 1, iy + 1) {
            continue;
        }
        for (dx, dy, t) in [(0, 0, 1), (1, 0, 0), (0, 1, 0), (1, 1, 0)] {
            p.dot(ix + dx, iy + dy, if t == 1 { c[1] } else if dx + dy == 2 { c[0].dark(0.3) } else { c[0] });
        }
    }
}

fn pine(p: &mut Pen, needles: Ramp, variant: usize, seed: u32) {
    let px = p.scale();
    let (tiers, wide, tall) = [(6, 0.86, 3.35), (5, 0.8, 3.1), (6, 0.74, 3.4), (4, 0.84, 2.6), (5, 0.9, 3.2), (6, 0.8, 3.0), (4, 0.7, 2.3), (5, 0.76, 3.4)][variant];
    trunk(p, 0.0, 0.7, 0.15, BARK, seed);
    let (cx, foot) = p.pixel(0.0, 0.34);
    let (_, top) = p.pixel(0.0, tall);
    let span = (foot - top) as f32;
    for k in 0..tiers {
        let f = k as f32 / tiers as f32;
        // each tier starts under the one above and ends in points
        let low = foot as f32 - span * f * 0.94;
        let rows = (span / tiers as f32 * 1.75) as i32;
        let half = wide * px * (1.0 - f * 0.86);
        for j in 0..rows {
            let t = (j as f32 + 1.0) / rows as f32;
            let y = low as i32 - rows + j;
            let edge = half * t.powf(0.86);
            let n = edge.ceil() as i32;
            for dx in -n..=n {
                let tuft = grain((dx + y.rem_euclid(2)).div_euclid(2), y.div_euclid(2), seed + k * 5);
                let hang = grain(dx.div_euclid(2), k as i32, seed + 77) * 3.2 + (dx.abs() as f32 / half) * -1.5;
                if dx.abs() as f32 > edge - tuft * 1.6 + 0.6 || j as f32 > rows as f32 - 1.0 - hang {
                    continue;
                }
                let side = dx as f32 / half;
                // dark where the tier above covers it, light on the tips
                let v = 0.20 + t * 0.44 - side * 0.26 + (tuft - 0.5) * 0.30 + f * 0.12;
                p.dot(cx + dx, y, needles.at(v.clamp(0.0, 0.999)));
            }
        }
    }
}

fn palm(p: &mut Pen, variant: usize, side: f32, seed: u32) {
    const GREEN: [Ramp; 2] = [
        Ramp::new([0x1c4a35, 0x2b6b3a, 0x43903d, 0x68b144, 0x9bcd55, 0xcfe67d]),
        Ramp::new([0x20463a, 0x33663f, 0x4e8a41, 0x76aa45, 0xa6c758, 0xd6e284]),
    ];
    let lean = [0.45, 0.45, 0.15, 0.15, 0.3, 0.3, 0.55, 0.55][variant] * side;
    let tall = [1.95, 1.8, 2.1, 1.7][variant % 4];
    let (x1, foot) = p.pixel(0.0, 0.0);
    let (_, top) = p.pixel(0.0, tall);
    for y in top..foot {
        let t = (foot - y) as f32 / (foot - top) as f32;
        let x = x1 + (lean * t * t * p.scale()).round() as i32;
        let half = if t < 0.08 { 2 } else { 1 };
        // rings of old leaves
        let ring = (foot - y) % 4 == 0;
        for d in -half..=half {
            let tone = 4 - (d + half) * 3 / (2 * half) - ring as i32;
            p.dot(x + d, y, BARK.step(tone));
        }
    }
    let (cx, cy) = (lean, tall);
    let ramp = &GREEN[variant / 4];
    // the fronds behind first: angle, length and how much they fall
    for (k, (a, long, fall)) in [(0.5f32, 0.8f32, 0.4f32), (2.6, 0.8, 0.4), (1.1, 0.75, 0.2), (2.05, 0.75, 0.2), (-0.12, 1.12, 0.62), (3.26, 1.12, 0.62), (0.34, 1.18, 0.62), (2.8, 1.18, 0.62), (-0.7, 0.8, 0.5), (3.84, 0.8, 0.5)].into_iter().enumerate() {
        let n = 26;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let (x, y) = (cx + a.cos() * long * t, cy + a.sin() * long * t * 0.62 + 0.42 * t * (1.0 - t) - fall * t * t);
            let (px, py) = p.pixel(x, y);
            let hang = ((t * std::f32::consts::PI).sin().max(0.0) * 4.6 + 0.6) as i32;
            for d in 0..=hang {
                // the leaflets open like a comb at the lower edge
                if d > 1 && d >= hang - 1 && grain(px, k as i32, seed) < 0.5 {
                    continue;
                }
                let tone = if d == 0 { 5 } else if d <= hang / 2 { 4 } else { 2 } - (k < 4) as i32 - (a.cos() > 0.0) as i32;
                p.dot(px, py + d, ramp.step(tone));
            }
        }
    }
    for (x, y) in [(-0.1, -0.08), (0.06, -0.12), (-0.02, -0.02)] {
        let (ix, iy) = p.pixel(cx + x, cy + y);
        for (dx, dy, t) in [(0, 0, 4), (1, 0, 3), (0, 1, 2), (1, 1, 1)] {
            p.dot(ix + dx, iy + dy, BARK.step(t));
        }
    }
}

/// A leafless tree, with a little of its branches in every direction.
fn bare(p: &mut Pen, side: f32, bark: Ramp) {
    let lines: [(&[(f32, f32)], f32); 9] = [
        (&[(0.0, 0.0), (0.0, 0.9), (0.06, 1.6), (0.0, 2.5)], 0.22),
        (&[(0.0, 0.85), (0.42, 1.3), (0.62, 2.1)], 0.13),
        (&[(0.0, 0.95), (-0.45, 1.4), (-0.66, 2.0)], 0.13),
        (&[(0.4, 1.3), (0.86, 1.5), (1.0, 1.85)], 0.08),
        (&[(-0.42, 1.38), (-0.86, 1.5), (-1.02, 1.72)], 0.08),
        (&[(0.05, 1.6), (0.32, 2.0), (0.3, 2.5)], 0.08),
        (&[(0.04, 1.5), (-0.28, 1.95), (-0.34, 2.45)], 0.08),
        (&[(0.56, 1.8), (0.8, 2.1)], 0.06),
        (&[(-0.6, 1.8), (-0.82, 2.2)], 0.06),
    ];
    for x in [-0.22, 0.22] {
        branch(p, &[(x, 0.0), (x * 0.3, 0.1), (0.0, 0.3)], 0.1, &bark);
    }
    for (line, w) in lines {
        let line: Vec<_> = line.iter().map(|&(x, y)| (x * side, y)).collect();
        branch(p, &line, w, &bark);
    }
}

/// A rounded stem with ribs and thorns.
fn column(p: &mut Pen, x: f32, y0: f32, y1: f32, half: f32, c: &Ramp) {
    p.block(x - half, y0, x + half, y1, |i, j, w, _| {
        let round = match j { 0 => (w / 4).max(1), 1 => (w / 8).max(0), _ => 0 };
        if i < round || i >= w - round {
            return None;
        }
        let rib = i % 2;
        let tone = 5 - i * 4 / (w - 1).max(1) - rib;
        Some(if rib == 0 && (j + i) % 5 == 2 { hex(0xf2eec2) } else { c.step(tone) })
    });
}

/// Boulders cut in faces, each with one tone and a light edge.
fn stones(p: &mut Pen, variant: usize, side: f32, c: Ramp, ore: Option<([C; 3], bool)>, seed: u32) {
    // middle, half of the width and height, from the back to the front
    let heaps: &[(f32, f32, f32)] = if ore.is_some() {
        [&[(0.4, 0.4, 0.62), (-0.18, 0.58, 1.0), (0.42, 0.26, 0.34)][..], &[(-0.42, 0.36, 0.7), (0.2, 0.56, 0.9), (-0.36, 0.3, 0.36)], &[(-0.1, 0.5, 1.05), (-0.46, 0.3, 0.56), (0.42, 0.38, 0.66)], &[(0.1, 0.66, 0.84), (-0.44, 0.34, 0.5), (0.14, 0.34, 0.4)]][variant % 4]
    } else {
        [&[(0.36, 0.32, 0.44), (-0.16, 0.46, 0.78), (0.18, 0.22, 0.26)][..], &[(-0.1, 0.5, 0.62), (0.44, 0.22, 0.32)], &[(0.0, 0.36, 0.8), (-0.4, 0.26, 0.42), (0.42, 0.24, 0.34)], &[(-0.24, 0.4, 0.5), (0.3, 0.36, 0.64), (-0.02, 0.18, 0.2)]][variant % 4]
    };
    for (h, &(x, half, tall)) in heaps.iter().enumerate() {
        let ramp = &c;
        // faces: a point on the stone, and the tone of the plane around it
        let faces = [(-0.5, 0.78, 5), (0.12, 0.9, 4), (-0.72, 0.3, 4), (-0.12, 0.4, 3), (0.55, 0.62, 2), (0.3, 0.16, 2), (0.8, 0.2, 1), (-0.4, 0.05, 2)];
        let salt = seed + h as u32 * 17;
        let near = |u: f32, v: f32| {
            let mut best = (9.0f32, 0i32);
            for (k, &(fx, fy, tone)) in faces.iter().enumerate() {
                let (jx, jy) = ((grain(k as i32, 1, salt) - 0.5) * 0.3, (grain(k as i32, 2, salt) - 0.5) * 0.24);
                let d = (u - fx - jx).powi(2) + ((v - fy - jy) * 1.1).powi(2);
                if d < best.0 {
                    best = (d, tone);
                }
            }
            best.1
        };
        let cut = 0.55 + grain(9, 9, salt) * 0.2;
        p.block(x * side - half, 0.0, x * side + half, tall, |i, j, w, n| {
            let (u, v) = ((i as f32 + 0.5) / w as f32 * 2.0 - 1.0, 1.0 - (j as f32 + 0.5) / n as f32);
            // the outline of the stone, with corners cut and never quite round
            let room = 1.0 - (v.max(0.0).powf(1.9)) * cut - (v < 0.12) as i32 as f32 * 0.04;
            let lean = u - 0.12 * (1.0 - v) * (grain(3, 3, salt) - 0.5);
            if lean.abs() > room || v > 1.02 - lean.abs().powi(3) * 0.5 {
                return None;
            }
            let own = near(u, v);
            let (du, dv) = (2.0 / w as f32, 1.0 / n as f32);
            // where a face meets a darker one, its edge shines
            let edge = near(u + du, v) < own || near(u, v - dv) < own;
            Some(ramp.step(own + (edge && own >= 3) as i32 - (grain(i, j, salt) > 0.93) as i32))
        });
    }
    let Some((ore, gem)) = ore else {
        if variant >= 5 {
            // moss on what faces up
            for k in 0..12 {
                let (ix, iy) = p.pixel(grain(k, 5, seed) * 1.1 - 0.62, 0.35 + grain(k, 6, seed) * 0.4);
                if !p.is_empty(ix, iy) && !p.is_empty(ix + 1, iy) {
                    p.dot(ix, iy, LEAVES[0].step(4));
                    p.dot(ix + 1, iy, LEAVES[0].step(3));
                }
            }
        }
        return;
    };
    for (k, (x, y)) in [(-0.42, 0.34), (-0.12, 0.66), (0.08, 0.26), (0.46, 0.34), (-0.22, 0.12), (0.3, 0.1), (0.16, 0.52)].into_iter().enumerate() {
        let (ix, iy) = p.pixel(x * side + (grain(k as i32, 3, seed) - 0.5) * 0.12, y + (grain(k as i32, 4, seed) - 0.5) * 0.1);
        let big = k < 4;
        let rows: &[&str] = match (gem, big) {
            (true, true) => &[".2.", "221", "211", "211", "110"],
            (true, false) => &["2.", "21", "10"],
            (false, true) => &[".21.", "2110", "1100", ".00."],
            (false, false) => &["21", "10"],
        };
        for (dy, row) in rows.iter().enumerate() {
            for (dx, b) in row.bytes().enumerate() {
                let (px, py) = (ix + dx as i32 - 1, iy + dy as i32 - rows.len() as i32 / 2);
                if b != b'.' && !p.is_empty(px, py) {
                    p.dot(px, py, ore[(b - b'0') as usize]);
                }
            }
        }
    }
}

