//! Icons of the interface, with the same brush, light and outline as the world. One unit is one pixel: 20 by 20,
//! x from -10 to 10, y from 0 at the bottom.

use super::pen::{C, Fill, Pen, hex};

const WATER: C = hex(0x3fa9dc);
const ICE: C = hex(0xcfeaf7);
const FIRE: C = hex(0xf0641e);
const SUN: C = hex(0xffc62e);
const RED: C = hex(0xd9402f);
const GREEN: C = hex(0x55a63f);
const STONE: C = hex(0x8f8b98);
const STEEL: C = hex(0xbcc7d4);
const WOOD: C = hex(0x9a6539);
const EARTH: C = hex(0x9b6b41);
const PAPER: C = hex(0xfdf3dc);
const PLUM: C = hex(0x6b4590);
const PINK: C = hex(0xf0779b);
const SKIN: C = hex(0xe8b48a);
const INK: C = hex(0x33204a);
const SICK: C = hex(0x9ac93d);

fn lit(c: C) -> Fill {
    Fill::Lit(c.light(0.38), c.dark(0.24))
}
fn ball(c: C) -> Fill {
    Fill::Ball(c.light(0.5), c.dark(0.26))
}

type P<'a> = &'a mut Pen;

fn drop(p: P, x: f32, y: f32, s: f32, c: C) {
    p.poly(&[(x - s * 0.82, y + s), (x, y + s * 2.9), (x + s * 0.82, y + s)], lit(c));
    p.ellipse(x, y + s, s, s, ball(c));
}
fn cloud(p: P, x: f32, y: f32, c: C) {
    p.ellipse(x - 4.5, y + 3.0, 4.0, 3.0, c.dark(0.16));
    p.ellipse(x + 4.5, y + 3.0, 4.2, 3.2, c.dark(0.2));
    p.ellipse(x - 0.5, y + 4.8, 5.2, 4.6, lit(c));
    p.rect(x - 6.0, y, x + 6.0, y + 3.0, c.dark(0.14));
}
fn flame(p: P, x: f32, y: f32, s: f32) {
    p.blob(&[(x, y), (x + 4.5 * s, y + 1.0 * s), (x + 4.6 * s, y + 6.0 * s), (x + 1.6 * s, y + 9.0 * s), (x + 0.5 * s, y + 15.0 * s), (x - 3.6 * s, y + 9.5 * s), (x - 4.8 * s, y + 4.0 * s), (x - 3.0 * s, y + 0.4 * s)], FIRE);
    p.blob(&[(x, y + 0.6), (x + 2.6 * s, y + 2.0 * s), (x + 1.6 * s, y + 6.0 * s), (x, y + 9.0 * s), (x - 2.4 * s, y + 5.0 * s), (x - 2.0 * s, y + 1.4 * s)], SUN);
}
fn sun(p: P, x: f32, y: f32, r: f32, c: C) {
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        p.line(&[(x + a.cos() * (r + 1.6), y + a.sin() * (r + 1.6)), (x + a.cos() * (r + 3.4), y + a.sin() * (r + 3.4))], 2.0, c);
    }
    p.ellipse(x, y, r, r, ball(c));
}
fn arrow(p: P, x: f32, y: f32, up: bool, c: C) {
    let d = if up { 1.0 } else { -1.0 };
    p.poly(&[(x - 1.6, y - 4.0 * d), (x + 1.6, y - 4.0 * d), (x + 1.6, y + 0.5 * d), (x + 4.4, y + 0.5 * d), (x, y + 5.0 * d), (x - 4.4, y + 0.5 * d), (x - 1.6, y + 0.5 * d)], c);
}
fn heart(p: P, x: f32, y: f32, s: f32, c: C) {
    p.ellipse(x - 2.5 * s, y + 6.4 * s, 2.9 * s, 2.9 * s, c.light(0.2));
    p.ellipse(x + 2.5 * s, y + 6.4 * s, 2.9 * s, 2.9 * s, c);
    p.poly(&[(x - 5.2 * s, y + 5.6 * s), (x + 5.2 * s, y + 5.6 * s), (x, y)], c);
    p.rect(x - 2.6 * s, y + 4.0 * s, x + 2.6 * s, y + 7.0 * s, c);
    p.ellipse(x - 2.8 * s, y + 7.2 * s, 1.1 * s, 1.0 * s, c.light(0.7));
}
fn skull(p: P, x: f32, y: f32, c: C) {
    p.round(x - 3.2, y, x + 3.2, y + 5.0, 1.0, c.dark(0.12));
    p.ellipse(x, y + 8.0, 6.0, 5.4, ball(c));
    p.ellipse(x - 2.6, y + 7.2, 1.7, 1.9, INK);
    p.ellipse(x + 2.6, y + 7.2, 1.7, 1.9, INK);
    p.rect(x - 0.6, y + 3.6, x + 0.6, y + 5.0, INK);
    for k in [-1.6, 0.6] {
        p.rect(x + k, y, x + k + 1.0, y + 2.0, INK.a(0.75));
    }
}
fn person(p: P, x: f32, y: f32, c: C) {
    p.round(x - 3.6, y, x + 3.6, y + 7.4, 2.6, lit(c));
    p.ellipse(x, y + 10.0, 3.4, 3.4, ball(SKIN));
    p.poly(&[(x - 3.6, y + 10.6), (x - 2.4, y + 13.6), (x + 2.4, y + 13.6), (x + 3.6, y + 10.6)], hex(0x6d4428));
}
fn crown(p: P, x: f32, y: f32, c: C) {
    p.poly(&[(x - 7.0, y), (x + 7.0, y), (x + 8.0, y + 9.0), (x + 3.6, y + 5.0), (x, y + 11.0), (x - 3.6, y + 5.0), (x - 8.0, y + 9.0)], lit(c));
    p.rect(x - 7.0, y, x + 7.0, y + 2.4, c.dark(0.24));
    p.ellipse(x, y + 4.4, 1.3, 1.5, RED);
}
fn sword(p: P, x: f32, y: f32, lean: f32, blade: C) {
    p.line(&[(x, y + 4.0), (x + lean, y + 16.0)], 2.8, blade);
    p.line(&[(x - 0.4, y + 5.0), (x + lean - 0.6, y + 16.0)], 1.0, blade.light(0.7));
    let s = lean.signum();
    p.line(&[(x - 2.6, y + 4.6 + s), (x + 3.0, y + 4.0 - s)], 2.0, SUN.dark(0.1));
    p.line(&[(x, y + 4.0), (x - lean * 0.25, y + 1.0)], 2.2, WOOD);
}
fn book(p: P, x: f32, y: f32, c: C) {
    p.poly(&[(x, y + 1.0), (x - 8.5, y + 2.6), (x - 8.5, y + 13.0), (x, y + 11.4)], c);
    p.poly(&[(x, y + 1.0), (x + 8.5, y + 2.6), (x + 8.5, y + 13.0), (x, y + 11.4)], c.dark(0.2));
    p.poly(&[(x, y + 2.4), (x - 7.0, y + 4.0), (x - 7.0, y + 14.0), (x, y + 12.4)], PAPER);
    p.poly(&[(x, y + 2.4), (x + 7.0, y + 4.0), (x + 7.0, y + 14.0), (x, y + 12.4)], PAPER.dark(0.12));
    for k in 0..3 {
        let q = y + 6.0 + k as f32 * 2.2;
        p.line(&[(x - 5.4, q + 0.9), (x - 1.8, q)], 1.0, INK.a(0.6));
        p.line(&[(x + 1.8, q), (x + 5.4, q + 0.9)], 1.0, INK.a(0.6));
    }
}
fn coin(p: P, x: f32, y: f32, r: f32) {
    p.ellipse(x, y, r, r, ball(SUN));
    p.ellipse(x, y, r * 0.62, r * 0.62, SUN.dark(0.22));
    p.rect(x - 0.7, y - r * 0.4, x + 0.7, y + r * 0.4, SUN.light(0.5));
}
fn hill(p: P, x: f32, y: f32, w: f32, h: f32, c: C) {
    p.poly(&[(x - w, y), (x + w, y), (x + w * 0.28, y + h), (x - w * 0.2, y + h)], c);
    p.poly(&[(x - w, y), (x - w * 0.1, y), (x - w * 0.02, y + h * 0.5), (x - w * 0.2, y + h)], c.light(0.24));
}
fn star(p: P, x: f32, y: f32, r: f32, c: C) {
    let q: Vec<_> = (0..10)
        .map(|k| {
            let (a, d) = (std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0, if k % 2 == 0 { r } else { r * 0.48 });
            (x + a.cos() * d, y + a.sin() * d)
        })
        .collect();
    p.poly(&q, lit(c));
}
fn thermometer(p: P, x: f32, c: C, full: f32) {
    p.round(x - 2.2, 4.0, x + 2.2, 18.0, 2.2, PAPER);
    p.ellipse(x, 4.0, 3.8, 3.8, ball(c));
    p.rect(x - 0.9, 4.0, x + 0.9, 4.0 + full, c);
}
fn flakes(p: P, x: f32, y: f32, r: f32, c: C) {
    for k in 0..3 {
        let a = k as f32 * std::f32::consts::PI / 3.0 + std::f32::consts::FRAC_PI_2;
        p.line(&[(x - a.cos() * r, y - a.sin() * r), (x + a.cos() * r, y + a.sin() * r)], 1.7, c);
    }
}
fn bolt(p: P, x: f32, y: f32, s: f32, c: C) {
    p.poly(&[(x + 2.0 * s, y + 18.0 * s), (x - 5.4 * s, y + 8.0 * s), (x - 0.6 * s, y + 8.0 * s), (x - 2.6 * s, y), (x + 5.6 * s, y + 10.8 * s), (x + 1.0 * s, y + 10.8 * s), (x + 5.0 * s, y + 18.0 * s)], c);
    p.line(&[(x + 2.4 * s, y + 17.0 * s), (x - 3.6 * s, y + 9.0 * s)], 1.0, c.light(0.75));
}
fn cross(p: P, c: C) {
    p.line(&[(-7.0, 3.0), (7.0, 17.0)], 3.0, c);
    p.line(&[(-7.0, 17.0), (7.0, 3.0)], 3.0, c);
}
fn house(p: P, x: f32, y: f32, roof: C) {
    p.rect(x - 5.0, y, x + 5.0, y + 6.0, hex(0xd9b27c));
    p.rect(x - 1.4, y, x + 1.6, y + 4.4, WOOD.dark(0.4));
    p.poly(&[(x - 7.4, y + 5.4), (x + 7.4, y + 5.4), (x + 3.4, y + 11.6), (x - 3.4, y + 11.6)], lit(roof));
}
fn meteor(p: P, x: f32, y: f32, r: f32) {
    p.poly(&[(x - r * 0.4, y + r), (x + r * 2.2, y + r * 3.0), (x + r, y - r * 0.2)], FIRE);
    p.poly(&[(x, y + r), (x + r * 1.6, y + r * 2.1), (x + r, y)], SUN);
    p.ellipse(x, y, r, r, ball(EARTH.dark(0.3)));
}
fn hourglass(p: P, sand_down: bool) {
    p.poly(&[(-5.0, 16.0), (5.0, 16.0), (0.8, 10.0), (5.0, 4.0), (-5.0, 4.0), (-0.8, 10.0)], ICE);
    if sand_down {
        p.poly(&[(-4.4, 4.0), (4.4, 4.0), (0.0, 8.6)], SUN);
    } else {
        p.poly(&[(-4.0, 15.4), (4.0, 15.4), (0.0, 10.4)], SUN);
    }
    p.rect(-6.6, 16.0, 6.6, 18.4, WOOD);
    p.rect(-6.6, 1.6, 6.6, 4.0, WOOD.dark(0.2));
}
fn wheat(p: P, x: f32, c: C) {
    p.line(&[(x, 1.0), (x, 14.0)], 1.4, c.dark(0.25));
    for k in 0..4 {
        let y = 7.0 + k as f32 * 2.9;
        p.ellipse(x - 1.9, y, 1.6, 1.8, c.light(0.25));
        p.ellipse(x + 1.9, y, 1.6, 1.8, c);
    }
}
fn banner(p: P, x: f32, y: f32, c: C) {
    p.line(&[(x, y), (x, y + 17.0)], 2.0, WOOD.dark(0.2));
    p.poly(&[(x + 1.0, y + 17.0), (x + 11.0, y + 15.0), (x + 7.6, y + 12.0), (x + 11.0, y + 8.6), (x + 1.0, y + 8.0)], lit(c));
}
fn basket(p: P, c: C) {
    p.curve(&[(-6.0, 8.0), (-5.0, 18.0), (5.0, 18.0), (6.0, 8.0)], 1.8, c.dark(0.25));
    p.poly(&[(-7.6, 9.0), (7.6, 9.0), (5.4, 1.0), (-5.4, 1.0)], lit(c));
    for y in [3.0, 6.0] {
        p.line(&[(-6.4, y), (6.4, y)], 1.0, c.dark(0.36));
    }
    p.rect(-8.0, 8.0, 8.0, 10.0, c.light(0.2));
}
fn gift(p: P, c: C) {
    p.rect(-7.0, 1.0, 7.0, 10.0, lit(c));
    p.rect(-8.0, 9.0, 8.0, 13.0, c.light(0.2));
    p.rect(-1.4, 1.0, 1.4, 13.0, SUN);
    p.ellipse(-3.0, 15.0, 2.8, 1.8, SUN);
    p.ellipse(3.0, 15.0, 2.8, 1.8, SUN.dark(0.15));
}
fn egg(p: P, x: f32, c: C) {
    p.blob(&[(x - 5.6, 6.0), (x - 4.0, 13.0), (x, 18.6), (x + 4.0, 13.0), (x + 5.6, 6.0), (x + 3.0, 1.2), (x - 3.0, 1.2)], ball(c));
}
fn bag(p: P, x: f32, c: C) {
    p.blob(&[(x - 7.6, 4.0), (x - 5.0, 11.0), (x, 13.0), (x + 5.0, 11.0), (x + 7.6, 4.0), (x + 4.0, 0.6), (x - 4.0, 0.6)], ball(c));
    p.poly(&[(x - 3.4, 16.6), (x + 3.4, 16.6), (x + 1.8, 12.4), (x - 1.8, 12.4)], c);
    p.line(&[(x - 2.6, 12.4), (x + 2.6, 12.4)], 1.6, RED);
}
fn sprout(p: P, x: f32, y: f32) {
    p.line(&[(x, y), (x, y + 8.0)], 1.8, GREEN.dark(0.25));
    p.ellipse(x - 3.4, y + 9.0, 3.6, 2.2, GREEN.light(0.25));
    p.ellipse(x + 3.4, y + 10.4, 3.6, 2.2, GREEN);
}
fn ground(p: P, c: C) {
    p.rect(-9.0, 1.0, 9.0, 5.0, Fill::Down(c.light(0.2), c.dark(0.2)));
}
fn axe(p: P, x: f32) {
    p.line(&[(x - 3.0, 2.0), (x + 2.6, 17.0)], 2.2, WOOD);
    p.poly(&[(x + 0.6, 16.6), (x + 3.4, 9.6), (x + 8.6, 10.0), (x + 7.6, 16.6)], lit(STEEL));
}

