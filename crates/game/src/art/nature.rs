//! Trees, bushes, rocks and ores.

use super::pen::{C, Fill, Pen, Rng, hex};
use sim::data::resource as r;

pub const VARIANTS: usize = 4;

/// Width and height in tiles, by resource.
pub const SIZE: [(f32, f32); 15] = [
    (2.5, 3.0), (2.8, 3.5), (1.9, 3.5), (2.3, 2.8), (1.7, 2.3), (1.1, 0.9), (2.6, 3.0), (1.1, 1.5), (1.5, 0.95),
    (1.7, 1.1), (1.7, 1.1), (1.7, 1.1), (1.7, 1.1), (1.7, 1.1), (1.7, 1.1),
];

const BARK: C = hex(0x7a5236);

pub fn resource(kind: usize, variant: usize) -> Pen {
    resource_at(kind, variant, super::pen::TILE_PX)
}

/// The same drawing with another number of pixels per tile, for the buttons of the interface.
pub fn resource_at(kind: usize, variant: usize, px: f32) -> Pen {
    let (w, h) = SIZE[kind];
    let mut p = Pen::with_scale(w, h, px, super::pen::PAD);
    let mut rng = Rng::new((kind * 31 + variant * 7 + 3) as u32);
    let t = variant as f32 / (VARIANTS - 1) as f32;
    match kind {
        r::TREE => {
            let leaf = [hex(0x5d9a3c), hex(0x6aa53d), hex(0x4f8f41), hex(0x7dac42)][variant % 4];
            trunk(&mut p, 0.0, 1.15, 0.17, BARK);
            crown(&mut p, &mut rng, 0.0, 1.78, 1.0 + 0.1 * t, 0.98, leaf, 60);
        }
        r::JUNGLE_TREE => {
            let leaf = [hex(0x2f8246), hex(0x37914a), hex(0x2a7550), hex(0x459b43)][variant % 4];
            trunk(&mut p, 0.0, 1.6, 0.2, hex(0x6b4a35));
            crown(&mut p, &mut rng, -0.45, 1.75, 0.72, 0.6, leaf.dark(0.12), 26);
            crown(&mut p, &mut rng, 0.5, 1.95, 0.72, 0.62, leaf.dark(0.06), 26);
            crown(&mut p, &mut rng, 0.0, 2.55, 0.98, 0.8, leaf, 46);
            p.curve(&[(-0.75, 1.5), (-0.8, 1.15), (-0.7, 0.8)], 0.05, leaf.dark(0.2));
            p.curve(&[(0.85, 1.6), (0.92, 1.25), (0.84, 0.95)], 0.05, leaf.dark(0.2));
        }
        r::PINE => {
            let leaf = [hex(0x2f6b56), hex(0x357560), hex(0x2a6350), hex(0x3d7c5c)][variant % 4];
            trunk(&mut p, 0.0, 0.6, 0.13, hex(0x6a4934));
            let layers = 5;
            for k in 0..layers {
                let f = k as f32 / (layers - 1) as f32;
                let (y, half, tall) = (0.42 + f * 2.05, 0.84 - f * 0.55, 1.02 - f * 0.18);
                let c = leaf.mix(leaf.light(0.22), f * 0.7);
                let teeth = 5;
                let mut pts = vec![(0.0, y + tall)];
                for i in 0..=teeth {
                    let x = half - 2.0 * half * i as f32 / teeth as f32;
                    pts.push((x, y + if i % 2 == 0 { 0.02 } else { 0.13 } + (x / half).powi(2) * 0.1 + rng.range(-0.02, 0.02)));
                }
                p.poly(&pts, Fill::Side(c.light(0.2), c.dark(0.26)));
                p.over(|o| o.ellipse(0.12, y - 0.02, half, 0.16, c.dark(0.55).a(0.35)));
            }
        }
        r::SWAMP_TREE => {
            let leaf = [hex(0x6d8248), hex(0x5f7a4b), hex(0x788a4a), hex(0x587352)][variant % 4];
            let bark = hex(0x5e5140);
            p.curve(&[(-0.42, 0.02), (-0.14, 0.34), (0.0, 0.9)], 0.13, bark);
            p.curve(&[(0.44, 0.02), (0.16, 0.36), (0.02, 0.9)], 0.13, bark.dark(0.25));
            trunk(&mut p, 0.0, 1.2, 0.15, bark);
            crown(&mut p, &mut rng, 0.0, 1.78, 1.02, 0.72, leaf, 36);
            for k in 0..9 {
                let x = -0.85 + k as f32 * 0.21;
                let drop = rng.range(0.35, 0.75);
                p.curve(&[(x, 1.6), (x + 0.04, 1.4), (x - 0.02, 1.55 - drop)], 0.06, leaf.dark(0.1 + 0.2 * rng.f()));
            }
        }
        r::DEAD_TREE => {
            let c = [hex(0xa08a6a), hex(0x94805f), hex(0xad9572), hex(0x8b7a62)][variant % 4];
            let lean = (t - 0.5) * 0.3;
            for (points, w) in [
                (vec![(0.0, 0.0), (0.02 + lean, 0.9), (lean * 1.6, 1.7)], 0.17),
                (vec![(0.02 + lean, 0.8), (0.42, 1.25), (0.62, 1.8)], 0.1),
                (vec![(0.02 + lean, 1.0), (-0.38, 1.3), (-0.6, 1.95)], 0.1),
                (vec![(0.42, 1.28), (0.68, 1.35), (0.76, 1.5)], 0.06),
                (vec![(-0.36, 1.35), (-0.66, 1.42), (-0.76, 1.6)], 0.06),
                (vec![(lean * 1.4, 1.5), (0.18, 1.8), (0.16, 2.1)], 0.07),
            ] {
                p.curve(&points, w, c.dark(0.25));
                let lit: Vec<_> = points.iter().map(|(x, y)| (x - w * 0.22, *y)).collect();
                p.curve(&lit, w * 0.4, c.light(0.2));
            }
        }
        r::BERRY_BUSH => {
            let leaf = [hex(0x4f8a48), hex(0x5a934a), hex(0x47804a), hex(0x679a4c)][variant % 4];
            crown(&mut p, &mut rng, 0.0, 0.4, 0.5, 0.38, leaf, 20);
            for _ in 0..7 {
                let (a, d) = (rng.f() * 6.28, rng.f().sqrt());
                let (x, y) = (a.cos() * d * 0.36, 0.42 + a.sin() * d * 0.24);
                p.ellipse(x, y, 0.055, 0.055, Fill::Ball(hex(0xff7d8c), hex(0xb01f45)));
            }
        }
        r::PALM => {
            let bend = (t - 0.5) * 0.8;
            let (top_x, top_y) = (bend, 1.95);
            let line = [(0.0, 0.0), (bend * 0.2, 1.1), (top_x, top_y)];
            p.curve(&line, 0.19, hex(0x8a6642));
            p.curve(&line.map(|(x, y)| (x - 0.04, y)), 0.08, hex(0xb98d5c));
            let leaf = [hex(0x57a045), hex(0x4b963f), hex(0x66aa48), hex(0x549a4d)][variant % 4];
            for k in 0..9 {
                let a = -0.45 + k as f32 / 8.0 * 4.04;
                let (dx, dy) = (a.cos(), a.sin());
                let len = 1.02 + 0.12 * rng.f();
                let tip = (top_x + dx * len, top_y + dy * len * 0.62 - 0.32);
                let mid = (top_x + dx * len * 0.55, top_y + dy * len * 0.5 + 0.2);
                let c = if dy > 0.3 { leaf.light(0.14) } else { leaf.dark(0.08 + 0.12 * rng.f()) };
                let n = (-dy * 0.1, dx.abs() * 0.1 + 0.05);
                p.blob(&[(top_x, top_y), (mid.0 + n.0, mid.1 + n.1), tip, tip, (mid.0 - n.0, mid.1 - n.1)], c);
                p.curve(&[(top_x, top_y), mid, tip], 0.025, c.light(0.3));
            }
            for (x, y) in [(-0.09, -0.06), (0.1, -0.08), (0.01, -0.14)] {
                p.ellipse(top_x + x, top_y + y, 0.09, 0.1, Fill::Ball(hex(0xa8743f), hex(0x5b3a20)));
            }
        }
        r::CACTUS => {
            let c = [hex(0x5d9c56), hex(0x549358), hex(0x6aa554), hex(0x4d8b5a)][variant % 4];
            let flip = if variant % 2 == 0 { 1.0 } else { -1.0 };
            p.curve(&[(0.16 * flip, 0.55), (0.4 * flip, 0.55), (0.4 * flip, 0.95)], 0.17, c.dark(0.12));
            p.curve(&[(-0.14 * flip, 0.4), (-0.36 * flip, 0.42), (-0.36 * flip, 0.72)], 0.15, c.dark(0.05));
            p.round(-0.17, 0.0, 0.17, 1.36, 0.17, Fill::Side(c.light(0.25), c.dark(0.3)));
            for x in [-0.08, 0.0, 0.08] {
                p.line(&[(x, 0.08), (x, 1.24)], 0.015, c.dark(0.45).a(0.5));
            }
            if variant > 1 {
                p.ellipse(0.0, 1.38, 0.08, 0.06, hex(0xff7fa5));
            }
        }
        r::ROCK => stones(&mut p, &mut rng, hex(0x9d9a99), None),
        _ => {
            let (stone, ore) = match kind {
                r::IRON => (hex(0x8d8683), hex(0xc4774f)),
                r::COAL => (hex(0x77757a), hex(0x26242c)),
                r::COPPER => (hex(0x8f8780), hex(0xe58a45)),
                r::TIN => (hex(0x84858b), hex(0xd4dfe8)),
                r::GOLD => (hex(0x8f8574), hex(0xffd23f)),
                _ => (hex(0x7d7a88), hex(0xb77bff)),
            };
            stones(&mut p, &mut rng, stone, Some((ore, kind == r::GEM)));
        }
    }
    p.outline();
    p
}

