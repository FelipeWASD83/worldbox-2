//! Everyone as seen on the map. The big drawings of `beings` are for the portraits; here an animal is the same drawing
//! with fewer pixels, and a person is drawn again, because a face does not survive being shrunk.

use super::beings::{self, Board, FRAMES, Look, dress, frame, is_dwarf, is_elf, is_orc, look, tone};
use super::pen::{C, Pen, TILE_PX, WORLD_PX, hex};
use sim::data::{equipment as e, species as sp};

/// Pixels per tile an animal is drawn with, out of the `TILE_PX` of its portrait.
const ANIMAL_PX: f32 = 10.5;

/// Width and height on the map, in tiles.
pub fn size(species: usize) -> (f32, f32) {
    if beings::is_person(species) {
        let b = build(species);
        ((b.wide + 2) as f32 / WORLD_PX, (b.legs + b.body + 6) as f32 / WORLD_PX)
    } else {
        let (w, h) = beings::SIZE[species];
        (w * ANIMAL_PX / WORLD_PX, h * ANIMAL_PX / WORLD_PX)
    }
}

pub fn animal(species: usize, frame: usize) -> Pen {
    beings::being_at(species, frame, ANIMAL_PX)
}

/// Legs, body without the head, and width with the arms, in pixels.
struct Build {
    legs: i32,
    body: i32,
    wide: i32,
}

fn build(species: usize) -> Build {
    let b = |legs, body, wide| Build { legs, body, wide };
    match species {
        sp::ELF | 20 => b(4, 4, 6),
        sp::DWARF | 21 | 23 => b(2, 4, 8),
        sp::ORC | 22 | 24 => b(3, 4, 8),
        25 => b(2, 4, 8),
        _ => b(3, 4, 6),
    }
}

fn bob(f: usize) -> i32 {
    match f { 3 | 5 => 1, frame::WIND => -1, _ => 0 }
}
fn ahead(f: usize) -> i32 {
    match f { frame::WIND => -1, frame::STRIKE => 1, _ => 0 }
}

/// Where the hand that holds things is, in pixels from the foot.
pub fn hand(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    let (half, top) = (b.wide / 2, b.legs + b.body + bob(f));
    match f {
        frame::WIND => (half, top + 1),
        frame::STRIKE => (half + 3, top - 2),
        2 => (half + 1, top - 3),
        4 => (half - 1, top - 4),
        _ => (half, top - 4),
    }
}

/// Where the shield is held.
pub fn off_hand(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    (-b.wide / 2 + match f { 2 => -1, 4 => 1, _ => 0 }, b.legs + b.body + bob(f) - 3)
}

/// The middle of the shoulders.
pub fn chest(species: usize, f: usize) -> (i32, i32) {
    let b = build(species);
    (ahead(f), b.legs + b.body + bob(f))
}

pub fn someone(species: usize, face: usize, f: usize, dress: usize) -> Pen {
    let mut p = figure(species, face, f, dress, false);
    p.outline();
    p
}

/// Only the clothes, in greys, to take the colour of the realm on the card.
pub fn clothes(species: usize, face: usize, f: usize, dress: usize) -> Pen {
    figure(species, face, f, dress, true)
}

