//! People and animals, always looking to the right; the drawing mirrors them. Three frames: standing and two steps.

use super::pen::{C, Fill, Pen, hex};
use sim::data::equipment as e;
use sim::data::species as sp;

pub const FRAMES: usize = 3;
const PX: f32 = super::pen::TILE_PX;

/// Width and height in tiles on the map.
pub const SIZE: [(f32, f32); 26] = [
    PERSON, PERSON, (0.95, 1.1), (1.15, 1.4), (0.75, 0.75), (1.1, 0.95), (1.25, 1.45), (1.2, 0.9), (0.75, 0.95), (1.35, 1.0), (1.25, 0.85),
    (1.6, 1.25), (1.6, 1.05), (1.1, 0.6), (0.85, 0.55), (1.7, 0.95), (0.95, 0.75), (3.6, 2.8), (1.6, 1.1), PERSON,
    PERSON, (0.95, 1.15), (1.05, 1.3), (0.95, 1.2), (1.05, 1.35), (1.05, 1.25),
];
const PERSON: (f32, f32) = (0.95, 1.25);

/// Main colour of each species: a dot when the map is far, and the counts of the interface.
pub const COLOUR: [u32; 26] = [
    0x4a8be0, 0x45b568, 0xdb8a3a, 0x7fae4c, 0xe6d9c4, 0xfaf4e8, 0xb8763e, 0x6b4f3c, 0x2b3240, 0x7a828c, 0xe0752e, 0x6a4b38, 0xef9a35, 0x8bac47,
    0x9fd8ea, 0x6d8293, 0x4f8ddb, 0xc93b35, 0x6d4a7c, 0x7da05f, 0x48a0a4, 0x938b8d, 0x659c96, 0x90a051, 0x62b25a, 0xad9c43,
];

struct Look {
    skin: C,
    hair: C,
    cloth: C,
    /// 1 is a person of usual build.
    wide: f32,
    tall: f32,
}

pub fn being(kind: usize, frame: usize) -> Pen {
    being_at(kind, frame, PX)
}

/// The same drawing with another number of pixels per tile, for portraits and buttons.
pub fn being_at(species: usize, frame: usize, px: f32) -> Pen {
    let (w, h) = SIZE[species];
    let mut p = Pen::with_scale(w, h, px, super::pen::PAD);
    // -1, 0 or 1: which pair of legs is ahead.
    let step = [0.0, 1.0, -1.0][frame];
    match species {
        sp::RABBIT => rabbit(&mut p, step),
        sp::SHEEP => sheep(&mut p, step),
        sp::DEER => deer(&mut p, step),
        sp::BOAR => boar(&mut p, step),
        sp::PENGUIN => penguin(&mut p, step),
        sp::WOLF => canine(&mut p, step, hex(0x858d97), hex(0xd9dde2), 1.0, 0.78),
        sp::FOX => canine(&mut p, step, hex(0xe67a30), hex(0xfff3e4), 0.88, 1.15),
        sp::BEAR => bear(&mut p, step),
        sp::TIGER => tiger(&mut p, step),
        sp::SNAKE => snake(&mut p, step),
        sp::FISH => fish(&mut p, step),
        sp::SHARK => shark(&mut p, step),
        sp::BIRD => bird(&mut p, step),
        sp::DRAGON => dragon(&mut p, step),
        sp::GIANT_SPIDER => spider(&mut p, step),
        _ => person(&mut p, species, step),
    }
    p.outline();
    p
}

