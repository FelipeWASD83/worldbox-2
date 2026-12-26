//! Buildings, seen a little from above: the front wall and the slope of the roof that faces the camera.
//! The material sets the look and the people who built it add their colour and shape.

use super::pen::{C, Fill, Pen, Rng, hex};
use sim::data::building as b;

pub const VARIANTS: usize = 2;

/// Width and height of the picture in tiles.
pub const SIZE: [(f32, f32); 22] = [
    (1.5, 1.4), (2.7, 2.9), (3.2, 3.0), (2.1, 2.1), (1.3, 1.5), (1.4, 3.3), (5.0, 5.4), (3.6, 2.8), (2.7, 2.6), (2.8, 3.1), (3.5, 2.6),
    (3.6, 4.2), (3.1, 4.6), (2.8, 3.2), (3.0, 3.3), (3.0, 3.3), (3.0, 3.0), (1.3, 1.7), (3.4, 4.6), (5.0, 3.4), (5.0, 3.6), (1.4, 1.1),
];

/// Looks of a wall and its roof.
#[derive(Clone, Copy)]
struct Style {
    wall: C,
    trim: C,
    roof: C,
    material: usize,
    people: usize,
    /// How steep the roof is.
    pitch: f32,
}

const PEOPLE: [C; 4] = [hex(0x3f78cf), hex(0x35a561), hex(0xd99a2f), hex(0xc4483a)];

/// The colour of a people; the crossings between peoples take the mix of the two.
fn people_colour(species: usize) -> C {
    match species {
        0..=3 => PEOPLE[species],
        20 => PEOPLE[0].mix(PEOPLE[1], 0.5),
        21 => PEOPLE[0].mix(PEOPLE[2], 0.5),
        22 => PEOPLE[0].mix(PEOPLE[3], 0.5),
        23 => PEOPLE[1].mix(PEOPLE[2], 0.5),
        24 => PEOPLE[1].mix(PEOPLE[3], 0.5),
        25 => PEOPLE[2].mix(PEOPLE[3], 0.5),
        _ => PEOPLE[0],
    }
}

fn style(material: usize, species: usize) -> Style {
    let m = material.min(3);
    let own = people_colour(species);
    let (wall, trim, roof, tint) = [
        (hex(0xc9a368), hex(0x7a5732), hex(0xd8b25a), 0.12),
        (hex(0xb47d4c), hex(0x6b442a), hex(0x9a5a3a), 0.4),
        (hex(0xb9b3a8), hex(0x7d776f), hex(0xb0573d), 0.5),
        (hex(0xf1ead9), hex(0xb9ab8f), hex(0x5b6f96), 0.62),
    ][m];
    let pitch = match species { 1 => 1.25, 2 => 0.82, 3 => 1.08, _ => 1.0 };
    Style { wall, trim, roof: roof.mix(own, tint), material: m, people: species, pitch }
}

pub fn building(kind: usize, material: usize, species: usize, variant: usize) -> Pen {
    building_at(kind, material, species, variant, super::pen::TILE_PX)
}