/// A thing of the world drawn small enough for a button. Ores show what comes out of them.
pub fn resource(kind: usize) -> Pen {
    use super::nature::{SIZE, resource_at};
    if kind < 9 {
        let (w, h) = SIZE[kind];
        return resource_at(kind, 1, (20.0 / w.max(h)).min(super::pen::TILE_PX));
    }
    let c = [hex(0xc96f3c), hex(0x3a3444), hex(0xe58a4a), hex(0xb9cbd2), SUN, hex(0xb07cf0)][kind - 9];
    let mut pen = Pen::with_scale(20.0, 20.0, 1.0, 1.0);
    let p = &mut pen;
    p.blob(&[(-9.0, 1.0), (-8.0, 7.0), (-3.0, 10.0), (5.0, 9.0), (9.0, 4.0), (8.6, 1.0)], lit(STONE.dark(0.1)));
    if kind == 14 {
        for (x, y, r) in [(-4.0, 8.0, 3.0), (4.4, 7.0, 3.0), (0.0, 11.0, 4.4)] {
            p.poly(&[(x - r, y + r * 0.4), (x, y + r * 1.8), (x + r, y + r * 0.4), (x, y - r * 1.2)], c);
            p.poly(&[(x - r, y + r * 0.4), (x, y + r * 1.8), (x, y - r * 1.2)], c.light(0.4));
        }
    } else {
        for (x, y, r) in [(-4.6, 5.4, 3.2), (4.4, 4.8, 3.2), (0.0, 10.4, 4.6)] {
            p.poly(&[(x - r, y), (x - r * 0.4, y + r), (x + r * 0.7, y + r * 0.8), (x + r, y - r * 0.3), (x + r * 0.2, y - r)], lit(c));
        }
    }
    pen.outline();
    pen
}

pub fn building(kind: usize, people: usize) -> Pen {
    let (w, h) = super::buildings::SIZE[kind];
    super::buildings::building_at(kind, 1, people, 0, (19.0 / w.max(h)).min(super::pen::TILE_PX))
}

pub fn being(kind: usize, box_px: f32) -> Pen {
    let (w, h) = super::beings::SIZE[kind];
    super::beings::being_at(kind, 0, (box_px / w.max(h)).floor())
}