/// Something a person carries or wears, in the frame of a person standing.
pub fn equipment(kind: usize) -> Pen {
    let mut p = Pen::with_scale(PERSON.0, PERSON.1, PX, super::pen::PAD);
    let (wood, steel) = (hex(0x8a5c38), hex(0xe2e9f0));
    let hand = (0.27, 0.36);
    match kind {
        e::CLUB => {
            p.line(&[hand, (0.34, 0.68)], 0.05, wood);
            p.blob(&[(0.28, 0.6), (0.27, 0.9), (0.42, 0.94), (0.44, 0.64)], Fill::Side(wood.light(0.25), wood.dark(0.2)));
        }
        e::SPEAR => {
            p.line(&[(0.26, 0.06), (0.35, 1.0)], 0.04, wood);
            p.poly(&[(0.29, 0.97), (0.37, 1.2), (0.42, 0.95)], Fill::Side(steel, steel.dark(0.35)));
        }
        e::SWORD => {
            p.poly(&[(0.25, 0.44), (0.32, 0.42), (0.4, 0.94), (0.36, 1.02), (0.31, 0.96)], Fill::Side(steel.light(0.5), steel.dark(0.3)));
            p.line(&[(0.2, 0.44), (0.36, 0.41)], 0.05, hex(0xf2b13a));
            p.line(&[(0.27, 0.42), (0.255, 0.32)], 0.045, wood.dark(0.2));
        }
        e::BOW => {
            p.curve(&[(0.24, 0.14), (0.52, 0.48), (0.28, 0.86)], 0.05, wood);
            p.line(&[(0.24, 0.14), (0.28, 0.86)], 0.014, hex(0xfffaf0));
        }
        e::WAR_AXE => {
            p.line(&[(0.25, 0.16), (0.34, 0.96)], 0.045, wood);
            p.blob(&[(0.3, 0.72), (0.5, 0.66), (0.54, 0.86), (0.48, 1.0), (0.33, 0.92)], Fill::Lit(steel.light(0.4), steel.dark(0.35)));
        }
        e::WOODEN_SHIELD => {
            p.ellipse(-0.2, 0.4, 0.17, 0.2, Fill::Ball(wood.light(0.35), wood.dark(0.15)));
            p.ellipse(-0.2, 0.4, 0.05, 0.06, hex(0xd9b25a));
        }
        e::IRON_SHIELD => {
            p.blob(&[(-0.38, 0.56), (-0.2, 0.62), (-0.02, 0.56), (-0.05, 0.3), (-0.2, 0.16), (-0.35, 0.3)], Fill::Lit(steel.light(0.3), steel.dark(0.45)));
            p.line(&[(-0.2, 0.56), (-0.2, 0.24)], 0.035, hex(0xe0483b));
        }
        _ => {
            let c = match kind {
                e::LEATHER => hex(0xa8683a),
                e::CHAINMAIL => hex(0xa3adb8),
                _ => hex(0xdde6ee),
            };
            p.blob(&[(-0.2, 0.58), (0.0, 0.62), (0.2, 0.58), (0.19, 0.3), (0.0, 0.26), (-0.19, 0.3)], Fill::Lit(c.light(0.25), c.dark(0.35)));
            if kind == e::PLATE {
                p.blob(&[(-0.21, 0.86), (-0.2, 1.06), (0.0, 1.16), (0.2, 1.06), (0.21, 0.88), (0.0, 0.96)], Fill::Lit(c.light(0.4), c.dark(0.3)));
            }
            p.line(&[(-0.19, 0.34), (0.19, 0.34)], 0.04, hex(0x6b432a));
        }
    }
    p.outline();
    p
}

/// Hull, mast and sail. 0 is a fishing boat, 1 a warship.
pub fn boat(kind: usize) -> Pen {
    let (w, h) = BOAT[kind];
    let mut p = Pen::new(w, h);
    let wood = if kind == 0 { hex(0xb57a45) } else { hex(0x8a5236) };
    let k = w / 2.3;
    p.line(&[(-0.1 * k, 0.4 * k), (-0.1 * k, 1.95 * k)], 0.08 * k, wood.dark(0.4));
    let sail = hex(0xfff8ea);
    p.blob(&[(0.0, 1.85 * k), (0.55 * k, 1.5 * k), (0.72 * k, 1.0 * k), (0.6 * k, 0.62 * k), (0.0, 0.62 * k), (0.12 * k, 1.2 * k)], Fill::Lit(sail, hex(0xd9cdb8)));
    p.poly(&[(-0.18 * k, 1.75 * k), (-0.18 * k, 0.62 * k), (-0.72 * k, 0.66 * k)], Fill::Down(sail, hex(0xd9cdb8)));
    if kind == 1 {
        p.over(|p| {
            for y in [0.85, 1.15, 1.45] {
                p.line(&[(-0.8 * k, y * k), (0.8 * k, y * k)], 0.13 * k, hex(0xd8453a).a(0.85));
            }
        });
    }
    p.blob(&[(-1.12 * k, 0.66 * k), (-0.92 * k, 0.12 * k), (0.0, 0.0), (0.86 * k, 0.1 * k), (1.14 * k, 0.72 * k), (0.6 * k, 0.46 * k), (-0.6 * k, 0.44 * k)], Fill::Down(wood.light(0.25), wood.dark(0.35)));
    p.over(|p| {
        p.curve(&[(-1.1 * k, 0.42 * k), (0.0, 0.2 * k), (1.1 * k, 0.44 * k)], 0.05 * k, wood.light(0.5));
        if kind == 1 {
            for x in [-0.5, -0.17, 0.17, 0.5] {
                p.ellipse(x * k, 0.32 * k, 0.12 * k, 0.12 * k, Fill::Ball(hex(0xf2b13a), hex(0xa85e20)));
            }
        }
    });
    p.outline();
    p
}
pub const BOAT: [(f32, f32); 2] = [(2.4, 2.2), (3.6, 3.3)];

fn eye(p: &mut Pen, x: f32, y: f32, r: f32) {
    p.ellipse(x, y, r, r * 1.15, hex(0x1d1626));
    p.ellipse(x + r * 0.25, y + r * 0.35, r * 0.36, r * 0.36, hex(0xffffff));
}