/// The same drawing with another number of pixels per tile, for the buttons of the interface.
pub fn building_at(kind: usize, material: usize, species: usize, variant: usize, px: f32) -> Pen {
    let (w, h) = SIZE[kind];
    let mut p = Pen::with_scale(w, h, px, super::pen::PAD);
    let mut rng = Rng::new((kind * 131 + material * 17 + species * 5 + variant) as u32 + 11);
    let s = style(material, species);
    let own = people_colour(species);
    let odd = variant == 1;
    match kind {
        b::CAMPFIRE => {
            for k in 0..9 {
                let a = k as f32 / 9.0 * std::f32::consts::TAU;
                p.ellipse(a.cos() * 0.5, 0.3 + a.sin() * 0.2, 0.13, 0.1, Fill::Ball(hex(0xb9b2aa), hex(0x5f5a5a)));
            }
            p.line(&[(-0.32, 0.22), (0.26, 0.46)], 0.13, hex(0x6b432a));
            p.line(&[(0.32, 0.22), (-0.26, 0.46)], 0.13, hex(0x86563a));
            flame(&mut p, 0.0, 0.32, 0.8 + 0.12 * variant as f32);
        }
        b::HOUSE => {
            house(&mut p, &mut rng, s, 1.08, 1.0, 1.35);
            let side = if odd { 1.0 } else { -1.0 };
            door(&mut p, 0.45 * side, 0.36, 0.66, s);
            window(&mut p, -0.42 * side, 0.42, 0.34, 0.34, s);
            chimney(&mut p, 0.6 * side, 1.65, 0.8, s);
        }
        b::GRANARY => {
            house(&mut p, &mut rng, Style { wall: s.wall.mix(hex(0xc65a3c), 0.35), ..s }, 1.36, 1.15, 1.25);
            let (c, l) = (s.trim, hex(0xf3e6c8));
            p.rect(-0.5, 0.0, 0.5, 0.86, Fill::Down(c.light(0.05), c.dark(0.25)));
            for q in [[(-0.5, 0.0), (0.0, 0.86)], [(0.0, 0.86), (0.5, 0.0)], [(-0.5, 0.86), (0.0, 0.0)], [(0.0, 0.0), (0.5, 0.86)]] {
                p.line(&q, 0.05, l);
            }
            p.line(&[(-0.5, 0.0), (-0.5, 0.86), (0.5, 0.86), (0.5, 0.0)], 0.06, l);
            p.ellipse(1.05, 0.2, 0.26, 0.22, Fill::Ball(hex(0xf5d36b), hex(0xa9782c)));
        }
        b::FARM => {
            p.round(-1.0, 0.03, 1.0, 2.03, 0.12, Fill::Lit(hex(0x9b6b41), hex(0x744a2e)));
            let crop = if odd { hex(0xe9bf47) } else { hex(0x8dbb4a) };
            for row in 0..5 {
                let y = 1.72 - row as f32 * 0.39;
                p.rect(-0.94, y - 0.11, 0.94, y - 0.03, hex(0x5b3823));
                for k in 0..13 {
                    let x = -0.86 + k as f32 * 0.143 + rng.range(-0.02, 0.02);
                    let c = crop.light(rng.range(0.0, 0.3));
                    p.blob(&[(x - 0.05, y - 0.05), (x - 0.07, y + 0.13), (x, y + 0.24), (x + 0.07, y + 0.13), (x + 0.05, y - 0.05)], Fill::Down(c, c.dark(0.34)));
                }
            }
        }
        b::WALL => {
            let c = s.wall.mix(hex(0xa9a49c), 0.35);
            p.rect(-0.55, 0.0, 0.55, 0.92, Fill::Down(c, c.dark(0.3)));
            bricks(&mut p, &mut rng, -0.55, 0.0, 0.55, 0.9, c);
            p.rect(-0.58, 0.86, 0.58, 1.06, Fill::Down(c.light(0.35), c.light(0.1)));
            for x in [-0.56, -0.13, 0.3] {
                p.rect(x, 1.04, x + 0.26, 1.32, Fill::Down(c.light(0.3), c.dark(0.08)));
            }
        }
        b::TOWER => {
            tower(&mut p, &mut rng, 0.0, 0.0, 0.42, 2.25, s);
            slit(&mut p, 0.0, 1.3);
            slit(&mut p, 0.0, 0.7);
            cone(&mut p, 0.0, 2.28, 0.6, 0.86, s.roof);
        }
        b::CASTLE => {
            let c = s.wall.mix(hex(0xb6b2ba), 0.4);
            let k = Style { wall: c, ..s };
            // the keep behind, the two towers and the curtain wall in front
            keep(&mut p, &mut rng, -0.85, 0.9, 0.85, 3.2, c);
            for (x, y) in [(-0.45, 2.55), (0.45, 2.55), (0.0, 2.0)] {
                lancet(&mut p, x, y, 0.15, 0.36);
            }
            cone(&mut p, -0.62, 3.35, 0.36, 0.85, s.roof);
            cone(&mut p, 0.62, 3.35, 0.36, 0.85, s.roof);
            tower(&mut p, &mut rng, 0.0, 2.6, 0.36, 1.2, k);
            cone(&mut p, 0.0, 3.82, 0.5, 0.95, s.roof);
            keep(&mut p, &mut rng, -1.95, 0.0, 1.95, 1.35, c.light(0.06));
            for x in [-1.98, 1.98] {
                tower(&mut p, &mut rng, x, 0.0, 0.46, 2.35, k);
                slit(&mut p, x, 1.4);
                cone(&mut p, x, 2.4, 0.62, 1.05, s.roof);
            }
            p.round(-0.5, -0.02, 0.5, 1.05, 0.45, c.dark(0.35));
            p.round(-0.4, -0.02, 0.4, 0.94, 0.38, Fill::Down(hex(0x3b2a26), hex(0x70492f)));
            for x in [-0.2, 0.0, 0.2] {
                p.line(&[(x, 0.0), (x, 0.88)], 0.035, hex(0x2a1d1b));
            }
            for x in [-1.12, 1.12] {
                banner(&mut p, x, 1.12, 0.36, 0.72, own);
            }
            flag(&mut p, 0.0, 4.72, own);
        }
        b::SAWMILL => {
            house(&mut p, &mut rng, Style { wall: hex(0xa8743f).mix(s.wall, 0.3), ..s }, 1.3, 0.95, 1.15);
            for (x, y) in [(-1.35, 0.12), (-1.08, 0.12), (-1.21, 0.33)] {
                p.ellipse(x, y, 0.14, 0.13, Fill::Ball(hex(0xe8c38c), hex(0xb07d4a)));
                p.ellipse(x, y, 0.06, 0.055, hex(0xa06c3e));
            }
            let (cx, cy, r) = (0.62, 0.45, 0.42);
            let teeth: Vec<_> = (0..28)
                .map(|i| {
                    let a = i as f32 / 28.0 * std::f32::consts::TAU;
                    let q = if i % 2 == 0 { r } else { r * 0.82 };
                    (cx + a.cos() * q, cy + a.sin() * q)
                })
                .collect();
            p.poly(&teeth, Fill::Lit(hex(0xf4f6f8), hex(0x8c97a3)));
            p.ellipse(cx, cy, 0.09, 0.09, hex(0x5b6570));
            p.rect(0.05, 0.0, 1.2, 0.36, Fill::Down(hex(0xc08a52), hex(0x7d5430)));
        }
        b::MINE => {
            let c = hex(0x948d8a);
            p.blob(&[(-1.28, 0.0), (-1.2, 1.0), (-0.72, 1.75), (-0.1, 2.3), (0.55, 2.0), (1.05, 1.25), (1.3, 0.0), (0.0, 0.0)], Fill::Lit(c.light(0.25), c.dark(0.45)));
            p.over(|p| {
                for _ in 0..16 {
                    let (x, y) = (rng.range(-1.1, 1.1), rng.range(0.1, 1.9));
                    let q = rng.range(0.1, 0.24);
                    p.poly(&[(x - q, y), (x, y + q), (x + q * 1.3, y + q * 0.3), (x + q * 0.3, y - q * 0.4)], if x < 0.1 { c.light(0.4).a(0.7) } else { c.dark(0.4).a(0.6) });
                }
            });
            p.round(-0.52, -0.02, 0.52, 1.1, 0.3, hex(0x1d1620));
            let wood = hex(0xb27d49);
            p.rect(-0.62, 0.0, -0.44, 1.05, Fill::Side(wood.light(0.2), wood.dark(0.3)));
            p.rect(0.44, 0.0, 0.62, 1.05, Fill::Side(wood.light(0.1), wood.dark(0.4)));
            p.rect(-0.74, 1.0, 0.74, 1.2, Fill::Down(wood.light(0.25), wood.dark(0.2)));
            p.line(&[(-0.2, 0.0), (-0.12, 0.42)], 0.04, hex(0x9aa1aa));
            p.line(&[(0.2, 0.0), (0.12, 0.42)], 0.04, hex(0x9aa1aa));
            p.poly(&[(-0.26, 0.1), (0.26, 0.1), (0.32, 0.4), (-0.32, 0.4)], Fill::Down(hex(0x7a828c), hex(0x4b515a)));
            p.ellipse(0.0, 0.42, 0.27, 0.12, hex(0xffc94d));
        }
        b::FORGE => {
            chimney_big(&mut p, 0.78, 1.1, 2.9, hex(0x7b6f6c));
            house(&mut p, &mut rng, Style { wall: s.wall.mix(hex(0x6d5a56), 0.55), roof: s.roof.dark(0.25), ..s }, 1.18, 1.05, 1.2);
            p.round(-0.62, 0.0, 0.14, 0.76, 0.3, hex(0x33211f));
            p.round(-0.52, 0.04, 0.04, 0.64, 0.24, Fill::Down(hex(0xffe07a), hex(0xf0581f)));
            p.poly(&[(0.42, 0.0), (0.98, 0.0), (0.86, 0.18), (0.8, 0.3), (1.04, 0.42), (0.36, 0.42), (0.54, 0.26)], Fill::Down(hex(0xaab2bd), hex(0x4d5561)));
        }
        b::MARKET => {
            let wood = hex(0x9a6a3e);
            for x in [-1.4, 1.4] {
                p.rect(x - 0.06, 0.0, x + 0.06, 1.6, wood.dark(0.15));
            }
            p.rect(-1.45, 0.0, 1.45, 0.62, Fill::Down(wood.light(0.15), wood.dark(0.3)));
            let goods = [hex(0xe4483b), hex(0xf5b83a), hex(0x7fb544), hex(0xef8432), hex(0xd4a0e8)];
            for (i, c) in goods.iter().enumerate() {
                let x = -1.12 + i as f32 * 0.56;
                p.rect(x - 0.24, 0.52, x + 0.24, 0.72, wood.light(0.35));
                for k in 0..5 {
                    p.ellipse(x - 0.16 + k as f32 * 0.08, 0.76 + (k % 2) as f32 * 0.06, 0.08, 0.075, Fill::Ball(c.light(0.3), c.dark(0.2)));
                }
            }
            let stripes = 8;
            for i in 0..stripes {
                let (x0, x1) = (-1.3 + i as f32 * 2.6 / stripes as f32, -1.3 + (i + 1) as f32 * 2.6 / stripes as f32);
                let out = |x: f32| x * 1.27;
                let c = if i % 2 == 0 { own } else { hex(0xfff6e4) };
                p.poly(&[(x0, 2.3), (x1, 2.3), (out(x1), 1.5), (out(x0), 1.5)], Fill::Down(c.light(0.16), c.dark(0.14)));
                p.ellipse((out(x0) + out(x1)) / 2.0, 1.5, (out(x1) - out(x0)) / 2.0, 0.13, c.dark(0.14));
            }
            p.over(|p| p.rect(-1.5, 0.62, 1.5, 1.38, hex(0x2a1a2a).a(0.0)));
        }
        b::TEMPLE => {
            let c = s.wall.mix(hex(0xf4ecd8), 0.6);
            for (k, (half, y)) in [(1.72, 0.0), (1.6, 0.18), (1.48, 0.36)].into_iter().enumerate() {
                p.rect(-half, y, half, y + 0.2, Fill::Down(c.light(0.3 - k as f32 * 0.05), c.dark(0.14)));
            }
            p.rect(-1.36, 0.55, 1.36, 2.4, Fill::Down(hex(0x4c3c55), hex(0x7a5f66)));
            p.round(-0.32, 0.55, 0.32, 1.7, 0.32, Fill::Down(hex(0xffd873), hex(0xe88b3a)));
            for x in [-1.24, -0.66, 0.66, 1.24] {
                p.rect(x - 0.16, 0.6, x + 0.16, 2.4, Fill::Side(c.light(0.45), c.dark(0.26)));
                for q in [-0.06, 0.05] {
                    p.line(&[(x + q, 0.66), (x + q, 2.32)], 0.022, c.dark(0.35).a(0.6));
                }
                p.rect(x - 0.22, 2.3, x + 0.22, 2.46, c.light(0.3));
                p.rect(x - 0.22, 0.55, x + 0.22, 0.7, c.light(0.15));
            }
            p.rect(-1.58, 2.42, 1.58, 2.7, Fill::Down(c.light(0.35), c.dark(0.05)));
            p.poly(&[(-1.72, 2.68), (1.72, 2.68), (0.0, 3.62)], Fill::Lit(s.roof.light(0.25), s.roof.dark(0.25)));
            p.poly(&[(-1.12, 2.8), (1.12, 2.8), (0.0, 3.38)], Fill::Down(c.light(0.25), c.dark(0.1)));
            sun(&mut p, 0.0, 2.99, 0.17);
            p.ellipse(0.0, 3.82, 0.15, 0.15, Fill::Ball(hex(0xfff0a8), hex(0xd9932b)));
        }
        b::TOWN_HALL => {
            house(&mut p, &mut rng, s, 1.3, 1.25, 1.05);
            tower(&mut p, &mut rng, 0.0, 0.0, 0.42, 2.95, s);
            cone(&mut p, 0.0, 2.95, 0.62, 0.95, s.roof);
            p.ellipse(0.0, 2.42, 0.3, 0.3, hex(0x5b4330));
            p.ellipse(0.0, 2.42, 0.25, 0.25, hex(0xfffaf0));
            p.line(&[(0.0, 2.42), (0.0, 2.6)], 0.04, hex(0x33222e));
            p.line(&[(0.0, 2.42), (0.12, 2.36)], 0.04, hex(0x33222e));
            door(&mut p, 0.0, 0.42, 0.78, s);
            for x in [-0.88, 0.88] {
                window(&mut p, x, 0.45, 0.32, 0.46, s);
            }
            flag(&mut p, 0.0, 3.86, own);
        }
        b::BANK => {
            let c = s.wall.mix(hex(0xe9dcb4), 0.5);
            p.rect(-1.24, 0.0, 1.24, 0.22, Fill::Down(c.light(0.3), c.dark(0.2)));
            p.rect(-1.12, 0.2, 1.12, 1.86, Fill::Down(c, c.dark(0.22)));
            p.round(-0.36, 0.2, 0.36, 1.25, 0.34, Fill::Ball(hex(0x9aa3ae), hex(0x4a525e)));
            p.ellipse(0.0, 0.72, 0.17, 0.17, hex(0xffd257));
            p.ellipse(0.0, 0.72, 0.09, 0.09, hex(0xa87318));
            for x in [-0.92, -0.56, 0.56, 0.92] {
                p.rect(x - 0.11, 0.22, x + 0.11, 1.84, Fill::Side(c.light(0.5), c.dark(0.2)));
            }
            p.rect(-1.28, 1.82, 1.28, 2.06, Fill::Down(c.light(0.4), c.dark(0.04)));
            p.poly(&[(-1.36, 2.04), (1.36, 2.04), (0.0, 2.82)], Fill::Lit(s.roof.light(0.2), s.roof.dark(0.3)));
            p.ellipse(0.0, 2.32, 0.2, 0.2, Fill::Ball(hex(0xfff2a8), hex(0xd8962a)));
        }
        b::LIBRARY => {
            house(&mut p, &mut rng, Style { wall: s.wall.mix(hex(0xb79bc4), 0.35), ..s }, 1.3, 1.45, 1.15);
            for x in [-0.86, 0.86] {
                lancet(&mut p, x, 0.45, 0.3, 0.74);
            }
            door(&mut p, 0.0, 0.42, 0.84, s);
            p.poly(&[(-0.34, 1.12), (0.0, 1.02), (0.0, 1.32), (-0.34, 1.42)], hex(0xfffaf0));
            p.poly(&[(0.34, 1.12), (0.0, 1.02), (0.0, 1.32), (0.34, 1.42)], hex(0xe5dccb));
        }
        b::TAVERN => {
            house(&mut p, &mut rng, Style { wall: s.wall.mix(hex(0xd98e4a), 0.35), ..s }, 1.22, 1.3, 1.3);
            door(&mut p, -0.1, 0.42, 0.78, s);
            window(&mut p, -0.8, 0.48, 0.38, 0.38, s);
            window(&mut p, 0.62, 0.48, 0.38, 0.38, s);
            chimney(&mut p, -0.7, 1.9, 0.9, s);
            p.line(&[(1.0, 1.3), (1.36, 1.3)], 0.06, hex(0x4a3226));
            p.round(1.02, 0.78, 1.38, 1.2, 0.08, Fill::Down(hex(0xffd668), hex(0xd98e2e)));
            p.ellipse(1.2, 1.2, 0.18, 0.08, hex(0xfffaf0));
            p.ellipse(-1.2, 0.2, 0.2, 0.22, Fill::Side(hex(0xc08a52), hex(0x6b432a)));
            p.line(&[(-1.4, 0.2), (-1.0, 0.2)], 0.04, hex(0x4a3a34));
        }
        b::BARRACKS => {
            let c = s.wall.mix(hex(0x9b8f86), 0.4);
            keep(&mut p, &mut rng, -1.32, 0.0, 1.32, 1.75, c);
            door(&mut p, 0.0, 0.52, 0.92, Style { trim: hex(0x5a4038), ..s });
            for x in [-0.86, 0.86] {
                p.ellipse(x, 0.9, 0.27, 0.3, Fill::Ball(own.light(0.25), own.dark(0.25)));
                p.ellipse(x, 0.9, 0.09, 0.1, hex(0xe8edf2));
                p.line(&[(x - 0.3, 0.45), (x + 0.3, 1.35)], 0.05, hex(0xd4dbe3));
            }
            flag(&mut p, -1.1, 2.0, own);
            flag(&mut p, 1.1, 2.0, own);
        }
        b::WELL => {
            let c = hex(0xa9a4a0);
            p.ellipse(0.0, 0.22, 0.52, 0.2, c.dark(0.35));
            p.rect(-0.52, 0.22, 0.52, 0.5, Fill::Side(c.light(0.2), c.dark(0.35)));
            bricks(&mut p, &mut rng, -0.52, 0.12, 0.52, 0.5, c);
            p.ellipse(0.0, 0.5, 0.52, 0.19, c.light(0.35));
            p.ellipse(0.0, 0.49, 0.4, 0.13, Fill::Down(hex(0x1b2d4d), hex(0x3f7fc0)));
            for x in [-0.46, 0.46] {
                p.rect(x - 0.05, 0.46, x + 0.05, 1.22, hex(0x7a5236));
            }
            p.line(&[(0.0, 1.1), (0.0, 0.72)], 0.025, hex(0xe8d6ac));
            p.round(-0.1, 0.56, 0.1, 0.76, 0.03, hex(0x9a6a3e));
            roof(&mut p, &mut rng, 0.62, 1.12, 0.46, s);
        }
        b::WINDMILL => {
            let c = s.wall.light(0.15);
            p.poly(&[(-0.86, 0.0), (0.86, 0.0), (0.56, 2.55), (-0.56, 2.55)], Fill::Side(c.light(0.25), c.dark(0.32)));
            p.over(|p| bricks(p, &mut rng, -0.8, 0.1, 0.8, 2.4, c));
            door(&mut p, 0.0, 0.4, 0.74, s);
            window(&mut p, 0.0, 1.25, 0.28, 0.3, s);
            p.blob(&[(-0.72, 2.5), (-0.6, 3.1), (0.0, 3.5), (0.6, 3.1), (0.72, 2.5), (0.0, 2.4)], Fill::Lit(s.roof.light(0.2), s.roof.dark(0.28)));
        }
        b::PORT => {
            let wood = hex(0xb07f4c);
            for x in [0.1, 0.8, 1.5, 2.2] {
                p.rect(x - 0.07, -0.02, x + 0.07, 0.62, wood.dark(0.45));
            }
            p.rect(-0.4, 0.42, 2.4, 0.66, Fill::Down(wood.light(0.25), wood.dark(0.2)));
            for k in 0..13 {
                p.line(&[(-0.3 + k as f32 * 0.21, 0.45), (-0.3 + k as f32 * 0.21, 0.64)], 0.022, wood.dark(0.5));
            }
            shift(&mut p, -1.25, |p| {
                house(p, &mut rng, s, 1.1, 1.05, 1.2);
                door(p, 0.3, 0.6, 0.72, s);
                window(p, -0.5, 0.46, 0.34, 0.34, s);
            });
            p.line(&[(1.2, 0.6), (1.2, 2.5)], 0.11, wood.dark(0.2));
            p.line(&[(1.2, 2.4), (2.15, 2.1)], 0.09, wood);
            p.line(&[(1.2, 1.8), (1.75, 2.2)], 0.06, wood.dark(0.2));
            p.line(&[(2.1, 2.1), (2.1, 1.2)], 0.025, hex(0xe8d6ac));
            p.rect(1.92, 0.9, 2.28, 1.22, Fill::Lit(hex(0xd9a768), hex(0x94653a)));
            for (x, y) in [(0.25, 0.64), (0.6, 0.64), (0.42, 0.94)] {
                p.rect(x - 0.16, y, x + 0.16, y + 0.3, Fill::Lit(hex(0xd9a768), hex(0x8d5f36)));
            }
        }
        b::VOLCANO => {
            let c = hex(0x6e5450);
            p.blob(&[(-2.45, 0.0), (-1.7, 0.7), (-0.95, 2.1), (-0.62, 3.0), (0.62, 3.0), (0.95, 2.1), (1.7, 0.7), (2.45, 0.0), (0.0, 0.0)], Fill::Side(c.light(0.22), c.dark(0.55)));
            p.over(|p| {
                for _ in 0..34 {
                    let x = rng.range(-2.0, 2.0);
                    let y = rng.range(0.0, 2.6);
                    let lean = x * 0.35;
                    p.line(&[(x, y), (x + lean * 0.5, y - rng.range(0.3, 0.7))], rng.range(0.05, 0.12), if x < 0.0 { c.light(0.3).a(0.45) } else { c.dark(0.6).a(0.5) });
                }
            });
            p.ellipse(0.0, 2.86, 0.62, 0.2, hex(0x3a1c1a));
            p.ellipse(0.0, 2.82, 0.52, 0.15, Fill::Ball(hex(0xfff2a0), hex(0xff6a1f)));
            for line in [vec![(0.1, 2.75), (0.2, 2.0), (0.0, 1.3), (0.25, 0.7)], vec![(-0.32, 2.75), (-0.55, 2.1), (-0.75, 1.5)], vec![(0.42, 2.75), (0.72, 2.0), (0.9, 1.6)]] {
                p.curve(&line, 0.15, hex(0xe2431b));
                p.curve(&line, 0.07, hex(0xffc04a));
            }
        }
        b::RUIN => {
            let c = hex(0x9c948a);
            for (x, w, h) in [(-0.46, 0.17, 0.95), (0.46, 0.15, 0.6), (0.05, 0.2, 0.3)] {
                p.poly(&[(x - w, 0.0), (x + w, 0.0), (x + w * 0.9, h * 0.8), (x + w * 0.2, h), (x - w * 0.3, h * 0.82), (x - w, h * 0.95)], Fill::Side(c.light(0.25), c.dark(0.4)));
            }
            p.ellipse(-0.1, 0.06, 0.2, 0.09, c.dark(0.15));
            p.ellipse(0.24, 0.05, 0.13, 0.08, c.light(0.1));
            p.blob(&[(-0.62, 0.0), (-0.6, 0.3), (-0.45, 0.4), (-0.36, 0.0)], hex(0x6d9a4c).a(0.85));
        }
        _ => {}
    }
    if kind != b::FARM {
        p.outline();
    }
    p
}

