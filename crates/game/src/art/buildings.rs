//! Buildings with depth: each one is put together from solids and shows its front and, behind it, the roof going back. The
//! material sets walls and tiles, and the people who built it add their colour and the shape of the roof.

use super::pen::{C, Pen, Ramp, TILE_PX, grain, hex};
use super::solid::{Cloth, Decal, Skin, Solid, decal, skin, spot};
use sim::data::building as b;
use sim::data::species as sp;

pub const VARIANTS: usize = 4;
/// The variant of a wall that runs up the screen.
pub const WALL_ALONG: usize = 1;
/// Depth of that piece: enough for each one to reach the foot of the next.
const WALL_DEPTH: f32 = 34.0;

/// Width and height of the picture in tiles.
pub const SIZE: [(f32, f32); 22] = [
    (1.9, 1.4), (2.8, 3.4), (3.3, 3.7), (2.1, 2.1), (1.9, 2.9), (1.4, 4.0), (5.3, 6.0), (3.7, 2.4), (3.0, 2.6), (2.7, 3.4), (3.6, 2.6),
    (3.5, 4.5), (3.6, 4.3), (3.1, 3.0), (3.6, 4.2), (3.8, 3.5), (3.5, 3.2), (1.2, 2.0), (2.0, 4.3), (5.2, 3.1), (4.9, 4.1), (1.2, 1.5),
];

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

const STONE: Ramp = Ramp::new([0x3f3d4e, 0x5f5c6b, 0x837e86, 0xa7a19f, 0xc9c2b8, 0xe6dfd0]);
const WOOD: Ramp = Ramp::new([0x33201f, 0x50322a, 0x714835, 0x946342, 0xb68255, 0xd6a673]);
const DARK_WOOD: Ramp = Ramp::new([0x261a1e, 0x3a2627, 0x54372e, 0x704b39, 0x8e6548, 0xae855f]);
const STRAW: Ramp = Ramp::new([0x5b3f26, 0x86602f, 0xb08740, 0xd2ab55, 0xebcb74, 0xfae59d]);
const CLAY: Ramp = Ramp::new([0x5a3f33, 0x80604a, 0xa58362, 0xc6a57d, 0xe0c59b, 0xf4e2bf]);
const LIME: Ramp = Ramp::new([0x7f7577, 0xa89d97, 0xcbc0b2, 0xe6dcc8, 0xf6eedc, 0xffffff]);
const MARBLE: Ramp = Ramp::new([0x777488, 0xa29daa, 0xc9c2c4, 0xe6dfd8, 0xf8f3e8, 0xffffff]);
const BRICK: Ramp = Ramp::new([0x552a2c, 0x7d3f36, 0xa35a44, 0xc27958, 0xdb9b74, 0xf0c09a]);
const RED_TILE: Ramp = Ramp::new([0x5a2229, 0x843430, 0xb04e38, 0xd16d44, 0xea9359, 0xfbbd82]);
const SLATE: Ramp = Ramp::new([0x262c46, 0x384260, 0x4f5d7e, 0x6b7c9b, 0x8d9eb7, 0xb7c5d3]);
const GOLD: Ramp = Ramp::new([0x7a4a18, 0xa9701f, 0xd69a2a, 0xf4c343, 0xffe27a, 0xfff7c4]);
const IRON: Ramp = Ramp::new([0x262a38, 0x3d4455, 0x596374, 0x7c8796, 0xa7b1bc, 0xd9e0e4]);
const LEAF: Ramp = Ramp::new([0x1d4438, 0x2b613b, 0x43833c, 0x67a53f, 0x95c54b, 0xc6de6e]);

/// Looks of the walls and roofs of one material in the hands of one people.
#[derive(Clone, Copy)]
struct Style {
    wall: Skin,
    /// Foundation, corners and frames.
    trim: Skin,
    roof: Skin,
    /// The part of a wall under the roof.
    gable: Skin,
    people: usize,
    /// How steep the roof is.
    pitch: f32,
}

fn style(material: usize, species: usize) -> Style {
    let own = Ramp::of(people_colour(species));
    let (wall, trim, roof, gable) = match material.min(3) {
        0 => (skin(CLAY, Cloth::Plaster), skin(WOOD, Cloth::Flat), skin(STRAW.mix(own, 0.1), Cloth::Thatch), skin(CLAY, Cloth::Boards)),
        1 => (skin(WOOD, Cloth::Logs), skin(DARK_WOOD, Cloth::Flat), skin(WOOD.mix(own, 0.62), Cloth::Tiles), skin(WOOD, Cloth::Boards)),
        2 => (skin(STONE.mix(CLAY, 0.25), Cloth::Bricks), skin(STONE, Cloth::Flat), skin(RED_TILE.mix(own, 0.5), Cloth::Tiles), skin(LIME.mix(CLAY, 0.3), Cloth::Beams)),
        _ => (skin(LIME, Cloth::Beams), skin(MARBLE, Cloth::Flat), skin(SLATE.mix(own, 0.6), Cloth::Tiles), skin(LIME, Cloth::Beams)),
    };
    let pitch = match species {
        sp::ELF | 20 | 24 => 1.25,
        sp::DWARF | 21 | 23 => 0.8,
        sp::ORC | 25 => 1.1,
        _ => 1.0,
    };
    Style { wall, trim, roof, gable, people: species, pitch }
}

/// Which way the ridge runs.
#[derive(Clone, Copy, PartialEq)]
enum Ridge {
    /// From left to right: one slope faces us and the other falls behind.
    Across,
    /// Away from us: the front wall ends in a point and there is a slope to each side.
    Away,
}

// drawings stuck on the walls