/// The icon with this name, or `None` when the thing has a picture in the world.
pub fn icon(id: &str) -> Option<Pen> {
    let mut pen = Pen::with_scale(20.0, 20.0, 1.0, 1.0);
    let p = &mut pen;
    match id {
        // ---- drawers
        "terreno" => {
            hill(p, 2.0, 1.0, 8.0, 16.0, STONE);
            p.poly(&[(-0.4, 13.0), (4.6, 17.0), (5.4, 12.4), (3.4, 13.4), (2.0, 11.4)], C(1.0, 1.0, 1.0, 1.0));
            hill(p, -4.6, 1.0, 5.4, 9.0, GREEN);
        }
        "bioma" => {
            p.rect(-9.0, 1.0, 9.0, 6.0, lit(WATER));
            p.blob(&[(-8.0, 5.0), (-3.0, 8.6), (4.0, 8.6), (8.6, 5.0), (3.0, 3.4), (-4.0, 3.4)], hex(0xefd08a));
            p.line(&[(1.0, 6.0), (0.0, 14.0)], 2.0, WOOD);
            for (x, y) in [(-6.0, 13.0), (-3.6, 17.4), (4.4, 17.0), (6.4, 12.6)] {
                p.curve(&[(0.0, 14.4), (x * 0.5, y + 1.4), (x, y)], 2.4, GREEN);
            }
        }
        "natureza" => {
            p.blob(&[(-7.0, 3.0), (-7.6, 12.0), (0.0, 17.0), (9.0, 18.0), (8.0, 9.0), (3.0, 2.6)], lit(GREEN));
            p.line(&[(-9.0, 1.4), (5.0, 14.6)], 1.6, GREEN.light(0.55));
            p.line(&[(-2.6, 7.4), (-3.4, 12.0)], 1.0, GREEN.light(0.5));
            p.line(&[(0.6, 10.4), (5.4, 9.4)], 1.0, GREEN.light(0.5));
        }
        "vida" => {
            let c = hex(0x8a5a3c);
            p.blob(&[(-5.6, 3.6), (-4.4, 8.4), (0.0, 10.8), (4.4, 8.4), (5.6, 3.6), (2.6, 1.2), (0.0, 2.4), (-2.6, 1.2)], ball(c));
            for (x, y) in [(-7.2, 10.0), (-3.0, 15.0), (3.0, 15.0), (7.2, 10.0)] {
                p.ellipse(x, y, 2.1, 2.7, ball(c));
            }
        }
        "construcao" => {
            p.line(&[(-6.0, 2.0), (3.0, 12.0)], 2.8, WOOD);
            p.poly(&[(-2.6, 13.6), (3.8, 19.0), (9.6, 12.6), (6.8, 10.0), (3.8, 12.4), (0.6, 9.6)], lit(STEEL));
        }
        "destruicao" | "raio" => bolt(p, 0.0, 1.0, 1.0, SUN),
        "reino" | "coroar" => crown(p, 0.0, 4.0, SUN),
        "saber" => book(p, 0.0, 2.0, RED),
        // ---- ground
        "elevar" => {
            hill(p, 0.0, 1.0, 9.0, 8.0, EARTH);
            arrow(p, 0.0, 13.6, true, GREEN);
        }
        "rebaixar" => {
            p.poly(&[(-9.0, 1.0), (9.0, 1.0), (9.0, 9.0), (5.0, 9.0), (2.6, 4.4), (-2.6, 4.4), (-5.0, 9.0), (-9.0, 9.0)], lit(EARTH));
            arrow(p, 0.0, 13.0, false, RED);
        }
        "agua" => drop(p, 0.0, 1.0, 6.0, WATER),
        "planicie" => {
            ground(p, GREEN);
            for x in [-6.0, -2.0, 2.0, 6.0] {
                p.poly(&[(x - 1.4, 4.0), (x + 1.4, 4.0), (x + 1.0, 11.0 + x.abs() * 0.4)], GREEN.light(0.2));
            }
        }
        "deserto" => {
            p.blob(&[(-9.6, 1.0), (-5.0, 7.0), (1.0, 5.0), (5.0, 11.0), (9.6, 3.0), (9.0, 0.6)], lit(hex(0xeec074)));
            sun(p, -4.0, 14.0, 2.4, SUN);
        }
        "montanha" => {
            hill(p, 0.0, 1.0, 9.0, 17.0, STONE);
            p.poly(&[(-3.4, 13.0), (-1.8, 18.0), (2.5, 18.0), (4.4, 12.4), (2.0, 14.0), (0.0, 11.6), (-1.6, 14.0)], C(1.0, 1.0, 1.0, 1.0));
        }
        "lava" => {
            hill(p, 0.0, 1.0, 9.0, 11.0, hex(0x5a4048));
            p.poly(&[(-2.0, 12.0), (2.8, 12.0), (1.6, 7.0), (4.0, 1.0), (-1.0, 1.0), (-0.6, 7.0)], FIRE);
            p.line(&[(0.4, 12.0), (0.6, 6.0), (1.6, 2.0)], 1.4, SUN);
            for (x, y) in [(-3.0, 15.4), (3.6, 16.0), (0.4, 17.4)] {
                p.ellipse(x, y, 1.4, 1.4, FIRE);
            }
        }
        "neve" | "nevasca" => {
            cloud(p, 0.0, 9.0, hex(0xe9f1f8));
            for (x, y) in [(-5.0, 5.0), (0.0, 3.4), (5.0, 5.4)] {
                p.ellipse(x, y, 1.6, 1.6, C(1.0, 1.0, 1.0, 1.0));
            }
        }
        "pantano" => {
            p.ellipse(0.0, 4.4, 9.0, 3.6, hex(0x5d7a4a));
            p.ellipse(-1.0, 4.8, 5.4, 1.8, hex(0x86a35e));
            for (x, h) in [(-4.0, 13.0), (0.6, 17.0), (5.0, 12.0)] {
                p.line(&[(x, 5.0), (x, h)], 1.4, GREEN.dark(0.2));
                p.round(x - 1.5, h - 1.0, x + 1.5, h + 3.0, 1.4, WOOD);
            }
        }
        "limpar" => {
            p.line(&[(3.0, 8.0), (8.0, 18.0)], 2.2, WOOD);
            p.poly(&[(-1.0, 9.6), (5.0, 6.6), (2.0, 0.8), (-8.6, 2.0)], lit(SUN));
            for x in [-5.0, -2.4, 0.4] {
                p.line(&[(x, 2.0), (x * 0.3 + 1.6, 7.4)], 1.0, SUN.dark(0.4));
            }
        }
        "nivelar" => {
            ground(p, EARTH);
            p.rect(-9.0, 7.0, 9.0, 11.0, lit(WOOD));
            p.round(-3.0, 7.6, 3.0, 10.6, 1.4, SICK);
            p.rect(-0.6, 8.0, 0.8, 10.4, INK);
        }
        "erodir" => {
            hill(p, -2.0, 1.0, 7.0, 14.0, EARTH);
            for (x, y, r) in [(5.0, 9.0, 1.6), (7.4, 5.0, 2.0), (4.8, 2.4, 1.6)] {
                p.ellipse(x, y, r, r, ball(STONE));
            }
        }
        "ilha" => {
            p.rect(-9.4, 1.0, 9.4, 5.0, WATER);
            p.blob(&[(-7.0, 4.0), (-4.0, 9.0), (3.0, 9.4), (7.6, 4.0), (0.0, 3.0)], lit(hex(0xf0d28c)));
            p.blob(&[(-4.4, 8.0), (-1.4, 13.0), (3.0, 12.0), (4.4, 7.6)], lit(GREEN));
            arrow(p, 0.0, 16.0, true, GREEN.dark(0.2));
        }
        "depressao" => {
            p.ellipse(0.0, 6.0, 9.4, 5.4, lit(EARTH));
            p.ellipse(0.0, 6.6, 6.4, 3.4, WATER.dark(0.2));
            arrow(p, 0.0, 14.0, false, RED);
        }
        "umedecer" => {
            drop(p, -4.0, 5.0, 3.4, WATER);
            drop(p, 4.4, 1.0, 4.2, WATER);
        }
        "ressecar" | "bioma_terra_rachada" => {
            p.round(-9.0, 1.0, 9.0, 14.0, 2.0, lit(hex(0xcf9a62)));
            for q in [[(-9.0, 9.0), (-3.0, 7.0), (0.0, 14.0)], [(-3.0, 7.0), (-1.0, 3.0), (-3.0, 1.0)], [(-1.0, 3.0), (5.0, 6.0), (9.0, 4.0)]] {
                p.line(&q, 1.6, INK.a(0.85));
            }
        }
        "aquecer" => {
            thermometer(p, -3.0, RED, 11.0);
            flame(p, 5.4, 3.0, 0.72);
        }
        "resfriar" => {
            thermometer(p, -4.0, WATER, 4.0);
            flakes(p, 5.0, 11.0, 4.4, WATER);
        }
        "pavimentar" | "despavimentar" => {
            p.poly(&[(-8.0, 1.0), (8.0, 1.0), (3.4, 18.0), (-3.4, 18.0)], lit(hex(0xc79a62)));
            for (y, w) in [(2.6, 1.6), (8.0, 1.2), (13.0, 0.9)] {
                p.rect(-w, y, w, y + 3.0, PAPER);
            }
            if id == "despavimentar" {
                cross(p, RED);
            }
        }
        // ---- sky and nature
        "chuva" => {
            cloud(p, 0.0, 9.0, hex(0xa7b6cc));
            for x in [-5.0, 0.0, 5.0] {
                p.line(&[(x + 1.0, 7.0), (x - 0.6, 2.4)], 2.0, WATER);
            }
        }
        "nublar" => cloud(p, 0.0, 5.0, hex(0xeff4f9)),
        "dissipar" => {
            sun(p, 1.6, 11.4, 4.6, SUN);
            p.ellipse(-5.6, 4.0, 3.4, 2.4, hex(0xeff4f9));
            p.ellipse(-2.4, 4.8, 3.0, 2.8, hex(0xeff4f9));
        }
        "virar_vento" => {
            let c = hex(0x9fd0e6);
            p.curve(&[(-9.0, 12.0), (2.0, 12.0), (7.6, 13.0), (5.4, 17.8), (2.0, 16.0)], 2.2, c);
            p.curve(&[(-9.0, 8.0), (4.0, 8.0), (9.4, 7.0), (7.0, 2.4), (4.0, 4.4)], 2.2, c.dark(0.12));
            p.line(&[(-8.0, 4.0), (0.0, 4.0)], 2.2, c.light(0.2));
        }
        "apagar_fogo" => {
            flame(p, -3.4, 1.0, 0.85);
            drop(p, 4.8, 3.0, 4.4, WATER);
        }
        "desmatar" => axe(p, -2.0),
        "capim" => {
            for (x, t, h) in [(-6.0, -8.6, 11.0), (-3.0, -4.4, 16.0), (0.0, 1.0, 18.0), (3.0, 5.4, 15.0), (6.0, 9.0, 10.0)] {
                p.poly(&[(x - 1.8, 1.0), (x + 1.8, 1.0), (t, h)], if x < 0.0 { GREEN.light(0.22) } else { GREEN });
            }
        }
        "estiagem" => {
            sun(p, 0.0, 12.0, 4.2, SUN);
            p.rect(-9.0, 1.0, 9.0, 4.0, hex(0xcf9a62));
            p.line(&[(-3.0, 4.0), (-1.0, 1.0)], 1.2, INK);
            p.line(&[(4.0, 4.0), (3.0, 1.0)], 1.2, INK);
        }
        // ---- life
        "curar" => {
            heart(p, 0.0, 2.0, 1.45, RED);
            p.rect(-1.4, 6.0, 1.4, 13.0, PAPER);
            p.rect(-3.6, 8.2, 3.6, 11.0, PAPER);
        }
        "aldeia" => {
            house(p, -2.0, 1.0, hex(0xc8703a));
            banner(p, 6.0, 1.0, WATER);
        }
        "fertilizar" => {
            p.blob(&[(-9.0, 1.0), (-5.0, 5.6), (5.0, 5.6), (9.0, 1.0)], EARTH.dark(0.2));
            sprout(p, 0.0, 5.0);
        }
        "mutar" => {
            for k in 0..9 {
                let y = 1.6 + k as f32 * 2.0;
                let a = (y * 0.42).sin() * 5.4;
                p.line(&[(-a, y), (a, y)], 1.0, STEEL);
                p.ellipse(a, y, 1.7, 1.4, PINK);
                p.ellipse(-a, y, 1.7, 1.4, WATER);
            }
        }
        "domesticar" => {
            p.curve(&[(-5.0, 1.0), (-8.0, 10.0), (-4.0, 18.0), (0.0, 18.4), (4.0, 18.0), (8.0, 10.0), (5.0, 1.0)], 4.0, STEEL.dark(0.12));
            for (x, y) in [(-5.8, 6.0), (-5.0, 12.0), (5.0, 12.0), (5.8, 6.0)] {
                p.ellipse(x, y, 0.8, 0.8, INK);
            }
        }
        "converter" => {
            person(p, -5.4, 1.0, WATER);
            person(p, 5.4, 1.0, RED);
            p.line(&[(-3.0, 17.4), (3.0, 17.4)], 1.8, SUN);
            p.poly(&[(2.4, 19.6), (2.4, 15.0), (6.0, 17.4)], SUN);
        }
        "envelhecer" => hourglass(p, true),
        "rejuvenescer" => {
            hourglass(p, false);
            star(p, 6.4, 6.0, 4.0, SICK);
        }
        "dom_gordo" => {
            p.ellipse(0.0, 9.0, 9.0, 7.6, ball(PINK));
            for x in [-6.0, 6.0] {
                p.poly(&[(x - 2.4, 14.0), (x + 2.4, 14.0), (x * 1.15, 18.6)], PINK.dark(0.1));
                p.ellipse(x * 0.6, 11.4, 1.1, 1.3, INK);
            }
            p.ellipse(0.0, 7.4, 3.6, 2.6, PINK.dark(0.18));
            p.ellipse(-1.4, 7.4, 0.8, 1.0, INK);
            p.ellipse(1.4, 7.4, 0.8, 1.0, INK);
        }
        "saciar" => {
            p.line(&[(-8.0, 2.6), (-2.0, 8.0)], 2.6, PAPER);
            p.ellipse(-8.0, 3.8, 1.6, 1.6, PAPER);
            p.ellipse(-6.6, 1.8, 1.6, 1.6, PAPER);
            p.ellipse(2.4, 11.0, 6.4, 6.2, ball(hex(0xb5632f)));
        }
        "esfomear" | "fome_geral" => {
            p.ellipse(0.0, 7.0, 9.4, 3.0, WOOD.dark(0.1));
            p.poly(&[(-9.0, 7.0), (9.0, 7.0), (5.0, 1.0), (-5.0, 1.0)], lit(WOOD));
            p.ellipse(0.0, 7.6, 7.0, 1.8, INK);
            p.line(&[(-2.0, 12.0), (2.0, 18.0)], 2.0, RED);
            p.line(&[(2.0, 12.0), (-2.0, 18.0)], 2.0, RED);
        }
        "enfurecer" | "odio" => {
            p.ellipse(0.0, 9.0, 8.4, 8.0, ball(RED));
            p.line(&[(-6.0, 13.0), (-1.6, 10.6)], 1.8, INK);
            p.line(&[(6.0, 13.0), (1.6, 10.6)], 1.8, INK);
            p.ellipse(-3.4, 9.0, 1.2, 1.4, INK);
            p.ellipse(3.4, 9.0, 1.2, 1.4, INK);
            p.rect(-3.6, 3.6, 3.6, 6.0, PAPER);
        }
        "acalmar" => {
            p.ellipse(0.0, 9.0, 8.4, 8.0, ball(hex(0x8fcbe0)));
            p.line(&[(-5.4, 9.6), (-2.0, 9.6)], 1.6, INK);
            p.line(&[(5.4, 9.6), (2.0, 9.6)], 1.6, INK);
            p.curve(&[(-3.4, 6.0), (0.0, 3.4), (3.4, 6.0)], 1.6, INK);
        }
        "fecundar" => {
            heart(p, -3.4, 5.0, 1.0, PINK);
            heart(p, 4.4, 1.0, 0.86, RED);
        }
        "estancar" => {
            heart(p, 0.0, 2.0, 1.45, PINK);
            p.line(&[(-9.0, 2.6), (9.0, 17.0)], 2.6, INK);
        }
        "dom_covarde" => {
            let c = hex(0xf5d64a);
            p.ellipse(0.0, 7.0, 7.6, 6.4, ball(c));
            p.ellipse(1.0, 13.4, 4.6, 4.4, ball(c));
            p.poly(&[(5.0, 14.4), (9.4, 13.0), (5.0, 11.6)], FIRE);
            p.ellipse(2.6, 14.4, 1.0, 1.3, INK);
            p.ellipse(-3.0, 7.0, 3.4, 2.6, c.dark(0.2));
        }
        "espantar" => {
            p.blob(&[(-7.0, 1.0), (-7.0, 13.0), (0.0, 19.0), (7.0, 13.0), (7.0, 1.0), (3.4, 4.0), (0.0, 1.0), (-3.4, 4.0)], lit(hex(0xeef1f8)));
            p.ellipse(-2.6, 11.0, 1.4, 2.0, INK);
            p.ellipse(2.6, 11.0, 1.4, 2.0, INK);
            p.ellipse(0.0, 6.6, 1.4, 1.6, INK);
        }
        // ---- gifts
        "dom_forte" => {
            p.rect(-6.0, 8.0, 6.0, 11.0, STEEL);
            for s in [-1.0, 1.0] {
                p.rect(s * 7.0 - 2.0, 3.4, s * 7.0 + 2.0, 15.6, lit(STONE.dark(0.25)));
            }
        }
        "dom_franzino" => {
            p.blob(&[(-6.0, 5.0), (-6.0, 12.0), (1.0, 18.6), (7.6, 18.6), (6.4, 11.0), (0.0, 5.0)], lit(hex(0xdfe7f2)));
            p.line(&[(-8.0, 1.0), (5.0, 16.0)], 1.4, STONE);
        }
        "dom_agil" => {
            p.poly(&[(-9.0, 5.0), (-7.0, 12.0), (9.0, 18.0), (6.0, 12.6), (8.0, 12.0), (4.0, 8.6), (6.0, 7.4), (0.0, 4.0)], lit(hex(0xf4f7fc)));
            p.line(&[(-6.0, 8.0), (6.0, 15.0)], 1.2, WATER);
        }
        "dom_lento" => {
            p.ellipse(5.8, 4.2, 3.0, 2.4, GREEN);
            p.ellipse(-4.6, 2.4, 2.0, 1.6, GREEN);
            p.ellipse(2.0, 2.4, 2.0, 1.6, GREEN);
            p.poly(&[(-8.0, 3.4), (4.6, 3.4), (3.0, 10.4), (-2.0, 12.8), (-6.4, 10.0)], ball(hex(0x7c6238)));
            p.ellipse(7.0, 5.0, 0.7, 0.7, INK);
        }
        "dom_magro" => {
            p.line(&[(-5.0, 5.0), (5.0, 14.0)], 3.0, PAPER);
            for (x, y) in [(-7.0, 5.6), (-5.0, 3.0), (5.0, 16.4), (7.0, 13.6)] {
                p.ellipse(x, y, 2.2, 2.2, PAPER);
            }
        }
        "dom_robusto" => {
            p.poly(&[(-7.6, 17.0), (0.0, 19.0), (7.6, 17.0), (7.0, 8.0), (0.0, 1.0), (-7.0, 8.0)], lit(WATER.dark(0.1)));
            p.poly(&[(-1.6, 18.0), (1.6, 18.0), (1.6, 3.6), (0.0, 2.0), (-1.6, 3.6)], PAPER);
        }
        "dom_doentio" | "praga" | "pestilencia" => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
                p.line(&[(a.cos() * 4.0, 10.0 + a.sin() * 4.0), (a.cos() * 8.0, 10.0 + a.sin() * 8.0)], 1.6, SICK.dark(0.3));
                p.ellipse(a.cos() * 8.0, 10.0 + a.sin() * 8.0, 1.4, 1.4, SICK);
            }
            p.ellipse(0.0, 10.0, 5.4, 5.4, ball(SICK));
            p.ellipse(-1.6, 11.4, 1.2, 1.2, SICK.dark(0.5));
            p.ellipse(2.0, 8.6, 1.4, 1.4, SICK.dark(0.5));
            if id == "pestilencia" {
                skull(p, 0.0, 3.0, PAPER);
            }
        }
        "dom_sabio" | "sabedoria" => {
            book(p, 0.0, 0.0, PLUM);
            star(p, 0.0, 15.4, 4.2, SUN);
        }
        "dom_tolo" | "ignorancia" => {
            p.poly(&[(-6.0, 4.0), (6.0, 4.0), (1.0, 19.0)], lit(PAPER));
            p.ellipse(0.0, 4.0, 8.0, 2.6, PAPER.dark(0.1));
            p.line(&[(-1.4, 11.4), (2.4, 11.4)], 1.4, RED);
            p.line(&[(1.0, 11.0), (0.0, 7.4)], 1.4, RED);
        }
        "dom_ganancioso" => {
            bag(p, 0.0, hex(0xb98b4e));
            coin(p, 0.0, 5.6, 3.0);
        }
        "dom_generoso" | "presente" => gift(p, RED),
        "dom_destemido" => sword(p, -4.0, 0.0, 8.0, STEEL),
        "dom_belo" => {
            p.line(&[(0.0, 1.0), (0.0, 10.0)], 1.8, GREEN);
            p.ellipse(3.0, 4.0, 3.0, 1.6, GREEN);
            for k in 0..5 {
                let a = k as f32 * 1.2566 + 0.3;
                p.ellipse(a.cos() * 3.8, 13.0 + a.sin() * 3.8, 2.8, 2.8, PINK);
            }
            p.ellipse(0.0, 13.0, 2.2, 2.2, SUN);
        }
        "dom_feio" => {
            p.ellipse(0.0, 7.0, 8.6, 6.0, ball(hex(0x7f9a48)));
            for x in [-4.6, 4.6] {
                p.ellipse(x, 13.0, 2.8, 2.8, hex(0x7f9a48));
                p.ellipse(x, 13.4, 1.4, 1.4, INK);
            }
            p.curve(&[(-5.0, 6.4), (0.0, 3.4), (5.0, 6.4)], 1.4, INK);
            p.ellipse(-1.6, 10.0, 0.9, 0.9, SICK);
        }
        "dom_fertil" => egg(p, 0.0, hex(0xf6e8cf)),
        "dom_esteril" => {
            egg(p, 0.0, hex(0xd8d0c4));
            p.line(&[(-5.0, 10.0), (-2.0, 12.6), (0.0, 9.4), (2.4, 12.4), (5.0, 9.6)], 1.6, INK);
        }
        "dom_imortal" => {
            p.ellipse(0.0, 14.0, 4.6, 5.0, SUN);
            p.rect(-1.6, 1.0, 1.6, 10.0, SUN.dark(0.1));
            p.rect(-7.0, 6.6, 7.0, 9.6, lit(SUN));
            p.ellipse(0.0, 14.2, 1.9, 2.4, INK);
        }
        // ---- works
        "demolir" => {
            p.line(&[(-7.0, 1.6), (1.0, 11.0)], 2.6, WOOD);
            p.poly(&[(-3.6, 13.0), (3.0, 19.0), (8.6, 12.6), (2.0, 7.0)], lit(STONE.dark(0.15)));
            for (x, y) in [(6.0, 3.0), (3.4, 1.8), (8.4, 5.6)] {
                p.rect(x - 1.0, y - 1.0, x + 1.0, y + 1.0, EARTH);
            }
        }
        "arruinar" => {
            p.poly(&[(-8.0, 1.0), (-8.0, 15.0), (-6.0, 13.0), (-4.0, 17.0), (-2.4, 12.0), (-2.4, 1.0)], lit(STONE));
            p.poly(&[(2.0, 1.0), (2.0, 8.0), (4.0, 6.6), (6.0, 10.0), (8.0, 7.6), (8.0, 1.0)], lit(STONE.dark(0.1)));
            p.rect(-2.4, 1.0, 2.0, 3.0, STONE.dark(0.3));
        }
        // ---- destruction
        "fogo" => flame(p, 0.0, 1.0, 1.2),
        "meteoro" => meteor(p, -3.0, 6.0, 4.6),
        "chuva_de_meteoros" => {
            meteor(p, 1.0, 13.0, 2.6);
            meteor(p, -6.0, 8.4, 2.4);
            meteor(p, 1.6, 4.0, 2.8);
        }
        "bomba" => {
            p.ellipse(-1.0, 7.0, 7.0, 6.6, ball(hex(0x453a56)));
            p.rect(1.6, 12.0, 5.6, 15.0, STONE);
            p.curve(&[(3.6, 15.0), (5.0, 18.4), (8.0, 17.4)], 1.4, WOOD);
            star(p, 8.0, 17.0, 3.0, SUN);
        }
        "terremoto" => {
            p.round(-9.0, 2.0, 9.0, 13.0, 1.4, lit(EARTH));
            p.poly(&[(-2.0, 13.0), (3.6, 13.0), (0.4, 9.6), (3.0, 7.6), (-0.6, 2.0), (-2.2, 2.0), (0.0, 7.0), (-2.6, 9.0)], INK);
            p.line(&[(-8.0, 16.4), (-4.0, 16.4)], 1.6, RED);
            p.line(&[(4.0, 16.4), (8.0, 16.4)], 1.6, RED);
        }
        "tsunami" => {
            p.blob(&[(-9.6, 1.0), (-8.0, 10.0), (-1.0, 18.0), (7.0, 16.0), (8.0, 10.6), (3.6, 13.0), (1.4, 9.0), (4.0, 4.0), (9.6, 1.0)], lit(WATER));
            p.curve(&[(-4.0, 14.0), (2.0, 18.0), (8.0, 13.0)], 1.8, C(1.0, 1.0, 1.0, 1.0));
        }
        "tornado" => {
            for (y, w, x) in [(17.0, 8.6, 0.0), (13.4, 6.6, 1.0), (10.0, 4.8, -0.6), (6.6, 3.2, 0.8), (3.4, 1.8, 0.0)] {
                p.ellipse(x, y, w, 2.0, Fill::Side(hex(0xe2e8f0), hex(0x8e97aa)));
            }
        }
        "abismo" => {
            p.ellipse(0.0, 8.0, 9.6, 7.0, lit(EARTH));
            p.ellipse(0.0, 8.6, 7.4, 5.2, hex(0x5a3a30));
            p.ellipse(0.0, 8.0, 5.6, 3.8, hex(0x150d20));
        }
        "era_do_gelo" => flakes(p, 0.0, 10.0, 8.4, hex(0x8fd0ef)),
        "desertificar" => {
            p.rect(-9.0, 1.0, 9.0, 5.0, hex(0xe8bb6c));
            p.round(-1.8, 4.0, 1.8, 17.0, 1.8, lit(GREEN));
            p.line(&[(1.6, 8.0), (5.4, 8.0), (5.4, 12.6)], 2.4, GREEN);
            p.line(&[(-1.6, 10.0), (-5.2, 10.0), (-5.2, 14.0)], 2.4, GREEN.light(0.14));
        }
        "queimada" => {
            p.line(&[(-4.0, 1.0), (-4.0, 8.0)], 2.2, WOOD.dark(0.3));
            p.poly(&[(-9.0, 6.0), (1.0, 6.0), (-4.0, 18.0)], GREEN.dark(0.25));
            flame(p, 3.8, 1.0, 0.98);
        }
        "bomba_atomica" => {
            p.poly(&[(-5.0, 14.0), (-6.4, 19.0), (6.4, 19.0), (5.0, 14.0)], SUN.dark(0.1));
            p.ellipse(0.0, 8.6, 5.6, 7.6, ball(hex(0x62745c)));
            p.rect(-5.4, 9.0, 5.4, 12.0, SUN);
            for x in [-4.4, -0.8, 2.8] {
                p.poly(&[(x, 9.0), (x + 1.8, 9.0), (x + 0.6, 12.0), (x - 1.2, 12.0)], INK);
            }
        }
        "buraco_negro" => {
            p.ellipse(0.0, 9.6, 9.8, 4.0, hex(0xe8703a));
            p.ellipse(0.0, 9.6, 8.6, 2.8, SUN);
            p.ellipse(0.0, 9.8, 5.8, 5.8, hex(0xfff1cf));
            p.ellipse(0.0, 9.8, 4.8, 4.8, hex(0x120820));
            p.curve(&[(-9.0, 9.0), (0.0, 5.4), (9.0, 9.0)], 1.8, SUN);
        }
        "raio_orbital" => {
            p.rect(-2.6, 3.0, 2.6, 19.6, hex(0x58b8f0));
            p.rect(-1.2, 3.0, 1.2, 19.6, hex(0xf4fbff));
            p.ellipse(0.0, 3.2, 8.0, 2.8, FIRE);
            p.ellipse(0.0, 3.4, 5.2, 1.7, SUN);
            for x in [-7.0, 7.0] {
                p.rect(x - 0.9, 7.0, x + 0.9, 8.8, SUN);
            }
        }
        "vulcao_novo" => {
            hill(p, 0.0, 1.0, 9.6, 9.0, hex(0x6d5560));
            p.poly(&[(-2.0, 10.0), (2.8, 10.0), (1.8, 6.0), (3.0, 3.0), (-0.4, 4.6)], FIRE);
            p.ellipse(0.4, 10.0, 2.6, 1.2, SUN);
            p.line(&[(-3.6, 13.0), (-5.6, 16.4)], 2.0, FIRE);
            p.line(&[(0.4, 13.4), (0.4, 18.6)], 2.0, SUN);
            p.line(&[(4.4, 13.0), (6.6, 16.0)], 2.0, FIRE);
        }
        "chuva_acida" => {
            cloud(p, 0.0, 10.0, hex(0x93b04e));
            for (x, y) in [(-5.0, 4.0), (0.0, 1.0), (5.0, 4.0)] {
                drop(p, x, y, 1.7, SICK);
            }
        }
        "granizo" => {
            cloud(p, 0.0, 10.0, hex(0xa9bbd4));
            for (x, y, r) in [(-5.4, 6.0, 1.8), (-1.4, 2.6, 2.3), (3.0, 6.6, 1.6), (6.2, 2.8, 2.0)] {
                p.ellipse(x, y, r, r, ball(ICE));
            }
        }
        "tempestade" => {
            bolt(p, -3.4, 0.0, 0.56, SUN);
            bolt(p, 4.4, 1.6, 0.48, SUN);
            cloud(p, 0.0, 10.4, hex(0x5a5f80));
        }
        "gafanhotos" => {
            p.line(&[(3.4, 6.0), (6.4, 13.0), (9.0, 2.0)], 1.8, GREEN.dark(0.2));
            p.ellipse(-0.4, 7.4, 7.4, 2.9, lit(SICK));
            p.ellipse(-6.6, 9.4, 3.0, 3.2, ball(SICK));
            p.ellipse(-7.6, 10.2, 1.0, 1.2, INK);
            p.line(&[(-7.4, 12.4), (-4.4, 17.6)], 1.2, INK);
            p.poly(&[(-3.0, 9.0), (8.6, 9.6), (3.0, 12.4)], PAPER.dark(0.1));
            p.line(&[(-3.4, 5.0), (-4.6, 1.4)], 1.5, GREEN.dark(0.2));
            p.line(&[(0.0, 4.8), (0.0, 1.4)], 1.5, GREEN.dark(0.2));
        }
        "horda" => {
            p.ellipse(0.0, 1.8, 9.4, 2.6, EARTH.dark(0.2));
            for (x, h) in [(-5.4, 9.0), (0.6, 14.0), (6.0, 8.0)] {
                p.line(&[(x, 1.6), (x, h)], 3.0, SICK.dark(0.12));
                for k in [-1.8, 0.0, 1.8] {
                    p.line(&[(x + k * 0.6, h), (x + k, h + 3.4)], 1.3, SICK);
                }
            }
        }
        "dizimar" => skull(p, 0.0, 2.0, PAPER),
        "arrasar" => {
            house(p, 0.0, 1.0, hex(0x7a4636));
            flame(p, 1.0, 8.0, 0.74);
        }
        "apagar_reino" => {
            crown(p, 0.0, 4.0, STONE);
            p.line(&[(1.0, 17.0), (-1.6, 11.0), (1.8, 8.0), (-0.6, 3.0)], 2.0, INK);
        }
        "maldicao" => {
            star(p, 0.0, 9.6, 9.6, PLUM);
            p.ellipse(0.0, 9.6, 3.0, 2.0, PAPER);
            p.ellipse(0.0, 9.6, 1.1, 1.8, INK);
        }
        // ---- realms
        "iluminar" => {
            p.round(-2.6, 1.0, 2.6, 5.0, 1.0, STONE);
            p.ellipse(0.0, 11.4, 6.6, 6.6, ball(SUN));
            p.line(&[(-1.6, 6.0), (-2.0, 11.0), (0.0, 9.6), (2.0, 11.0), (1.6, 6.0)], 1.2, FIRE);
        }
        "revoltar" => {
            p.line(&[(0.0, 1.0), (0.0, 11.0)], 2.2, WOOD);
            p.line(&[(-5.0, 18.0), (-5.0, 11.6), (5.0, 11.6), (5.0, 18.0)], 2.2, STEEL.dark(0.1));
            p.line(&[(0.0, 11.0), (0.0, 18.4)], 2.2, STEEL.dark(0.1));
        }
        "revelar" | "ver" => {
            p.poly(&[(-9.4, 9.6), (-4.0, 15.0), (4.0, 15.0), (9.4, 9.6), (4.0, 4.4), (-4.0, 4.4)], lit(PAPER));
            p.ellipse(0.0, 9.6, 3.8, 4.2, ball(WATER));
            p.ellipse(0.0, 9.6, 1.6, 1.9, INK);
        }
        "tregua" => banner(p, -5.0, 1.0, hex(0xf4f7fc)),
        "inspirar" => {
            p.poly(&[(-8.0, 8.0), (-8.0, 12.0), (3.0, 17.0), (3.0, 3.0)], lit(SUN));
            p.ellipse(3.0, 10.0, 2.4, 7.0, SUN.dark(0.2));
            p.line(&[(7.0, 10.0), (9.4, 10.0)], 1.6, RED);
            p.line(&[(6.6, 14.6), (8.8, 16.4)], 1.6, RED);
            p.line(&[(6.6, 5.4), (8.8, 3.6)], 1.6, RED);
        }
        "enriquecer" => {
            coin(p, -3.4, 5.6, 4.6);
            coin(p, 4.4, 6.4, 4.6);
            coin(p, 0.4, 13.4, 4.8);
        }
        "confiscar" => {
            bag(p, 0.0, hex(0xb98b4e));
            arrow(p, 5.6, 9.0, false, RED);
        }
        "desanimar" => {
            p.ellipse(0.0, 9.0, 8.4, 8.0, ball(hex(0x8d9bc0)));
            p.ellipse(-3.4, 10.4, 1.2, 1.4, INK);
            p.ellipse(3.4, 10.4, 1.2, 1.4, INK);
            p.curve(&[(-3.6, 4.6), (0.0, 7.8), (3.6, 4.6)], 1.6, INK);
            p.ellipse(4.6, 7.0, 1.2, 1.8, WATER);
        }
        "expandir" | "retrair" => {
            banner(p, -2.0, 2.0, if id == "expandir" { GREEN } else { STONE });
            let out = if id == "expandir" { 1.0 } else { -1.0 };
            for s in [-1.0, 1.0] {
                let x = s * 7.6;
                p.poly(&[(x - 1.6 * s * out, 6.4), (x - 1.6 * s * out, 0.8), (x + 2.0 * s * out, 3.6)], if out > 0.0 { SUN } else { RED });
            }
        }
        "novo_cla" => {
            p.poly(&[(-7.6, 17.0), (7.6, 17.0), (7.0, 7.0), (0.0, 1.0), (-7.0, 7.0)], lit(PLUM));
            p.poly(&[(0.0, 17.0), (7.6, 17.0), (7.0, 7.0), (0.0, 1.0)], SUN);
            star(p, 0.0, 10.6, 4.4, PAPER);
        }
        "unir" => {
            for (x, c) in [(-3.6, SUN), (3.6, WATER)] {
                p.ellipse(x, 10.0, 6.0, 6.0, lit(c));
                p.ellipse(x, 10.0, 3.2, 3.2, hex(0xe8f1f5));
            }
            p.line(&[(-0.6, 13.6), (1.6, 11.0)], 2.6, SUN);
        }
        "separar" => {
            for (x, c, d) in [(-5.0, SUN, -1.0), (5.0, WATER, 1.0)] {
                p.ellipse(x, 10.0 + d, 4.8, 4.8, lit(c));
                p.ellipse(x, 10.0 + d, 2.4, 2.4, hex(0xe8f1f5));
            }
            p.line(&[(-1.6, 18.0), (1.0, 10.0), (-1.4, 9.0), (1.4, 1.6)], 1.8, RED);
        }
        "guerra_geral" | "guerras" => {
            sword(p, 6.0, 0.6, -12.0, STEEL);
            sword(p, -6.0, 0.6, 12.0, STEEL);
        }
        "povoar_vila" | "reinos_povo" => {
            person(p, -5.4, 2.0, GREEN);
            person(p, 5.4, 2.0, RED);
            person(p, 0.0, 0.6, WATER);
        }
        // ---- knowledge
        "esquecer" => {
            book(p, 0.0, 2.0, STONE);
            p.line(&[(-8.0, 3.0), (8.0, 16.0)], 2.8, RED);
        }
        "ensinar_coleta" => {
            basket(p, WOOD.light(0.15));
            for x in [-4.0, 0.0, 4.0] {
                p.ellipse(x, 11.0, 2.2, 2.2, ball(RED));
            }
        }
        "ensinar_caca" => {
            p.line(&[(-7.0, 1.6), (4.0, 13.0)], 2.0, WOOD);
            p.poly(&[(1.6, 13.4), (8.8, 18.8), (4.8, 10.6)], lit(STEEL));
        }
        "ensinar_abrigo" => {
            p.poly(&[(-9.0, 1.0), (9.0, 1.0), (1.0, 16.0), (-1.0, 16.0)], lit(hex(0xc8955a)));
            p.poly(&[(-3.0, 1.0), (3.0, 1.0), (0.0, 10.0)], INK);
            p.line(&[(-2.6, 18.6), (1.0, 15.0)], 1.4, WOOD);
            p.line(&[(2.6, 18.6), (-1.0, 15.0)], 1.4, WOOD);
        }
        "ensinar_agricultura" => {
            wheat(p, -4.0, SUN);
            wheat(p, 4.0, SUN.dark(0.08));
        }
        "ensinar_cestaria" => basket(p, hex(0xd9ab5e)),
        "ensinar_arco_e_flecha" => {
            p.curve(&[(-3.0, 1.0), (7.0, 4.0), (7.0, 16.0), (-3.0, 19.0)], 2.2, WOOD);
            p.line(&[(-3.0, 1.0), (-3.0, 19.0)], 1.0, PAPER);
            p.line(&[(-8.0, 10.0), (6.0, 10.0)], 1.4, WOOD.light(0.3));
            p.poly(&[(5.0, 12.4), (5.0, 7.6), (9.6, 10.0)], STEEL);
        }
        "ensinar_carpintaria" => {
            p.poly(&[(-9.0, 5.0), (4.0, 7.0), (4.0, 13.0), (-9.0, 8.6)], lit(STEEL));
            for k in 0..5 {
                let x = -8.0 + k as f32 * 2.5;
                p.poly(&[(x, 5.4), (x + 2.4, 5.8), (x + 1.2, 3.4)], STEEL.dark(0.2));
            }
            p.round(3.0, 5.0, 9.4, 14.0, 2.4, lit(WOOD));
            p.round(5.0, 7.4, 7.4, 11.6, 1.0, INK);
        }
        "ensinar_fermentacao" => {
            p.curve(&[(4.0, 4.0), (9.0, 5.0), (9.0, 12.0), (4.0, 12.0)], 2.2, WOOD);
            p.rect(-6.0, 1.0, 5.0, 14.0, lit(SUN.dark(0.12)));
            p.rect(-6.0, 3.0, 5.0, 4.6, WOOD.dark(0.2));
            for x in [-5.0, -1.4, 2.6] {
                p.ellipse(x, 14.6, 3.0, 2.6, PAPER);
            }
        }
        "ensinar_alvenaria" => {
            for (r, y) in [(0, 1.0), (1, 6.0), (0, 11.0)] {
                for k in 0..3 {
                    let x = -9.0 + k as f32 * 6.4 - if r == 1 { 3.0 } else { 0.0 };
                    let (a, b) = (x.max(-9.0), (x + 5.6).min(9.0));
                    if b > a {
                        p.rect(a, y, b, y + 4.2, lit(hex(0xbf6a45)));
                    }
                }
            }
        }
        "ensinar_moagem" => {
            p.ellipse(0.0, 5.0, 9.0, 3.8, STONE.dark(0.2));
            p.ellipse(0.0, 9.6, 8.0, 3.6, STONE.dark(0.05));
            p.rect(-8.0, 7.4, 8.0, 10.0, STONE.dark(0.05));
            p.ellipse(0.0, 11.4, 8.0, 3.6, lit(STONE.light(0.2)));
            p.ellipse(0.0, 11.4, 2.0, 1.0, INK);
            p.line(&[(6.0, 12.0), (6.0, 17.4)], 2.0, WOOD);
        }
        "ensinar_metalurgia" => {
            for (x, y) in [(-4.4, 2.0), (4.4, 2.0), (0.0, 8.6)] {
                p.poly(&[(x - 4.6, y), (x + 4.6, y), (x + 3.0, y + 5.4), (x - 3.0, y + 5.4)], lit(hex(0xd98a3e)));
                p.rect(x - 2.6, y + 4.0, x + 2.6, y + 5.4, hex(0xf6bd76));
            }
        }
        "ensinar_navegacao" => {
            p.rect(-0.9, 5.0, 0.9, 19.0, WOOD);
            p.poly(&[(-1.4, 7.0), (-1.4, 18.0), (-8.0, 7.0)], PAPER);
            p.poly(&[(1.6, 7.0), (1.6, 16.0), (7.6, 7.0)], PAPER.dark(0.12));
            p.poly(&[(-9.0, 5.6), (9.0, 5.6), (6.0, 1.0), (-6.0, 1.0)], lit(WOOD));
        }
        "ensinar_escrita" => {
            p.poly(&[(-8.0, 1.0), (4.0, 1.0), (4.0, 13.0), (-8.0, 13.0)], PAPER);
            for y in [4.0, 7.0, 10.0] {
                p.line(&[(-6.0, y), (1.6, y)], 1.0, INK.a(0.7));
            }
            p.poly(&[(0.0, 4.0), (3.0, 13.0), (9.0, 19.0), (8.6, 11.0)], lit(WATER));
        }
        "ensinar_moeda" => coin(p, 0.0, 9.6, 8.4),
        "ensinar_cantaria" => {
            p.rect(-7.0, 1.0, 7.0, 4.0, STONE.light(0.3));
            p.rect(-4.6, 4.0, 4.6, 15.0, Fill::Side(STONE.light(0.6), STONE));
            for x in [-2.0, 1.4] {
                p.line(&[(x, 4.6), (x, 14.4)], 1.0, STONE.dark(0.15));
            }
            p.rect(-7.0, 15.0, 7.0, 18.4, STONE.light(0.45));
        }
        "ensinar_aco" => {
            p.poly(&[(-9.0, 13.0), (8.6, 13.0), (4.0, 8.6), (2.6, 5.0), (6.0, 2.0), (-6.0, 2.0), (-2.6, 5.0), (-4.0, 8.6)], lit(STEEL.dark(0.25)));
            star(p, 3.0, 16.4, 3.0, SUN);
        }
        "ensinar_banca" => {
            p.round(-9.0, 1.0, 9.0, 9.0, 1.0, lit(WOOD));
            p.round(-9.0, 8.0, 9.0, 15.0, 3.0, lit(WOOD.light(0.15)));
            p.rect(-9.0, 7.6, 9.0, 9.4, SUN.dark(0.1));
            p.rect(-1.8, 5.0, 1.8, 10.0, SUN);
            p.rect(-0.6, 6.2, 0.6, 8.0, INK);
        }
        // ---- the interface itself
        "populacao" => person(p, 0.0, 2.0, WATER),
        "reinos" => banner(p, -5.0, 1.0, RED),
        "mundo" => {
            p.ellipse(0.0, 10.0, 8.6, 8.6, ball(WATER));
            p.blob(&[(-7.0, 12.0), (-3.0, 17.0), (1.0, 14.0), (-2.0, 10.0), (-4.0, 7.0)], GREEN);
            p.blob(&[(2.0, 9.0), (7.4, 11.0), (6.0, 5.0), (2.4, 3.6)], GREEN);
        }
        "opcoes" => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                p.line(&[(a.cos() * 4.0, 10.0 + a.sin() * 4.0), (a.cos() * 7.6, 10.0 + a.sin() * 7.6)], 3.6, STEEL.dark(0.18));
            }
            p.ellipse(0.0, 10.0, 6.0, 6.0, ball(STEEL));
            p.ellipse(0.0, 10.0, 2.4, 2.4, INK);
        }
        "salvar" => {
            p.round(-8.0, 1.6, 8.0, 17.6, 1.0, lit(WATER));
            p.rect(-4.6, 11.6, 4.6, 17.6, STEEL);
            p.rect(1.0, 12.8, 3.0, 16.6, INK);
            p.rect(-5.4, 1.6, 5.4, 8.6, PAPER);
        }
        "abrir" => {
            p.poly(&[(-9.0, 3.0), (-9.0, 16.0), (-3.0, 16.0), (-1.4, 14.0), (7.0, 14.0), (7.0, 3.0)], SUN.dark(0.25));
            p.poly(&[(-9.0, 2.0), (-5.6, 11.0), (9.6, 11.0), (6.6, 2.0)], lit(SUN));
        }
        "apagar" => {
            p.poly(&[(-6.0, 13.0), (6.0, 13.0), (5.0, 1.0), (-5.0, 1.0)], lit(STEEL.dark(0.2)));
            p.rect(-8.0, 13.0, 8.0, 15.4, STEEL);
            p.rect(-2.6, 15.4, 2.6, 17.4, STEEL.dark(0.2));
            for x in [-2.6, 0.0, 2.6] {
                p.line(&[(x, 3.0), (x, 11.0)], 1.0, INK.a(0.8));
            }
        }
        "cadeado" => {
            p.curve(&[(-4.4, 9.0), (-5.0, 18.6), (5.0, 18.6), (4.4, 9.0)], 2.4, STEEL);
            p.round(-7.0, 1.0, 7.0, 11.0, 1.4, lit(STONE));
            p.rect(-0.9, 4.0, 0.9, 8.0, INK);
        }
        "som" => {
            p.poly(&[(-8.6, 7.0), (-8.6, 13.0), (-5.0, 13.0), (0.0, 18.0), (0.0, 2.0), (-5.0, 7.0)], lit(STEEL.dark(0.1)));
            p.curve(&[(3.0, 14.0), (5.6, 10.0), (3.0, 6.0)], 1.8, WATER);
            p.curve(&[(6.0, 17.0), (10.4, 10.0), (6.0, 3.0)], 1.8, WATER);
        }
        "primavera" => {
            for k in 0..5 {
                let a = k as f32 * 1.2566 + 0.3;
                p.ellipse(a.cos() * 5.0, 10.0 + a.sin() * 5.0, 3.8, 3.8, PINK.light(0.2));
            }
            p.ellipse(0.0, 10.0, 3.0, 3.0, SUN);
        }
        "verao" => sun(p, 0.0, 10.0, 5.0, SUN),
        "outono" => {
            p.blob(&[(-7.0, 3.0), (-7.6, 12.0), (0.0, 17.0), (9.0, 18.0), (8.0, 9.0), (3.0, 2.6)], lit(hex(0xe07a2a)));
            p.line(&[(-9.0, 1.4), (5.0, 14.6)], 1.6, hex(0x8a3a14));
        }
        "inverno" => flakes(p, 0.0, 10.0, 8.0, hex(0x8fd0ef)),
        _ => return None,
    }
    pen.outline();
    Some(pen)
}