/// A leg from the hip to the ground, swung by `s` tiles.
fn leg(p: &mut Pen, x: f32, hip: f32, s: f32, w: f32, c: C, foot: C) {
    let lift = if s > 0.0 { 0.04 } else { 0.0 };
    p.line(&[(x, hip), (x + s, w * 0.5 + lift)], w, c);
    p.line(&[(x + s, w * 0.42 + lift), (x + s + w * 0.35, w * 0.42 + lift)], w * 0.85, foot);
}

fn four_legs(p: &mut Pen, back: f32, front: f32, hip: f32, step: f32, w: f32, c: C, foot: C) {
    let s = step * 0.1;
    leg(p, back + 0.08, hip, -s, w, c.dark(0.35), foot.dark(0.3));
    leg(p, front + 0.08, hip, s, w, c.dark(0.35), foot.dark(0.3));
    leg(p, back - 0.02, hip, s, w, c, foot);
    leg(p, front - 0.02, hip, -s, w, c, foot);
}

fn rabbit(p: &mut Pen, step: f32) {
    let c = hex(0xe0d2bd);
    let hop = step.abs() * 0.05;
    leg(p, 0.12, 0.2, step * 0.05, 0.07, c.dark(0.15), c);
    p.ellipse(-0.08, 0.24 + hop, 0.24, 0.2, Fill::Ball(c.light(0.4), c.dark(0.24)));
    p.ellipse(-0.14, 0.08 + hop * 0.5, 0.14, 0.07, c.dark(0.08));
    p.ellipse(-0.31, 0.25 + hop, 0.08, 0.08, hex(0xffffff));
    p.curve(&[(0.13, 0.46 + hop), (0.08, 0.6), (0.0, 0.7 + hop * 0.5)], 0.085, c.dark(0.12));
    p.curve(&[(0.18, 0.46 + hop), (0.17, 0.62), (0.13, 0.72 + hop * 0.5)], 0.085, c);
    p.line(&[(0.175, 0.52 + hop), (0.15, 0.68)], 0.03, hex(0xf2a7a7));
    p.ellipse(0.18, 0.39 + hop, 0.15, 0.13, Fill::Ball(c.light(0.45), c.dark(0.12)));
    eye(p, 0.23, 0.42 + hop, 0.03);
    p.ellipse(0.32, 0.38 + hop, 0.025, 0.02, hex(0xe58a8a));
}

fn sheep(p: &mut Pen, step: f32) {
    let (wool, dark) = (hex(0xfbf5ea), hex(0x4a3f42));
    four_legs(p, -0.24, 0.18, 0.3, step, 0.085, dark, dark);
    for (x, y, r) in [(-0.3, 0.42, 0.17), (-0.18, 0.6, 0.18), (0.04, 0.64, 0.19), (0.2, 0.52, 0.17), (0.12, 0.36, 0.18), (-0.12, 0.34, 0.19), (-0.04, 0.5, 0.24)] {
        p.ellipse(x, y, r, r * 0.94, Fill::Ball(wool.light(0.6), wool.dark(0.2)));
    }
    p.ellipse(0.24, 0.62, 0.06, 0.04, dark);
    p.blob(&[(0.24, 0.66), (0.42, 0.62), (0.5, 0.46), (0.4, 0.38), (0.26, 0.44)], Fill::Lit(dark.light(0.2), dark.dark(0.2)));
    p.ellipse(0.28, 0.69, 0.12, 0.07, wool);
    eye(p, 0.38, 0.55, 0.026);
}

fn deer(p: &mut Pen, step: f32) {
    let c = hex(0xb9783f);
    let horn = hex(0xe8cf9f);
    four_legs(p, -0.32, 0.18, 0.46, step, 0.07, c.dark(0.1), hex(0x4a3226));
    p.blob(&[(-0.5, 0.62), (-0.36, 0.76), (0.0, 0.72), (0.3, 0.78), (0.34, 0.5), (0.0, 0.42), (-0.4, 0.42)], Fill::Down(c.light(0.22), c.dark(0.2)));
    p.over(|p| {
        p.ellipse(-0.05, 0.42, 0.32, 0.08, hex(0xf6e4c8));
        for (x, y) in [(-0.3, 0.68), (-0.18, 0.62), (-0.06, 0.67), (0.06, 0.62)] {
            p.ellipse(x, y, 0.026, 0.024, hex(0xfff3dc));
        }
    });
    p.ellipse(-0.49, 0.64, 0.05, 0.075, hex(0xfff3dc));
    p.blob(&[(0.16, 0.66), (0.26, 0.98), (0.4, 1.02), (0.42, 0.62), (0.3, 0.52)], Fill::Side(c.light(0.1), c.dark(0.12)));
    p.blob(&[(0.24, 1.0), (0.36, 1.1), (0.56, 0.96), (0.58, 0.88), (0.4, 0.88)], Fill::Lit(c.light(0.2), c));
    p.blob(&[(0.26, 1.03), (0.12, 1.1), (0.16, 0.99)], c.dark(0.1));
    p.ellipse(0.57, 0.925, 0.03, 0.03, hex(0x2c1c1a));
    eye(p, 0.41, 1.0, 0.026);
    for (x, d) in [(0.27, -1.0f32), (0.34, 0.5)] {
        p.curve(&[(x, 1.08), (x + 0.1 * d, 1.22), (x + 0.04 * d, 1.42)], 0.035, horn);
        p.line(&[(x + 0.06 * d, 1.22), (x + 0.17 * d, 1.32)], 0.03, horn);
    }
}