/// The four sails of the windmill, alone: the drawing turns them. Two units wide, centred.
pub fn sails() -> Pen {
    let mut p = Pen::new(3.4, 3.4);
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
        let (u, v) = ((a.cos(), a.sin()), (-a.sin(), a.cos()));
        let q = |d: f32, s: f32| (u.0 * d + v.0 * s, 1.7 + u.1 * d + v.1 * s);
        p.poly(&[q(0.36, 0.02), q(1.6, 0.02), q(1.6, 0.42), q(0.36, 0.36)], Fill::Flat(hex(0xfff8e8)));
        for d in [0.6, 0.85, 1.1, 1.35] {
            p.line(&[q(d, 0.02), q(d, 0.39)], 0.03, hex(0xb08a5c));
        }
        p.line(&[q(0.36, 0.2), q(1.6, 0.22)], 0.025, hex(0xb08a5c));
        p.line(&[q(0.0, 0.0), q(1.64, 0.0)], 0.085, hex(0x7a5236));
    }
    p.ellipse(0.0, 1.7, 0.14, 0.14, Fill::Ball(hex(0xc08a52), hex(0x5a3a26)));
    p.outline();
    p
}

fn shift(p: &mut Pen, dx: f32, draw: impl FnOnce(&mut Pen)) {
    p.slide(dx);
    draw(p);
    p.slide(-dx);
}

