//! Draws the disasters that last, each from its age: nothing here is remembered between frames.

use std::f32::consts::TAU;

use sim::systems::disasters as d;

use super::Instance;
use super::objects::{CLOUD, GLOW, RAIN, SNOWFALL, bolt, flat, puff, ring, speck, twinkle};
use crate::art::pen::{Rng, WORLD_PX};
use crate::view::Disaster;

/// How far from its middle something of it is drawn.
pub fn reach(q: &Disaster) -> f32 {
    match q.kind {
        d::METEOR | d::NUKE => 60.0,
        d::RAY => 200.0,
        d::BLACK_HOLE | d::CHASM => q.radius * 2.6,
        _ => q.radius * 1.8 + 14.0,
    }
}

/// `low` lies on the ground, `out` floats over everything. `time` in seconds, `s` in pixels per tile.
pub fn draw(low: &mut Vec<Instance>, out: &mut Vec<Instance>, q: &Disaster, time: f32, s: f32, open: f32) {
    if q.age < 0.0 {
        return;
    }
    let (x, y, r) = (q.x, q.y, q.radius);
    let at = (q.age / q.life).clamp(0.0, 1.0);
    // comes and goes softly
    let near = (q.age / 24.0).min((q.life - q.age) / 40.0).clamp(0.0, 1.0);
    let mut rng = Rng::new((q.seed * 977.0) as u32 | 1);
    match q.kind {
        d::METEOR => meteor(low, out, q, at, time),
        d::NUKE => bomb(low, out, q, at, time),
        d::TORNADO => tornado(out, x, y, r, near, time),
        d::QUAKE => {
            let front = r * at;
            dust_ring(out, x, y, front, r, time, [[196, 170, 130], [172, 146, 110], [214, 192, 154]]);
            // pebbles that jump all over where it passed
            for k in 0..(r * 3.0) as usize {
                let (a, far) = (rng.range(0.0, TAU), r * rng.range(0.0, 1.0).sqrt());
                if far < front {
                    let hop = ((time * 5.0 + k as f32 * 0.7).sin()).max(0.0) * 0.35 * (1.0 - at);
                    out.push(speck(x + a.cos() * far, y + a.sin() * far - hop, 2.0, [104, 82, 62]));
                }
            }
        }
        d::TSUNAMI => wave(out, x, y, r * at, (at * std::f32::consts::PI).sin().max(0.25), (1.0 - at) * 3.0, time),
        d::CHASM => {
            let long = r * 1.7;
            let (cos, sin) = (q.seed.cos(), q.seed.sin());
            for side in [-1.0f32, 1.0] {
                for k in 0..10 {
                    let along = (long * at + rng.range(-1.6, 0.4)).max(0.0) * side;
                    let across = (along * 0.42 + q.seed * 7.0).sin() * 1.7 + (along * 1.1 + q.seed).sin() * 0.8 + rng.range(-1.2, 1.2);
                    let up = ((time * 1.7 + k as f32 * 0.31).fract()) * 1.6;
                    let (px, py) = (x + cos * along - sin * across, y + sin * along + cos * across);
                    out.push(puff(px, py - up, 1.0 + up * 0.5, [172, 146, 110], 0.5 * (1.0 - up / 1.7), k as f32 * 2.7));
                    out.push(speck(px + 0.3, py - up * 1.6, 3.0, [96, 74, 56]));
                }
            }
        }
        d::ICE_AGE => {
            let front = r * at;
            dust_ring(out, x, y, front, r, time, [[226, 242, 252], [196, 224, 244], [244, 250, 255]]);
            out.push(flat(SNOWFALL, x, y, front * 2.1, front * 2.1, [255, 255, 255, 220]));
        }
        d::DROUGHT => dust_ring(out, x, y, r * at, r, time, [[232, 196, 128], [214, 170, 100], [240, 214, 156]]),
        d::FALLOUT => {
            let left = 1.0 - at;
            for k in 0..(r * r * 0.16) as usize {
                let (a, far) = (rng.range(0.0, TAU), r * rng.range(0.0, 1.0).sqrt());
                let turn = (time * rng.range(0.10, 0.22) + k as f32 * 0.618).fract();
                let shine = (turn * std::f32::consts::PI).sin() * left;
                if shine > 0.25 {
                    twinkle(out, x + a.cos() * far, y + a.sin() * far - turn * 1.8, shine * 0.6, [168, 236, 72]);
                }
            }
        }
        d::BLACK_HOLE => black_hole(low, out, q, at, time),
        d::RAY => ray(low, out, q, time, s),
        d::ACID => {
            weather(out, q, near, open, [70, 118, 20], Some(([150, 240, 40], RAIN)));
            for k in 0..(r * 1.5) as usize {
                let turn = (time * 1.1 + k as f32 * 0.618).fract();
                let (a, far) = ((k as f32 + (time * 1.1 + k as f32 * 0.618).floor() * 7.0) * 2.399, r * ((k as f32 * 0.7548).fract()).sqrt());
                if turn < 0.5 {
                    // it hisses where it falls
                    out.push(puff(x + a.cos() * far, y + a.sin() * far * 0.9 - turn, 0.5 + turn, [190, 224, 120], 0.35 * near * (1.0 - turn * 2.0), k as f32));
                }
            }
        }
        d::HAIL => {
            weather(out, q, near, open, [120, 146, 196], None);
            for k in 0..(r * r * 0.55) as usize {
                let turn = time * 1.9 + k as f32 * 0.618;
                let (fall, round) = (turn.fract(), turn.floor());
                let (a, far) = ((k as f32 * 1.7 + round * 5.3) * 2.399, r * ((k as f32 * 0.7548 + round * 0.31).fract()).sqrt());
                let (px, py) = (x + a.cos() * far, y + a.sin() * far * 0.9);
                if k as f32 / (r * r * 0.55) > near {
                    break;
                }
                // it falls, hits the ground and jumps once
                let up = if fall < 0.7 { (0.7 - fall) * 11.0 } else { ((fall - 0.7) / 0.3 * std::f32::consts::PI).sin() * 0.35 };
                out.push(speck(px - up * 0.12, py - up, if k % 4 == 0 { 3.0 } else { 2.0 }, [232, 246, 255]));
            }
        }
        d::STORM => weather(out, q, near, open, [30, 32, 62], Some(([170, 196, 226], RAIN))),
        d::LOCUSTS => {
            // a cloud with a life of its own: each one goes around a point that also goes around
            let many = (r * r * 7.0).clamp(90.0, 1200.0) as usize;
            for k in 0..(many as f32 * near.max(0.05)) as usize {
                let (p, z) = (k as f32 * 2.399, (k as f32 * 0.7548).fract());
                let far = r * z.sqrt();
                let (cx, cy) = (x + (p + time * 0.5).cos() * far, y + (p + time * 0.5).sin() * far * 0.7);
                let (wx, wy) = ((time * (3.0 + z * 3.0) + p * 5.0).sin() * 0.9, (time * (3.6 + z * 2.0) + p * 3.0).cos() * 0.6);
                let flap = (time * 14.0 + p).fract() < 0.5;
                out.push(speck(cx + wx, cy + wy - 0.6 - z, 2.0, if flap { [110, 128, 30] } else { [52, 58, 24] }));
                if flap {
                    out.push(speck(cx + wx + 1.0 / WORLD_PX, cy + wy - 0.6 - z - 2.0 / WORLD_PX, 1.0, [226, 232, 190]));
                }
            }
            if s < 9.0 {
                low.push(puff(x, y, r * 1.6, [98, 106, 44], 0.35 * near, q.seed));
            }
        }
        _ => {
            // the ground swells: smoke out of it, and light from below
            let grow = r * at.max(0.3);
            low.push(flat(GLOW, x, y, grow * 2.4, grow * 2.0, [255, 96, 24, (160.0 * at) as u8]));
            dust_ring(out, x, y, grow, r, time, [[132, 112, 104], [104, 88, 86], [170, 138, 116]]);
            for k in 0..18 {
                let turn = (time * 0.9 + k as f32 * 0.618).fract();
                let (a, far) = (k as f32 * 2.399, grow * 0.6 * ((k as f32 + 0.5) / 18.0).sqrt());
                out.push(puff(x + a.cos() * far, y + a.sin() * far * 0.7 - turn * 3.5, 0.8 + turn * 1.6, [92, 80, 84], 0.55 * (1.0 - turn), k as f32 * 1.7));
            }
        }
    }
}