fn boar(p: &mut Pen, step: f32) {
    let c = hex(0x6d5140);
    four_legs(p, -0.28, 0.16, 0.26, step, 0.09, c.dark(0.2), hex(0x2c211d));
    p.curve(&[(-0.46, 0.5), (-0.56, 0.46), (-0.53, 0.38)], 0.03, c);
    p.blob(&[(-0.5, 0.42), (-0.4, 0.68), (0.0, 0.78), (0.3, 0.64), (0.34, 0.32), (0.0, 0.2), (-0.38, 0.22)], Fill::Down(c.light(0.18), c.dark(0.3)));
    for k in 0..9 {
        let x = -0.36 + k as f32 * 0.075;
        let y = 0.68 + 0.07 * (1.0 - (x + 0.05).abs() * 2.0).max(0.0);
        p.line(&[(x, y - 0.04), (x - 0.05, y + 0.07)], 0.035, c.dark(0.5));
    }
    p.blob(&[(0.2, 0.6), (0.36, 0.56), (0.56, 0.38), (0.56, 0.24), (0.34, 0.2), (0.18, 0.3)], Fill::Lit(c.light(0.16), c.dark(0.1)));
    p.poly(&[(0.2, 0.56), (0.18, 0.72), (0.32, 0.6)], c.dark(0.2));
    p.ellipse(0.55, 0.31, 0.045, 0.075, hex(0xd0887c));
    p.curve(&[(0.44, 0.26), (0.5, 0.28), (0.51, 0.39)], 0.035, hex(0xfffbe8));
    eye(p, 0.37, 0.45, 0.026);
}

fn penguin(p: &mut Pen, step: f32) {
    let c = hex(0x2c3446);
    let lean = step * 0.03;
    p.ellipse(-0.1 + step * 0.04, 0.05, 0.1, 0.045, hex(0xf6a32c));
    p.ellipse(0.11 - step * 0.04, 0.05, 0.1, 0.045, hex(0xf6a32c));
    p.blob(&[(-0.26, 0.1), (-0.27, 0.45), (-0.16 + lean, 0.86), (0.14 + lean, 0.88), (0.25, 0.45), (0.24, 0.1), (0.0, 0.03)], Fill::Lit(c.light(0.22), c.dark(0.25)));
    p.blob(&[(-0.1, 0.1), (-0.12, 0.4), (0.0, 0.6), (0.18, 0.56), (0.2, 0.3), (0.16, 0.1)], Fill::Down(hex(0xffffff), hex(0xdfe6ef)));
    p.ellipse(0.08 + lean, 0.7, 0.1, 0.09, hex(0xffffff));
    p.poly(&[(0.16 + lean, 0.74), (0.34 + lean, 0.68), (0.16 + lean, 0.63)], hex(0xf6a32c));
    eye(p, 0.1 + lean, 0.74, 0.03);
    p.blob(&[(-0.14, 0.54), (-0.2, 0.3), (-0.34 - step * 0.04, 0.2), (-0.26, 0.46)], c.dark(0.1));
}