const DOOR: &[&str] = &[".fFFFf.", "fDDddDf", "fDddDDf", "fDddDdf", "fDddDdf", "fDdgDdf", "fDddDdf", "fDddDdf", "fDddDdf"];
const WIDE_DOOR: &[&str] = &[".fFFFFFFf.", "fDDdDDdDDf", "fDdDDdDDdf", "fDdDDdDDdf", "fMMMMMMMMf", "fDdDDdDDdf", "fDdDgGdDdf", "fDdDDdDDdf", "fMMMMMMMMf", "fDdDDdDDdf", "fDdDDdDDdf"];
const WINDOW: &[&str] = &["fFFFFf", "fYyfWf", "fyofyf", "fffyff", "fyofof", "FFFFFF", "f....f"];
const SMALL: &[&str] = &["fFFf", "fYyf", "fyof", "FFFF"];
const SHUTTER: &[&str] = &["sfFFFFfs", "SfYyfYfS", "sfyofyfs", "SfffffFS", "sfyofofs", "SFFFFFFS"];
const ARCH: &[&str] = &["..FF..", ".FYYF.", "FYyyoF", "FYfyoF", "FyfyoF", "FyfooF", "FffffF", "FyfooF", "FyfooF", "FFFFFF"];
const SLIT: &[&str] = &["kk", "kk", "kk", "kk", "FF"];
const FLOWERS: &[&str] = &["rlylrl", "llrlll", "DDDDDD"];
const BARN: &[&str] = &["WWWWWWWWWWWW", "WrRrRrRrRrRW", "WWRrRrRrRrWW", "WRWrRrRrRWRW", "WrRWRrRrWRrW", "WRrRWrRWrRrW", "WrRrRWWRrRrW", "WRrRWrRWrRrW", "WrRWrRrRWrRW", "WRWrRrRrRWRW", "WWrRrRrRrRWW"];
const HATCH: &[&str] = &["WWWWWW", "WkkkkW", "WhHhkW", "WHhHHW", "WWWWWW"];
const SAW: &[&str] = &["..M.N.M..", ".MNNNNNM.", "MNNMMMNNM", ".NMMkMMm.", "MNMkgkMmM", ".MMMkMmm.", "MMMMMmmmM"];
const FIRE: &[&str] = &["..mMMMm..", ".mkkkkkm.", "mkkoookkm", "mkoYYookm", "mkoYWYokm", "mkoYWYYom", "mooYYYoom"];
const CLOCK: &[&str] = &[".gGGg.", "gWWkWg", "GWWkWG", "GWWkkG", "gWWWWg", ".gGGg."];
const COIN: &[&str] = &["..gGGg..", ".gYYYYg.", "gYYgGYYg", "GYgYYYYG", "GYYggYYG", "GYYYYgYG", "gYYGgYYg", ".gYYYYg.", "..gGGg.."];
const VAULT: &[&str] = &["..mMMMMm..", ".mMNNNMMm.", "mMNmmmmMMm", "MNmMggMmMM", "MNmgGYgmMM", "MNmgYGgmMM", "MMmMggMmMm", "mMMmmmmMMm", "mMMMMMMMMm", "mMMMMMMMMm"];
const BOOK: &[&str] = &["WWWWW.WWWWW", "WkkkWWWkkkV", "WWWWWWWWWWV", "WkkkWVWkkkV", "WWWWWVWWWWV", ".VVVVkVVVV."];
const MUG: &[&str] = &["DDDDDDDD", "DWWWWDDD", "DYyYyWWD", "DYyYyDWD", "DYyYyWWD", "DyoyoDDD", "DDDDDDDD"];
const CREST: &[&str] = &["pppPPP", "pppPPP", "pgGgPP", "ppgPPP", ".ppPP.", "..pP.."];
const BANNER: &[&str] = &["DDDDDDD", ".pppPP.", ".pppPP.", ".pgGPP.", ".pGgPP.", ".pppPP.", ".pppPP.", ".pp.PP.", ".p...P."];
const SWORDS: &[&str] = &["N.....N", "NM...NM", ".NM.NM.", "..NNM..", "..NMN..", ".gM.Mg.", "gD...Dg"];
const GATE: &[&str] = &["...ffFFff...", "..fkkkkkkf..", ".fkDdkDdkdf.", "fkDMdMDMdMkf", "fkDddkDddkdf", "fkDMdMDMdMkf", "fkDddkDddkdf", "fkDMdMDMdMkf", "fkDddkDddkdf", "fkDddkDddkdf", "fkDddkDddkdf", "fkDddkDddkdf"];
const GLOW: &[&str] = &["..FFFF..", ".FYWWYF.", "FYWWWYyF", "FYWWYYyF", "FYWWYYyF", "FyYWYyoF", "FyYYYyoF", "FyYYYyoF", "FoyYyooF", "FoyYyooF", "FoyyyooF"];
const ROSE: &[&str] = &["..FF..", ".FcCF.", "FYcCpF", "FyocYF", ".FpYF.", "..FF.."];

/// Colours of the letters above. `s`, `p` and `r` follow the people and the material.
fn letter(k: u8, own: C) -> Option<C> {
    Some(match k {
        b'f' => hex(0x5a3d30),
        b'F' => hex(0x8f6a4b),
        b'D' => hex(0x7d5236),
        b'd' => hex(0x5d3b2b),
        b'k' => hex(0x231a26),
        b'g' => hex(0xd0912c),
        b'G' => hex(0xffd869),
        b'Y' => hex(0xffe79a),
        b'y' => hex(0xf8bd55),
        b'o' => hex(0xdd8437),
        b'W' => hex(0xfff8e6),
        b'V' => hex(0xd8cbb4),
        b'M' => hex(0x9aa5b2),
        b'm' => hex(0x5d6778),
        b'N' => hex(0xe2e9ed),
        b's' => own,
        b'S' => own.dark(0.28),
        b'p' => own.light(0.16),
        b'P' => own.dark(0.2),
        b'r' => hex(0xb2453a),
        b'R' => hex(0x8c3233),
        b'l' => hex(0x5e9a40),
        b'h' => hex(0xd8ac4c),
        b'H' => hex(0xf4d47a),
        b'c' => hex(0x7ec3ee),
        b'C' => hex(0x4a86d8),
        _ => return None,
    })
}

/// A building being put together, with what has to be drawn over it afterwards.
struct Site {
    s: Solid,
    /// Flags: the foot of the pole.
    flags: Vec<[f32; 3]>,
    st: Style,
}

impl Site {
    /// Walls and roof of a house. `at` is the lower left front corner and `size` width, height of the wall and depth.
    #[allow(clippy::too_many_arguments)]
    fn house(&mut self, at: [f32; 3], size: [f32; 3], slope: f32, ridge: Ridge, front: &[Decal]) {
        let st = self.st;
        self.shell(at, size, slope * st.pitch, ridge, st.wall, st.gable, st.roof, front);
    }

    #[allow(clippy::too_many_arguments)]
    fn shell(&mut self, [x, y, z]: [f32; 3], [w, h, d]: [f32; 3], up: f32, ridge: Ridge, wall: Skin, gable: Skin, roof: Skin, front: &[Decal]) {
        let up = up.round();
        // a step of stone under the walls
        let base = skin(self.st.trim.ramp, Cloth::Flat);
        self.s.block([x - 1.0, y, z - 1.0], [w + 2.0, 2.0, d + 2.0], base, base, &[]);
        self.s.block([x, y, z], [w, h, d], wall, wall, front);
        let top = y + h;
        let over = 2.0;
        let edge = Skin { cloth: Cloth::Flat, ..roof }.lift(-0.1);
        let out = |k: f32| over * k;
        match ridge {
            Ridge::Across => {
                let half = d / 2.0;
                let slip = up / half * over;
                let (x0, x1) = (x - out(1.0), x + w + out(1.0));
                let (a, r) = ([z - over, top - slip], [z + half, top + up]);
                self.s.sheet([[x0, a[1], a[0]], [x1, a[1], a[0]], [x1, r[1], r[0]], [x0, r[1], r[0]]], [0.0, r[1] - a[1], r[0] - a[0]], 2.0, roof, edge);
                self.s.sheet([[x1, a[1], z + d + over], [x0, a[1], z + d + over], [x0, r[1], r[0]], [x1, r[1], r[0]]], [0.0, r[1] - a[1], -half - over], 2.0, roof, edge);
                self.ridge([x0, r[1], r[0]], [x1, r[1], r[0]], edge);
            }
            Ridge::Away => {
                let half = w / 2.0;
                let slip = up / half * over;
                self.s.face(&[[x, top, z], [x + w, top, z], [x + half, top + up, z]], [0.0, 1.0, 0.0], gable, &[]);
                let (z0, z1) = (z - out(1.0), z + d + out(1.0));
                let (low, high) = (top - slip, top + up);
                self.s.sheet([[x + w + over, low, z0], [x + w + over, low, z1], [x + half, high, z1], [x + half, high, z0]], [-half - over, high - low, 0.0], 2.0, roof, edge);
                self.s.sheet([[x - over, low, z1], [x - over, low, z0], [x + half, high, z0], [x + half, high, z1]], [half + over, high - low, 0.0], 2.0, roof, edge.lift(0.24));
                self.ridge([x + half, high, z0], [x + half, high, z1], edge);
            }
        }
    }