/// Every name `icon` knows, for the sheet and the tests.
pub const ALL: &[&str] = &[
    "terreno", "bioma", "natureza", "vida", "construcao", "destruicao", "reino", "saber", "elevar", "rebaixar", "agua", "planicie", "deserto", "montanha", "lava", "neve", "pantano", "limpar", "nivelar",
    "erodir", "ilha", "depressao", "umedecer", "ressecar", "aquecer", "resfriar", "pavimentar", "despavimentar", "chuva", "nublar", "dissipar", "virar_vento", "apagar_fogo", "desmatar", "capim", "estiagem",
    "curar", "aldeia", "fertilizar", "mutar", "domesticar", "converter", "envelhecer", "rejuvenescer", "saciar", "esfomear", "enfurecer", "acalmar", "fecundar", "estancar", "espantar", "dom_forte",
    "dom_franzino", "dom_agil", "dom_lento", "dom_gordo", "dom_covarde", "dom_magro", "dom_robusto", "dom_doentio", "dom_sabio", "dom_tolo", "dom_ganancioso", "dom_generoso", "dom_destemido", "dom_belo", "dom_feio", "dom_fertil",
    "dom_esteril", "dom_imortal", "demolir", "arruinar", "fogo", "meteoro", "chuva_de_meteoros", "bomba", "bomba_atomica", "buraco_negro", "raio_orbital", "vulcao_novo", "chuva_acida", "granizo", "tempestade", "gafanhotos", "horda", "terremoto", "tsunami", "tornado", "abismo", "era_do_gelo", "desertificar", "queimada",
    "pestilencia", "dizimar", "arrasar", "apagar_reino", "maldicao", "iluminar", "revoltar", "revelar", "tregua", "inspirar", "enriquecer", "confiscar", "desanimar", "expandir", "retrair", "novo_cla",
    "unir", "separar", "guerra_geral", "povoar_vila", "esquecer", "ensinar_coleta", "ensinar_caca", "ensinar_abrigo", "ensinar_agricultura", "ensinar_cestaria", "ensinar_arco_e_flecha",
    "ensinar_carpintaria", "ensinar_fermentacao", "ensinar_alvenaria", "ensinar_moagem", "ensinar_metalurgia", "ensinar_navegacao", "ensinar_escrita", "ensinar_moeda", "ensinar_cantaria", "ensinar_aco",
    "ensinar_banca", "populacao", "reinos", "mundo", "opcoes", "salvar", "abrir", "apagar", "cadeado", "som", "primavera", "verao", "outono", "inverno",
];