/// How much a front that spreads goes ahead or stays behind in each direction.
fn uneven(a: f32, far: f32) -> f32 {
    ((a * 5.0 + far * 0.2).sin() * 0.6 + (a * 11.0 - far * 0.35).sin() * 0.4) * (far * 0.12).min(1.0)
}

/// Dust that runs over the ground in a circle, with a little behind it.
fn dust_ring(out: &mut Vec<Instance>, x: f32, y: f32, front: f32, r: f32, time: f32, tones: [[u8; 3]; 3]) {
    let left = (1.0 - front / r).clamp(0.0, 1.0).sqrt().max(0.2);
    let many = (front * 6.0).clamp(8.0, 180.0) as usize;
    for k in 0..many {
        let a = k as f32 / many as f32 * TAU;
        let wild = (k as f32 * 1.9 + time * 3.0).sin() * 0.5;
        for (back, size) in [(0.0, 1.2), (0.9, 0.8)] {
            let far = (front - back + wild + uneven(a, front)).max(0.0);
            out.push(puff(x + a.cos() * far, y + a.sin() * far - (k % 3) as f32 * 0.25, size * (0.8 + 0.3 * (k as f32 * 0.7).sin().abs()), tones[k % 3], 0.5 * left, k as f32 * 2.7 + back));
        }
    }
}