fn figure(species: usize, face: usize, f: usize, dress: usize, only_cloth: bool) -> Pen {
    debug_assert!(f < FRAMES);
    let l: Look = look(species, face);
    let c = |k: u8| tone(&l, only_cloth, k);
    let q = build(species);
    let zombie = species == sp::ZOMBIE;
    let mut b = Board::new(20, 22);
    let (dx, half) = (ahead(f), q.wide / 2);
    let hips = q.legs + bob(f);
    let top = hips + q.body;

    if dress == dress::LEADER {
        // the cape opens towards the ground
        for k in 1..top {
            let far = half + (k < top / 2) as i32 + match f { 2 | 4 => (k < 4) as i32, _ => 0 };
            b.put(-far + dx, k, &["Rr"], &c);
        }
    }
    // legs, two pixels each: the far one first
    if dress == dress::SCHOLAR {
        for k in 0..hips {
            b.put(-half + 1, k, &[&format!("C{}D", "C".repeat(q.wide as usize - 4))], &c);
        }
    } else {
        let step = match f { 2 => 1, 4 => -1, frame::STRIKE => 1, _ => 0 };
        for (x, far) in [(half - 3, true), (-half + 1, false)] {
            let s = if far { step } else { -step };
            let lift = (f == 3 && far || f == 5 && !far) as i32;
            for k in 0..hips {
                let at = x + if k * 2 < hips { s } else { 0 };
                let row = match (k, far) { (0, true) => "bb", (0, false) => "BB", (_, true) => "pp", _ => "Pp" };
                if k + lift <= hips {
                    b.put(at, k + lift, &[row], &c);
                }
            }
        }
    }
    // the far arm, with what it holds
    let reach = |b: &mut Board, from: (i32, i32), to: (i32, i32), sleeve: &str, skin: &str| {
        let n = (from.0 - to.0).abs().max((from.1 - to.1).abs()).max(1);
        for i in 0..=n {
            let (x, y) = (from.0 + (to.0 - from.0) * i / n, from.1 + (to.1 - from.1) * i / n);
            b.put(x, y, &[if i == n { skin } else { sleeve }], &c);
        }
    };
    let to = if zombie { (half + 3, top - 1) } else { hand(species, f) };
    reach(&mut b, (half - 1 + dx, top - 1), to, "D", "S");
    // body
    let inner = q.wide as usize - 3;
    for k in 0..q.body {
        let row = match q.body - 1 - k {
            0 => format!("K{}D", "C".repeat(inner)),
            _ if k == 0 => format!("T{}Gt", "T".repeat(inner - 1)),
            _ => format!("CK{}D", "C".repeat(inner - 1)),
        };
        b.put(-half + 1 + dx, hips + k, &[&row], &c);
    }
    match dress {
        dress::SMITH => b.put(-1 + dx, hips - 1, &["AAa", "AAa", "tTt", "AAa"], &c),
        dress::MERCHANT => b.put(-1 + dx, hips + 1, &["V..", ".Y.", "..Y"], &c),
        dress::SCHOLAR => b.put(dx, hips - 1, &["u", "u", "G", "u"], &c),
        dress::LEADER => b.put(-half + 1 + dx, top - 1, &[&"u".repeat(q.wide as usize - 2)], &c),
        dress::BUILDER => b.put(-half + 1 + dx, hips + 1, &["A..", ".A.", "..A"], &c),
        _ if zombie => b.put(-1 + dx, hips + 1, &["se", ".s"], &c),
        _ => {}
    }
    let to = if zombie { (half + 1, top - 2) } else { off_hand(species, f) };
    reach(&mut b, (-half + dx, top - 1), to, "C", "L");

    head(&mut b, species, face, dress, dx, top - (f == frame::BREATHE) as i32, &c);
    b.p
}

fn head(b: &mut Board, species: usize, face: usize, dress: usize, dx: i32, low: i32, c: &impl Fn(u8) -> Option<C>) {
    let x = -3 + dx;
    if species == sp::ORC || species == 25 {
        b.put(x, low, &["SLLLSS.", "SSLLLSs", "SeSSeSs", "SxSSxSs", "WSSSSWs", ".sSSSs."], c);
        b.put(x - 1, low + 3, &["L"], c);
        match face % 3 {
            0 => b.put(x + 2, low + 6, &["H.", "HI"], c),
            1 => b.put(x, low + 5, &[".HIHH..", "HHHHHHh"], c),
            _ => b.put(x, low + 5, &["..NMM..", "MNMMMMm"], c),
        }
    } else {
        let short: &[&str] = &[".HIIH.", "HHIHHH", "HHSLLS", "HSxLxL", ".SSSSs"];
        let long: &[&str] = &[".HIIH.", "HIIHHH", "HISLLS", "HHxLxL", "HHSSSs"];
        let tied: &[&str] = &["..IIH.", ".HIHHH", "HHSLLS", "I.xLxL", "H.SSSs"];
        let ragged: &[&str] = &[".h.HH.", "hHSSSs", "SSSSSS", "SSxSWx", ".sSees"];
        let rows = match species {
            sp::ZOMBIE => ragged,
            s if is_elf(s) => [long, tied, short][face % 3],
            _ => [short, long, tied][face % 3],
        };
        b.put(x, low, rows, c);
        if std::ptr::eq(rows, long) {
            b.put(x - 1, low - 2, &["H", "Hh", "h."], c);
        } else if std::ptr::eq(rows, tied) {
            b.put(x - 1, low - 1, &["H", "h"], c);
        }
        if is_elf(species) {
            b.put(x - 2, low + 1, &["L..", ".LS"], c);
        }
        if is_orc(species) {
            b.put(x + 2, low, &["W..W"], c);
        }
    }
    if is_dwarf(species) {
        b.put(x, low - 2, &["H....H", "HHIIHH", "HIHHIH", ".hHHh."], c);
    }
    match dress {
        dress::FARMER => b.put(x - 1, low + 3, &["..VYYy..", ".VYYYYy.", "VYYYYYYy"], c),
        dress::WOODCUTTER => b.put(x, low + 3, &["..KC..", ".KCCCC", "cccccc"], c),
        dress::MINER => b.put(x, low + 3, &["..MM..", ".NMMMV", "mMMMMm"], c),
        dress::BUILDER => b.put(x, low + 3, &[".AAAa.", "aaaaaaa"], c),
        dress::SMITH => b.put(x - 1, low + 3, &["cDDDDDD"], c),
        dress::MERCHANT => b.put(x, low + 3, &["u.....", "uuKKC.", ".DDDDDD"], c),
        dress::SCHOLAR => b.put(x, low + 3, &[".KKCC.", "DDDDDD"], c),
        dress::LEADER => b.put(x, low + 3, &["Y.V..Y", "YYVYYY", "yYrYrY"], c),
        _ => {}
    }
}