/// Front wall and roof slope. `half` is half of the width, `wall` its height and `slope` the height of the roof.
fn house(p: &mut Pen, rng: &mut Rng, s: Style, half: f32, wall: f32, slope: f32) {
    let c = s.wall;
    p.rect(-half, 0.0, half, wall, Fill::Down(c.light(0.1), c.dark(0.16)));
    p.over(|p| match s.material {
        0 => {
            for k in 0..(half * 16.0) as i32 {
                let x = -half + k as f32 / 8.0 + rng.range(0.0, 0.05);
                p.line(&[(x, 0.0), (x + rng.range(-0.02, 0.02), wall)], 0.03, if k % 2 == 0 { c.dark(0.22) } else { c.light(0.25) }.a(0.7));
            }
        }
        1 => {
            let n = (wall / 0.19).ceil() as i32;
            for k in 0..n {
                let y = k as f32 * 0.19;
                p.rect(-half, y, half, y + 0.19, Fill::Down(c.light(0.22), c.dark(0.12 + 0.1 * rng.f())));
                p.line(&[(-half, y), (half, y)], 0.02, c.dark(0.5));
            }
        }
        2 => bricks(p, rng, -half, 0.0, half, wall, c),
        _ => {
            for y in [0.06, 0.12] {
                p.line(&[(-half, y), (half, y)], 0.12, s.trim.a(0.5));
            }
        }
    });
    if s.material != 0 {
        for x in [-half + 0.06, half - 0.06] {
            p.rect(x - 0.06, 0.0, x + 0.06, wall, if x < 0.0 { s.trim.light(0.2) } else { s.trim.dark(0.15) });
        }
    }
    // the eaves throw a shadow on the wall
    p.over(|p| p.rect(-half, wall - 0.26, half, wall, Fill::Down(hex(0x1c1026).a(0.5), hex(0x1c1026).a(0.0))));
    roof(p, rng, half + 0.2, wall - 0.06, slope * s.pitch, s);
}