/// What falls comes from the upper right, with its shadow and a target on the ground.
fn falling(q: &Disaster, at: f32) -> (f32, f32, f32) {
    let left = 1.0 - at;
    (q.x + left * 11.0, q.y - left * 26.0, left)
}

fn meteor(low: &mut Vec<Instance>, out: &mut Vec<Instance>, q: &Disaster, at: f32, time: f32) {
    let (x, y, left) = falling(q, at);
    let size = (q.radius * 0.34).clamp(1.2, 4.6);
    low.push(puff(q.x, q.y, size * (0.4 + at * 0.6), [92, 70, 66], 0.45 * at, q.seed));
    low.push(flat(GLOW, q.x, q.y, q.radius * 2.0 * at, q.radius * 1.6 * at, [255, 120, 40, (150.0 * at) as u8]));
    let trail = 16;
    for k in (1..trail).rev() {
        let back = k as f32 / trail as f32;
        let (px, py) = (x + back * 5.6 * size.sqrt(), y - back * 14.6 * size.sqrt());
        let c = match back {
            b if b < 0.15 => [255, 240, 170],
            b if b < 0.32 => [255, 186, 66],
            b if b < 0.52 => [242, 108, 36],
            b if b < 0.72 => [160, 66, 46],
            _ => [104, 86, 90],
        };
        let shake = ((time * 23.0 + k as f32 * 2.1).sin() * 0.16, (time * 19.0 + k as f32).cos() * 0.12);
        out.push(puff(px + shake.0, py + shake.1, size * (1.15 - back * 0.75), c, 0.55, k as f32 + (time * 12.0).floor()));
    }
    out.push(flat(GLOW, x, y, size * 6.0, size * 6.0, [255, 120, 36, 255]));
    out.push(puff(x, y, size * 1.25, [255, 206, 96], 0.6, (time * 14.0).floor()));
    out.push(puff(x + size * 0.04, y + size * 0.05, size * 0.95, [96, 66, 62], 0.6, q.seed));
    out.push(puff(x - size * 0.16, y + size * 0.2, size * 0.4, [240, 120, 44], 0.6, q.seed + 3.0));
    for k in 0..7 {
        let t = (time * 2.4 + k as f32 * 0.143).fract();
        out.push(speck(x + t * 4.0 + (k as f32 * 2.4).sin() * size * 0.5, y - t * 10.0 + (k as f32 * 1.7).cos() * size * 0.5, 3.0 - t * 2.0, [255, 204, 96]));
    }
    // the ring where it will fall closes as it comes
    low.push(ring(q.x, q.y, q.radius * (0.55 + left * 0.9), [255, 98, 60, 230], (q.radius * 3.0).max(10.0)));
}