    /// The beam on top of a roof, and what each people puts on its ends.
    fn ridge(&mut self, a: [f32; 3], z: [f32; 3], edge: Skin) {
        let across = z[0] - a[0] > 1.0;
        let bar = edge.lift(0.26);
        if across {
            self.s.block([a[0], a[1] - 1.0, a[2] - 1.0], [z[0] - a[0], 2.0, 2.0], bar, bar, &[]);
        } else {
            self.s.block([a[0] - 1.0, a[1] - 1.0, a[2]], [2.0, 2.0, z[2] - a[2]], bar, bar, &[]);
        }
        let ends = [a, z];
        match self.st.people {
            sp::ORC | 22 | 25 => {
                let bone = skin(Ramp::new([0x7d6a58, 0xa8927a, 0xcdb99b, 0xe8d8b8, 0xf8eed6, 0xffffff]), Cloth::Flat);
                for (k, e) in ends.into_iter().enumerate() {
                    let lean = if across { if k == 0 { -1.0 } else { 1.0 } } else { 0.0 };
                    self.s.round(e[0] + lean, e[2], (1.4, 0.4), (e[1], e[1] + 6.0), bone, &[]);
                }
            }
            sp::ELF | 20 | 24 => {
                for e in ends {
                    self.s.round(e[0], e[2], (1.0, 0.2), (e[1], e[1] + 5.0), skin(GOLD, Cloth::Flat), &[]);
                }
            }
            sp::DWARF | 21 | 23 => {
                for e in ends {
                    self.s.block([e[0] - 1.5, e[1] - 1.0, e[2] - 1.5], [3.0, 3.0, 3.0], skin(STONE, Cloth::Flat), skin(STONE, Cloth::Flat), &[]);
                }
            }
            _ => {}
        }
    }

    /// The foot of the smoke is its top.
    fn chimney(&mut self, x: f32, y0: f32, y1: f32, z: f32, wide: f32) {
        let c = skin(BRICK.mix(STONE, 0.35), Cloth::Bricks);
        self.s.block([x, y0, z], [wide, y1 - y0, wide], c, skin(IRON, Cloth::Flat).lift(-0.5), &[]);
        let lip = skin(STONE, Cloth::Flat);
        self.s.block([x - 1.0, y1 - 2.0, z - 1.0], [wide + 2.0, 2.0, wide + 2.0], lip, skin(IRON, Cloth::Flat).lift(-0.45), &[]);
    }

    /// Square teeth around the top of a wall.
    fn teeth(&mut self, [x, y, z]: [f32; 3], [w, d]: [f32; 2], c: Skin) {
        let plain = Skin { cloth: Cloth::Flat, ..c };
        self.s.block([x - 1.0, y, z - 1.0], [w + 2.0, 2.0, d + 2.0], plain.lift(0.05), plain.lift(-0.12), &[]);
        let (tooth, gap) = (3.0, 3.0);
        let mut row = |from: f32, long: f32, put: &mut dyn FnMut(&mut Solid, f32, f32)| {
            let n = ((long + gap) / (tooth + gap)).round().max(2.0);
            let pace = (long - tooth) / (n - 1.0);
            for k in 0..n as i32 {
                put(&mut self.s, from + k as f32 * pace, tooth);
            }
        };
        row(x - 1.0, w + 2.0, &mut |s, at, t| s.block([at, y + 2.0, z - 1.0], [t, 3.0, 2.0], plain, plain, &[]));
        row(x - 1.0, w + 2.0, &mut |s, at, t| s.block([at, y + 2.0, z + d - 1.0], [t, 3.0, 2.0], plain, plain, &[]));
        for side in [x - 1.0, x + w - 1.0] {
            row(z - 1.0, d + 2.0, &mut |s, at, t| s.block([side, y + 2.0, at], [2.0, 3.0, t], plain, plain, &[]));
        }
    }

    /// A round tower with its pointed roof.
    fn tower(&mut self, x: f32, z: f32, r: f32, y: (f32, f32), point: f32, wall: Skin, decals: &[Decal]) {
        let plain = Skin { cloth: Cloth::Flat, ..wall };
        self.s.round(x, z, (r + 1.0, r + 1.0), (y.0, y.0 + 2.0), plain, &[]);
        self.s.round(x, z, (r, r), y, wall, decals);
        self.s.round(x, z, (r + 0.5, r + 1.5), (y.1 - 3.0, y.1), plain.lift(0.06), &[]);
        self.s.round(x, z, (r + 2.6, 0.0), (y.1, y.1 + point * self.st.pitch), self.st.roof, &[]);
        self.s.round(x, z, (0.8, 0.8), (y.1 + point * self.st.pitch - 2.0, y.1 + point * self.st.pitch + 2.0), skin(GOLD, Cloth::Flat), &[]);
    }

    fn crate_(&mut self, x: f32, y: f32, z: f32, q: f32) {
        self.s.block([x, y, z], [q, q, q], skin(WOOD, Cloth::Boards), skin(WOOD, Cloth::Flat), &[]);
    }
    fn barrel(&mut self, x: f32, z: f32) {
        self.s.round(x, z, (2.6, 3.0), (0.0, 3.0), skin(WOOD, Cloth::Boards), &[]);
        self.s.round(x, z, (3.0, 2.6), (3.0, 6.0), skin(WOOD, Cloth::Boards), &[]);
    }
    fn hay(&mut self, x: f32, z: f32, r: f32) {
        self.s.ball([x, r * 0.6, z], [r, r, r], skin(STRAW, Cloth::Thatch));
    }
    fn bush(&mut self, x: f32, z: f32, r: f32) {
        self.s.ball([x, r * 0.7, z], [r, r, r], skin(LEAF, Cloth::Rock).lift(0.05));
    }
    fn post(&mut self, x: f32, z: f32, y: (f32, f32), ramp: Ramp) {
        self.s.block([x - 1.0, y.0, z - 1.0], [2.0, y.1 - y.0, 2.0], skin(ramp, Cloth::Flat), skin(ramp, Cloth::Flat), &[]);
    }
}

pub fn building(kind: usize, material: usize, species: usize, variant: usize) -> Pen {
    building_at(kind, material, species, variant, TILE_PX)
}

/// Marks what has a light of its own with an alpha a little short of whole, which the shader looks for: the
/// panes of the windows and the mouths of the forges, or the whole picture.
pub fn lamps(p: &mut Pen, all: bool) {
    let warm = [b'Y', b'y', b'o'].map(|k| letter(k, hex(0)).map_or([0; 3], |c| [c.0, c.1, c.2].map(|v| (v * 255.0).round() as u8)));
    for q in p.map.data_mut().chunks_exact_mut(4).filter(|q| q[3] == 255) {
        if all || warm.iter().any(|w| (0..3).all(|k| q[k].abs_diff(w[k]) < 3)) {
            q[3] = 245;
        }
    }
}

/// Where the smoke comes out, in tiles from the foot of the picture.
pub fn smoke(kind: usize, species: usize, variant: usize) -> Option<(f32, f32)> {
    let mut site = Site { s: Solid::default(), flags: Vec::new(), st: style(1, species) };
    let top = raise(&mut site, kind, 1, variant)?;
    let (a, z) = site.s.width();
    Some(spot(top, -(a + z) / 2.0))
}