/// The slope of a roof with its rows of thatch, boards or tiles.
fn roof(p: &mut Pen, rng: &mut Rng, half: f32, y: f32, h: f32, s: Style) {
    let c = s.roof;
    let top = half * if s.people == 2 { 0.86 } else { 0.7 };
    let rows = if s.material == 0 { 4 } else { ((h / 0.2) as i32).max(3) };
    if s.people == 1 {
        // elves: the ends of the roof curl up
        p.blob(&[(-half - 0.1, y + 0.16), (-half + 0.25, y), (0.0, y - 0.03), (half - 0.25, y), (half + 0.1, y + 0.16), (top, y + h), (-top, y + h)], c.dark(0.2));
    }
    p.poly(&[(-half, y), (half, y), (top, y + h), (-top, y + h)], Fill::Lit(c.light(0.24), c.dark(0.24)));
    p.over(|p| {
        for r in 0..rows {
            let (f0, f1) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32);
            let (y0, y1) = (y + h * f0, y + h * f1);
            let wide = half + (top - half) * f0;
            let n = if s.material == 0 { (wide * 22.0) as i32 } else { (wide * 9.0) as i32 };
            for k in 0..n {
                let x0 = -wide + 2.0 * wide * k as f32 / n as f32 + if r % 2 == 0 { 0.0 } else { wide / n as f32 };
                let w = 2.0 * wide / n as f32;
                let q = c.light(0.24 * (1.0 - (x0 + wide) / (2.0 * wide))).dark(0.22 * rng.f());
                if s.material == 0 {
                    p.line(&[(x0, y0 - 0.02), (x0 + rng.range(-0.02, 0.02), y1)], 0.04, q);
                } else {
                    p.round(x0 + 0.008, y0 - 0.035, x0 + w - 0.008, y1 + 0.02, 0.05, Fill::Down(q.light(0.1), q.dark(0.14)));
                }
            }
            p.line(&[(-wide, y0 - 0.02), (wide, y0 - 0.02)], 0.03, c.dark(0.62).a(0.42));
        }
    });
    p.line(&[(-top, y + h), (top, y + h)], 0.12, c.light(0.3));
    p.line(&[(-half, y), (half, y)], 0.07, c.dark(0.42));
    if s.people == 3 {
        // orcs: tusks on the ridge
        for d in [-1.0, 1.0] {
            p.blob(&[(top * d, y + h - 0.05), (top * d + 0.2 * d, y + h + 0.05), (top * d + 0.2 * d, y + h + 0.36), (top * d + 0.02 * d, y + h + 0.16)], Fill::Down(hex(0xfff8e4), hex(0xc9b48c)));
        }
    }
}

