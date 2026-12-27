//! The whole state as named fields, hashed one by one.
//!
//! It was built to prove this port against the TypeScript original, field by field after each system. It stays
//! because the golden hashes of `tests/golden` are what guarantees that a seed still gives the same world: an
//! optimization that changes one of them changed the game.

use crate::data::{SPECIES_COUNT, TECH_COUNT};
use crate::generation::{Options, SHAPES, populate};
use crate::powers;
use crate::world::World;

pub enum Values<'a> {
    U8(&'a [u8]),
    I16(&'a [i16]),
    I32(&'a [i32]),
    U32(&'a [u32]),
    F32(&'a [f32]),
    F64(Vec<f64>),
}

impl Values<'_> {
    /// FNV over 32-bit words of the raw bytes, with a mix so the high bits reach the low ones.
    pub fn hash(&self) -> u32 {
        let mut h = Hasher::new(self.byte_len());
        match self {
            Values::U8(v) => {
                let words = v.chunks_exact(4);
                let rest = words.remainder();
                words.for_each(|b| h.word(u32::from_le_bytes([b[0], b[1], b[2], b[3]])));
                rest.iter().for_each(|b| h.word(*b as u32));
            }
            Values::I16(v) => {
                let words = v.chunks_exact(2);
                let rest = words.remainder();
                words.for_each(|b| h.word(b[0] as u16 as u32 | (b[1] as u16 as u32) << 16));
                rest.iter().flat_map(|b| b.to_le_bytes()).for_each(|b| h.word(b as u32));
            }
            Values::I32(v) => v.iter().for_each(|n| h.word(*n as u32)),
            Values::U32(v) => v.iter().for_each(|n| h.word(*n)),
            Values::F32(v) => v.iter().for_each(|n| h.word(n.to_bits())),
            Values::F64(v) => v.iter().for_each(|n| h.double(*n)),
        }
        h.state
    }

    fn byte_len(&self) -> usize {
        match self {
            Values::U8(v) => v.len(),
            Values::I16(v) => v.len() * 2,
            Values::I32(v) => v.len() * 4,
            Values::U32(v) => v.len() * 4,
            Values::F32(v) => v.len() * 4,
            Values::F64(v) => v.len() * 8,
        }
    }

    pub fn to_vec(&self) -> Vec<f64> {
        match self {
            Values::U8(v) => v.iter().map(|n| *n as f64).collect(),
            Values::I16(v) => v.iter().map(|n| *n as f64).collect(),
            Values::I32(v) => v.iter().map(|n| *n as f64).collect(),
            Values::U32(v) => v.iter().map(|n| *n as f64).collect(),
            Values::F32(v) => v.iter().map(|n| *n as f64).collect(),
            Values::F64(v) => v.clone(),
        }
    }
}

struct Hasher {
    state: u32,
}

impl Hasher {
    fn new(bytes: usize) -> Self {
        Hasher { state: 0x811c9dc5 ^ bytes as u32 }
    }

    #[inline]
    fn word(&mut self, w: u32) {
        self.state = (self.state ^ w).wrapping_mul(0x01000193);
        self.state ^= self.state >> 15;
    }

    fn double(&mut self, n: f64) {
        let bits = n.to_bits();
        self.word(bits as u32);
        self.word((bits >> 32) as u32);
    }
}

/// Hash of a text, over its UTF-16 units.
pub fn hash_text(text: &str) -> u32 {
    let mut h = Hasher::new(text.encode_utf16().count() * 8);
    text.encode_utf16().for_each(|u| h.double(u as f64));
    h.state
}

/// Every field, in a fixed order.
pub fn fields(w: &World) -> Vec<(&'static str, Values<'_>)> {
    use Values::*;
    let (g, c, r) = (&w.grid, &w.creatures, &w.routes);
    let mut out = vec![
        ("grid.alt", U8(&g.alt)),
        ("grid.biome", U8(&g.biome)),
        ("grid.humidity", U8(&g.humidity)),
        ("grid.temp", U8(&g.temp)),
        ("grid.vegetation", U8(&g.vegetation)),
        ("grid.fire", U8(&g.fire)),
        ("grid.territory", I16(&g.territory)),
        ("grid.building", U8(&g.building)),
        ("grid.village", I16(&g.village)),
        ("grid.occupancy", I32(&g.occupancy)),
        ("grid.road", U8(&g.road)),
        ("grid.resource", U8(&g.resource)),
        ("grid.resource_amount", U8(&g.resource_amount)),
        ("grid.finish", U8(&g.finish)),
        ("grid.hue", U8(&g.hue)),
        ("grid.dirty", U8(&g.dirty)),
        ("c.alive", U8(&c.alive)),
        ("c.species", U8(&c.species)),
        ("c.x", F32(&c.x)),
        ("c.y", F32(&c.y)),
        ("c.life", F32(&c.life)),
        ("c.hunger", F32(&c.hunger)),
        ("c.energy", F32(&c.energy)),
        ("c.age", F32(&c.age)),
        ("c.longevity", F32(&c.longevity)),
        ("c.state", U8(&c.state)),
        ("c.target", I32(&c.target)),
        ("c.dest_x", I16(&c.dest_x)),
        ("c.dest_y", I16(&c.dest_y)),
        ("c.village", I16(&c.village)),
        ("c.realm", I16(&c.realm)),
        ("c.child_wait", F32(&c.child_wait)),
        ("c.dir", U8(&c.dir)),
        ("c.load", F32(&c.load)),
        ("c.load_material", U8(&c.load_material)),
        ("c.marks", U8(&c.marks)),
        ("c.xp", F32(&c.xp)),
        ("c.strike_wait", F32(&c.strike_wait)),
        ("c.skill", F32(&c.skill)),
        ("c.shelter", I32(&c.shelter)),
        ("c.shelter_time", F32(&c.shelter_time)),
        ("c.weapon", U8(&c.weapon)),
        ("c.shield", U8(&c.shield)),
        ("c.armor", U8(&c.armor)),
        ("c.wealth", F32(&c.wealth)),
        ("c.family", I16(&c.family)),
        ("c.clan", I16(&c.clan)),
        ("c.loyalty", F32(&c.loyalty)),
        ("c.traits", U32(&c.traits)),
        ("c.news", I16(&c.news)),
        ("c.generation", U32(&c.generation)),
        ("c.free", I32(c.free_list())),
        ("c.counts", F64(vec![c.limit() as f64, c.count() as f64])),
        ("routes.x", I16(&r.x)),
        ("routes.y", I16(&r.y)),
        ("routes.n", U8(&r.n)),
        ("routes.k", U8(&r.k)),
        ("routes.to", I32(&r.to)),
        ("routes.wait", I32(&r.wait)),
        ("routes.large", U8(&r.large)),
        ("routes.counts", F64(vec![r.total_searches as f64, r.total_found as f64])),
        ("rng", F64(w.rng.state().map(|v| v as u32 as f64).to_vec())),
        (
            "clock",
            F64(vec![
                w.tick as f64,
                w.next_family as f64,
                w.snow_line,
                w.snow_version as f64,
                w.wind_x,
                w.wind_y,
                w.migration as u8 as f64,
                w.fauna_density,
            ]),
        ),
        ("prices", F32(&w.prices)),
        ("species_cap", I32(&w.species_cap)),
    ];
    let s = &w.stats;
    let mut l = List::default();
    l.push(s.population as f64);
    s.by_species.iter().for_each(|n| l.push(*n as f64));
    for n in [s.villages, s.realms, s.wars, s.water_tiles, s.land_tiles, s.fires] {
        l.push(n as f64);
    }
    out.push(("stats", l.take()));
    out.push(("flames", F64(w.flames.iter().map(|t| t as f64).collect())));
    out.push(("ground_full", F64(w.ground_full.iter().map(|b| *b as u8 as f64).collect())));
    out.push(("volcanoes", F64(w.volcanoes.iter().map(|t| *t as f64).collect())));
    out.push(("bombs", F64(w.bombs.iter().flat_map(|b| [b.x, b.y, b.vx, b.vy, b.z, b.vz]).collect())));
    out.push(("disasters", F64(w.disasters.iter().flat_map(|d| [d.kind as f64, d.x, d.y, d.vx, d.vy, d.radius, d.age, d.life, d.seed]).collect())));
    let cloud = |n: &crate::world::Cloud| {
        [n.x, n.y, n.radius, n.vx, n.vy, n.kind as f64, n.strength, n.age, n.life]
    };
    out.push(("clouds", F64(w.clouds.iter().flat_map(cloud).collect())));
    let boat = |b: &crate::world::Boat| {
        [
            b.kind as f64,
            b.x,
            b.y,
            b.dest_x,
            b.dest_y,
            b.village as f64,
            b.port as f64,
            b.course as u8 as f64,
            b.load,
            b.crew as f64,
            b.dir as f64,
            b.wait,
            b.legs as f64,
        ]
    };
    out.push(("boats", F64(w.boats.iter().flat_map(boat).collect())));

    macro_rules! each {
        ($name:literal, $items:expr, |$l:ident, $v:ident| $body:block) => {{
            let mut list = List::default();
            for $v in &$items {
                let $l = &mut list;
                $body
            }
            out.push(($name, list.take()));
        }};
    }
    each!("v.who", w.villages, |l, v| {
        l.all([v.id as f64, v.active as u8 as f64, v.realm as f64, v.species as f64]);
        l.all([v.x as f64, v.y as f64, v.founded_at as f64]);
    });
    each!("v.name", w.villages, |l, v| { l.text(&v.name) });
    each!("v.population", w.villages, |l, v| { l.push(v.population as f64) });
    each!("v.stock", w.villages, |l, v| { l.all(v.stock) });
    each!("v.size", w.villages, |l, v| {
        l.all([v.level as f64, v.houses as f64, v.capacity as f64, v.stock_cap, v.gold_cap, v.radius as f64]);
    });
    each!("v.professions", w.villages, |l, v| { l.all(v.professions.map(|n| n as f64)) });
    each!("v.houses", w.villages, |l, v| { l.counted(v.house_tiles.iter().map(|t| *t as f64)) });
    each!("v.mills", w.villages, |l, v| { l.counted(v.mill_tiles.iter().map(|t| *t as f64)) });
    each!("v.ruler", w.villages, |l, v| { l.all([v.ruler as f64, v.ruler_gen as f64]) });
    each!("v.territory", w.villages, |l, v| { l.all([v.territory as f64, v.territory_limit as f64]) });
    each!("v.fringe", w.villages, |l, v| { l.counted(v.fringe.iter().map(|t| *t as f64)) });
    each!("v.buildings", w.villages, |l, v| { l.all(v.buildings.map(|n| n as f64)) });
    each!("v.mood", w.villages, |l, v| {
        l.all([v.morale, v.works_wait, v.focus as f64, v.tax, v.wood_bonus, v.stone_bonus]);
    });
    each!("clans", w.clans, |l, k| {
        l.all([k.id as f64, k.species as f64, k.martial, k.greed, k.submission, k.closedness]);
        l.push(k.founded_at as f64);
    });
    each!("clans.name", w.clans, |l, k| { l.text(&k.name) });
    each!("r.who", w.realms, |l, k| {
        l.all([k.id as f64, k.active as u8 as f64, k.color as f64, k.species as f64, k.capital as f64]);
        l.push(k.founded_at as f64);
    });
    each!("r.name", w.realms, |l, k| { l.text(&k.name) });
    each!("r.villages", w.realms, |l, k| { l.counted(k.villages.iter().map(|v| *v as f64)) });
    each!("r.known", w.realms, |l, k| { l.counted(k.known.iter().map(|v| v as f64)) });
    each!("r.grudges", w.realms, |l, k| { l.pairs(k.grudges.iter()) });
    each!("r.since", w.realms, |l, k| { l.pairs(k.since.iter().map(|(k, v)| (k, v as f64))) });
    each!("r.relations", w.realms, |l, k| { l.pairs(k.relations.iter()) });
    each!("r.wars", w.realms, |l, k| { l.counted(k.wars.iter().map(|v| v as f64)) });
    each!("r.allies", w.realms, |l, k| { l.counted(k.allies.iter().map(|v| v as f64)) });
    each!("r.techs", w.realms, |l, k| {
        l.all([k.era as f64, k.knowledge]);
        l.counted(k.techs.iter().map(|v| v as f64));
    });
    each!("r.size", w.realms, |l, k| { l.all([k.population as f64, k.territory as f64, k.treasury]) });
    each!("r.king", w.realms, |l, k| { l.all([k.king as f64, k.king_gen as f64, k.royal_house as f64]) });
    // the first two kinds are about the program, not about the simulation
    out.push(("events", F64(w.event_counts[2..].iter().map(|n| *n as f64).collect())));
    out
}

#[derive(Default)]
struct List(Vec<f64>);

impl List {
    fn push(&mut self, n: f64) {
        self.0.push(n);
    }

    fn all(&mut self, items: impl IntoIterator<Item = f64>) {
        self.0.extend(items);
    }

    fn counted(&mut self, items: impl Iterator<Item = f64>) {
        let at = self.0.len();
        self.0.push(0.0);
        self.0.extend(items);
        self.0[at] = (self.0.len() - at - 1) as f64;
    }

    fn pairs(&mut self, items: impl Iterator<Item = (i32, f64)>) {
        let at = self.0.len();
        self.0.push(0.0);
        self.0.extend(items.flat_map(|(k, v)| [k as f64, v]));
        self.0[at] = ((self.0.len() - at - 1) / 2) as f64;
    }

    fn text(&mut self, text: &str) {
        self.counted(text.encode_utf16().map(|u| u as f64));
    }

    fn take(self) -> Values<'static> {
        Values::F64(self.0)
    }
}

/// All hashes, in the order of `fields`.
pub fn hashes(w: &World) -> Vec<u32> {
    fields(w).iter().map(|f| f.1.hash()).collect()
}

/// Fires every power in turn, one each five ticks, aimed by a generator of its own. Half of the shots go to a
/// village, or most of them would fall on nobody.
pub struct Player {
    aim: crate::rng::Rng,
}

impl Player {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Player { aim: crate::rng::Rng::from_text("powers") }
    }

    pub fn play(&mut self, w: &mut World) {
        if w.tick % 5 != 0 {
            return;
        }
        let k = (w.tick / 5) as usize % powers::POWERS.len();
        let mut x = self.aim.int(w.grid.width) as f64;
        let mut y = self.aim.int(w.grid.height) as f64;
        let village = self.aim.int(w.villages.len().max(1));
        let species = self.aim.int(SPECIES_COUNT);
        if self.aim.chance(0.5) && !w.villages.is_empty() {
            x = w.villages[village].x as f64;
            y = w.villages[village].y as f64;
        }
        powers::apply(w, k, powers::Shot { species, ..powers::Shot::at(x, y, powers::POWERS[k].radius) });
    }
}

/// Every technology to every realm, for the cases about ships and mills: a people takes tens of thousands of
/// ticks to reach them. Asked by `"taught":1` in the options.
pub fn teach_everything(w: &mut World) {
    for r in w.realms.iter_mut().filter(|r| r.active) {
        (0..TECH_COUNT as i32).for_each(|t| r.techs.add(t));
        r.era = 3;
    }
}

/// The world after generation, ready for the first tick.
pub fn start(w: &mut World, json: &str) {
    populate(w, &options(json));
    if json.contains("\"taught\"") {
        teach_everything(w);
    }
    w.recompute_stats();
}

/// `{"islands":0.9,"land":0.3}` into options of generation. Names and numbers only.
pub fn options(json: &str) -> Options {
    let mut op = Options::default();
    let given: serde_json::Map<String, serde_json::Value> = serde_json::from_str(json).expect("an object");
    for (name, value) in given {
        let v = value.as_f64().expect("a number");
        match name.as_str() {
            "taught" => {} // see `start`
            "shape" => op.shape = SHAPES[v as usize],
            "land" => op.land = v,
            "rivers" => op.rivers = v,
            "wildlife" => op.wildlife = v,
            "civilizations" => op.civilizations = v as usize,
            "mountains" => op.mountains = v,
            "islands" => op.islands = v,
            "climate" => op.climate = v,
            "humidity" => op.humidity = v,
            "richness" => op.richness = v,
            other => panic!("unknown option {other}"),
        }
    }
    op
}