/// The same drawing with fewer pixels per tile, for the buttons of the interface.
pub fn building_at(kind: usize, material: usize, species: usize, variant: usize, px: f32) -> Pen {
    let (w, h) = SIZE[kind];
    let own = people_colour(species);
    let mut p = Pen::new(w, h);
    match kind {
        b::CAMPFIRE => campfire(&mut p, variant),
        b::FARM => farm(&mut p, variant),
        _ => {
            let mut site = Site { s: Solid::default(), flags: Vec::new(), st: style(material, species) };
            raise(&mut site, kind, material, variant);
            let (a, z) = site.s.width();
            let dx = -((a + z) / 2.0).round();
            site.s.draw(&mut p, dx, &|k| letter(k, own));
            for f in site.flags {
                let (x, y) = p.pixel(spot(f, dx).0, spot(f, dx).1);
                flag(&mut p, x, y, own);
            }
            if kind == b::VOLCANO {
                lava(&mut p);
            }
        }
    }
    let mut p = if px < TILE_PX { p.shrunk(px) } else { p };
    if kind != b::FARM {
        p.outline();
    }
    if kind == b::WALL && px >= TILE_PX {
        open_ends(&mut p, variant == WALL_ALONG);
    }
    p
}

/// Takes the line off the two ends of a piece of wall, so the next one goes on from it.
fn open_ends(p: &mut Pen, along: bool) {
    let (w, h) = (p.map.width() as usize, p.map.height() as usize);
    let full = |px: &[u8], x: usize, y: usize| px[(y * w + x) * 4 + 3] > 0;
    let px = p.map.data_mut();
    if along {
        for x in 0..w {
            let ends = [(0..h).find(|y| full(px, x, *y)), (0..h).rev().find(|y| full(px, x, *y))];
            ends.into_iter().flatten().for_each(|y| px[(y * w + x) * 4..][..4].fill(0));
        }
    } else {
        for y in 0..h {
            let ends = [(0..w).find(|x| full(px, *x, y)), (0..w).rev().find(|x| full(px, *x, y))];
            ends.into_iter().flatten().for_each(|x| px[(y * w + x) * 4..][..4].fill(0));
        }
    }
}