fn bricks(p: &mut Pen, rng: &mut Rng, x0: f32, y0: f32, x1: f32, y1: f32, c: C) {
    let h = 0.17;
    let mut row = 0;
    let mut y = y0;
    while y < y1 - 0.02 {
        let mut x = x0 - if row % 2 == 0 { 0.0 } else { 0.15 };
        while x < x1 {
            let w = rng.range(0.24, 0.36);
            let (a, b) = (x.max(x0) + 0.012, (x + w).min(x1) - 0.012);
            if b > a {
                let q = if rng.f() > 0.5 { c.light(rng.range(0.05, 0.3)) } else { c.dark(rng.range(0.02, 0.16)) };
                p.round(a, y + 0.012, b, (y + h).min(y1) - 0.012, 0.035, q);
            }
            x += w;
        }
        y += h;
        row += 1;
    }
}

fn keep(p: &mut Pen, rng: &mut Rng, x0: f32, y0: f32, x1: f32, y1: f32, c: C) {
    p.rect(x0, y0, x1, y1, Fill::Side(c.light(0.12), c.dark(0.28)));
    p.over(|p| bricks(p, rng, x0, y0, x1, y1 - 0.1, c));
    p.over(|p| p.rect(x0, y0, x1, y1, Fill::Side(c.light(0.5).a(0.12), c.dark(0.9).a(0.34))));
    p.rect(x0 - 0.07, y1 - 0.12, x1 + 0.07, y1 + 0.08, Fill::Down(c.light(0.36), c.dark(0.02)));
    let n = ((x1 - x0) / 0.36).round().max(2.0) as i32;
    for k in 0..n {
        let x = x0 - 0.05 + (x1 - x0 + 0.1) * (k as f32 + 0.22) / n as f32;
        p.rect(x, y1 + 0.06, x + (x1 - x0) / n as f32 * 0.56, y1 + 0.3, Fill::Down(c.light(0.34), c.dark(0.08)));
    }
}