/// Something long in the hand, seen from its side: letters by row, the hand at `grip` columns from the left in the
/// middle row. Turned to each end of the swing: carried, back and forward.
fn held(rows: &[&str], grip: i32, end: usize) -> Pen {
    const HALF: i32 = 13;
    let mut b = Board::new(HALF * 2, HALF * 2);
    let paint = |k: u8| {
        Some(hex(match k {
            b'A' => 0xb58455,
            b'a' => 0x744a31,
            b'M' => 0xbecad3,
            b'm' => 0x7e8a9c,
            b'N' => 0xffffff,
            b'G' => 0xf2c14a,
            b'r' => 0xd23c3c,
            b'w' => 0xf6efe0,
            _ => return None,
        }))
    };
    let middle = rows.len() as i32 / 2;
    for (j, row) in rows.iter().enumerate() {
        for (i, k) in row.bytes().enumerate() {
            let Some(c) = paint(k) else { continue };
            // along the thing and to its side, then turned by whole quarters and halves of them
            let (a, s) = (i as i32 - grip, middle - j as i32);
            let (x, y) = match end {
                1 => (-(a - s) * 3 / 4, (a + s) * 3 / 4),
                2 => (a, s),
                _ => (-s, a),
            };
            b.dot(x, HALF + y, c);
        }
    }
    b.p.outline();
    b.p
}

/// Pixels under the hand in the pictures of `weapon` and `tool`.
pub const HELD: i32 = 13;

pub fn weapon(kind: usize, end: usize) -> Pen {
    match kind {
        e::CLUB => held(&["...AAA", "AAaaAA", "...aaa"], 1, end),
        e::SPEAR => held(&["......mM.", "aAaAaArMN", "......mM."], 3, end),
        e::SWORD => held(&["..G.....", "aAGMMNNN", "..Gmmmm."], 1, end),
        // a bow is only raised and lowered
        e::BOW => held(&["wwwwwwwww", "a.......a", ".A.....A.", "..AAAAA.."], 4, if end == 1 { 0 } else { end.min(0) }),
        _ => held(&["......", "aAaAAM", "...mMM", "...mMN"], 1, end),
    }
}

/// Tools are not things of the simulation: the trade says which one is in the hand.
pub fn tool(trade: usize, end: usize) -> Pen {
    match trade {
        dress::FARMER => held(&["......", "aAaAAM", ".....m", ".....m"], 1, end),
        dress::MINER => held(&["....m.", ".....M", "aAaAAM", ".....M", "....m."], 1, end),
        dress::WOODCUTTER => held(&["......", "aAaAAa", "...mMM", "....MN"], 1, end),
        _ => held(&["...MM", "aAaMM", "...mm"], 1, end),
    }
}

/// The shield is around its own middle; armour is hung from the chest and has `HUNG` pixels under it.
pub const HUNG: i32 = 6;

pub fn worn(kind: usize) -> Pen {
    let shield = kind < e::LEATHER;
    let mut b = Board::new(12, if shield { 6 } else { 16 });
    let c = |k: u8| {
        Some(hex(match k {
            b'M' => 0x9aa6b4,
            b'm' => 0x5e6a7c,
            b'N' => 0xe2eaee,
            b'G' => 0xf2c14a,
            b'r' => 0xd23c3c,
            b'A' => 0xa9764a,
            b'a' => 0x7a4f34,
            b'O' => 0xcf9c66,
            _ => return None,
        }))
    };
    match kind {
        e::WOODEN_SHIELD => b.put(-2, 0, &[".OA.", "OAAa", "AGGa", "AAaa", ".aa."], &c),
        e::IRON_SHIELD => b.put(-2, 0, &["NNNm", "NrrM", "NGrM", "MrrM", ".Mm."], &c),
        e::LEATHER => b.put(-2, HUNG - 3, &["OAAa", "AAAa", "aGaa"], &c),
        e::CHAINMAIL => {
            b.put(-2, HUNG - 3, &["NMNm", "MNMm", "NMNm"], &c);
            b.put(-3, HUNG + 3, &[".NMM..", "NMMMMm"], &c);
        }
        _ => {
            b.put(-3, HUNG - 3, &["NNMMMm", ".NGMm.", ".MMmm."], &c);
            b.put(-3, HUNG + 3, &["..rr..", ".NNMM.", "NMMMMm"], &c);
        }
    }
    if shield {
        b.p.outline();
    }
    b.p
}

const _: () = assert!(TILE_PX > ANIMAL_PX);
