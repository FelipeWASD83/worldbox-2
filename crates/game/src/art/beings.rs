//! People and animals, always looking to the right; the drawing mirrors them. Every one is written pixel by pixel in
//! letters, in parts: the body, the head and what moves. A letter is a tone; the palette of each species says which.

use super::pen::{C, Fill, Pen, Ramp, TILE_PX, hex};
use sim::data::equipment as e;
use sim::data::species as sp;

/// The pictures of one body, in this order.
pub mod frame {
    pub const STAND: usize = 0;
    /// Breathing out: what is above the hips comes down one pixel.
    pub const BREATHE: usize = 1;
    /// Four steps, up to 5. The third of flight and swimming too.
    pub const WALK: usize = 2;
    /// The arm goes back, or the animal gathers itself.
    pub const WIND: usize = 6;
    pub const STRIKE: usize = 7;
    /// Lying down.
    pub const REST: usize = 8;
}
pub const FRAMES: usize = 9;
/// How many different faces each people has.
pub const FACES: usize = 3;

/// What a person has on besides the clothes: 1 to 7 are the trades of the simulation.
pub mod dress {
    pub const FARMER: usize = 1;
    pub const WOODCUTTER: usize = 2;
    pub const MINER: usize = 3;
    pub const BUILDER: usize = 4;
    pub const SMITH: usize = 5;
    pub const MERCHANT: usize = 6;
    pub const SCHOLAR: usize = 7;
    pub const LEADER: usize = 8;
}

/// The face of whoever has this place in the list of the living: the same on the map and in the panels.
pub fn face_of(slot: u32) -> usize {
    (slot.wrapping_mul(2654435761) >> 16) as usize % FACES
}

/// What someone puts on for what they do.
pub fn dress_of(species: usize, leader: bool, soldier: bool, trade: u8) -> usize {
    if leader {
        dress::LEADER
    } else if soldier || species == sim::data::species::ZOMBIE {
        0
    } else {
        trade.into()
    }
}

/// Width and height in tiles on the map.
pub const SIZE: [(f32, f32); 38] = [
    PERSON, PERSON, (0.95, 1.1), (1.15, 1.4), (0.75, 0.75), (1.1, 0.95), (1.25, 1.45), (1.2, 0.9), (0.75, 0.95), (1.35, 1.0), (1.25, 0.85),
    (1.6, 1.25), (1.6, 1.05), (1.1, 0.6), (0.85, 0.55), (1.7, 0.95), (0.95, 0.75), (3.6, 2.8), (1.6, 1.1), PERSON,
    PERSON, (0.95, 1.15), (1.05, 1.3), (0.95, 1.2), (1.05, 1.35), (1.05, 1.25),
    (0.9, 0.95), (1.7, 1.25), (1.75, 1.45), (2.1, 1.55), (1.7, 1.55), (1.8, 1.25), (1.15, 1.05), (2.2, 0.75), (1.1, 0.7), (2.4, 1.0), (1.15, 0.75), (1.6, 1.25),
];
const PERSON: (f32, f32) = (0.95, 1.25);

/// Main colour of each species: a dot when the map is far, and the counts of the interface.
pub const COLOUR: [u32; 38] = [
    0x4a8be0, 0x45b568, 0xdb8a3a, 0x7fae4c, 0xe6d9c4, 0xfaf4e8, 0xb8763e, 0x6b4f3c, 0x2b3240, 0x7a828c, 0xe0752e, 0x6a4b38, 0xef9a35, 0x8bac47,
    0x9fd8ea, 0x6d8293, 0x4f8ddb, 0xc93b35, 0x6d4a7c, 0x7da05f, 0x48a0a4, 0x938b8d, 0x659c96, 0x90a051, 0x62b25a, 0xad9c43,
    0xc8703a, 0xf0e7da, 0xb46e40, 0x929aa6, 0xd6a35e, 0xe8b056, 0x9e6c4a, 0x70904e, 0xa0a84a, 0x5478a4, 0xe6663c, 0xe6ecf2,
];

const INK: C = hex(0x1d1626);

pub fn is_person(species: usize) -> bool {
    species < 4 || (sp::ZOMBIE..=sp::DWARF_ORC).contains(&species)
}

pub fn being(kind: usize, frame: usize) -> Pen {
    being_at(kind, frame, TILE_PX)
}

/// The same drawing with fewer pixels per tile, for portraits and buttons.
pub fn being_at(species: usize, frame: usize, px: f32) -> Pen {
    let p = if is_person(species) { person(species, 0, frame, 0) } else { animal(species, frame) };
    let mut p = if px < TILE_PX { p.shrunk(px) } else { p };
    p.outline();
    p
}

/// One person of a people: `face` from 0 to `FACES`, `dress` as in the module of that name.
pub fn someone(species: usize, face: usize, frame: usize, dress: usize) -> Pen {
    let mut p = person(species, face, frame, dress);
    p.outline();
    p
}

fn letter(ramp: &Ramp, second: &Ramp, k: u8) -> Option<C> {
    Some(match k {
        b'0'..=b'5' => ramp.0[(k - b'0') as usize],
        b'A'..=b'F' => second.0[(k - b'A') as usize],
        b'x' => INK,
        b'w' => hex(0xffffff),
        b'v' => hex(0xd5dfeb),
        b'k' => hex(0x33201f),
        b'n' => hex(0xe58a84),
        b'o' => hex(0xf6a32c),
        b'q' => hex(0xc9741c),
        b'y' => hex(0xecd6a6),
        b'z' => hex(0xb69a6c),
        b'r' => hex(0xe0483b),
        _ => return None,
    })
}

/// A canvas in pixels: x from the middle, y up from the ground.
pub(super) struct Board {
    pub(super) p: Pen,
    half: i32,
    tall: i32,
}

impl Board {
    pub(super) fn new(w: i32, h: i32) -> Self {
        Self { p: Pen::new(w as f32 / TILE_PX, h as f32 / TILE_PX), half: w / 2, tall: h }
    }
    /// Rows with their lower left corner at a point.
    pub(super) fn put(&mut self, x: i32, up: i32, rows: &[&str], c: &impl Fn(u8) -> Option<C>) {
        self.p.stamp(self.half + x, self.tall - up - rows.len() as i32, rows, c);
    }
    pub(super) fn dot(&mut self, x: i32, up: i32, c: C) {
        self.p.dot(self.half + x + 1, self.tall - up, c);
    }
}

// Animals

/// A leg of an animal: where its left side is, whether it is on the far side and which half of the step it takes.
type Leg = (i32, bool, bool);

/// Four beats: ahead, lifted, back, under. The two halves of the step are always opposite.
fn stride(f: usize, half: bool) -> (i32, i32) {
    if !(frame::WALK..frame::WIND).contains(&f) {
        return match f {
            frame::STRIKE => (if half { 2 } else { -2 }, 0),
            _ => (0, 0),
        };
    }
    [(2, 0), (0, 0), (-2, 0), (0, 1)][(f - frame::WALK + if half { 2 } else { 0 }) % 4]
}

#[allow(clippy::too_many_arguments)]
fn legs(b: &mut Board, f: usize, all: &[Leg], long: i32, wide: i32, near: C, far: C, hoof: C) {
    if f == frame::REST {
        return;
    }
    let mut order = all.to_vec();
    order.sort_by_key(|l| !l.1);
    for (x, behind, half) in order {
        let (dx, lift) = stride(f, half);
        let c = if behind { far } else { near };
        for k in 0..long {
            // the foot takes the whole step and the hip none
            let at = x + (dx * (long - k) + if dx < 0 { -long / 2 } else { long / 2 }) / long;
            for i in 0..wide {
                let tone = if k < 1 + (long > 5) as i32 { if behind { hoof.dark(0.3) } else { hoof } } else if i == 0 && !behind && wide > 2 { c.light(0.16) } else { c };
                b.dot(at + i, k + lift, tone);
            }
        }
    }
}

/// How far the body is from its place: x ahead and y up.
fn sway(f: usize, long: i32) -> (i32, i32) {
    match f {
        frame::BREATHE => (0, 0),
        3 | 5 => (0, 1),
        frame::WIND => (-1, -1),
        frame::STRIKE => (2, 0),
        frame::REST => (0, 1 - long),
        _ => (0, 0),
    }
}