fn bomb(low: &mut Vec<Instance>, out: &mut Vec<Instance>, q: &Disaster, at: f32, time: f32) {
    let left = 1.0 - at;
    let (x, y) = (q.x, q.y - left * left * 30.0 - left * 8.0);
    low.push(puff(q.x, q.y, 0.6 + at * 0.8, [92, 70, 66], 0.5, q.seed));
    low.push(ring(q.x, q.y, q.radius * (0.3 + left * 0.7), [255, 220, 60, 230], (q.radius * 2.0).max(12.0)));
    if (time * 6.0).fract() < 0.5 {
        low.push(ring(q.x, q.y, 1.6, [255, 70, 50, 255], 0.0));
    }
    // a fat bomb with fins, in whole pixels
    const SHAPE: [&str; 17] = [
        "..kkkkkkk..", ".kyykkkyyk.", ".kyk...kyk.", "..kkkkkkk..", "...kgggk...", "..kGgggdk..", ".kGGggggdk.", ".kGGggggdk.", ".kyykkyykk.", ".kykkyykkk.", ".kGGggggdk.", ".kGGggggdk.",
        ".kGGggggdk.", "..kGgggdk..", "..kGgggdk..", "...krrrk...", "....kkk....",
    ];
    let one = 2.0 / WORLD_PX;
    let snap = |v: f32| (v * WORLD_PX).round() / WORLD_PX;
    for (j, line) in SHAPE.iter().enumerate() {
        for (i, c) in line.bytes().enumerate() {
            let c = match c {
                b'k' => [40, 34, 48],
                b'y' => [250, 206, 58],
                b'g' => [98, 116, 92],
                b'G' => [146, 168, 130],
                b'd' => [70, 84, 72],
                b'r' => [214, 66, 48],
                _ => continue,
            };
            out.push(speck(snap(x) + (i as f32 - 5.0) * one, snap(y) + (j as f32 - 16.0) * one, 2.0, c));
        }
    }
    for k in 0..6 {
        let t = (time * 1.6 + k as f32 / 6.0).fract();
        out.push(puff(x + (k as f32 * 2.1).sin() * 0.3, y - 1.8 - t * 5.0, 0.6 + t * 0.9, [214, 214, 222], 0.4 * (1.0 - t), k as f32 * 3.0));
    }
}

fn tornado(out: &mut Vec<Instance>, x: f32, y: f32, r: f32, near: f32, time: f32) {
    let tall = r.clamp(5.0, 13.0) * 1.5 * near.sqrt();
    if tall < 0.6 {
        return;
    }
    let turn = time * 11.0;
    let mid = |up: f32| x + (time * 1.9 + up * 2.6).sin() * 0.9 * up * (r / 7.0).min(1.6) + (time * 0.8).sin() * r * 0.16 * up;
    let mut bits = vec![];
    let many = 96;
    for k in 0..many {
        let up = k as f32 / many as f32;
        let wide = 0.24 + up.powf(1.5) * tall * 0.30;
        let (dy, dx) = (turn - up * 9.0 + (k % 3) as f32 * TAU / 3.0).sin_cos();
        let shade = 112.0 + 46.0 * up + 38.0 * dy;
        let c = [shade + 12.0, shade, shade - 12.0 + 20.0 * up].map(|v| v.clamp(0.0, 255.0) as u8);
        bits.push((dy, puff(mid(up) + dx * wide, y - up * tall + dy * wide * 0.28, 0.75 + up * tall * 0.22, c, 0.58, k as f32 * 1.9)));
    }
    bits.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.extend(bits.into_iter().map(|b| b.1));
    // the dust at its foot
    for k in 0..14 {
        let (dy, dx) = (turn * 0.6 + k as f32 * 2.399).sin_cos();
        let far = 0.6 + (k % 5) as f32 * 0.35 * near;
        out.push(puff(x + dx * far, y + dy * far * 0.45, 0.9 + 0.3 * (k % 3) as f32, [188, 162, 124], 0.45 * near, k as f32 * 2.3));
    }
    for k in 0..34 {
        // what it tore off goes around it, up to the top
        let up = (k as f32 * 0.137 + time * 0.55).fract();
        let (dy, dx) = (turn * 0.62 + k as f32 * 2.399).sin_cos();
        let wide = 1.0 + up * tall * 0.44;
        let c = [[104, 74, 48], [92, 150, 52], [150, 116, 72], [196, 72, 58], [176, 176, 190]][k % 5];
        let (px, py) = (mid(up) + dx * wide, y - up * tall * 0.86 + dy * wide * 0.3);
        out.push(speck(px, py, 2.0 + (k % 3) as f32, c));
        if k % 4 == 0 {
            // a plank and not a crumb
            out.push(speck(px + 3.0 / WORLD_PX, py + 1.0 / WORLD_PX, 3.0, c.map(|v| (v as f32 * 0.8) as u8)));
        }
    }
}