fn canine(p: &mut Pen, step: f32, c: C, belly: C, k: f32, tail: f32) {
    four_legs(p, -0.3 * k, 0.2 * k, 0.36 * k, step, 0.085 * k, c, c.dark(0.45));
    p.blob(&[(-0.36 * k, 0.56 * k), (-0.62 * k, (0.5 + 0.08 * step) * k * tail), (-0.72 * k, (0.34 + 0.05 * step) * k), (-0.52 * k, 0.32 * k), (-0.34 * k, 0.44 * k)], Fill::Side(belly, c));
    p.blob(&[(-0.44 * k, 0.56 * k), (-0.2 * k, 0.66 * k), (0.16 * k, 0.7 * k), (0.32 * k, 0.56 * k), (0.26 * k, 0.34 * k), (-0.1 * k, 0.34 * k), (-0.4 * k, 0.34 * k)], Fill::Down(c.light(0.2), c.dark(0.18)));
    p.over(|p| p.ellipse(0.04 * k, 0.33 * k, 0.32 * k, 0.09 * k, belly.a(0.9)));
    p.poly(&[(0.2 * k, 0.82 * k), (0.17 * k, 1.0 * k), (0.31 * k, 0.88 * k)], c.dark(0.25));
    p.blob(&[(0.14 * k, 0.78 * k), (0.28 * k, 0.92 * k), (0.44 * k, 0.82 * k), (0.66 * k, 0.66 * k), (0.62 * k, 0.56 * k), (0.4 * k, 0.55 * k), (0.2 * k, 0.56 * k)], Fill::Lit(c.light(0.22), c));
    p.poly(&[(0.27 * k, 0.86 * k), (0.28 * k, 1.05 * k), (0.4 * k, 0.86 * k)], Fill::Down(c.dark(0.35), c));
    p.blob(&[(0.36 * k, 0.6 * k), (0.52 * k, 0.65 * k), (0.63 * k, 0.61 * k), (0.56 * k, 0.55 * k), (0.4 * k, 0.53 * k)], belly);
    p.ellipse(0.64 * k, 0.635 * k, 0.032 * k, 0.028 * k, hex(0x1d1626));
    eye(p, 0.42 * k, 0.74 * k, 0.028 * k);
}

fn bear(p: &mut Pen, step: f32) {
    let c = hex(0x74523c);
    four_legs(p, -0.38, 0.22, 0.36, step, 0.17, c.dark(0.12), c.dark(0.42));
    p.blob(&[(-0.62, 0.5), (-0.5, 0.88), (-0.1, 0.98), (0.3, 0.96), (0.42, 0.6), (0.2, 0.3), (-0.4, 0.28)], Fill::Down(c.light(0.2), c.dark(0.3)));
    for x in [0.34, 0.54] {
        p.ellipse(x, 1.08, 0.075, 0.075, Fill::Ball(c.light(0.1), c.dark(0.25)));
    }
    p.ellipse(0.46, 0.9, 0.24, 0.21, Fill::Ball(c.light(0.28), c.dark(0.12)));
    p.ellipse(0.62, 0.83, 0.12, 0.09, hex(0xc9a078));
    p.ellipse(0.69, 0.87, 0.04, 0.032, hex(0x1d1626));
    eye(p, 0.53, 0.95, 0.03);
}

fn tiger(p: &mut Pen, step: f32) {
    let c = hex(0xf29a37);
    four_legs(p, -0.38, 0.24, 0.32, step, 0.13, c, hex(0xfff3e0));
    p.curve(&[(-0.54, 0.54), (-0.74, 0.5), (-0.76, 0.74 + step * 0.05), (-0.66, 0.84 + step * 0.05)], 0.075, c);
    p.line(&[(-0.71, 0.78 + step * 0.05), (-0.66, 0.84 + step * 0.05)], 0.078, hex(0x2c1c1a));
    p.blob(&[(-0.6, 0.5), (-0.46, 0.7), (0.0, 0.72), (0.34, 0.76), (0.44, 0.5), (0.2, 0.28), (-0.44, 0.28)], Fill::Down(c.light(0.2), c.dark(0.14)));
    p.over(|p| {
        p.ellipse(-0.05, 0.28, 0.42, 0.09, hex(0xfff3e0));
        for k in 0..6 {
            let x = -0.44 + k as f32 * 0.14;
            p.curve(&[(x, 0.76), (x + 0.03, 0.6), (x - 0.02, 0.46)], 0.045, hex(0x33201c));
        }
    });
    for x in [0.38, 0.6] {
        p.ellipse(x, 0.94, 0.065, 0.065, Fill::Ball(c, c.dark(0.4)));
    }
    p.ellipse(0.5, 0.78, 0.22, 0.19, Fill::Ball(c.light(0.3), c));
    p.ellipse(0.62, 0.7, 0.12, 0.085, hex(0xfff3e0));
    p.ellipse(0.7, 0.75, 0.032, 0.026, hex(0xd0685c));
    for (a, b) in [((0.44, 0.96), (0.45, 0.88)), ((0.52, 0.97), (0.52, 0.89)), ((0.31, 0.8), (0.39, 0.78))] {
        p.line(&[a, b], 0.03, hex(0x33201c));
    }
    eye(p, 0.57, 0.82, 0.03);
}

fn snake(p: &mut Pen, step: f32) {
    let c = hex(0x86ab3f);
    let w = step * 0.05;
    let body = [(-0.48, 0.1), (-0.32, 0.3 + w), (-0.14, 0.06), (0.02, 0.06), (0.14, 0.28 - w), (0.3, 0.3), (0.36, 0.42)];
    p.curve(&body, 0.13, c.dark(0.18));
    p.curve(&body.map(|(x, y)| (x - 0.01, y + 0.02)), 0.07, c.light(0.28));
    p.ellipse(0.4, 0.42, 0.11, 0.08, Fill::Ball(c.light(0.3), c));
    eye(p, 0.43, 0.45, 0.024);
    p.line(&[(0.49, 0.4), (0.54, 0.38)], 0.016, hex(0xe0483b));
}