fn trunk(p: &mut Pen, x: f32, h: f32, w: f32, c: C) {
    let s = w * 0.5;
    p.blob(&[(x - w * 1.25, 0.0), (x - s, 0.24), (x - s, h), (x + s, h), (x + s, 0.24), (x + w * 1.25, 0.0), (x, 0.06)], Fill::Side(c.light(0.2), c.dark(0.4)));
}

/// A leafy mass: dark underneath, dabs of leaves over it, lit from the upper left.
fn crown(p: &mut Pen, rng: &mut Rng, cx: f32, cy: f32, rx: f32, ry: f32, leaf: C, dabs: usize) {
    let n = 11;
    let edge: Vec<_> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = if i % 2 == 0 { 1.12 } else { 0.94 } + rng.range(-0.05, 0.05);
            (cx + a.cos() * rx * k, cy + a.sin() * ry * k)
        })
        .collect();
    p.blob(&edge, Fill::Lit(leaf.light(0.08), leaf.dark(0.42)));
    p.over(|p| {
        for i in 0..dabs {
            let (a, d) = (rng.f() * std::f32::consts::TAU, rng.f().sqrt() * 0.96);
            let (u, v) = (a.cos() * d, a.sin() * d);
            // Light falls from the upper left; the last dabs are the bright ones on top.
            let lit = (v * 0.75 - u * 0.55 + rng.range(-0.28, 0.28)).clamp(-1.0, 1.0);
            let c = if lit > 0.0 { leaf.light(lit * 0.42) } else { leaf.dark(-lit * 0.42) };
            let s = rng.range(0.13, 0.22) * (rx + ry) * if i * 3 > dabs * 2 { 0.62 } else { 0.9 };
            p.ellipse(cx + u * rx, cy + v * ry, s, s * 0.72, c.a(0.82));
        }
        p.ellipse(cx + rx * 0.25, cy - ry * 0.95, rx * 1.05, ry * 0.42, leaf.dark(0.62).a(0.4));
    });
}