/// Puts up one building and says where its smoke comes out, if it has any.
fn raise(t: &mut Site, kind: usize, material: usize, variant: usize) -> Option<[f32; 3]> {
    let st = t.st;
    let odd = variant % 2 == 1;
    let more = variant >= 2;
    match kind {
        b::HOUSE => {
            if !odd {
                let glass = if material == 0 { WINDOW } else { SHUTTER };
                let front = [decal(if more { 4 } else { 22 }, 0, DOOR), decal(if more { 15 } else { 3 }, 5, glass), decal(if more { 25 } else { 13 }, 5, glass), decal(if more { 16 } else { 4 }, 3, if material > 1 { FLOWERS } else { &[] })];
                t.house([0.0; 3], [34.0, 18.0, 26.0], 6.0, Ridge::Across, &front);
                if more {
                    t.barrel(36.0, 0.0);
                } else {
                    t.bush(-1.0, 0.0, 3.0);
                }
                t.chimney(if more { 24.0 } else { 5.0 }, 20.0, 32.0, 15.0, 4.0);
                Some([if more { 26.0 } else { 7.0 }, 33.0, 17.0])
            } else {
                let front = [decal(if more { 17 } else { 4 }, 0, DOOR), decal(if more { 4 } else { 16 }, 5, WINDOW)];
                t.house([0.0; 3], [28.0, 16.0, 28.0], 11.0, Ridge::Away, &front);
                if more {
                    t.crate_(-4.0, 0.0, 0.0, 5.0);
                } else {
                    t.bush(30.0, 1.0, 3.0);
                }
                t.chimney(19.0, 16.0, 31.0, 16.0, 4.0);
                Some([21.0, 32.0, 18.0])
            }
        }
        b::GRANARY => {
            let red = Skin { ramp: st.wall.ramp.mix(BRICK, 0.75), cloth: Cloth::Boards, lift: 0.0 };
            let front = [decal(14, 0, BARN), decal(3, 5, SMALL), decal(33, 5, SMALL)];
            t.shell([0.0; 3], [40.0, 15.0, 32.0], 13.0 * st.pitch, Ridge::Away, red, red, st.roof, &front);
            t.s.face(&[[17.0, 16.0, -0.2], [23.0, 16.0, -0.2], [23.0, 21.0, -0.2], [17.0, 21.0, -0.2]], [0.0, 1.0, 0.0], red, &[decal(0, 0, HATCH)]);
            t.hay(-1.0, 1.0, 4.4);
            t.hay(4.0, -1.0, 3.2);
            if odd {
                t.barrel(43.0, 0.0);
            } else {
                t.crate_(41.0, 0.0, -1.0, 5.0);
            }
            None
        }
        b::WALL => {
            let c = Skin { ramp: st.wall.ramp.mix(STONE, 0.6), cloth: Cloth::Blocks, lift: 0.0 };
            let plain = Skin { cloth: Cloth::Flat, ..c };
            // one tile of wall from edge to edge: across the screen, or along it
            if variant == WALL_ALONG {
                t.s.block([8.0, 0.0, 0.0], [9.0, 15.0, WALL_DEPTH], c, c, &[]);
                t.s.block([7.0, 15.0, 0.0], [11.0, 2.0, WALL_DEPTH], plain, plain.lift(-0.05), &[]);
                for z in [2.0, 14.0, 26.0] {
                    for x in [7.0, 15.0] {
                        t.s.block([x, 17.0, z], [3.0, 4.0, 5.0], plain, plain, &[]);
                    }
                }
            } else {
                t.s.block([0.0; 3], [25.0, 15.0, 8.0], c, c, &[]);
                t.s.block([0.0, 15.0, -1.0], [25.0, 2.0, 10.0], plain, plain.lift(-0.05), &[]);
                for x in [0.0, 8.0, 16.0] {
                    t.s.block([x + 2.0, 17.0, -1.0], [5.0, 4.0, 3.0], plain, plain, &[]);
                }
            }
            None
        }
        b::TOWER => {
            let c = Skin { ramp: st.wall.ramp.mix(STONE, 0.5), cloth: Cloth::Bricks, lift: 0.0 };
            t.tower(0.0, 8.0, 7.5, (0.0, 34.0), 16.0, c, &[decal(-1, 22, SLIT), decal(-1, 11, SLIT)]);
            None
        }
        b::CASTLE => {
            let c = Skin { ramp: st.wall.ramp.mix(STONE, 0.65), cloth: Cloth::Blocks, lift: 0.0 };
            let (w, d) = (64.0, 38.0);
            // towers behind, the walls between them, the keep, then the front with its gate
            for x in [0.0, w] {
                t.tower((x - w / 2.0) * 0.72 + w / 2.0, d, 6.0, (0.0, 25.0), 13.0, c, &[]);
                t.s.block([x - 2.0, 0.0, 2.0], [4.0, 17.0, d], c, c.lift(-0.04), &[]);
            }
            t.s.block([0.0, 0.0, d], [w, 17.0, 4.0], c, c, &[]);
            t.s.block([17.0, 0.0, 13.0], [30.0, 36.0, 18.0], c, c.lift(-0.06), &[decal(4, 22, ARCH), decal(20, 22, ARCH)]);
            t.teeth([17.0, 36.0, 13.0], [30.0, 18.0], c);
            t.tower(32.0, 22.0, 7.0, (34.0, 50.0), 14.0, c, &[decal(-1, 7, SLIT)]);
            t.s.block([0.0, 0.0, 0.0], [w, 18.0, 4.0], c, c, &[decal(26, 0, GATE), decal(14, 6, BANNER), decal(43, 6, BANNER)]);
            t.teeth([0.0, 18.0, 0.0], [w, 4.0], c);
            for x in [0.0, w] {
                t.tower(x, 0.0, 7.0, (0.0, 26.0), 14.0, c, &[decal(-1, 13, SLIT)]);
            }
            t.flags.push([32.0, 50.0 + 14.0 * st.pitch, 22.0]);
            None
        }
        b::SAWMILL => {
            let open = [decal(3, 0, DOOR), decal(12, 5, SMALL)];
            t.house([0.0; 3], [24.0, 17.0, 22.0], 5.0, Ridge::Across, &open);
            // the lean-to where the saw is
            for (x, z) in [(44.0, 1.0), (44.0, 16.0)] {
                t.post(x, z, (0.0, 11.0), DARK_WOOD);
            }
            let edge = Skin { cloth: Cloth::Flat, ..st.roof }.lift(-0.08);
            t.s.sheet([[47.0, 14.0, 5.0], [47.0, 14.0, 21.0], [25.0, 17.0, 21.0], [25.0, 17.0, 5.0]], [-22.0, 3.0, 0.0], 2.0, st.roof.lift(0.1), edge);
            t.s.block([28.0, 0.0, 1.0], [15.0, 4.0, 6.0], skin(WOOD, Cloth::Boards), skin(WOOD, Cloth::Flat), &[]);
            t.s.face(&[[31.0, 3.0, 3.0], [40.0, 3.0, 3.0], [40.0, 10.0, 3.0], [31.0, 10.0, 3.0]], [0.0, 1.0, 0.0], skin(IRON, Cloth::Flat), &[decal(0, 0, SAW)]);
            for (x, y) in [(-7.0, 2.6), (-1.8, 2.6), (-4.4, 7.0)] {
                t.s.log(x, y, 2.6, (-3.0, 11.0), skin(WOOD, Cloth::Flat));
            }
            None
        }
        b::MINE => {
            let c = skin(STONE.mix(CLAY, 0.15), Cloth::Rock);
            t.s.ball([4.0, 0.0, 16.0], [18.0, 27.0, 15.0], c);
            t.s.ball([18.0, 0.0, 14.0], [13.0, 18.0, 12.0], c);
            t.s.ball([-8.0, 0.0, 12.0], [9.0, 12.0, 9.0], c);
            let hole = skin(IRON, Cloth::Flat).lift(-0.9);
            t.s.block([-3.0, 0.0, -1.0], [14.0, 14.0, 8.0], hole, skin(WOOD, Cloth::Boards), &[]);
            for x in [-3.0, 11.0] {
                t.post(x, -1.0, (0.0, 14.0), WOOD);
            }
            t.s.block([-6.0, 13.0, -3.0], [20.0, 3.0, 5.0], skin(WOOD, Cloth::Flat), skin(WOOD, Cloth::Boards), &[]);
            // rails and the cart
            for x in [1.0, 6.0] {
                t.s.block([x, 0.0, -4.0], [1.0, 1.0, 5.0], skin(IRON, Cloth::Flat), skin(IRON, Cloth::Flat), &[]);
            }
            let ore = [GOLD, Ramp::new([0x3b2360, 0x5a3a96, 0x7e5ac8, 0xa67eec, 0xcbb0ff, 0xf0e4ff]), Ramp::of(hex(0xc8704a)), IRON][variant % 4];
            for (x, z) in [(2.0, 0.0), (5.0, 1.0), (3.6, -1.0)] {
                t.s.ball([x, 6.5, z], [2.2, 2.0, 2.0], skin(ore, Cloth::Flat).lift(0.15));
            }
            t.s.block([0.0, 1.0, -3.0], [8.0, 5.0, 5.0], skin(IRON, Cloth::Boards), skin(IRON, Cloth::Flat).lift(-0.3), &[]);
            None
        }
        b::FORGE => {
            let dark = Skin { ramp: st.wall.ramp.mix(STONE, 0.7), cloth: Cloth::Bricks, lift: -0.04 };
            let roof = Skin { ramp: st.roof.ramp.mix(IRON, 0.35), ..st.roof };
            t.shell([0.0; 3], [34.0, 18.0, 26.0], 6.0 * st.pitch, Ridge::Across, dark, dark, roof, &[decal(4, 1, FIRE), decal(16, 0, DOOR), decal(26, 6, SMALL)]);
            t.chimney(4.0, 18.0, 37.0, 12.0, 8.0);
            // the anvil on its stump, and the barrel to cool the iron
            t.s.round(29.0, -3.0, (2.4, 2.4), (0.0, 3.0), skin(WOOD, Cloth::Boards), &[]);
            t.s.block([26.0, 3.0, -4.0], [6.0, 2.0, 2.0], skin(IRON, Cloth::Flat).lift(0.12), skin(IRON, Cloth::Flat).lift(0.2), &[]);
            Some([8.0, 38.0, 16.0])
        }
        b::MARKET => {
            let board = skin(WOOD, Cloth::Boards);
            t.s.block([0.0, 0.0, 0.0], [46.0, 8.0, 9.0], board, skin(WOOD, Cloth::Flat), &[]);
            let goods = [hex(0xe4483b), hex(0xf5b83a), hex(0x7fb544), hex(0xef8432), hex(0xb887e0)];
            for k in 0..5 {
                let c = Ramp::of(goods[(k + variant) % 5]);
                let x = 1.5 + k as f32 * 9.0;
                t.s.block([x, 8.0, 0.5], [7.5, 2.0, 8.0], skin(DARK_WOOD, Cloth::Flat).lift(0.12), skin(DARK_WOOD, Cloth::Flat), &[]);
                for j in 0..6 {
                    t.s.ball([x + 1.4 + (j % 3) as f32 * 2.3, 10.6, 2.6 + (j / 3) as f32 * 3.6], [1.5, 1.6, 1.6], skin(c, Cloth::Flat).lift(0.1));
                }
            }
            for (x, z) in [(1.0, 8.0), (45.0, 8.0)] {
                t.post(x, z, (0.0, 20.0), DARK_WOOD);
            }
            let own = Ramp::of(people_colour(st.people));
            let cloth = skin(own, Cloth::Stripes(hex(0xfff3dc)));
            t.s.sheet([[-2.0, 20.0, 6.0], [48.0, 20.0, 6.0], [48.0, 25.0, 20.0], [-2.0, 25.0, 20.0]], [0.0, 5.0, 14.0], 3.0, cloth.lift(0.05), cloth);
            t.barrel(-4.0, 3.0);
            None
        }
        b::TEMPLE => {
            let c = skin(MARBLE.mix(st.trim.ramp, 0.2), Cloth::Flat);
            let wall = Skin { cloth: Cloth::Blocks, ..c };
            for k in 0..3 {
                let q = k as f32 * 2.0;
                t.s.block([q, q, q], [54.0 - q * 2.0, 2.0, 40.0 - q * 2.0], c, c.lift(0.04), &[]);
            }
            t.s.block([11.0, 6.0, 14.0], [32.0, 22.0, 18.0], wall.lift(-0.08), wall, &[decal(12, 0, GLOW)]);
            for x in [8.0, 18.0, 36.0, 46.0] {
                t.s.round(x, 8.0, (3.0, 3.0), (6.0, 8.0), c, &[]);
                t.s.round(x, 8.0, (2.5, 2.2), (8.0, 26.0), c, &[]);
                t.s.round(x, 8.0, (2.4, 3.2), (25.0, 28.0), c, &[]);
            }
            t.s.block([4.0, 28.0, 4.0], [46.0, 4.0, 30.0], c, c, &[]);
            let frieze = Skin { ramp: Ramp::of(people_colour(st.people)).mix(MARBLE, 0.35), cloth: Cloth::Flat, lift: 0.0 };
            t.s.face(&[[4.0, 32.0, 4.0], [50.0, 32.0, 4.0], [27.0, 44.0, 4.0]], [0.0, 1.0, 0.0], frieze, &[decal(20, 2, ROSE)]);
            let edge = c.lift(0.05);
            t.s.sheet([[52.0, 31.0, 2.0], [52.0, 31.0, 36.0], [27.0, 45.0, 36.0], [27.0, 45.0, 2.0]], [-25.0, 14.0, 0.0], 2.0, st.roof, edge);
            t.s.sheet([[2.0, 31.0, 36.0], [2.0, 31.0, 2.0], [27.0, 45.0, 2.0], [27.0, 45.0, 36.0]], [25.0, 14.0, 0.0], 2.0, st.roof, edge);
            t.s.ball([27.0, 47.0, 3.0], [2.6, 2.6, 2.6], skin(GOLD, Cloth::Flat));
            None
        }
        b::TOWN_HALL => {
            t.house([0.0; 3], [48.0, 19.0, 26.0], 6.0, Ridge::Across, &[decal(5, 6, SHUTTER), decal(35, 6, SHUTTER)]);
            let c = Skin { ramp: st.wall.ramp.mix(STONE, 0.3), cloth: Cloth::Bricks, lift: 0.0 };
            t.s.block([16.0, 0.0, -4.0], [16.0, 36.0, 16.0], c, c, &[decal(3, 0, WIDE_DOOR), decal(5, 28, CLOCK), decal(5, 14, ARCH)]);
            let plain = Skin { cloth: Cloth::Flat, ..c };
            t.s.block([15.0, 35.0, -5.0], [18.0, 2.0, 18.0], plain, plain, &[]);
            let (a, z, top) = ([14.0, 37.0, -6.0], [34.0, 37.0, 14.0], [24.0, 37.0 + 13.0 * st.pitch, 4.0]);
            t.s.face(&[a, [z[0], a[1], a[2]], top], [0.0, top[1] - a[1], 10.0], st.roof, &[]);
            t.s.face(&[[z[0], a[1], a[2]], z, top], [-10.0, top[1] - a[1], 0.0], st.roof, &[]);
            t.s.face(&[[a[0], a[1], z[2]], a, top], [10.0, top[1] - a[1], 0.0], st.roof, &[]);
            t.s.face(&[z, [a[0], a[1], z[2]], top], [0.0, top[1] - a[1], -10.0], st.roof, &[]);
            t.flags.push(top);
            None
        }
        b::BANK => {
            let c = skin(MARBLE.mix(CLAY, 0.4), Cloth::Blocks);
            let plain = Skin { cloth: Cloth::Flat, ..c };
            t.s.block([-1.0, 0.0, -3.0], [48.0, 3.0, 30.0], plain, plain, &[]);
            t.s.block([1.0, 3.0, 2.0], [44.0, 20.0, 22.0], c, c, &[decal(17, 0, VAULT)]);
            for x in [4.0, 12.0, 34.0, 42.0] {
                t.s.round(x, 0.0, (2.4, 2.2), (3.0, 22.0), plain.lift(0.03), &[]);
            }
            t.s.block([-1.0, 22.0, -3.0], [48.0, 3.0, 28.0], plain.lift(0.04), plain, &[]);
            t.s.block([4.0, 25.0, 2.0], [38.0, 4.0, 18.0], c, st.roof.lift(-0.05), &[]);
            t.s.block([17.0, 25.0, -3.0], [12.0, 11.0, 4.0], plain, plain, &[decal(2, 1, COIN)]);
            for (x, z) in [(1.0, 23.0), (45.0, 23.0), (1.0, -2.0), (45.0, -2.0)] {
                t.s.ball([x, 27.0, z], [2.0, 2.2, 2.0], skin(GOLD, Cloth::Flat));
            }
            None
        }
        b::LIBRARY => {
            let front = [decal(3, 4, ARCH), decal(11, 4, ARCH), decal(29, 4, ARCH), decal(37, 4, ARCH), decal(18, 0, WIDE_DOOR), decal(17, 14, BOOK)];
            t.house([0.0; 3], [46.0, 23.0, 30.0], 13.0, Ridge::Away, &front);
            t.bush(-2.0, 0.0, 3.0);
            t.bush(48.0, 0.0, 3.0);
            None
        }
        b::TAVERN => {
            // the upper floor goes out over the lower one
            let low = Skin { ramp: st.wall.ramp.mix(STONE, 0.4), cloth: Cloth::Bricks, lift: 0.0 };
            t.s.block([1.0, 0.0, 1.0], [42.0, 14.0, 22.0], low, low, &[decal(16, 0, WIDE_DOOR), decal(5, 3, WINDOW), decal(30, 3, WINDOW)]);
            let wall = if material == 0 { st.wall } else { skin(LIME.mix(CLAY, 0.45), Cloth::Beams) };
            t.shell([0.0, 14.0, -1.0], [44.0, 13.0, 26.0], 6.0 * st.pitch, Ridge::Across, wall, wall, st.roof, &[decal(6, 4, SMALL), decal(20, 4, SMALL), decal(34, 4, SMALL)]);
            t.chimney(6.0, 29.0, 41.0, 14.0, 4.0);
            t.s.block([43.0, 13.0, -3.0], [9.0, 1.0, 1.0], skin(DARK_WOOD, Cloth::Flat), skin(DARK_WOOD, Cloth::Flat), &[]);
            t.s.face(&[[44.0, 5.0, -3.0], [52.0, 5.0, -3.0], [52.0, 12.0, -3.0], [44.0, 12.0, -3.0]], [0.0, 1.0, 0.0], skin(WOOD, Cloth::Flat), &[decal(0, 0, MUG)]);
            t.barrel(-2.0, 0.0);
            t.barrel(-5.0, 6.0);
            Some([8.0, 42.0, 16.0])
        }
        b::BARRACKS => {
            let c = Skin { ramp: st.wall.ramp.mix(STONE, 0.55), cloth: Cloth::Blocks, lift: 0.0 };
            t.s.block([0.0, 0.0, 0.0], [46.0, 21.0, 26.0], c, c.lift(-0.06), &[decal(18, 0, WIDE_DOOR), decal(7, 6, CREST), decal(33, 6, CREST), decal(19, 12, SWORDS)]);
            t.teeth([0.0, 21.0, 0.0], [46.0, 26.0], c);
            t.s.block([29.0, 21.0, 9.0], [12.0, 9.0, 11.0], c, c.lift(-0.06), &[decal(4, 2, SMALL)]);
            t.teeth([29.0, 30.0, 9.0], [12.0, 11.0], c);
            t.flags.push([8.0, 21.0, 12.0]);
            // spears against the wall
            for x in [-3.0, -6.0] {
                t.s.block([x, 0.0, 0.0], [1.0, 16.0, 1.0], skin(WOOD, Cloth::Flat), skin(WOOD, Cloth::Flat), &[]);
                t.s.round(x + 0.5, 0.5, (1.5, 0.0), (16.0, 20.0), skin(IRON, Cloth::Flat).lift(0.2), &[]);
            }
            None
        }
        b::WELL => {
            let c = skin(STONE, Cloth::Bricks);
            t.s.round(0.0, 7.0, (7.5, 7.5), (0.0, 7.0), c, &[]);
            t.s.round(0.0, 7.0, (5.6, 5.6), (7.0, 7.1), skin(Ramp::new([0x16263f, 0x1d3a5c, 0x28567f, 0x3f86b0, 0x74bfd8, 0xbfe8ef]), Cloth::Flat).lift(-0.1), &[]);
            for x in [-6.5, 6.5] {
                t.post(x, 7.0, (6.0, 19.0), DARK_WOOD);
            }
            t.s.block([-6.0, 16.0, 6.5], [12.0, 1.5, 1.5], skin(WOOD, Cloth::Flat), skin(WOOD, Cloth::Flat), &[]);
            t.s.round(0.0, 7.0, (1.6, 2.0), (9.0, 12.0), skin(WOOD, Cloth::Flat), &[]);
            t.s.block([-0.4, 12.0, 6.6], [1.0, 4.0, 1.0], skin(STRAW, Cloth::Flat), skin(STRAW, Cloth::Flat), &[]);
            let edge = Skin { cloth: Cloth::Flat, ..st.roof }.lift(-0.08);
            t.s.sheet([[-9.0, 18.0, 0.0], [9.0, 18.0, 0.0], [9.0, 25.0, 7.0], [-9.0, 25.0, 7.0]], [0.0, 7.0, 7.0], 1.5, st.roof, edge);
            t.s.sheet([[9.0, 18.0, 14.0], [-9.0, 18.0, 14.0], [-9.0, 25.0, 7.0], [9.0, 25.0, 7.0]], [0.0, 7.0, -7.0], 1.5, st.roof, edge);
            None
        }
        b::WINDMILL => {
            let c = Skin { lift: 0.02, cloth: if material == 1 { Cloth::Boards } else { st.wall.cloth }, ramp: st.wall.ramp.mix(LIME, 0.3) };
            let c = if c.cloth == Cloth::Beams { Skin { cloth: Cloth::Bricks, ..c } } else { c };
            let base = skin(STONE, Cloth::Bricks);
            t.s.round(0.0, 12.0, (15.0, 14.4), (0.0, 6.0), base, &[]);
            t.s.round(0.0, 12.0, (13.6, 8.8), (6.0, 41.0), c, &[decal(-3, 14, WINDOW), decal(-2, 26, SMALL)]);
            t.s.round(0.0, 12.0, (15.0, 14.0), (0.0, 9.0), base, &[decal(-3, 0, DOOR)]);
            t.s.round(0.0, 12.0, (10.4, 10.4), (40.0, 42.0), skin(DARK_WOOD, Cloth::Flat), &[]);
            t.s.round(0.0, 12.0, (10.6, 1.0), (42.0, 42.0 + 13.0 * st.pitch), st.roof, &[]);
            t.s.block([-1.5, 41.0, -2.0], [3.0, 3.0, 8.0], skin(DARK_WOOD, Cloth::Flat), skin(DARK_WOOD, Cloth::Flat), &[]);
            None
        }
        b::PORT => {
            let deck = skin(WOOD, Cloth::Boards);
            for (x, z) in [(38.0, 24.0), (54.0, 24.0), (70.0, 24.0), (38.0, 1.0), (54.0, 1.0), (70.0, 1.0)] {
                t.post(x, z, (0.0, 6.0), DARK_WOOD);
            }
            t.s.block([32.0, 5.0, 0.0], [40.0, 3.0, 26.0], skin(WOOD, Cloth::Flat), deck, &[]);
            t.house([0.0; 3], [32.0, 18.0, 26.0], 6.0, Ridge::Across, &[decal(19, 0, DOOR), decal(5, 5, SHUTTER)]);
            t.crate_(35.0, 8.0, 6.0, 7.0);
            t.crate_(43.0, 8.0, 9.0, 6.0);
            t.crate_(38.0, 15.0, 8.0, 5.0);
            // the crane and its load
            t.s.block([60.0, 8.0, 16.0], [3.0, 26.0, 3.0], skin(DARK_WOOD, Cloth::Flat).lift(0.05), deck, &[]);
            t.s.block([54.0, 33.0, 16.5], [22.0, 2.0, 2.0], skin(WOOD, Cloth::Flat), deck, &[]);
            t.s.block([73.0, 21.0, 17.0], [1.0, 12.0, 1.0], skin(STRAW, Cloth::Flat), deck, &[]);
            t.crate_(70.5, 15.0, 15.0, 6.0);
            t.barrel(66.0, 3.0);
            None
        }
        b::VOLCANO => {
            let c = skin(Ramp::new([0x211923, 0x35262d, 0x4e3839, 0x6b4f49, 0x8a6b5c, 0xaa8c76]), Cloth::Rock);
            t.s.round(0.0, 20.0, (39.0, 25.0), (-6.0, 12.0), c, &[]);
            t.s.round(0.0, 20.0, (25.0, 11.0), (12.0, 42.0), c, &[]);
            None
        }
        _ => {
            // what is left of a wall
            let c = skin(STONE.mix(CLAY, 0.2), Cloth::Bricks);
            let top = Skin { cloth: Cloth::Rock, ..c };
            let heights: [&[(f32, f32)]; 2] = [&[(0.0, 14.0), (4.0, 11.0), (8.0, 5.0), (12.0, 3.0)], &[(0.0, 4.0), (4.0, 8.0), (8.0, 15.0), (12.0, 10.0)]];
            for &(x, h) in heights[variant % 2] {
                t.s.block([x, 0.0, 6.0], [4.0, h, 4.0], c, top, &[]);
            }
            t.s.block([if odd { 12.0 } else { 0.0 }, 0.0, 0.0], [4.0, if odd { 6.0 } else { 9.0 }, 6.0], c, top, &[]);
            t.s.block([6.0, 0.0, -1.0], [4.0, 2.0, 3.0], c, top, &[]);
            t.bush(if odd { 2.0 } else { 15.0 }, 2.0, 2.4);
            None
        }
    }
}