fn fish(p: &mut Pen, step: f32) {
    let c = hex(0x8fd3ea);
    p.poly(&[(-0.18, 0.27), (-0.4, 0.44 + step * 0.05), (-0.34, 0.27 + step * 0.03), (-0.4, 0.1 + step * 0.05)], Fill::Side(c.dark(0.2), c));
    p.poly(&[(-0.05, 0.4), (0.08, 0.53), (0.14, 0.38)], c.dark(0.18));
    p.blob(&[(-0.26, 0.27), (-0.08, 0.42), (0.2, 0.4), (0.4, 0.26), (0.18, 0.13), (-0.08, 0.13)], Fill::Down(c.light(0.1), hex(0xf4fbff)));
    p.curve(&[(0.14, 0.38), (0.1, 0.27), (0.14, 0.16)], 0.025, c.dark(0.3));
    eye(p, 0.25, 0.3, 0.035);
}

fn shark(p: &mut Pen, step: f32) {
    let c = hex(0x748a9c);
    let t = step * 0.06;
    p.blob(&[(-0.5, 0.36), (-0.8, 0.8 + t), (-0.66, 0.4 + t * 0.5), (-0.78, 0.12 + t), (-0.52, 0.28)], Fill::Down(c, c.dark(0.3)));
    p.poly(&[(-0.12, 0.54), (0.02, 0.92), (0.24, 0.54)], Fill::Side(c.light(0.1), c.dark(0.3)));
    p.blob(&[(-0.66, 0.34), (-0.2, 0.6), (0.4, 0.56), (0.8, 0.36), (0.4, 0.16), (-0.2, 0.18)], Fill::Down(c.light(0.12), c.dark(0.1)));
    p.over(|p| p.ellipse(0.1, 0.16, 0.62, 0.13, hex(0xf2f7fb)));
    p.poly(&[(0.02, 0.26), (-0.2, 0.02), (0.22, 0.2)], c.dark(0.25));
    for x in [0.26, 0.33, 0.4] {
        p.line(&[(x, 0.42), (x - 0.02, 0.28)], 0.018, c.dark(0.5));
    }
    eye(p, 0.56, 0.41, 0.03);
}

fn bird(p: &mut Pen, step: f32) {
    let c = hex(0x5b97e2);
    p.poly(&[(-0.2, 0.36), (-0.44, 0.44), (-0.42, 0.28)], c.dark(0.3));
    let up = step * 0.24;
    p.blob(&[(0.06, 0.42), (0.0, 0.5 + up), (-0.16, 0.62 + up * 1.1), (-0.26, 0.5 + up), (-0.14, 0.38)], c.dark(0.24));
    p.ellipse(0.0, 0.34, 0.24, 0.14, Fill::Down(c.light(0.18), hex(0xf5f0e6)));
    p.ellipse(0.2, 0.43, 0.12, 0.11, Fill::Ball(c.light(0.3), c));
    p.poly(&[(0.3, 0.46), (0.43, 0.41), (0.3, 0.38)], hex(0xf6a32c));
    eye(p, 0.23, 0.45, 0.026);
    p.blob(&[(0.08, 0.36), (0.04, 0.44 + up), (-0.1, 0.52 + up * 1.3), (-0.28, 0.42 + up * 1.2), (-0.12, 0.3)], Fill::Down(c, c.dark(0.35)));
}