/// A wall of water: the deep part, the lit part and the foam that breaks over it.
fn wave(out: &mut Vec<Instance>, x: f32, y: f32, far: f32, swell: f32, thin: f32, time: f32) {
    let many = (far * 11.0).clamp(24.0, 420.0) as usize;
    let mut front: Vec<_> = (0..many).map(|k| (k as f32 / many as f32 * TAU).sin_cos()).enumerate().collect();
    front.sort_by(|a, b| a.1.0.total_cmp(&b.1.0));
    let thin = thin.min(1.0) * 0.6;
    for (depth, lift, size, c) in [(-1.1, 0.0, 1.7, [32, 108, 164]), (0.0, 0.25, 1.9, [38, 128, 180]), (0.15, 0.95, 1.5, [84, 190, 214]), (0.35, 1.5, 0.95, [236, 250, 252])] {
        for (k, (sin, cos)) in &front {
            let n = *k as f32;
            let wild = (n * 0.9).sin() * (n * 0.37 + time * 2.0).cos();
            let d = (far + depth + uneven(sin.atan2(*cos), far)).max(0.0);
            out.push(puff(x + cos * d + wild * 0.2, y + sin * d - lift * swell + wild * 0.18, size * (1.0 + wild * 0.22), c, thin, n * 2.3 + lift));
        }
    }
    for k in 0..many / 4 {
        let a = k as f32 * 2.399;
        let hop = ((time * 2.2 + k as f32 * 0.37).fract() * std::f32::consts::PI).sin();
        out.push(speck(x + a.cos() * (far + 0.8), y + a.sin() * (far + 0.8) - 1.6 * swell - hop * 1.1, 2.0, [240, 252, 255]));
    }
}

fn black_hole(low: &mut Vec<Instance>, out: &mut Vec<Instance>, q: &Disaster, at: f32, time: f32) {
    let (x, y, r) = (q.x, q.y, q.radius);
    let grown = (at / 0.7).min(1.0);
    // it closes in the last moment, before it lets go
    let mouth = (0.8 + r * 0.34 * grown) * ((1.0 - at) * 14.0).min(1.0);
    low.push(flat(GLOW, x, y, r * 3.6, r * 3.0, [120, 70, 255, 130]));
    let many = 260;
    let mut bits = vec![];
    for k in 0..many {
        // matter that falls in a spiral, faster as it gets closer
        let t = (time * 0.42 + k as f32 * 0.7548).fract();
        let far = mouth * 0.9 + (r * 1.25 - mouth * 0.5) * (1.0 - t).powf(1.4) * (0.35 + 0.65 * grown);
        let a = k as f32 * 2.399 + time * (1.2 + 6.0 * t);
        let c = match t {
            t if t > 0.8 => [255, 250, 224],
            t if t > 0.55 => [255, 190, 110],
            t if t > 0.3 => [220, 104, 170],
            _ => [116, 84, 190],
        };
        bits.push((a.sin(), puff(x + a.cos() * far, y + a.sin() * far * 0.42, 0.3 + mouth * (0.10 + 0.34 * t), c, 0.58 * (t * 5.0).min(1.0), k as f32)));
    }
    bits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let front = bits.iter().position(|b| b.0 > 0.0).unwrap_or(bits.len());
    out.extend(bits[..front].iter().map(|b| b.1));
    for (size, c) in [(2.36, [255, 224, 170]), (2.16, [140, 70, 180]), (2.0, [10, 4, 20]), (1.7, [4, 1, 10]), (1.2, [4, 1, 10])] {
        out.push(puff(x, y - mouth * 0.35, mouth * size, c, 1.0, 0.5));
    }
    out.extend(bits[front..].iter().map(|b| b.1));
    for k in 0..12 {
        let t = (time * 0.7 + k as f32 * 0.618).fract();
        let a = k as f32 * 2.399 + t * 2.0;
        let far = r * 1.5 * (1.0 - t) + mouth * t;
        out.push(speck(x + a.cos() * far, y + a.sin() * far * 0.7, 3.0, [[104, 74, 48], [92, 150, 52], [150, 140, 150]][k % 3]));
    }
}