fn campfire(p: &mut Pen, variant: usize) {
    let mut s = Solid::default();
    for k in 0..9 {
        let a = k as f32 / 9.0 * std::f32::consts::TAU + 0.2;
        s.ball([a.cos() * 8.0, 1.0, 9.0 + a.sin() * 10.0], [2.3, 2.2, 2.6], skin(STONE, Cloth::Flat));
    }
    for (x, z) in [(-3.0, 4.0), (2.4, 5.0), (0.0, 9.0)] {
        s.log(x, 2.2, 1.8, (z, z + 8.0), skin(DARK_WOOD, Cloth::Flat));
    }
    s.draw(p, 0.0, &|_| None);
    flame(p, 0.0, 0.45, 0.92 + 0.08 * (variant % 2) as f32);
}

/// Seen from above, because people walk on it: furrows and what grows between them.
fn farm(p: &mut Pen, variant: usize) {
    const SOIL: Ramp = Ramp::new([0x3d2620, 0x54362a, 0x6e4936, 0x895f45, 0xa67a58, 0xc29872]);
    p.block(-1.0, 0.0, 1.0, 2.0, |x, y, w, h| {
        let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
        let clod = grain(x, y, 5);
        let corner = (x < 2 || x >= w - 2) && (y < 2 || y >= h - 2) && (x == 0 || x == w - 1) == (y == 0 || y == h - 1) && edge;
        if corner {
            return None;
        }
        Some(SOIL.step(if edge { 1 } else { [3, 4, 3, 2, 1, 2][(y % 6) as usize] + (clod > 0.9) as i32 - (clod < 0.08) as i32 }))
    });
    const WHEAT: &[&str] = &[".H.", "HhH", ".hH", ".h.", ".l."];
    const GREENS: &[&str] = &["G.g", "gGg", ".gG", ".g."];
    const PUMPKIN: &[&str] = &[".g..", "oOoG", "oOoo", ".oo."];
    const CORN: &[&str] = &[".G..", "GgYG", ".gYg", "Gg.G", ".g..", ".g.."];
    let crop = [WHEAT, GREENS, PUMPKIN, CORN][variant % 4];
    let c = |k: u8| {
        Some(match k {
            b'H' => hex(0xf9dc7c),
            b'h' => hex(0xd8a23c),
            b'l' => hex(0x8f7a34),
            b'G' => hex(0x9ed04f),
            b'g' => hex(0x4c8a3a),
            b'O' => hex(0xf9a63f),
            b'o' => hex(0xd96d2a),
            b'Y' => hex(0xffe27a),
            _ => return None,
        })
    };
    let pace = crop[0].len() as i32 + 1;
    let (x0, y0) = p.pixel(-1.0, 2.0);
    for row in 0..5 {
        for k in 0..(29 / pace) {
            let jump = (grain(k, row, 3) * 2.0) as i32;
            p.stamp(x0 + 1 + k * pace + (row % 2), y0 + 5 + row * 6 - crop.len() as i32 + jump - 2, crop, c);
        }
    }
}