fn dragon(p: &mut Pen, step: f32) {
    let (c, w) = (hex(0xd8443a), hex(0xf08a3c));
    let up = step * 0.5;
    let wing = |p: &mut Pen, dx: f32, c: C, w: C| {
        let tip = (-0.9 + dx, 2.3 + up);
        let root = (0.15 + dx, 1.25);
        p.blob(&[root, (-0.1 + dx, 2.0 + up * 0.7), tip, tip, (-1.0 + dx, 1.8 + up * 0.8), (-0.95 + dx, 1.45 + up * 0.5), (-0.6 + dx, 1.5 + up * 0.3), (-0.5 + dx, 1.15)], Fill::Down(w.light(0.12), w.dark(0.25)));
        for q in [(-1.05 + dx, 1.75 + up * 0.8), (-0.62 + dx, 1.4 + up * 0.35), tip] {
            p.curve(&[root, (-0.15 + dx, 1.95 + up * 0.7), q], 0.055, c.dark(0.1));
        }
    };
    wing(p, 0.35, c.dark(0.35), w.dark(0.35));
    p.curve(&[(-0.5, 1.0), (-1.1, 0.75), (-1.35, 0.35), (-1.62, 0.55)], 0.2, c.dark(0.05));
    p.poly(&[(-1.55, 0.45), (-1.78, 0.62), (-1.6, 0.74)], w);
    for (x, s) in [(-0.35, -1.0f32), (0.3, 1.0)] {
        leg(p, x, 0.7, s * step * 0.08, 0.2, c.dark(0.18), hex(0x3a1c20));
    }
    p.blob(&[(-0.78, 0.9), (-0.4, 1.3), (0.2, 1.36), (0.62, 1.1), (0.4, 0.62), (-0.4, 0.56)], Fill::Down(c.light(0.2), c.dark(0.24)));
    p.over(|p| p.ellipse(0.05, 0.62, 0.55, 0.17, hex(0xffc877)));
    p.curve(&[(0.42, 1.1), (0.85, 1.35), (0.95, 1.8)], 0.3, c);
    for (x, y) in [(-0.5, 1.22), (-0.22, 1.36), (0.08, 1.4), (0.42, 1.38), (0.66, 1.58)] {
        p.poly(&[(x - 0.09, y - 0.05), (x - 0.02, y + 0.16), (x + 0.1, y - 0.03)], w.light(0.2));
    }
    p.line(&[(0.86, 2.0), (0.66, 2.3)], 0.07, hex(0xffe9b8));
    p.line(&[(0.98, 2.04), (0.86, 2.34)], 0.07, hex(0xffe9b8));
    p.blob(&[(0.74, 1.95), (0.98, 2.14), (1.3, 1.98), (1.62, 1.8), (1.56, 1.62), (1.1, 1.6), (0.78, 1.68)], Fill::Lit(c.light(0.24), c.dark(0.1)));
    p.line(&[(1.16, 1.68), (1.56, 1.68)], 0.035, hex(0x3a1c20));
    p.ellipse(1.5, 1.8, 0.035, 0.03, hex(0x3a1c20));
    p.ellipse(1.12, 1.92, 0.07, 0.065, hex(0xffe25a));
    p.ellipse(1.14, 1.92, 0.024, 0.055, hex(0x1d1626));
    wing(p, 0.0, c, w);
}

fn spider(p: &mut Pen, step: f32) {
    let c = hex(0x5e4270);
    for k in 0..4 {
        let s = if (k as f32 * 1.0) as i32 % 2 == 0 { step } else { -step } * 0.05;
        for d in [-1.0, 1.0] {
            let x = d * (0.1 + k as f32 * 0.03);
            let out = d * (0.36 + k as f32 * 0.13);
            p.line(&[(x, 0.4), (out * 0.8, 0.74 - k as f32 * 0.07 + s), (out + s, 0.06 + k as f32 * 0.03)], 0.055, if d < 0.0 { c.dark(0.35) } else { c.dark(0.15) });
        }
    }
    p.ellipse(-0.22, 0.5, 0.32, 0.27, Fill::Ball(c.light(0.25), c.dark(0.4)));
    p.over(|p| p.poly(&[(-0.34, 0.66), (-0.14, 0.66), (-0.24, 0.5), (-0.12, 0.36), (-0.36, 0.36), (-0.24, 0.5)], hex(0xf0566a)));
    p.ellipse(0.2, 0.4, 0.19, 0.16, Fill::Ball(c.light(0.3), c.dark(0.2)));
    for (x, y) in [(0.26, 0.47), (0.34, 0.43), (0.24, 0.4), (0.32, 0.36)] {
        p.ellipse(x, y, 0.03, 0.03, hex(0xff6b6b));
    }
    p.line(&[(0.3, 0.28), (0.36, 0.2)], 0.035, hex(0xfff3e0));
}

fn look(species: usize) -> Look {
    let l = |skin, hair, cloth, wide, tall| Look { skin: hex(skin), hair: hex(hair), cloth: hex(cloth), wide, tall };
    match species {
        sp::HUMAN => l(0xf0bf94, 0x7a4a2c, 0x3f7fd4, 1.0, 1.0),
        sp::ELF => l(0xf8dcb8, 0xf2d06b, 0x3fab62, 0.9, 1.08),
        sp::DWARF => l(0xeab088, 0xc8622c, 0xb8513f, 1.18, 0.86),
        sp::ORC => l(0x8fbc58, 0x33262c, 0x7a4a30, 1.24, 1.12),
        sp::ZOMBIE => l(0x8fae6e, 0x4a4a3a, 0x6b5a4a, 0.98, 1.0),
        20 => l(0xf4cda6, 0xb58a45, 0x3f97a4, 0.95, 1.04),
        21 => l(0xedb88e, 0xa0522d, 0x7b689c, 1.09, 0.93),
        22 => l(0xc0be76, 0x55382c, 0x5d6b85, 1.12, 1.05),
        23 => l(0xf1c6a0, 0xdd994b, 0x7c8450, 1.04, 0.97),
        24 => l(0xc3cc88, 0x92794c, 0x5d8248, 1.07, 1.09),
        _ => l(0xbcb670, 0x7e442c, 0x99583a, 1.2, 0.99),
    }
}