/// The little signs over a head: fight, fright, sickness, soldier.
pub fn badge(kind: usize) -> Pen {
    const SIGNS: [&[&str]; 4] = [
        &["w...w", ".w.w.", "..w..", "ow.wo", ".o.o."],
        &["yy", "yy", "yy", "..", "yy"],
        &[".gg.", "gGgg", "gGgg", ".gg."],
        &["r..", "rRr", "r..", "b.."],
    ];
    let mut p = Pen::from_rows(SIGNS[kind], |k| {
        Some(hex(match k {
            b'w' => 0xf3f6f7,
            b'o' => 0xd8913a,
            b'y' => 0xffe05a,
            b'g' => 0x78b83c,
            b'G' => 0xc8ec7a,
            b'r' => 0xf2b530,
            b'R' => 0xffe07a,
            b'b' => 0x8a5b3c,
            _ => return None,
        }))
    });
    p.outline();
    p
}

/// Foam around what stands in the water.
pub fn ripple(frame: usize) -> Pen {
    const RINGS: [&[&str]; 2] = [&["..ww..ww..", "w........w", "..www..w.."], &["...ww.w...", ".w......w.", "..ww.www.."]];
    Pen::from_rows(RINGS[frame], |k| (k == b'w').then(|| hex(0xe4f8f6)))
}