/// What runs down the volcano, from the mouth to the foot.
fn lava(p: &mut Pen) {
    let c = [hex(0x8f1f1c), hex(0xe2431b), hex(0xff8a2b), hex(0xffd25a), hex(0xfff3b4)];
    let (mx, my) = p.pixel(0.0, 56.0 / 16.0);
    for y in -6..=6i32 {
        for x in -10..=10i32 {
            let d = (x as f32 / 9.4).powi(2) + (y as f32 / 6.0).powi(2);
            if d < 1.0 {
                let heat = 1.0 - d + (grain(x, y, 4) - 0.5) * 0.5;
                p.dot(mx + x, my + y, c[((heat * 4.4) as i32 + 1).clamp(1, 4) as usize]);
            }
        }
    }
    for (from, bend, long, wide) in [(-6i32, -1.0f32, 26i32, 1i32), (1, 0.25, 42, 2), (7, 1.1, 21, 1)] {
        let mut x = from as f32;
        for k in 0..long {
            x += bend * 0.42 + (grain(k / 3, from, 9) - 0.5) * 1.2;
            let half = if k > long - 5 { 0 } else { wide };
            for d in -half - 1..=half + 1 {
                let tone = if d.abs() == half + 1 { 0 } else if d.abs() == half { 1 } else { 3 - (k * 3 / long) + (grain(d, k, 2) > 0.8) as i32 };
                let (ix, iy) = (mx + x as i32 + d, my + 5 + k);
                if !p.is_empty(ix, iy) {
                    p.dot(ix, iy, c[tone.clamp(0, 4) as usize]);
                }
            }
        }
    }
}