fn animal(species: usize, f: usize) -> Pen {
    let r = Ramp::new;
    let resting = f == frame::REST;
    let nod = (f == frame::BREATHE) as i32;
    match species {
        sp::RABBIT => {
            let ramp = r([0x5c4a44, 0x8c735f, 0xb39a7e, 0xd4bf9f, 0xebdcc0, 0xfcf4e0]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(18, 16);
            let up = [0, 0, 1, 3, 2, 0, 0, 2, 0][f];
            let ears: &[&str] = if (3..5).contains(&f) || resting {
                &[".344444.", "34nnn44.", ".3333444"]
            } else {
                &["..44.44.", ".454.454", ".4n4.4n4", ".34n44n4", "..34434."]
            };
            b.put(-2, 8 + up - nod, ears, &c);
            b.put(-6, 1 + up, &["..34455......", ".3445555.....", "334445555555.", "w34444555444.", "ww3344444443.", ".w233333333.."], &c);
            b.put(0, 3 + up - nod, &[".344455..", "34444x55.", "34444x55n", ".3444555w", "..33444.."], &c);
            if up > 1 {
                b.put(-7, up - 1, &["334....33.", "34......44"], &c);
            } else {
                b.put(-5, up, &[".34443..443.", ".444444.4444"], &c);
            }
            b.p
        }
        sp::SHEEP => {
            let wool = r([0x8b8399, 0xb3abb4, 0xd6cec9, 0xefe8da, 0xfbf7ec, 0xffffff]);
            let dark = r([0x2a2430, 0x3b323c, 0x51454c, 0x6c5b5d, 0x8a7672, 0xa89288]);
            let c = |k| letter(&wool, &dark, k);
            let mut b = Board::new(24, 18);
            let (dx, dy) = sway(f, 4);
            legs(&mut b, f, &[(-6, false, false), (-4, true, true), (2, false, true), (4, true, false)], 5, 2, dark.0[2], dark.0[1], dark.0[0]);
            b.put(
                -9 + dx,
                4 + dy,
                &["...4554..55.....", "..455554555544..", ".45545555455554.", ".44455545554555.", "3445554455554444", "3444555544555444", "3344455555544443", ".334444555444433", ".233444444344432", "..2233343333332.", "...122222222221."],
                &c,
            );
            b.put(4 + dx, 7 + dy - nod * 2, &[".4555...", "455554..", "4454DEE.", "BCCDDxED", ".BCCDDDE", "..BCDDDD", "...BCCC."], &c);
            b.p
        }
        sp::DEER => {
            let ramp = r([0x4b2c28, 0x73432f, 0x99603a, 0xbd8049, 0xd89f61, 0xefc48a]);
            let pale = r([0x8d7565, 0xb79c82, 0xd9c3a4, 0xf1e2c8, 0xfdf6e6, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(26, 28);
            let (dx, dy) = sway(f, 7);
            legs(&mut b, f, &[(-9, false, false), (-6, true, true), (1, false, true), (4, true, false)], 8, 2, ramp.0[2], ramp.0[1], ramp.0[0]);
            b.put(
                -11 + dx,
                7 + dy,
                &[".DE34444455444444", "DEE444E4454E44444", "DED34444E4444E443", ".D3334E444444443.", "..33334444E44433.", "..222BCCCCCC3332.", "...22.BCCCC.222.."],
                &c,
            );
            b.put(
                1 + dx,
                10 + dy - nod,
                &["y...y.y..y.", "y.y.y.y..y.", ".yy.yy.yyy.", "..yyz.yyz..", "....z..z...", ".33.z44z...", "..34444455.", "...344x4555", "...3444444k", "...344433D.", "...44443...", "..344443...", ".3344443...", ".334444...."],
                &c,
            );
            b.p
        }
        sp::BOAR => {
            let ramp = r([0x241a20, 0x3c2a2a, 0x573d35, 0x735444, 0x917056, 0xb39270]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(24, 17);
            let (dx, dy) = sway(f, 4);
            legs(&mut b, f, &[(-7, false, false), (-5, true, true), (1, false, true), (3, true, false)], 5, 3, ramp.0[2], ramp.0[1], ramp.0[0]);
            b.put(
                -10 + dx,
                4 + dy,
                &["....0.0.0.0.....", "...0101010101...", "..11343434341...", ".13444554444431.", "0344445544444433", "1334444444444443", "0333444444444433", ".233334444433332", ".223333333333322", "..2222222222222."],
                &c,
            );
            b.put(2 + dx, 4 + dy - nod, &[".22.........", ".233.44.....", "..344444....", ".33444x44...", ".334444444..", "..33444444nn", "..2333w4w4nk", "...2223w33nn", "......222..."], &c);
            b.dot(-11 + dx, 9 + dy, ramp.0[1]);
            b.dot(-12 + dx, 8 + dy + nod, ramp.0[1]);
            b.p
        }
        sp::PENGUIN => {
            let ramp = r([0x141826, 0x20273a, 0x2f3950, 0x43506c, 0x5f7090, 0x8798b4]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(16, 18);
            let lean = match f { 2 => 1, 4 => -1, frame::STRIKE => 2, _ => 0 };
            let (l, q) = match f { 2 => (1, 0), 4 => (0, 1), _ => (0, 0) };
            let low = if resting { 0 } else { 1 };
            b.put(-4, l, &["ooo.", "oqoo"], &c);
            b.put(1, q, &["ooo.", "oqoo"], &c);
            b.put(-5, low, &["..23333332..", ".233wwwwww2.", ".23wwwwwwww.", "223wwwwwwww1", "223wwwwwwww1", "123wwwwwwwv1", ".22wwwwwwvv.", ".12vwwwwvv..", "..1vvvvvv..."], &c);
            b.put(-4 + lean, 9 + low - nod, &["..3443...", ".344443..", ".34wwx4..", "234wwxwoo", "23wwwwoqo", "233wwww3."], &c);
            let flap: &[&str] = if matches!(f, 3 | 5 | frame::STRIKE) { &["..32", ".321", "321.", "21.."] } else { &["33", "32", "32", "21", "1."] };
            b.put(if flap.len() == 4 { -8 } else { -5 }, 4 + low, flap, &c);
            b.p
        }
        sp::WOLF | sp::FOX => {
            let wolf = species == sp::WOLF;
            let ramp = if wolf { r([0x2f3142, 0x4c5163, 0x6b7280, 0x8b939c, 0xaab1b5, 0xced1cd]) } else { r([0x5a2420, 0x8c3a22, 0xbb5626, 0xe07a30, 0xf49c48, 0xffc478]) };
            let pale = if wolf { r([0x777c8c, 0x9ba0aa, 0xbec2c6, 0xdadcda, 0xf0f0ea, 0xffffff]) } else { r([0xa37a68, 0xc7a48c, 0xe6cdb2, 0xf9ebd6, 0xfffaf0, 0xffffff]) };
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(32, 20);
            let long = if wolf { 7 } else { 5 };
            let (dx, dy) = sway(f, long);
            legs(&mut b, f, &[(-8, false, false), (-5, true, true), (2, false, true), (5, true, false)], long + 1, 2, ramp.0[if wolf { 3 } else { 2 }], ramp.0[1], ramp.0[if wolf { 2 } else { 0 }]);
            let wag = match f { 3 | 5 | frame::BREATHE => 1, _ => 0 };
            let tail: &[&str] = if wolf { &["....333", "..34443", ".34443.", "D3443..", "DE3....", ".E....."] } else { &["....3333.", "..344443.", ".34445543", "D34444433", "EED33333.", ".EEDD...."] };
            b.put(-8 - tail[0].len() as i32 + 1 + dx, long - 1 + dy + wag, tail, &c);
            b.put(
                -9 + dx,
                long + dy,
                &["..3444444444444..", ".344444555554444.", "33444445555544444", "33344444444444443", ".3334444444444333", "..DDD23333333DD..", "....DDDDDDDDD...."],
                &c,
            );
            b.put(
                4 + dx,
                long + 2 + dy - nod,
                &["..2..3.....", "..23.34....", "..2n434....", "..344444...", ".3344x444..", ".33444DEEkk", ".3344DEEEE.", ".334DDDE...", "..33DD....."],
                &c,
            );
            b.p
        }
        sp::BEAR | sp::POLAR_BEAR => {
            let brown = species == sp::BEAR;
            let ramp = if brown { r([0x2a1a1e, 0x442c28, 0x614134, 0x7f5a43, 0x9d7655, 0xbf9a72]) } else { r([0x66788f, 0x92a4ba, 0xb9c8d6, 0xdce5ec, 0xf1f5f7, 0xffffff]) };
            let pale = if brown { r([0x6b4a3a, 0x93694c, 0xb98f69, 0xd9b48b, 0xf0d6b0, 0xffffff]) } else { r([0x8496aa, 0xacbccb, 0xcfdae3, 0xeaf0f3, 0xfbfcfc, 0xffffff]) };
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(34, 25);
            let (dx, dy) = sway(f, 6);
            legs(&mut b, f, &[(-11, false, false), (-6, true, true), (0, false, true), (5, true, false)], 7, 4, ramp.0[3], ramp.0[1], ramp.0[1]);
            b.put(
                -13 + dx,
                5 + dy,
                &["....334444444......", "..3344455555444....", ".334444555555444...", ".3344444555554444..", "334444444555444444.", "334444444444444444.", "2333444444444444443", "2333344444444444433", "2233333444444433333", ".223333333333333332", ".222233333333333322", "..22222222222222222"],
                &c,
            );
            b.put(
                3 + dx,
                9 + dy - nod,
                &[".33...33....", "3243.3423...", ".34444444...", "3444455444..", "34444x4444..", "344444DEEEkk", ".34444DEEEEk", ".33344CDEEE.", "..3333CCDD..", "...3333....."],
                &c,
            );
            b.p
        }
        sp::TIGER => {
            let ramp = r([0x6b2c1c, 0x9e4a1e, 0xcf6e22, 0xf0932f, 0xfdb24c, 0xffd684]);
            let pale = r([0xa8806a, 0xcda78a, 0xe8cfb2, 0xfbebd4, 0xfffaf0, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(36, 21);
            let (dx, dy) = sway(f, 5);
            legs(&mut b, f, &[(-9, false, false), (-6, true, true), (3, false, true), (6, true, false)], 6, 3, ramp.0[3], ramp.0[1], pale.0[3]);
            let tail: &[&str] = if matches!(f, 3 | 5 | frame::BREATHE) { &["kk....", "k4....", ".k4...", ".34k..", "..3443", "...333"] } else { &[".kk...", ".4k...", ".k4...", ".34k..", "..3443", "...333"] };
            b.put(-16 + dx, 8 + dy, tail, &c);
            b.put(
                -12 + dx,
                5 + dy,
                &["..34k4455k455k44...", ".344k4455k455k4444.", "3344kk444kk44k44444", "334k444k444k444k444", "33k4444k444k444k443", ".3k444k444k4444k433", ".33DD4kDD44DDDk333.", "..DDDDDDDDDDDDDD..."],
                &c,
            );
            b.put(
                4 + dx,
                7 + dy - nod,
                &[".33...33...", "3Dk3.3kD3..", ".344k4k44..", "34k4k4k444.", "3k44444444.", "34k44x44x4.", ".3444DDnD4.", "3kk4DEEkEE.", ".334DEkkkE.", "..33CDDDD.."],
                &c,
            );
            b.p
        }
        sp::SNAKE => {
            let ramp = r([0x2c4423, 0x456428, 0x64862f, 0x89ab3e, 0xb1cd58, 0xdbe98a]);
            let mut b = Board::new(24, 12);
            let c = |k| letter(&ramp, &ramp, k);
            let t = match f { 2..=5 => (f - 2) as f32 * std::f32::consts::FRAC_PI_2, _ => 0.6 };
            let raised = matches!(f, frame::WIND | frame::STRIKE);
            for k in (0..36).rev() {
                let u = k as f32 / 35.0;
                let x = -9.0 + u * if raised { 12.0 } else { 15.0 };
                let y = 2.4 + (u * 11.0 - t).sin() * 1.9 * (1.0 - (u - 0.4).abs() * 0.8);
                let thick = if u < 0.18 { 1 } else { 3 };
                for j in 0..thick {
                    let tone = [2, 4, if k % 5 < 2 { 1 } else { 3 }][(j as usize).min(2)];
                    b.dot(x.round() as i32, y.round() as i32 - 1 + j, ramp.0[tone]);
                }
            }
            let (hx, hy) = match f { frame::WIND => (0, 5), frame::STRIKE => (6, 3), frame::REST => (5, 1), _ => (5, 3 + ((11.0 - t).sin() > 0.4) as i32) };
            if raised {
                b.put(hx.min(3), 2, &["34", "34", "34", "44"], &c);
            }
            b.put(hx, hy, &[".3445.", "344x55", "334443", ".2333."], &c);
            if !matches!(f, 0 | 3 | frame::REST) {
                b.dot(hx + 6, hy + 1, hex(0xe0483b));
                b.dot(hx + 7, hy + 1 + (f % 2) as i32, hex(0xe0483b));
            }
            b.p
        }
        sp::FISH => {
            let ramp = r([0x2a5a86, 0x3c82ae, 0x5cacd0, 0x86d0e6, 0xb4e8f2, 0xe6fbfa]);
            let fin = r([0x7e3a24, 0xad5526, 0xdc7f2f, 0xf6a545, 0xffc974, 0xffe9ac]);
            let c = |k| letter(&ramp, &fin, k);
            let mut b = Board::new(18, 12);
            let wave = match f { 2 | 3 => 1, 4 | 5 => -1, _ => 0 };
            let tail: &[&str] = match wave { 1 => &["CD..", "DDD.", ".DDC", ".DC.", "CC.."], -1 => &["CC..", ".DC.", ".DDC", "DDD.", "CD.."], _ => &["DD..", "DDD.", ".DDC", "DDD.", "DD.."] };
            b.put(-8, 2, tail, &c);
            b.put(-5, 1, &["....CDD.....", "..2333332...", ".23444443332", "234444443x33", "345555554443", ".3455555553.", "...CD.455..."], &c);
            b.p
        }
        sp::SHARK => {
            let ramp = r([0x24324a, 0x384b63, 0x506a80, 0x6d8a9c, 0x8eaab6, 0xb8cdd0]);
            let pale = r([0x7f93a4, 0xa5b7c2, 0xcbd8dc, 0xe6eeee, 0xf8fbf8, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(36, 20);
            let wave = match f { 3 => 1, 5 => -1, _ => 0 };
            let bite = f == frame::STRIKE;
            b.put(-17, 3 + wave, &["33....", "333...", "2333..", ".2333.", "..2333", "..2333", ".2223.", ".222..", ".22..."], &c);
            b.put(-2, 13, &["...3...", "..343..", "..3443.", ".34443.", ".344433", "3444433"], &c);
            let body: &[&str] = if bite {
                &["......33444444433.........", "...33344444444444443......", "..3334444444444444444433..", ".33334444442424244x444444.", "333333444424242444444DEw..", ".23333333333333333DDrrr...", "..CDDDDDDDDDDDDDDDDEEw....", "....CCDDDDDDDDDDDDDDDD....", "........CCCCCCCCC........."]
            } else {
                &["......33444444433.........", "...33344444444444443......", "..3334444444444444444433..", ".33334444442424244x4444443", "3333334444242424444444443.", ".23333333333333333333DEE..", "..CDDDDDDDDDDDDDDDDEEkk...", "....CCDDDDDDDDDDDDDDD.....", "........CCCCCCCCC........."]
            };
            b.put(-12, 4, body, &c);
            b.put(-3, 0, &["333333", ".33332", "..2322", "...22."], &c);
            b.p
        }
        sp::BIRD => {
            let ramp = r([0x1f3568, 0x2f559c, 0x437bcb, 0x65a2ea, 0x97c8f8, 0xcfe8ff]);
            let pale = r([0x9a8f98, 0xbfb4b0, 0xddd2c4, 0xf4ebdb, 0xfffaf0, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(22, 18);
            b.put(-8, 5, &["11......", "2211....", ".2221..."], &c);
            b.put(-5, 4, &[".......333..", "......34443.", "......344x4.", ".2333334444o", "233344444DDo", ".2333444DDD.", "..CDDDDDDD..", "....CCDD...."], &c);
            let wing: (i32, &[&str]) = match f {
                2 => (9, &["11......", "2211....", "12322...", ".12332..", "..12333.", "...12333"]),
                3 => (8, &["1221.....", ".1232211.", "..1233322", "....12333"]),
                4 => (3, &["....23332", "...12332.", "..12332..", ".1221....", ".11......"]),
                5 => (6, &[".....2333", "122223332", ".11122221"]),
                _ => (5, &["..233332.", "112233332", ".1112222."]),
            };
            b.put(-7, wing.0, wing.1, &c);
            if matches!(f, frame::STAND | frame::BREATHE | frame::REST) {
                b.put(0, 2, &["o.o", "o.o"], &c);
            }
            b.p
        }
        sp::HEN => {
            let ramp = r([0x5a2a20, 0x8a4426, 0xb8642e, 0xd98640, 0xeda95e, 0xfcd08e]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(18, 17);
            let low = if resting { 0 } else { 3 };
            if !resting {
                for (x, half) in [(-2, true), (1, false)] {
                    let (s, lift) = stride(f, half);
                    b.put(x + s.signum(), lift, &["q..", "q..", "qqq"], &c);
                }
            }
            b.put(
                -7,
                low,
                &[
                    "2.............",
                    "332......3....",
                    "4333....344...",
                    "44333333444...",
                    "34444444445...",
                    ".3433445545...",
                    ".33443344454..",
                    "..3344333444..",
                    "..223344333...",
                    "....222222....",
                ],
                &c,
            );
            // it pecks the ground when it stops
            let (hx, hy) = match f { frame::BREATHE => (3, low + 2), frame::STRIKE => (4, low + 3), _ => (2, low + 6) };
            b.put(hx, hy, &["..r.r.", ".rrrr.", ".3445.", "344x5.", "3444oo", ".34rr.", ".344r."], &c);
            b.p
        }
        sp::COW => {
            let pale = r([0x8a7d88, 0xb3a6a4, 0xd6cabf, 0xf0e7da, 0xfcf7ec, 0xffffff]);
            let dark = r([0x221a22, 0x35292f, 0x4b3a3d, 0x64504e, 0x80685f, 0x9c8475]);
            let c = |k| letter(&pale, &dark, k);
            let mut b = Board::new(36, 24);
            let (dx, dy) = sway(f, 6);
            legs(&mut b, f, &[(-11, false, false), (-7, true, true), (2, false, true), (6, true, false)], 7, 3, pale.0[3], pale.0[1], dark.0[1]);
            let tail = match f { 3 | 5 | frame::BREATHE => -1, _ => 0 };
            b.put(-14 + dx + tail, 7 + dy, &["..3", ".33", ".3.", ".3.", "3..", "BB.", "BB."], &c);
            b.put(
                -12 + dx,
                6 + dy,
                &[
                    "..44444444444444....",
                    ".445CCBB4445554444..",
                    "44CCCBBBB445CC44444.",
                    "44CBBBBBB45CBBB4444.",
                    "444BBBBB455BBBBB444.",
                    "4444BBB4445BBBBB4444",
                    "3444444444444BB44444",
                    "34BB444444444444444.",
                    ".BBBB44444444444433.",
                    ".3BB33333333333333..",
                    "..2222222nn22222....",
                ],
                &c,
            );
            b.put(
                4 + dx,
                9 + dy - nod * 2,
                &[
                    ".y....y....",
                    ".zy..yz....",
                    "..3344.....",
                    "BB3444BB...",
                    ".B344BBBB..",
                    ".3444BxB4..",
                    ".344BBB444.",
                    "..3444nnnn.",
                    "..3334nknk.",
                    "...333nnn..",
                ],
                &c,
            );
            b.p
        }
        sp::HORSE => {
            let ramp = r([0x3f2220, 0x643728, 0x8e4f31, 0xb46e40, 0xd0905a, 0xeab888]);
            let mane = r([0x1f1620, 0x33232a, 0x4a3336, 0x634744, 0x7d5d54, 0x9a7868]);
            let c = |k| letter(&ramp, &mane, k);
            let mut b = Board::new(36, 30);
            let (dx, dy) = sway(f, 9);
            legs(&mut b, f, &[(-11, false, false), (-7, true, true), (2, false, true), (5, true, false)], 10, 2, ramp.0[2], ramp.0[1], mane.0[1]);
            let tail = match f { 3 | 5 => (-17, 8), 2 | 4 => (-16, 8), _ => (-15, 7) };
            b.put(tail.0 + dx, tail.1 + dy, &["..BBB", ".BCBB", "BCB..", "BBB..", "BB...", "BB...", "B...."], &c);
            b.put(
                -12 + dx,
                9 + dy,
                &[
                    "..34444444444443..",
                    ".3445555544444444.",
                    "334455555444444444",
                    "334444444444444444",
                    "333444444444444443",
                    ".3344444444444433.",
                    "..33333444433333..",
                    "...2222222222.....",
                ],
                &c,
            );
            b.put(
                1 + dx,
                13 + dy - nod * 3,
                &[
                    "....B..4.4...",
                    "...BBB344....",
                    "..BBCB44444..",
                    "..BCB444x444.",
                    ".BBCB44444444",
                    ".BCB4444444k4",
                    ".BCB44443.444",
                    "BBCB44443....",
                    "BBB44444.....",
                    "BB344444.....",
                    ".3444444.....",
                ],
                &c,
            );
            b.p
        }
        sp::ELEPHANT => {
            let ramp = r([0x3c4250, 0x565e6c, 0x747c8a, 0x929aa6, 0xaeb4bc, 0xccd0d4]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(44, 32);
            let (dx, dy) = sway(f, 8);
            legs(&mut b, f, &[(-14, false, false), (-8, true, true), (0, false, true), (5, true, false)], 9, 5, ramp.0[3], ramp.0[1], ramp.0[2]);
            b.put(-18 + dx, 9 + dy + matches!(f, 3 | 5) as i32, &[".33", ".3.", "33.", "3..", "3..", "1.."], &c);
            b.put(
                -16 + dx,
                8 + dy,
                &[
                    "......34444444.........",
                    "....344555554444.......",
                    "...344555555544444.....",
                    "..344455555554444444...",
                    ".3444455555444444444...",
                    ".34444444444444444444..",
                    "344444444444444444444..",
                    "344444444444444444444..",
                    "344444444444444444444..",
                    "334444444444444444444..",
                    "333444444444444444443..",
                    ".33344444444444444433..",
                    "..3333333333333333333..",
                    "...22222222222222222...",
                ],
                &c,
            );
            b.put(
                4 + dx,
                4 + dy + match f { frame::STRIKE => 3, frame::BREATHE => -1, _ => 0 },
                &[
                    "....344444.....",
                    "..3444555544...",
                    ".22233324555...",
                    "2334443324x54..",
                    "23444433244554.",
                    "23444433244444.",
                    "23444333244444.",
                    ".2344332ww444..",
                    ".2233322.ww44..",
                    "..22222...w44..",
                    "...........43..",
                    "...........44..",
                    "...........43..",
                    "...........44..",
                    "..........443..",
                    ".........443...",
                ],
                &c,
            );
            b.p
        }
        sp::CAMEL => {
            let ramp = r([0x6b4428, 0x946338, 0xb98348, 0xd6a35e, 0xebc07c, 0xfadca4]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(36, 32);
            let (dx, dy) = sway(f, 9);
            legs(&mut b, f, &[(-11, false, false), (-7, true, true), (1, false, true), (4, true, false)], 11, 2, ramp.0[3], ramp.0[1], ramp.0[0]);
            b.put(
                -13 + dx,
                10 + dy,
                &[
                    ".......344........",
                    "......34554.......",
                    ".....3445554......",
                    "....334455544.....",
                    "..3344444444444...",
                    ".334444444444444..",
                    "33444444444444444.",
                    "3.444444444444444.",
                    "3.33444444444443..",
                    "3..333444433333...",
                    "2....2222222......",
                ],
                &c,
            );
            b.put(
                2 + dx,
                12 + dy - nod * 2,
                &[
                    "......3.3....",
                    ".....34444...",
                    ".....344x444.",
                    ".....3444444k",
                    ".....344.333.",
                    ".....344.....",
                    ".....344.....",
                    ".2...344.....",
                    "333.3444.....",
                    "33444444.....",
                    ".3444444.....",
                    "..34444......",
                ],
                &c,
            );
            b.p
        }
        sp::LION => {
            let ramp = r([0x7a4a22, 0xa86a2c, 0xce8e3c, 0xe8b056, 0xf7cc7c, 0xffe6ac]);
            let mane = r([0x4a2418, 0x6c3620, 0x904a28, 0xb46232, 0xd07e40, 0xe8a058]);
            let c = |k| letter(&ramp, &mane, k);
            let mut b = Board::new(38, 24);
            let (dx, dy) = sway(f, 5);
            legs(&mut b, f, &[(-11, false, false), (-7, true, true), (1, false, true), (5, true, false)], 7, 3, ramp.0[3], ramp.0[1], ramp.0[4]);
            let tail: &[&str] = if matches!(f, 3 | 5 | frame::BREATHE) { &["CC....", "DDC...", ".34...", ".34...", "..34..", "..344.", "...334"] } else { &[".CC...", "CDD...", ".34...", "..34..", "..34..", "...34.", "...334"] };
            b.put(-17 + dx, 9 + dy, tail, &c);
            b.put(
                -13 + dx,
                6 + dy,
                &[
                    "..34444444444444...",
                    ".3445555544444444..",
                    "3444555554444444444",
                    "3444444444444444444",
                    "3344444444444444444",
                    ".33444444444444443.",
                    "..3333333333333333.",
                ],
                &c,
            );
            b.put(
                1 + dx,
                6 + dy - nod,
                &[
                    "....CDDDDC....",
                    "..CDDEEEEDDC..",
                    ".CDE3DDDD3DDC.",
                    ".CDDE44444DDC.",
                    "CDDE4444444DD.",
                    "CDDD44x44x4DD.",
                    "CDDD44444444D.",
                    "CDDD4wwkkww4C.",
                    ".CDDDwwkwwwDC.",
                    ".CCDDDwwwwDC..",
                    "..CCDDDDDDC...",
                    "....CCCCC.....",
                ],
                &c,
            );
            b.p
        }
        sp::MONKEY => {
            let ramp = r([0x35211e, 0x54342a, 0x7a4e38, 0x9e6c4a, 0xc08c62, 0xdcae84]);
            let pale = r([0x9a6a52, 0xbd8a68, 0xdcae84, 0xf0ca9e, 0xfde2bc, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(24, 21);
            let (dx, dy) = sway(f, 4);
            legs(&mut b, f, &[(-5, false, false), (-3, true, true), (1, false, true), (3, true, false)], 5, 2, ramp.0[2], ramp.0[1], ramp.0[1]);
            let tail: &[&str] = if matches!(f, 3 | 5 | frame::BREATHE) { &["33..", "..3.", "...3", "...3", "..3.", "..3.", "..33"] } else { &[".33.", "3..3", "3...", ".3..", ".33.", "..3.", "..33"] };
            b.put(-10 + dx, 6 + dy, tail, &c);
            b.put(
                -7 + dx,
                4 + dy,
                &[
                    "...3344.....",
                    ".33444443...",
                    "334444444433",
                    "333444444433",
                    ".33334444433",
                    "...2222233..",
                ],
                &c,
            );
            b.put(
                0 + dx,
                8 + dy - nod,
                &[
                    "...344...",
                    "..34444..",
                    "D34444444",
                    "DD4DDDDD4",
                    ".D4DxDDx4",
                    "..3DDDDD.",
                    "...DDkDD.",
                    "....DDD..",
                ],
                &c,
            );
            b.p
        }
        sp::CROCODILE => {
            let ramp = r([0x24352a, 0x385232, 0x527040, 0x70904e, 0x94b062, 0xc0d28a]);
            let pale = r([0x8d8a58, 0xaeac70, 0xccca8c, 0xe2e0aa, 0xf4f0c8, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(44, 16);
            let (dx, dy) = sway(f, 2);
            let dy = dy.max(-1);
            legs(&mut b, f, &[(-9, false, false), (-6, true, true), (4, false, true), (7, true, false)], 3, 3, ramp.0[2], ramp.0[1], ramp.0[1]);
            let swing = match f { 3 => 1, 5 => -1, _ => 0 };
            b.put(-21 + dx, 2 + dy + swing, &["2.........", "32........", ".332.2.2.2", "..33333333", "....333333", ".......333"], &c);
            b.put(
                -12 + dx,
                2 + dy,
                &[
                    ".2.2.2.2.2.2.2....",
                    "2343434343434332..",
                    "344444444444444433",
                    "344444444444444444",
                    "333333333333333333",
                    ".DDDDDDDDDDDDDDDD.",
                ],
                &c,
            );
            let mouth: &[&str] = if f == frame::STRIKE {
                &["......344..", "....3444...", "..33344w...", "..3444w....", ".y4x44.....", ".4444rr....", "3444rrr.w..", "33DDDDDDDDD"]
            } else {
                &[".343.......", "3yx433.....", "44444433344", "44444444444", "3w3w3w3w3w.", ".DDDDDDDDD."]
            };
            b.put(5 + dx, 2 + dy, mouth, &c);
            b.p
        }
        sp::TURTLE => {
            let shell = r([0x3a3a20, 0x56592a, 0x7a8036, 0xa0a84a, 0xc4c870, 0xe4e4a0]);
            let skin = r([0x2e4a34, 0x44683f, 0x62894c, 0x86a95e, 0xaac87c, 0xd2e6a8]);
            let c = |k| letter(&shell, &skin, k);
            let mut b = Board::new(22, 13);
            if !resting {
                for (x, half) in [(-7, false), (2, true)] {
                    let (s, lift) = stride(f, half);
                    b.put(x + s.signum(), lift, &["CDD", "CDD", "BCC"], &c);
                }
            }
            let low = if resting { 0 } else { 2 };
            b.put(-10, low, &["D.", "DD"], &c);
            let out = match f { frame::STRIKE => 1, frame::REST => -4, _ => 0 };
            b.put(5 + out, low + 1 - nod, &["..DEE.", "..DxDE", "DDDDDE", "DDDDD."], &c);
            b.put(
                -8,
                low,
                &[
                    "....34444.....",
                    "..344554444...",
                    ".34255425443..",
                    ".42444244244..",
                    "3424442444243.",
                    "22222222222222",
                ],
                &c,
            );
            b.p
        }
        sp::WHALE => {
            let ramp = r([0x1c2c4a, 0x2a4268, 0x3c5c88, 0x5478a4, 0x7498bc, 0xa0bcd4]);
            let pale = r([0x8296ae, 0xa4b6c8, 0xc6d4de, 0xe2eaee, 0xf6faf8, 0xffffff]);
            let c = |k| letter(&ramp, &pale, k);
            let mut b = Board::new(50, 28);
            let wave = match f { 3 => 1, 5 => -1, _ => 0 };
            b.put(-24, 9 + wave * 2, &["33....33..", "333..333..", ".333333...", "..3333....", "...333....", "...3333...", "....33333.", ".....33333"], &c);
            b.put(
                -18,
                2,
                &[
                    "..............3333333333..............",
                    ".........3334444444444444433..........",
                    "......3344444555555554444444433.......",
                    "...33344445555555555544444444444433...",
                    ".33344444444444444444444444444444444..",
                    "333444444444444444444444444444x444444.",
                    "3334444444444444444444444444444444444.",
                    ".333333444444443333444444DDDDDDDDDDDD.",
                    "..3333333333333333DDDDDDDCDDCDDCDDCDD.",
                    ".....333333333DDDDDDDCDDCDDCDDCDDCDD..",
                    ".........33DDDDDDDDDCDDCDDCDDCDDCDD...",
                    "..............CCCDDDDDDDDDDDDDDD......",
                ],
                &c,
            );
            b.put(-1, wave, &["2333", "22333", ".2233", "..223"], &c);
            // it blows as it comes up
            if f == 3 || f == frame::BREATHE {
                b.put(4, 14, &["vw.v.wv", "w.vwv.w", "..vwv..", "...w...", "...w..."], &c);
            }
            b.p
        }
        sp::CRAB => {
            let ramp = r([0x5e1c1c, 0x8e2c24, 0xc2442e, 0xe6663c, 0xf8905a, 0xffc08c]);
            let c = |k| letter(&ramp, &ramp, k);
            let mut b = Board::new(24, 13);
            let side = match f { 2 | 3 => 1, _ => 0 };
            b.put(-8, 0, if side == 1 { &[".22....22.", "2.2...2.2.", "2..2.2..2."] } else { &["..22..22..", ".2.2..2.2.", ".2..22..2."] }, &c);
            b.put(-1, 0, if side == 1 { &["..22..22.", ".2.2..2.2", "2..2..2.2"] } else { &[".22...22.", "2.2..2.2.", "2.2..2..2"] }, &c);
            let snap = match f { frame::STRIKE => 2, frame::BREATHE | 4 => 1, _ => 0 };
            b.put(-10, 3 + snap, &["44.4", "4.44", "4444", ".33.", "..33"], &c);
            b.put(6, 3 + snap, &["4.44", "44.4", "4444", ".33.", "33.."], &c);
            b.put(
                -6,
                2,
                &[
                    "...w....w...",
                    "...x....x...",
                    "..34444443..",
                    ".3455444443.",
                    "344444444443",
                    "334444444433",
                    ".3333333333.",
                ],
                &c,
            );
            b.p
        }
        sp::DRAGON => dragon(f),
        _ => spider(f),
    }
}

/// The biggest of all: shapes first, then scales, plates and the bones of the wings over them.
fn dragon(f: usize) -> Pen {
    const RED: Ramp = Ramp::new([0x4a1428, 0x7a1f30, 0xab2e34, 0xd6463a, 0xee7048, 0xffa468]);
    const SKIN: Ramp = Ramp::new([0x6e2430, 0x9c3c30, 0xc95f32, 0xea8a3c, 0xf9b255, 0xffd986]);
    const BONE: Ramp = Ramp::new([0x8b6a55, 0xb0906e, 0xd2b78b, 0xecd8ab, 0xfaeecb, 0xffffff]);
    let (w, h) = (3.9, 3.0);
    let mut p = Pen::new(w, h);
    let up = match f { 2 => 0.55, 3 => 0.1, 4 => -0.62, 5 => -0.1, 6 => 0.6, 7 => 0.2, 8 => -0.75, _ => 0.0 };
    let low = if f == frame::REST { -0.38 } else { 0.0 };
    let nod = if f == frame::BREATHE { -0.06 } else { 0.0 };
    let wing = |p: &mut Pen, dx: f32, near: bool| {
        let (skin, bone) = if near { (SKIN, RED) } else { (SKIN.mix(RED, 0.45), RED) };
        let d = if near { 0 } else { 1 };
        let (root, elbow, tip) = ((0.2 + dx, 1.3 + low), (-0.05 + dx, 2.05 + up * 0.7 + low), (-0.95 + dx, 2.36 + up + low));
        let ends = [tip, (-1.32 + dx, 1.86 + up * 0.9 + low), (-1.22 + dx, 1.42 + up * 0.6 + low), (-0.62 + dx, 1.2 + up * 0.25 + low)];
        // the membrane hangs between the fingers
        let mut edge = vec![root, elbow];
        for k in 0..ends.len() {
            edge.push(ends[k]);
            if k + 1 < ends.len() {
                let (a, b) = (ends[k], ends[k + 1]);
                edge.push(((a.0 + b.0) * 0.5 + 0.17, (a.1 + b.1) * 0.5 + 0.02));
            }
        }
        p.poly(&edge, Fill::Lit(skin.step(4 - d), skin.step(1)));
        p.over(|p| {
            for q in ends {
                p.line(&[elbow, q], 0.16, skin.step(2 - d));
            }
        });
        for q in ends {
            p.line(&[elbow, q], 0.065, bone.step(3 - d));
        }
        p.line(&[root, elbow], 0.13, bone.step(3 - d));
        p.line(&[elbow, tip], 0.1, bone.step(4 - d));
        p.poly(&[(elbow.0 - 0.05, elbow.1), (elbow.0 + 0.06, elbow.1), (elbow.0 + 0.08, elbow.1 + 0.2)], BONE.step(4));
    };
    wing(&mut p, 0.42, false);
    let tail = match f { 3 => 0.08, 5 => -0.08, _ => 0.0 };
    p.curve(&[(-0.5, 0.98 + low), (-1.05, 0.72 + low), (-1.38, 0.36 - low * 0.3 + tail), (-1.68, 0.6 + tail)], 0.27, RED.step(2));
    p.curve(&[(-0.5, 1.04 + low), (-1.05, 0.78 + low), (-1.38, 0.41 - low * 0.3 + tail), (-1.66, 0.62 + tail)], 0.13, RED.step(3));
    p.poly(&[(-1.6, 0.48 + tail), (-1.9, 0.66 + tail), (-1.68, 0.98 + tail), (-1.56, 0.7 + tail)], Fill::Lit(SKIN.step(4), SKIN.step(2)));
    let walk = match f { 2 => 0.1, 4 => -0.1, _ => 0.0 };
    if f != frame::REST {
        for (x, s, far) in [(-0.16, -walk, true), (0.5, walk, true), (-0.4, walk, false), (0.26, -walk, false)] {
            let c = if far { 1 } else { 2 };
            p.line(&[(x, 0.78), (x + s * 0.4 - 0.04, 0.42), (x + s, 0.14)], 0.24, RED.step(c));
            if !far {
                p.line(&[(x - 0.05, 0.78), (x - 0.06, 0.44)], 0.09, RED.step(3));
            }
            p.line(&[(x + s, 0.08), (x + s + 0.12, 0.08)], 0.16, RED.step(c));
            for k in 0..2 {
                p.poly(&[(x + s + 0.02 + k as f32 * 0.12, 0.1), (x + s + 0.12 + k as f32 * 0.12, 0.1), (x + s + 0.16 + k as f32 * 0.12, 0.0)], BONE.step(4 - far as i32));
            }
        }
    } else {
        for x in [-0.4, 0.34] {
            p.line(&[(x, 0.12), (x + 0.36, 0.1)], 0.2, RED.step(2));
        }
    }
    p.blob(&[(-0.78, 0.9 + low), (-0.42, 1.3 + low), (0.2, 1.38 + low), (0.62, 1.12 + low), (0.42, 0.62 + low), (-0.4, 0.56 + low)], Fill::Lit(RED.step(4), RED.step(1)));
    p.over(|p| {
        p.ellipse(0.1, 0.56 + low, 0.5, 0.17, SKIN.step(4));
        for k in 0..4 {
            p.line(&[(-0.2 + k as f32 * 0.2, 0.7 + low), (-0.24 + k as f32 * 0.2, 0.44 + low)], 0.04, SKIN.step(3));
        }
        // scales in rows out of step
        for j in 0..3 {
            for k in 0..6 {
                let (x, y) = (-0.6 + k as f32 * 0.2 + (j % 2) as f32 * 0.1, 0.9 + low + j as f32 * 0.13);
                p.line(&[(x, y), (x + 0.045, y)], 0.045, RED.step(if j > 1 { 4 } else { 1 }));
            }
        }
    });
    // neck and head, that go forward when it strikes
    let (hx, hy) = match f { frame::WIND => (-0.16, 0.1), frame::STRIKE => (0.22, -0.2), frame::REST => (0.12, -1.0), _ => (0.0, nod) };
    let neck = [(0.4, 1.06 + low), (0.82 + hx * 0.4, 1.28 + low + hy * 0.3), (0.92 + hx, 1.84 + hy)];
    p.curve(&neck, 0.34, RED.step(2));
    p.curve(&neck.map(|(x, y)| (x - 0.05, y + 0.02)), 0.19, RED.step(3));
    p.curve(&neck.map(|(x, y)| (x + 0.12, y - 0.04)), 0.09, SKIN.step(4));
    for (x, y) in [(-0.5, 1.24 + low), (-0.22, 1.37 + low), (0.08, 1.42 + low), (0.42, 1.36 + low), (0.66 + hx * 0.4, 1.5 + low + hy * 0.5), (0.74 + hx, 1.78 + hy)] {
        p.poly(&[(x - 0.1, y - 0.05), (x - 0.05, y + 0.2), (x + 0.1, y - 0.03)], Fill::Down(SKIN.step(5), SKIN.step(3)));
    }
    p.curve(&[(0.88 + hx, 2.0 + hy), (0.7 + hx, 2.2 + hy), (0.52 + hx, 2.3 + hy)], 0.09, BONE.step(3));
    p.curve(&[(1.0 + hx, 2.06 + hy), (0.88 + hx, 2.3 + hy), (0.72 + hx, 2.44 + hy)], 0.09, BONE.step(4));
    let open = if f == frame::STRIKE { 0.16 } else { 0.0 };
    p.blob(&[(0.9 + hx, 1.72 + hy), (1.2 + hx, 1.66 + hy - open), (1.56 + hx, 1.6 + hy - open), (1.5 + hx, 1.52 + hy - open), (1.0 + hx, 1.54 + hy - open * 0.6)], Fill::Down(RED.step(2), RED.step(1)));
    if open > 0.0 {
        p.poly(&[(1.1 + hx, 1.72 + hy), (1.56 + hx, 1.7 + hy), (1.5 + hx, 1.58 + hy - open * 0.6), (1.1 + hx, 1.6 + hy)], hex(0xffc94d));
    }
    p.blob(&[(0.74 + hx, 1.95 + hy), (0.98 + hx, 2.14 + hy), (1.28 + hx, 2.0 + hy), (1.66 + hx, 1.84 + hy), (1.62 + hx, 1.7 + hy), (1.1 + hx, 1.68 + hy), (0.78 + hx, 1.7 + hy)], Fill::Lit(RED.step(5), RED.step(2)));
    for k in 0..3 {
        let x = 1.26 + hx + k as f32 * 0.13;
        p.poly(&[(x - 0.03, 1.7 + hy), (x + 0.05, 1.7 + hy), (x + 0.01, 1.58 + hy)], hex(0xffffff));
    }
    p.ellipse(1.54 + hx, 1.8 + hy, 0.035, 0.03, RED.step(0));
    let (ex, ey) = p.pixel(1.12 + hx, 1.92 + hy);
    if f == frame::REST {
        for d in 0..3 {
            p.dot(ex + d - 1, ey, RED.step(0));
        }
    } else {
        for (x, y, c) in [(-1, 0, 0xffe25a), (0, 0, 0x1d1626), (1, 0, 0xffe25a), (0, -1, 0xffe25a), (-1, -1, 0x7a1f30), (1, -1, 0xffe25a), (0, -2, 0x7a1f30), (1, -2, 0x7a1f30), (0, 1, 0x1d1626)] {
            p.dot(ex + x, ey + y, hex(c));
        }
    }
    wing(&mut p, 0.0, true);
    p
}

fn spider(f: usize) -> Pen {
    let ramp = Ramp::new([0x1f1430, 0x352148, 0x503362, 0x6f4a80, 0x946aa0, 0xc097c2]);
    let c = |k| letter(&ramp, &ramp, k);
    let mut b = Board::new(34, 20);
    let (dx, dy) = match f { frame::WIND => (-1, 1), frame::STRIKE => (3, 0), frame::REST => (0, -3), frame::BREATHE => (0, -1), _ => (0, 0) };
    let mut leg = |far: bool, k: i32, out: i32| {
        let half = (k % 2 == 0) != far;
        let (s, lift) = stride(f, half);
        let hip = (4 + out.signum() * 2 + dx + if far { 1 } else { 0 }, 8 + dy);
        let foot = (4 + out + s, lift);
        let knee = ((hip.0 + foot.0) / 2 + out.signum() * 2, 12 + dy - k + lift - far as i32);
        for (a, z) in [(hip, knee), (knee, foot)] {
            let n = (a.0 - z.0).abs().max((a.1 - z.1).abs()).max(1);
            for i in 0..=n {
                let (x, y) = (a.0 + (z.0 - a.0) * i / n, a.1 + (z.1 - a.1) * i / n);
                let tone = if far { 1 } else if z == foot { 2 } else { 3 };
                b.dot(x, y, ramp.0[tone]);
                if !far && z == knee {
                    b.dot(x, y - 1, ramp.0[1]);
                }
            }
        }
    };
    for (k, out) in [(0, 9), (3, -8)] {
        leg(true, k, out);
    }
    for (k, out) in [(0, 12), (1, 6), (2, -5), (3, -13)] {
        leg(false, k, out);
    }
    b.put(
        -13 + dx,
        5 + dy,
        &["....234443.....", "..2344554432...", ".23445rr54432..", ".234445rr4432..", "1234444rr44321.", "1233444rr44321.", "12233445rr4321.", ".1223345rr3321.", ".112233333321..", "...1112221....."],
        &c,
    );
    b.put(0 + dx, 5 + dy, &["..3444..", ".344554.", "344r44r3", "34rr4rr3", "2334r4r3", ".223333.", "..w2.w.."], &c);
    b.p
}

// People

/// How a people is built: height of the legs and of the body, and half of the width of the shoulders.
#[derive(Clone, Copy)]
struct Build {
    legs: i32,
    body: i32,
    half: i32,
}

pub(super) struct Look {
    skin: Ramp,
    hair: Ramp,
    cloth: Ramp,
}

pub(super) fn is_elf(s: usize) -> bool {
    matches!(s, sp::ELF | 20 | 23 | 24)
}
pub(super) fn is_dwarf(s: usize) -> bool {
    matches!(s, sp::DWARF | 21 | 23 | 25)
}
pub(super) fn is_orc(s: usize) -> bool {
    matches!(s, sp::ORC | 22 | 24 | 25)
}

fn build(species: usize) -> Build {
    let b = |legs, body, half| Build { legs, body, half };
    match species {
        sp::ELF | 20 => b(5, 7, 4),
        sp::DWARF | 21 | 23 => b(3, 6, 5),
        sp::ORC | 22 | 24 => b(4, 7, 6),
        25 => b(3, 7, 6),
        _ => b(4, 6, 4),
    }
}

pub(super) fn look(species: usize, face: usize) -> Look {
    const SKIN: [Ramp; 3] = [
        Ramp::new([0x6e3a38, 0xa35f4c, 0xcf8d69, 0xecb68c, 0xfbd3ab, 0xffeacb]),
        Ramp::new([0x43242a, 0x693e34, 0x8f5a42, 0xb47a56, 0xd29b72, 0xeabd93]),
        Ramp::new([0x5c3034, 0x8c5143, 0xb87a58, 0xdba176, 0xf1c196, 0xfddbb4]),
    ];
    const ORC: Ramp = Ramp::new([0x24442f, 0x3a6236, 0x55833c, 0x79a848, 0xa0c85e, 0xcbe58c]);
    const HAIR: [Ramp; 6] = [
        Ramp::new([0x2c1a1e, 0x472a24, 0x68402c, 0x8b5a38, 0xad7a4a, 0xcc9c66]),
        Ramp::new([0x7a5424, 0xa87a30, 0xd2a640, 0xeec75a, 0xfbe182, 0xfff4b8]),
        Ramp::new([0x17141f, 0x25202e, 0x373042, 0x4e465a, 0x6e6678, 0x948ca0]),
        Ramp::new([0x5c1f1e, 0x8a3422, 0xb85228, 0xda7534, 0xef9a4c, 0xfcc078]),
        Ramp::new([0x6d6a80, 0x918ea0, 0xb5b2bf, 0xd2d0d6, 0xe8e6e6, 0xffffff]),
        Ramp::new([0x3b2230, 0x5c3540, 0x844e4c, 0xa86e5a, 0xc8906c, 0xe4b48a]),
    ];
    let cloth = |c: u32| Ramp::of(hex(c));
    let (skin, hair, cloth) = match species {
        sp::HUMAN => (SKIN[face % 3], HAIR[[0, 3, 2][face % 3]], cloth(0x3f7fd4)),
        sp::ELF => (SKIN[0].mix(Ramp::of(hex(0xffe8cc)), 0.4), HAIR[[1, 4, 3][face % 3]], cloth(0x3fab62)),
        sp::DWARF => (SKIN[[2, 0, 1][face % 3]], HAIR[[3, 0, 4][face % 3]], cloth(0xb8513f)),
        sp::ORC => (ORC.mix(Ramp::of(hex([0x79a848, 0x5f9a5c, 0x93a44a][face % 3])), 0.5), HAIR[[2, 0, 2][face % 3]], cloth(0x7a4a30)),
        sp::ZOMBIE => (Ramp::new([0x33443a, 0x4d6448, 0x6b8557, 0x8da86c, 0xaec489, 0xcddcaa]), HAIR[2].mix(ORC, 0.3), cloth(0x6b5a4a)),
        20 => (SKIN[0], HAIR[[1, 0, 3][face % 3]], cloth(0x3f97a4)),
        21 => (SKIN[[2, 0, 1][face % 3]], HAIR[[0, 3, 2][face % 3]], cloth(0x7b689c)),
        22 => (ORC.mix(SKIN[2], 0.5), HAIR[[2, 0, 5][face % 3]], cloth(0x5d6b85)),
        23 => (SKIN[0], HAIR[[1, 3, 4][face % 3]], cloth(0x7c8450)),
        24 => (ORC.mix(SKIN[0], 0.4), HAIR[[5, 2, 1][face % 3]], cloth(0x5d8248)),
        _ => (ORC.mix(SKIN[2], 0.35), HAIR[[3, 2, 0][face % 3]], cloth(0x99583a)),
    };
    Look { skin, hair, cloth }
}

/// How much the body goes up or down in each picture.
fn bob(f: usize) -> i32 {
    match f { frame::BREATHE | frame::WIND => -1, 3 | 5 => 1, _ => 0 }
}
fn ahead(f: usize) -> i32 {
    match f { frame::WIND => -1, frame::STRIKE => 1, _ => 0 }
}

/// Where the hand that holds the weapon is, in pixels from the foot.
pub fn hand(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    let top = b.legs + b.body + bob(f);
    match f {
        frame::WIND => (b.half + 1, top + 3),
        frame::STRIKE => (b.half + 5, top - 3),
        2 => (b.half + 2, top - 5),
        4 => (b.half - 1, top - 6),
        _ => (b.half + 1, top - 6),
    }
}
/// Where the shield is held.
pub fn off_hand(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    let top = b.legs + b.body + bob(f);
    (-b.half - match f { 2 => 2, 4 => 0, _ => 1 }, top - 5)
}
/// The middle of the shoulders and the top of the head.
pub fn chest(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    (ahead(f), b.legs + b.body + bob(f))
}

fn person(species: usize, face: usize, f: usize, dress: usize) -> Pen {
    assemble(species, face, f, dress, false)
}

/// Only the clothes, in greys, to take the colour of the realm on the card. Same place as in `someone`.
pub fn clothes(species: usize, face: usize, f: usize, dress: usize) -> Pen {
    assemble(species, face, f, dress, true)
}

/// The letters a person is drawn with. The clothes alone come in greys, and the rest of that picture is empty.
pub(super) fn tone(l: &Look, only_cloth: bool, k: u8) -> Option<C> {
    const GREY: [u32; 6] = [0x5c5c66, 0x84848e, 0xb4b4bc, 0xdcdce0, 0xf6f6f6, 0xffffff];
    const NOTHING: C = C(0.0, 0.0, 0.0, 0.0);
    // letters: C c K clothes, S s L skin, H h I hair, T t G belt, P p trousers, B b boots, Y y V straw or gold, M m N metal
    let cloth = match k { b'c' => Some(1), b'C' => Some(3), b'D' => Some(2), b'K' => Some(4), _ => None };
    if let Some(t) = cloth {
        return Some(if only_cloth { hex(GREY[t]) } else { l.cloth.0[t] });
    }
    let own = match k {
        b's' => l.skin.0[2],
        b'S' => l.skin.0[3],
        b'L' => l.skin.0[4],
        b'e' => l.skin.0[1],
        b'h' => l.hair.0[1],
        b'H' => l.hair.0[2],
        b'I' => l.hair.0[4],
        b'x' => INK,
        b'W' => hex(0xffffff),
        b'T' => hex(0x6b432a),
        b't' => hex(0x4a2e24),
        b'G' => hex(0xf2c14a),
        b'P' => hex(0x5b4a4c),
        b'p' => hex(0x41343c),
        b'B' => hex(0x6a4632),
        b'b' => hex(0x452c28),
        b'V' => hex(0xffe9a0),
        b'Y' => hex(0xf0c450),
        b'y' => hex(0xb98230),
        b'M' => hex(0xb4bcc8),
        b'm' => hex(0x78818f),
        b'N' => hex(0xe9eef2),
        b'A' => hex(0xa9764a),
        b'a' => hex(0x7d5236),
        b'r' => hex(0xd23c3c),
        b'R' => hex(0x96283a),
        b'u' => hex(0xf4ead2),
        _ => return None,
    };
    Some(if only_cloth { NOTHING } else { own })
}

fn assemble(species: usize, face: usize, f: usize, dress: usize, only_cloth: bool) -> Pen {
    let l = look(species, face);
    let q = build(species);
    let zombie = species == sp::ZOMBIE;
    let mut b = Board::new(24, 26);
    let c = |k: u8| tone(&l, only_cloth, k);
    let (up, dx) = (bob(f), ahead(f));
    let hips = q.legs + up;
    let top = hips + q.body;
    let robe = dress == self::dress::SCHOLAR;

    if dress == self::dress::LEADER {
        let wide = q.half as usize;
        for k in 0..top - 1 {
            let spread = 1 + (top - 1 - k) / 4 + match f { 2 | 4 => 1, _ => 0 };
            let row = format!("R{}", "r".repeat(wide + spread as usize - 1));
            b.put(-(wide as i32) - spread + dx, k, &[&row], &c);
        }
        b.put(-(wide as i32) - 3 + dx, 0, &["uu"], &c);
    }

    // legs: the far one first
    for (far, half) in [(true, true), (false, false)] {
        let (s, lift) = stride(f, half);
        let s = s.clamp(-2, 2);
        let x = if far { 0 } else { -q.half + 1 } + (q.half == 6 && far) as i32;
        let wide = if q.half > 4 { 4 } else { 3 };
        for k in 0..hips.max(1) {
            let at = x + s * (hips - k) / hips.max(1);
            let boot = k < 2;
            for i in 0..wide + (k == 0) as i32 {
                let shade = if far || i == wide - 1 { true } else { i == 0 && k > 1 && far };
                let kind = match (boot, shade) { (true, true) => b'b', (true, false) => b'B', (false, true) => b'p', _ => b'P' };
                if k + lift < hips + 1
                    && let Some(v) = c(kind)
                {
                    b.dot(at + i, k + lift, v);
                }
            }
        }
    }
    if robe {
        let wide = q.half as usize * 2 - 1;
        for k in 1..hips + 1 {
            let row = format!("cC{}Dc", "C".repeat(wide - 4 + ((hips - k) / 2) as usize));
            b.put(-q.half + 1 - (hips - k) / 4, k, &[&row], &c);
        }
    }

    // far arm, with the weapon
    let shoulder = top - 2;
    let far_hand = hand(species, f);
    let from = (q.half - 2 + dx, shoulder);
    let limb = |b: &mut Board, from: (i32, i32), to: (i32, i32), sleeve: [u8; 2], skin: [u8; 2]| {
        let n = (from.0 - to.0).abs().max((from.1 - to.1).abs()).max(1);
        for i in 0..=n {
            let (x, y) = (from.0 + (to.0 - from.0) * i / n, from.1 + (to.1 - from.1) * i / n);
            let k = if i + 1 >= n { skin } else { sleeve };
            for (o, tone) in [(0, k[0]), (1, k[1])] {
                if let Some(v) = c(tone) {
                    b.dot(x + o, y, v);
                    if (from.0 - to.0).abs() > 3 {
                        b.dot(x + o, y - 1, v);
                    }
                }
            }
        }
    };
    let far_to = if zombie { (q.half + 4, shoulder) } else { (far_hand.0 - 1, far_hand.1) };
    limb(&mut b, from, far_to, [b'D', b'c'], [b'S', b's']);

    // body
    let inner = (q.half * 2 - 4) as usize;
    for k in 0..q.body {
        let from_top = q.body - 1 - k;
        let row = if from_top == 0 {
            format!("..{}{}..", "K".repeat(inner / 2), "C".repeat(inner - inner / 2))
        } else if k == 1 {
            format!(".t{}G{}t.", "T".repeat(inner / 2), "T".repeat(inner - inner / 2 - 1))
        } else if k == 0 {
            format!(".D{}Dc.", "C".repeat(inner - 1))
        } else {
            format!(".C{}{}Dc.", "K".repeat(inner / 2), "C".repeat(inner - 1 - inner / 2))
        };
        b.put(-q.half + dx, hips + k, &[&row], &c);
    }
    match dress {
        self::dress::SMITH => b.put(-q.half + 2 + dx, hips - 1, &["a..a", "aAAa", "aAAa", "tTTt", "aAAa", "aAAa"], &c),
        self::dress::MERCHANT => b.put(-2 + dx, hips, &["V..", ".Y.", "..Y", "TGT", ".YY"], &c),
        self::dress::SCHOLAR => b.put(-1 + dx, hips - 2, &["uu", "uu", "uu", "GG", "uu", "uu"], &c),
        self::dress::LEADER => b.put(-3 + dx, top - 2, &["uuuuuu", ".uGGu."], &c),
        self::dress::BUILDER => b.put(-q.half + 1 + dx, hips + 1, &["A", ".A", "..A", "...A"][..(q.body - 2).min(4) as usize].as_ref(), &c),
        _ if zombie => b.put(-2 + dx, hips + 1, &[".ee", "se.", ".s."], &c),
        _ => {}
    }

    // near arm
    let off = off_hand(species, f);
    let to = if zombie { (q.half + 2, shoulder - 1) } else { off };
    limb(&mut b, (-q.half + dx, shoulder), to, [b'C', b'D'], [b'L', b'S']);

    head(&mut b, species, face, dress, dx, top - 1 + if f == frame::BREATHE { 0 } else { 0 }, &c);
    b.p
}

fn head(b: &mut Board, species: usize, face: usize, dress: usize, dx: i32, low: i32, c: &impl Fn(u8) -> Option<C>) {
    let zombie = species == sp::ZOMBIE;
    let x = -5 + dx;
    if species == sp::ORC || species == 25 {
        let rows: &[&str] = &["..sSSLLSS..", ".sSSLLLLLS.", "sSSSSLLLLLS", "sSSeeSSeeeS", "sSSSxWSSxWS", "sSSSSSSSSSs", ".sSSSssSSSs", ".sSWessssW.", "..seSSSSs.."];
        b.put(x - 1, low, rows, c);
        b.put(x - 2, low + 4, &["s..", "Ls.", ".Ss"], c);
        match face % 3 {
            0 => b.put(x + 2, low + 9, &["HH..", ".HIh", ".HHh"], c),
            1 => b.put(x, low + 8, &["..HIHHH..", ".HHIHHHh.", ".Hh......"], c),
            _ => b.put(x - 1, low + 7, &["MM.......MM", ".Mm.MMM.mM.", "..mMMNMMm..", ".mMMMMMMMm."], c),
        }
    } else {
        let long: &[&str] = &["..HHIIHH..", ".HHIIIHHH.", "HHIIHHHHHH", "HHIHHSLLSH", "HHHhSSLLLS", "HHHsSxSLxL", "hHHsSxSLxL", "hHHhSSSSSs", "hHh.sSSSs."];
        let short: &[&str] = &["..hHIIH...", ".hHIIHHHh.", ".HIIHHHHHH", "hHHHSSLSSH", "hHHSSSLLLS", "hHssSxSLxL", ".hLsSxSLxL", "..sSSSSSSs", "...sSSSSs."];
        let tied: &[&str] = &["...HIIH...", "..HIIHHHh.", ".HIIHHHHHH", ".hHHHSLSSH", ".hHSSSLLLS", "..hsSxSLxL", "...sSxSLxL", "...sSSSSSs", "....sSSSs."];
        let ragged: &[&str] = &["..h.HH....", ".hHHHSSh..", ".HHhSSSSS.", "hHSSSSLSSs", "hSSSeSSeeS", "sSSSxWSSxW", ".sSSSSSSSs", "..sexexeSs", "...sSSSSs."];
        let rows = if zombie { ragged } else { [short, long, tied][if is_elf(species) { (face + 1) % 3 } else { face % 3 }] };
        b.put(x, low, rows, c);
        if std::ptr::eq(rows, long) {
            b.put(x, low - 3, &["hHh", ".Hh", ".h."], c);
        } else if std::ptr::eq(rows, tied) {
            b.put(x - 1, low + 6, &[".II.", "HIHh", "hHHh", ".hh."], c);
        }
        if is_elf(species) {
            b.put(x - 2, low + 2, &["s.....", "Ls....", ".LSs..", "..LSs."], c);
        }
        if is_orc(species) {
            b.put(x + 4, low + 1, &["W...W"], c);
        }
    }
    if is_dwarf(species) {
        b.put(x + 1, low - 4, &["H......H", "HHHHHHHH", "HIHHHHIH", "hIIHIIHh", ".HIHIHh.", ".hHIHh..", "..hHh..."], c);
        b.put(x + 5, low + 1, &["ee"], c);
    }
    match dress {
        dress::FARMER => b.put(x - 1, low + 5, &["...VYYY.....", "..VYYYYYy...", "..yyyyyyy...", "VYYYYYYYYYYy"], c),
        dress::WOODCUTTER => b.put(x, low + 5, &["...KKC....", "..KKCCCC..", ".KCCCCCCD.", ".cccccccc."], c),
        dress::MINER => b.put(x, low + 5, &["...MMM....", "..MNMMMM..", ".MNMMMMVV.", "mMMMMMMVVm"], c),
        dress::BUILDER => b.put(x, low + 6, &["..AAAAA...", ".AAAAAAAa.", ".aaaaaaaaa"], c),
        dress::SMITH => b.put(x, low + 5, &[".CCCCCCCC.", "cDDDDDDDDD", "cc........"], c),
        dress::MERCHANT => b.put(x - 1, low + 6, &[".u..........", ".uuKKKK.....", "..uCCCCCC...", ".DDDDDDDDDD."], c),
        dress::SCHOLAR => b.put(x, low + 6, &["..KKKKK...", ".CCCCCCC..", "DDDDDDDDD."], c),
        dress::LEADER => b.put(x + 1, low + 7, &["V..V..V.", "YV.YV.YV", "YYVYYVYY", "yrYYrYYy"], c),
        _ => {}
    }
}

// What people hold

/// A weapon in the hand, turned by an angle in degrees: 90 points up. The hand is in the middle of the picture.
pub fn weapon(kind: usize, angle: f32) -> Pen {
    const HALF: i32 = 18;
    let mut b = Board::new(HALF * 2, HALF * 2);
    let (s, k) = angle.to_radians().sin_cos();
    let mut put = |along: f32, side: f32, c: C| b.dot((along * k - side * s).round() as i32, HALF + (along * s + side * k).round() as i32, c);
    let wood = Ramp::new([0x3a241f, 0x553427, 0x744a31, 0x966641, 0xb58455, 0xd2a571]);
    let steel = Ramp::new([0x4a5366, 0x6d788a, 0x97a3b1, 0xbecad3, 0xdfe8ec, 0xffffff]);
    let mut shaft = |a: f32, z: f32| {
        let mut t = a;
        while t <= z {
            put(t, 0.5, wood.0[4]);
            put(t, -0.5, wood.0[2]);
            t += 0.5;
        }
    };
    // half pixels, so that no turn leaves holes
    let fill = |put: &mut dyn FnMut(f32, f32, C), a: f32, z: f32, half: &dyn Fn(f32) -> (f32, f32), tone: &dyn Fn(f32, f32) -> C| {
        let mut t = a;
        while t <= z {
            let (lo, hi) = half(t);
            let mut v = lo;
            while v <= hi {
                put(t, v, tone(t, v));
                v += 0.5;
            }
            t += 0.5;
        }
    };
    match kind {
        e::CLUB => {
            shaft(-2.0, 4.0);
            fill(&mut put, 4.0, 11.0, &|t| { let h = if t > 10.0 { 1.0 } else { 1.0 + (t - 4.0) * 0.16 }; (-h, h) }, &|t, v| if (t as i32) % 3 == 0 && v < 0.5 { wood.0[1] } else if v > 0.6 { wood.0[4] } else { wood.0[3] });
        }
        e::SPEAR => {
            shaft(-7.0, 11.0);
            fill(&mut put, 11.0, 16.0, &|t| { let h = (16.2 - t) * 0.42; (-h, h) }, &|_, v| if v > 0.2 { steel.0[5] } else { steel.0[2] });
            put(11.0, 0.0, hex(0xd23c3c));
        }
        e::SWORD => {
            shaft(-2.0, 1.0);
            fill(&mut put, 2.0, 2.5, &|_| (-2.6, 2.6), &|_, _| hex(0xf2c14a));
            fill(&mut put, 3.0, 13.5, &|t| { let h = if t > 12.0 { 13.6 - t } else { 1.1 }; (-h, h) }, &|_, v| if v > 0.4 { steel.0[5] } else if v < -0.6 { steel.0[2] } else { steel.0[4] });
            put(-2.5, 0.0, hex(0xf2c14a));
        }
        e::BOW => {
            for i in 0..=40 {
                let a = (i as f32 / 40.0 - 0.5) * 2.0;
                let bend = 4.2 * (1.0 - a * a);
                put(bend, a * 8.0, wood.0[4]);
                put(bend - 1.0, a * 8.0, wood.0[2]);
                if i % 2 == 0 {
                    put(-0.6, a * 7.6, hex(0xf6efe0));
                }
            }
        }
        _ => {
            shaft(-4.0, 11.0);
            fill(&mut put, 6.5, 12.0, &|t| (-(3.0 + (t - 9.2).abs() * 0.7), -0.8), &|_, v| if v < -3.4 { steel.0[5] } else { steel.0[3] });
            fill(&mut put, 7.5, 11.0, &|t| (1.0, 3.2 - (t - 9.2).abs()), &|_, _| steel.0[2]);
        }
    }
    b.p.outline();
    b.p
}

/// Tools are not things of the simulation: the trade says which one is in the hand.
pub fn tool(trade: usize, angle: f32) -> Pen {
    const HALF: i32 = 18;
    let mut b = Board::new(HALF * 2, HALF * 2);
    let (s, k) = angle.to_radians().sin_cos();
    let mut put = |along: f32, side: f32, c: C| b.dot((along * k - side * s).round() as i32, HALF + (along * s + side * k).round() as i32, c);
    let (wood, pale, iron, shine) = (hex(0x744a31), hex(0xb58455), hex(0x8a95a5), hex(0xe4ecf0));
    let long = if matches!(trade, dress::FARMER | dress::MINER) { 9 } else { 7 };
    for t in -3..=long {
        put(t as f32, 0.0, if t % 2 == 0 { wood } else { pale });
    }
    let l = long as f32;
    match trade {
        dress::FARMER => (0..4).for_each(|i| { put(l, -(i as f32), iron); put(l - 1.0, -(i as f32) - 0.4, shine) }),
        dress::MINER => (-4..=4).for_each(|i| { let a = i as f32; put(l - a * a * 0.12, a, shine); put(l - 1.0 - a * a * 0.12, a, iron) }),
        dress::WOODCUTTER => (0..4).for_each(|i| (-1..=(i > 1) as i32 + 1).for_each(|j| put(l - 1.0 + j as f32, -(i as f32), if i == 3 { shine } else { iron }))),
        _ => (-2..=2).for_each(|i| { put(l, i as f32, iron); put(l - 1.0, i as f32, shine) }),
    }
    b.p.outline();
    b.p
}

const SHIELD: [&[&str]; 2] = [
    &["..2332..", ".344532.", "34454321", "344GG321", "334GG321", "33454321", ".334321.", "..2211.."],
    &["MNNNNNNm", "MNrrrrMm", "MNrGGrMm", "MNrGGrMm", "MNrrrrMm", ".NMrrMm.", "..NMMm..", "...mm..."],
];

/// The shield is around its own middle; armour is hung from the chest and has 12 pixels under it.
pub fn worn(kind: usize) -> Pen {
    let mut b = Board::new(18, if kind >= e::LEATHER { 26 } else { 10 });
    let wood = Ramp::new([0x3a241f, 0x553427, 0x744a31, 0x966641, 0xb58455, 0xd2a571]);
    let c = |k: u8| match k {
        b'M' => Some(hex(0x9aa6b4)),
        b'm' => Some(hex(0x5e6a7c)),
        b'N' => Some(hex(0xe2eaee)),
        b'G' => Some(hex(0xf2c14a)),
        b'r' => Some(hex(0xd23c3c)),
        b'A' => Some(hex(0xa9764a)),
        b'a' => Some(hex(0x7a4f34)),
        b'O' => Some(hex(0xcf9c66)),
        _ => letter(&wood, &wood, k),
    };
    match kind {
        e::WOODEN_SHIELD => b.put(-4, 1, SHIELD[0], &c),
        e::IRON_SHIELD => b.put(-4, 1, SHIELD[1], &c),
        e::LEATHER => {
            b.put(-3, 8, &["OAAAAa", "OAAAAa", "aGaaGa"], &c);
            b.put(-3, 7, &["aA.Aa."], &c);
        }
        e::CHAINMAIL => {
            b.put(-4, 7, &[".NMNMNm.", "NMNMNMNm", "MNMNMNMm", ".mMmMmm."], &c);
            b.put(-5, 17, &["...NMM....", "..NNMMMm..", ".NMMMMMMm."], &c);
        }
        _ => {
            b.put(-5, 7, &["NNm.NN.NMm", "NMNNNNMMMm", "MmNNGNMMmm", "..NMMMMm..", "..mMmMmm.."], &c);
            b.put(-5, 15, &["....rrr...", "..rrNNMm..", "..NNNMMMm.", ".NNMMMMMm.", ".NMmmmmmm."], &c);
        }
    }
    b.p.outline();
    b.p
}

/// The same things standing alone, for the buttons and the records.
pub fn equipment(kind: usize) -> Pen {
    if kind < e::WOODEN_SHIELD { weapon(kind, if kind == e::BOW { 20.0 } else { 52.0 }) } else { worn(kind) }
}

/// Ends of the swing of an arm: carried, back and forward.
pub const SWING: [f32; 3] = [76.0, 128.0, 8.0];

/// The angle of a weapon in the hand. A bow is only raised and lowered.
pub fn swing(kind: usize, at: usize) -> f32 {
    if kind == e::BOW { [-12.0, 14.0, 0.0][at] } else { SWING[at] }
}

/// Hull, mast and sail. 0 is a fishing boat, 1 a warship. The sail fills and empties in two pictures.
pub fn boat(kind: usize, frame: usize) -> Pen {
    const OAK: Ramp = Ramp::new([0x33201f, 0x50322a, 0x714835, 0x946342, 0xb68255, 0xd6a673]);
    const CANVAS: Ramp = Ramp::new([0x8d7f7c, 0xb5a79a, 0xd6cab4, 0xefe5cd, 0xfbf5e4, 0xffffff]);
    let war = kind == 1;
    let (w, h, deep, mast) = if war { (56, 54, 14, 48) } else { (38, 35, 9, 32) };
    let mut b = Board::new(w, h);
    let half = w / 2 - 3;
    let sheet = |b: &mut Board, x0: i32, y0: i32, wide: i32, tall: i32, stripes: bool| {
        for j in 0..tall {
            // the wind pushes the middle of the cloth
            let belly = ((j as f32 / tall as f32 * std::f32::consts::PI).sin() * (3.0 + frame as f32)) as i32;
            for i in 0..wide + belly {
                let red = stripes && (j / 5) % 2 == 1;
                let tone = if i == 0 { 2 } else if i > wide + belly - 3 { 5 } else if j < 3 || i < 3 { 3 } else { 4 } - (j % 9 == 0) as i32;
                let c = CANVAS.step(tone);
                b.dot(x0 + i, y0 + tall - 1 - j, if red { hex(0xd8453a).mix(c, 0.25).dark(if tone < 3 { 0.2 } else { 0.0 }) } else { c });
            }
        }
    };
    let masts: &[(i32, i32)] = if war { &[(-13, mast - 8), (4, mast)] } else { &[(-3, mast)] };
    for &(x, top) in masts {
        for y in deep - 3..top {
            b.dot(x, y, OAK.0[4]);
            b.dot(x + 1, y, OAK.0[2]);
        }
        let wide = if war { 13 } else { 11 };
        for i in -1..wide + 1 {
            b.dot(x + i, top - 4, OAK.0[2]);
        }
        sheet(&mut b, x + 1, deep + 4, wide, top - 9 - deep, war);
        for (i, r) in [[0, 1, 1, 0, 1], [1, 1, 1, 1, 0], [0, 1, 1, 0, 0]].iter().enumerate() {
            for (k, on) in r.iter().enumerate() {
                if *on == 1 {
                    b.dot(x - 1 - k as i32, top - 1 - i as i32, hex(if i == 0 { 0xe8625a } else { 0xc23a3a }));
                }
            }
        }
    }
    // the jib in front
    let bow = half + 2;
    let from = masts[masts.len() - 1];
    for j in 0..from.1 - deep - 8 {
        let y = deep + 3 + j;
        let edge = bow - 1 - j * (bow - from.0 - 4) / (from.1 - deep - 8);
        for i in 0..=((from.1 - deep - 8 - j) / 4).min(7) {
            b.dot(edge - i, y, CANVAS.step(if i == 0 { 5 } else { 4 - (i > 4) as i32 }));
        }
    }
    // the hull: higher at both ends, planks along it
    for x in -half..=half {
        let t = x as f32 / half as f32;
        let rail = deep + (t.abs().powi(3) * if t > 0.0 { 5.0 } else { 6.0 }) as i32 - 2;
        let keel = (t.abs().powi(4) * deep as f32 * 0.95) as i32;
        for y in keel..rail {
            let from_top = rail - y;
            let tone = match from_top { 1 => 5, 2 => 1, _ => 4 - (from_top - 2) * 3 / deep - (from_top % 4 == 0) as i32 };
            b.dot(x, y, OAK.step(tone - (t > 0.5) as i32));
        }
    }
    if war {
        for (k, c) in [0xf2b13a, 0xd23c3c, 0xf2b13a, 0xd23c3c, 0xf2b13a].into_iter().enumerate() {
            b.put(-19 + k as i32 * 8, 6, &[".44.", "4554", "4GG3", "3433", ".22."], &|q| match q { b'G' => Some(hex(0xe9eef2)), b'.' => None, _ => Some(Ramp::of(hex(c)).step((q - b'0') as i32)) });
        }
    } else {
        b.put(-12, 7, &["n.HH.", "SSHH.", "CCC..", "CCCSS"], &|q| match q { b'H' => Some(hex(0xf0c450)), b'S' => Some(hex(0xecb68c)), b'C' => Some(hex(0x3f7fd4)), _ => None });
    }
    b.p.outline();
    b.p
}