fn tower(p: &mut Pen, rng: &mut Rng, x: f32, y: f32, half: f32, h: f32, s: Style) {
    let c = s.wall.mix(hex(0xb0aba6), 0.3);
    p.rect(x - half, y, x + half, y + h, Fill::Side(c.light(0.2), c.dark(0.3)));
    p.over(|p| bricks(p, rng, x - half, y, x + half, y + h, c));
    p.over(|p| p.rect(x - half, y, x + half, y + h, Fill::Side(c.light(0.6).a(0.22), c.dark(0.9).a(0.42))));
    p.rect(x - half - 0.1, y + h - 0.16, x + half + 0.1, y + h + 0.06, Fill::Side(c.light(0.4), c.dark(0.16)));
}

fn cone(p: &mut Pen, x: f32, y: f32, half: f32, h: f32, c: C) {
    p.ellipse(x, y, half, half * 0.26, c.dark(0.4));
    p.poly(&[(x - half, y), (x + half, y), (x, y + h)], Fill::Side(c.light(0.28), c.dark(0.36)));
    p.over(|p| {
        for k in 1..5 {
            let f = k as f32 / 5.0;
            let w = half * (1.0 - f);
            p.curve(&[(x - w, y + h * f), (x, y + h * f - 0.07), (x + w, y + h * f)], 0.03, c.dark(0.55).a(0.5));
        }
    });
}