/// The four sails of the windmill, alone: the drawing turns them. Centred.
pub fn sails() -> Pen {
    let mut p = Pen::new(3.6, 3.6);
    let (wood, cloth, shade) = (hex(0x6b4632), hex(0xfbf1dc), hex(0xd8c8a8));
    let (cx, cy) = p.pixel(0.0, 1.8);
    for k in 0..4 {
        let turn = |x: i32, y: i32| match k { 0 => (x, y), 1 => (-y, x), 2 => (-x, -y), _ => (y, -x) };
        let mut put = |x: i32, y: i32, c: C| {
            let (a, b) = turn(x, y);
            p.dot(cx + a, cy + b, c);
        };
        for r in 5..27 {
            for s in 1..7 {
                let frame = r % 5 == 1 || s == 6 || r == 26;
                put(r, s, if frame { hex(0xa57f56) } else if (r + s) % 7 == 0 { shade } else { cloth });
            }
        }
        for r in 0..28 {
            put(r, 0, wood);
            put(r, -1, hex(0x8f6345));
        }
    }
    for y in -2..=2i32 {
        for x in -2..=2i32 {
            if x.abs() + y.abs() < 4 {
                p.dot(cx + x, cy + y, if x + y < 0 { hex(0xd6a673) } else { hex(0x714835) });
            }
        }
    }
    p.outline();
    p
}

fn flag(p: &mut Pen, x: i32, y: i32, own: C) {
    for k in 0..11 {
        p.dot(x, y - k, hex(0x5a4038));
        p.dot(x - 1, y - k, hex(0x8f6a4b));
    }
    let rows: [&[u8]; 6] = [b"pp......", b"PppppPp.", b"PpppPPpp", b"PppPPPpp", b"PpPP.PPp", b".PP....."];
    for (j, r) in rows.iter().enumerate() {
        for (i, k) in r.iter().enumerate() {
            if let Some(c) = letter(*k, own) {
                p.dot(x + 1 + i as i32, y - 11 + j as i32, c);
            }
        }
    }
}

/// Fire, in the pictures of `FLAMES`: tongues that climb and break off.
pub fn flame(p: &mut Pen, x: f32, y: f32, h: f32) {
    burn(p, x, y, h, 0);
}

pub const FLAMES: usize = 6;

pub fn burn(p: &mut Pen, x: f32, y: f32, h: f32, frame: usize) {
    const HOT: [C; 5] = [hex(0xb4241c), hex(0xec5a1e), hex(0xff9a2c), hex(0xffd65a), hex(0xfffbd6)];
    let (cx, foot) = p.pixel(x, y);
    let tall = h * p.scale();
    let half = tall * 0.36;
    let turn = frame as f32 / FLAMES as f32 * std::f32::consts::TAU;
    for j in 0..(tall * 1.15) as i32 {
        let up = j as f32 / tall;
        // wide low, narrow at the tip, bending more the higher it goes
        let lean = (turn + up * 4.2).sin() * up * half * 0.55;
        let wide = half * (up * 5.0).min(1.0).sqrt() * (1.0 - up.min(1.0)).powf(0.75);
        for d in -(half as i32) - 3..=half as i32 + 3 {
            let off = (d as f32 - lean).abs();
            let lick = (grain(d.div_euclid(2) + 40, (j - frame as i32 * 3).rem_euclid(18).div_euclid(3), 7) - 0.4) * 3.2 * up;
            let room = wide + lick;
            if off > room || (up > 0.86 && grain(d, j / 2 + frame as i32 * 5, 3) > 0.4) {
                continue;
            }
            let heat = (1.0 - off / room.max(0.5)) * (1.25 - up);
            p.dot(cx + d, foot - 1 - j, HOT[((heat * 5.2) as i32).clamp(0, 4) as usize]);
        }
    }
}