fn person(p: &mut Pen, species: usize, step: f32) {
    let l = look(species);
    let (w, t) = (l.wide, l.tall);
    let (elf, dwarf, orc) = (matches!(species, sp::ELF | 20 | 23 | 24), matches!(species, sp::DWARF | 21 | 23 | 25), matches!(species, sp::ORC | 22 | 24 | 25));
    let zombie = species == sp::ZOMBIE;
    let boots = hex(0x4a3029);
    let s = step * 0.1;
    for (x, d) in [(-0.08, s), (0.08, -s)] {
        let lift = if d > 0.0 { 0.04 } else { 0.0 };
        p.line(&[(x * w, 0.32 * t), (x * w + d, 0.08 + lift)], 0.12 * w, l.cloth.dark(0.45));
        p.line(&[(x * w + d, 0.06 + lift), (x * w + d + 0.05, 0.06 + lift)], 0.1 * w, boots);
    }
    // far arm, body, near arm
    let arm = if zombie { (0.3 * w, 0.52 * t) } else { (0.2 * w + s, 0.32 * t) };
    p.line(&[(0.13 * w, 0.54 * t), arm], 0.085 * w, l.cloth.dark(0.3));
    p.ellipse(arm.0, arm.1, 0.05 * w, 0.05 * w, l.skin.dark(0.12));
    p.blob(&[(-0.2 * w, 0.24 * t), (-0.19 * w, 0.5 * t), (-0.1 * w, 0.66 * t), (0.1 * w, 0.66 * t), (0.19 * w, 0.5 * t), (0.2 * w, 0.24 * t), (0.0, 0.2 * t)], Fill::Lit(l.cloth.light(0.25), l.cloth.dark(0.26)));
    p.over(|p| {
        p.line(&[(-0.24 * w, 0.36 * t), (0.24 * w, 0.36 * t)], 0.05, boots);
        p.ellipse(0.02, 0.36 * t, 0.035, 0.035, hex(0xf2c14a));
        if zombie {
            p.line(&[(-0.1, 0.56), (0.05, 0.44)], 0.03, hex(0x9c3a3a));
        }
    });
    let near = if zombie { (0.24 * w, 0.47 * t) } else { (-0.21 * w - s, 0.32 * t) };
    p.line(&[(-0.14 * w, 0.55 * t), near], 0.09 * w, l.cloth.light(0.06));
    p.ellipse(near.0, near.1, 0.053 * w, 0.053 * w, l.skin);

    let y = 0.84 * t;
    let (rx, ry) = (0.2 * w.min(1.12), 0.2);
    if elf {
        p.blob(&[(-0.24, y - 0.16), (-0.26, y + 0.12), (0.0, y + 0.26), (0.1, y + 0.1), (-0.06, y - 0.2)], l.hair.dark(0.18));
    }
    if elf || orc {
        p.poly(&[(-0.12, y + 0.05), (-0.36, y + 0.14), (-0.13, y - 0.07)], Fill::Side(l.skin.light(0.1), l.skin.dark(0.2)));
    }
    p.ellipse(0.0, y, rx, ry, Fill::Ball(l.skin.light(0.35), l.skin.dark(0.12)));
    if !orc || species != sp::ORC {
        p.blob(&[(-0.215, y - 0.03), (-0.22, y + 0.17), (0.0, y + 0.255), (0.19, y + 0.16), (0.2, y + 0.06), (0.03, y + 0.11), (-0.09, y + 0.06)], Fill::Lit(l.hair.light(0.28), l.hair.dark(0.15)));
    } else {
        p.blob(&[(-0.1, y + 0.17), (-0.13, y + 0.32), (0.0, y + 0.24), (0.05, y + 0.32), (0.08, y + 0.17)], l.hair);
    }
    if dwarf {
        p.blob(&[(-0.12, y - 0.02), (-0.13, y - 0.22), (0.03, y - 0.38), (0.2, y - 0.2), (0.2, y - 0.02), (0.06, y - 0.07)], Fill::Down(l.hair.light(0.2), l.hair.dark(0.12)));
    }
    if orc {
        for x in [0.05, 0.14] {
            p.poly(&[(x - 0.02, y - 0.1), (x + 0.01, y - 0.02), (x + 0.03, y - 0.1)], hex(0xfffaea));
        }
    }
    eye(p, 0.05, y + 0.01, 0.027);
    eye(p, 0.145, y + 0.01, 0.025);
}