fn door(p: &mut Pen, x: f32, w: f32, h: f32, s: Style) {
    let c = s.trim.dark(0.2);
    p.round(x - w / 2.0 - 0.06, -0.02, x + w / 2.0 + 0.06, h + 0.07, w / 2.0, s.trim.light(0.32));
    p.round(x - w / 2.0, -0.02, x + w / 2.0, h, w / 2.0, Fill::Side(c.light(0.24), c.dark(0.3)));
    p.ellipse(x + w * 0.25, h * 0.45, 0.035, 0.035, hex(0xffd668));
}

fn window(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, s: Style) {
    let r = w / 2.0;
    p.rect(x - r - 0.06, y - 0.06, x + r + 0.06, y + h + 0.06, s.trim.dark(0.12));
    p.rect(x - r, y, x + r, y + h, Fill::Lit(hex(0xfff3b8), hex(0xf0a94a)));
    p.line(&[(x, y), (x, y + h)], 0.035, s.trim.dark(0.2));
    p.line(&[(x - r, y + h / 2.0), (x + r, y + h / 2.0)], 0.035, s.trim.dark(0.2));
    p.rect(x - r - 0.09, y - 0.11, x + r + 0.09, y - 0.03, s.trim.light(0.35));
}

fn lancet(p: &mut Pen, x: f32, y: f32, w: f32, h: f32) {
    p.round(x - w / 2.0 - 0.05, y - 0.05, x + w / 2.0 + 0.05, y + h + 0.05, w, hex(0x55485a));
    p.round(x - w / 2.0, y, x + w / 2.0, y + h, w, Fill::Down(hex(0xffeaa0), hex(0xe9973f)));
    p.line(&[(x, y), (x, y + h)], 0.03, hex(0x55485a));
}

fn slit(p: &mut Pen, x: f32, y: f32) {
    p.round(x - 0.06, y, x + 0.06, y + 0.32, 0.06, hex(0x2c2230));
}

fn chimney(p: &mut Pen, x: f32, y: f32, h: f32, s: Style) {
    let c = if s.material == 0 { hex(0x9a8a78) } else { s.wall.mix(hex(0xa07060), 0.5) };
    p.rect(x - 0.13, y, x + 0.13, y + h, Fill::Side(c.light(0.2), c.dark(0.35)));
    p.rect(x - 0.17, y + h - 0.08, x + 0.17, y + h + 0.06, c.light(0.3));
}

fn chimney_big(p: &mut Pen, x: f32, y: f32, top: f32, c: C) {
    p.rect(x - 0.22, y, x + 0.22, top, Fill::Side(c.light(0.22), c.dark(0.4)));
    p.rect(x - 0.28, top - 0.16, x + 0.28, top + 0.04, c.light(0.25));
}

fn banner(p: &mut Pen, x: f32, top: f32, w: f32, h: f32, c: C) {
    p.poly(&[(x - w / 2.0, top), (x + w / 2.0, top), (x + w / 2.0, top - h), (x, top - h * 0.78), (x - w / 2.0, top - h)], Fill::Down(c.light(0.2), c.dark(0.12)));
    p.ellipse(x, top - h * 0.36, 0.08, 0.08, hex(0xffe28a));
}

fn flag(p: &mut Pen, x: f32, y: f32, c: C) {
    p.line(&[(x, y - 0.1), (x, y + 0.6)], 0.07, hex(0x5a4038));
    p.blob(&[(x + 0.02, y + 0.6), (x + 0.24, y + 0.64), (x + 0.48, y + 0.52), (x + 0.46, y + 0.3), (x + 0.24, y + 0.36), (x + 0.02, y + 0.3)], Fill::Side(c.light(0.25), c));
}

fn sun(p: &mut Pen, x: f32, y: f32, r: f32) {
    let pts: Vec<_> = (0..16)
        .map(|i| {
            let a = i as f32 / 16.0 * std::f32::consts::TAU;
            let q = if i % 2 == 0 { r } else { r * 0.6 };
            (x + a.cos() * q, y + a.sin() * q)
        })
        .collect();
    p.poly(&pts, hex(0xf2b13a));
    p.ellipse(x, y, r * 0.5, r * 0.5, hex(0xffe28a));
}

pub fn flame(p: &mut Pen, x: f32, y: f32, h: f32) {
    let w = h * 0.36;
    let shape = |k: f32| [(x - w * k, y + h * 0.22 * k), (x - w * 0.7 * k, y + h * 0.55 * k), (x + w * 0.1 * k, y + h * 1.12 * k), (x + w * 0.75 * k, y + h * 0.5 * k), (x + w * k, y + h * 0.2 * k), (x, y - h * 0.06)];
    p.blob(&shape(1.0), Fill::Down(hex(0xffa02e), hex(0xf0481a)));
    p.blob(&shape(0.68), Fill::Down(hex(0xffd44a), hex(0xff9526)));
    p.blob(&shape(0.38), hex(0xfff6c2));
}