/// The beam comes down from outside of the screen.
fn ray(low: &mut Vec<Instance>, out: &mut Vec<Instance>, q: &Disaster, time: f32, s: f32) {
    let (x, y) = (q.x, q.y);
    let wide = (q.radius * 0.4).max(1.2);
    let top = y - 1700.0 / s.max(4.0);
    if q.age < 14.0 {
        // it takes aim first
        let on = (q.age * 0.6).fract() < 0.6;
        low.push(ring(x, y, wide * (3.0 - q.age / 7.0), [255, 70, 60, 255], 10.0));
        if on {
            bolt(out, [x, top], [x, y], 0.03);
        }
        return;
    }
    let left = ((q.life - q.age) / 10.0).clamp(0.0, 1.0);
    let beat = 1.0 + 0.10 * (time * 31.0).sin();
    low.push(flat(GLOW, x, y, wide * 9.0, wide * 7.0, [90, 190, 255, 255]));
    for (k, c) in [(1.0, [30, 96, 255]), (0.74, [70, 170, 255]), (0.44, [255, 255, 255])] {
        bolt(out, [x, top], [x, y], wide * 0.7 * k * left * beat);
        if let Some(q) = out.last_mut() {
            q.colour = [c[0], c[1], c[2], 255];
            q.param[1] = 1.0;
        }
    }
    for k in 0..26 {
        let t = (time * 2.1 + k as f32 * 0.618).fract();
        let a = k as f32 * 2.399 + (time * 2.1 + k as f32 * 0.618).floor();
        let far = wide * (0.6 + t * 2.2);
        out.push(puff(x + a.cos() * far, y + a.sin() * far * 0.5 - t * 1.6, 0.7 + t * 1.1, if t < 0.3 { [255, 240, 200] } else if t < 0.6 { [255, 160, 70] } else { [120, 104, 112] }, 0.5 * (1.0 - t), k as f32 * 1.9));
        out.push(speck(x + a.cos() * far * 1.3, y + a.sin() * far * 0.6 - (t * std::f32::consts::PI).sin() * 2.6, 3.0 - t * 2.0, [190, 236, 255]));
    }
}

/// A cloud of its own colour over the place and what falls from it.
fn weather(out: &mut Vec<Instance>, q: &Disaster, near: f32, open: f32, tone: [u8; 3], fall: Option<([u8; 3], u32)>) {
    let (x, y, r) = (q.x, q.y, q.radius);
    if let Some((c, kind)) = fall {
        for k in 0..2 {
            out.push(flat(kind, x + k as f32 * 0.37, y + k as f32 * 0.6, r * 2.2, r * 2.0, [c[0], c[1], c[2], (near * 200.0) as u8]));
        }
    }
    // the cloud hangs over the far half, and what falls is seen under it
    for k in 0..4 {
        let a = k as f32 * 2.399 + q.seed;
        let far = if k == 0 { 0.0 } else { r * 0.6 };
        let mut c = flat(CLOUD, x + a.cos() * far, y + a.sin() * far * 0.25 - r * 0.8, r * 1.5, r * 0.85, [tone[0], tone[1], tone[2], (near * open.max(0.55) * 250.0) as u8]);
        c.param = [q.seed * 0.013 + k as f32 * 0.21, q.seed * 0.007 + k as f32 * 0.13];
        out.push(c);
    }
}