fn stones(p: &mut Pen, rng: &mut Rng, c: C, ore: Option<(C, bool)>) {
    let mut lump = |p: &mut Pen, x: f32, w: f32, h: f32, c: C| {
        let j = |rng: &mut Rng| rng.range(-0.05, 0.05);
        let top = [(x - w * 0.42, h * 0.86 + j(rng)), (x + w * 0.1 + j(rng), h), (x + w * 0.62, h * 0.8 + j(rng))];
        p.poly(&[(x - w, 0.0), (x - w * 0.86, h * 0.45), top[0], top[1], top[2], (x + w * 0.96, h * 0.36), (x + w, 0.0)], Fill::Lit(c.light(0.28), c.dark(0.42)));
        p.poly(&[(x - w * 0.86, h * 0.45), top[0], top[1], (x - w * 0.02, h * 0.52)], c.light(0.36));
        p.poly(&[top[1], top[2], (x + w * 0.5, h * 0.45), (x - w * 0.02, h * 0.52)], c.light(0.14));
    };
    if ore.is_some() {
        lump(p, 0.42, 0.4, 0.62, c.dark(0.1));
        lump(p, -0.2, 0.56, 0.95, c);
    } else {
        lump(p, 0.38, 0.32, 0.44, c.dark(0.1));
        lump(p, -0.12, 0.46, 0.76, c);
        lump(p, 0.12, 0.22, 0.26, c.light(0.1));
    }
    let Some((ore, gem)) = ore else { return };
    for (x, y, s) in [(-0.42, 0.34, 0.13), (-0.12, 0.62, 0.15), (0.1, 0.28, 0.12), (0.5, 0.36, 0.12), (-0.18, 0.16, 0.08), (0.34, 0.14, 0.07)] {
        let (x, y) = (x + rng.range(-0.04, 0.04), y + rng.range(-0.03, 0.03));
        if gem {
            p.poly(&[(x - s * 0.7, y), (x - s * 0.5, y + s * 1.7), (x, y + s * 2.4), (x, y)], ore.light(0.45));
            p.poly(&[(x + s * 0.7, y), (x + s * 0.5, y + s * 1.7), (x, y + s * 2.4), (x, y)], Fill::Down(ore, ore.dark(0.35)));
        } else {
            p.poly(&[(x - s, y), (x - s * 0.4, y + s * 0.8), (x + s * 0.7, y + s * 0.7), (x + s, y - s * 0.2), (x, y - s * 0.7)], Fill::Lit(ore.light(0.35), ore.dark(0.25)));
            p.ellipse(x - s * 0.25, y + s * 0.25, s * 0.2, s * 0.16, ore.light(0.75));
        }
    }
}
