//! The tools in the hand of the player.
//!
//! Each power is one entry of `POWERS`. Five families come ready from the registries: a brush for each biome,
//! a planting for each resource, a work for each building, a gift for each trait and a lesson for each
//! technology. A new biome brings its own brush without a line here.

use crate::creatures::{MARK_SICK, MARK_SOLDIER, MARK_TAMED, state};
use crate::data::*;
use crate::events::{Cause, Event, Motive, Origin};
use crate::generation::biome_for;
use crate::grid::{MOUNTAIN_LEVEL, SEA_LEVEL};
use crate::js;
use crate::systems::culture::try_rebel;
use crate::systems::ecology::ignite;
use crate::systems::genetics;
use crate::systems::knowledge::{best_material, learn, next_discovery};
use crate::systems::migration::settle_people;
use crate::systems::politics::seat_chiefs;
use crate::systems::urbanism::{building_anchor, knock_down, lot_fits, raise};
use crate::world::{Cloud, World};
use std::sync::LazyLock;

/// The tabs, in the order they appear. `Power::category` is an index of this.
pub const CATEGORIES: [&str; 8] =
    ["terreno", "bioma", "natureza", "vida", "construcao", "destruicao", "reino", "saber"];

const TERRAIN: usize = 0;
const BIOME: usize = 1;
const NATURE: usize = 2;
const LIFE: usize = 3;
const BUILD: usize = 4;
const DESTRUCTION: usize = 5;
const REALM: usize = 6;
const KNOWLEDGE: usize = 7;

pub struct Power {
    pub id: String,
    /// The glyph of the original toolbar.
    pub icon: &'static str,
    pub category: usize,
    /// Starting radius, in tiles.
    pub radius: f64,
    /// Goes on being applied while the button is held.
    pub continuous: bool,
    effect: Effect,
}

/// Where and with what a power is being used.
#[derive(Clone, Copy)]
struct Shot {
    x: f64,
    y: f64,
    radius: f64,
    species: usize,
}

#[derive(Clone, Copy)]
enum Effect {
    Hand(fn(&mut World, Shot)),
    Paint { biome: usize, lowest: u8, highest: u8 },
    Plant(usize),
    Raise(usize),
    Gift(usize),
    Teach(usize),
}

/// In button order.
pub static POWERS: LazyLock<Vec<Power>> = LazyLock::new(registry);

pub fn by_id(id: &str) -> Option<usize> {
    POWERS.iter().position(|p| p.id == id)
}

/// Applies a power at a point, in tiles with fraction. `species` is the being the player chose, read only by
/// `criar` and `aldeia`.
pub fn use_power(w: &mut World, power: usize, x: f64, y: f64, radius: f64, species: usize) {
    apply(w, power, x, y, radius, species);
    w.emit(Event::PowerUsed { power, x, y });
}

/// The same without announcing it.
pub(crate) fn apply(w: &mut World, power: usize, x: f64, y: f64, radius: f64, species: usize) {
    let s = Shot { x, y, radius, species };
    match POWERS[power].effect {
        Effect::Hand(f) => f(w, s),
        Effect::Paint { biome, lowest, highest } => paint_biome(w, s, biome, lowest, highest),
        Effect::Plant(resource) => plant(w, s, resource),
        Effect::Raise(kind) => raise_work(w, s, kind),
        Effect::Gift(t) => gift(w, s, t),
        Effect::Teach(tech) => {
            for r in realms_in(w, s) {
                if w.realms[r].active {
                    learn(w, r, tech);
                }
            }
        }
    }
}

fn registry() -> Vec<Power> {
    let hand = |id: &str, icon, category, radius: f64, continuous, f| Power {
        id: id.to_owned(),
        icon,
        category,
        radius,
        continuous,
        effect: Effect::Hand(f),
    };
    let mut all = vec![
        hand("elevar", "▲", TERRAIN, 4.0, true, lift),
        hand("rebaixar", "▼", TERRAIN, 4.0, true, lower),
        hand("agua", "≈", TERRAIN, 4.0, true, flood),
        hand("planicie", "❞", TERRAIN, 4.0, true, |w, s| cover(w, s, biome::PLAINS, SEA_LEVEL + 6, 170)),
        hand("floresta", "♣", TERRAIN, 4.0, true, |w, s| cover(w, s, biome::FOREST, SEA_LEVEL + 6, 250)),
        hand("deserto", "░", TERRAIN, 4.0, true, desert),
        hand("montanha", "⛰", TERRAIN, 3.0, true, mountain),
        hand("lava", "🜂", TERRAIN, 3.0, true, lava),
        hand("neve", "❄", TERRAIN, 5.0, true, snow),
        hand("pantano", "≈", TERRAIN, 4.0, true, swamp),
        hand("limpar", "⌫", TERRAIN, 5.0, true, clear),
        hand("criar", "✿", LIFE, 2.0, false, create_beings),
        hand("curar", "✚", LIFE, 6.0, true, heal),
        hand("aldeia", "⚑", LIFE, 2.0, false, found),
        hand("fertilizar", "✽", LIFE, 6.0, true, fertilize),
        hand("mutar", "🜛", LIFE, 5.0, false, mutate),
        hand("domesticar", "☘", LIFE, 5.0, false, tame),
        hand("converter", "☉", LIFE, 5.0, false, convert),
        hand("raio", "⚡", DESTRUCTION, 2.0, false, lightning),
        hand("fogo", "🔥", DESTRUCTION, 2.0, true, burn),
        hand("meteoro", "☄", DESTRUCTION, 9.0, false, meteor),
        hand("bomba", "☠", DESTRUCTION, 8.0, true, |w, s| {
            each_creature(w, s, |w, i, _| w.kill(i, Cause::Player, None))
        }),
        hand("praga", "☣", DESTRUCTION, 4.0, false, |w, s| {
            each_creature(w, s, |w, i, _| w.creatures.marks[i] |= MARK_SICK)
        }),
        hand("terremoto", "≋", DESTRUCTION, 14.0, false, earthquake),
        hand("tsunami", "〰", DESTRUCTION, 16.0, false, tsunami),
        hand("tornado", "↻", DESTRUCTION, 7.0, false, tornado),
        hand("iluminar", "☀", REALM, 12.0, false, enlighten),
        hand("revoltar", "⚔", REALM, 10.0, false, incite),
        hand("revelar", "👁", REALM, 12.0, false, reveal),
        hand("odio", "☹", REALM, 12.0, false, sow_hatred),
        hand("tregua", "☮", REALM, 14.0, false, truce),
        hand("presente", "✦", REALM, 6.0, false, plenty),
        hand("inspirar", "♪", REALM, 8.0, false, inspire),
        hand("nivelar", "▬", TERRAIN, 6.0, true, level),
        hand("erodir", "⌁", TERRAIN, 6.0, true, erode),
        hand("ilha", "◠", TERRAIN, 8.0, false, island),
        hand("depressao", "◡", TERRAIN, 8.0, false, basin),
        hand("umedecer", "☂", TERRAIN, 6.0, true, |w, s| climate(w, s, 30.0, 0.0)),
        hand("ressecar", "⌇", TERRAIN, 6.0, true, |w, s| climate(w, s, -30.0, 0.0)),
        hand("aquecer", "☼", TERRAIN, 6.0, true, |w, s| climate(w, s, 0.0, 28.0)),
        hand("resfriar", "☃", TERRAIN, 6.0, true, |w, s| climate(w, s, 0.0, -28.0)),
        hand("pavimentar", "═", TERRAIN, 3.0, true, pave),
        hand("despavimentar", "╌", TERRAIN, 4.0, true, unpave),
        hand("chuva", "☔", NATURE, 10.0, false, |w, s| call_cloud(w, s, 1)),
        hand("nevasca", "❅", NATURE, 10.0, false, |w, s| call_cloud(w, s, 2)),
        hand("nublar", "☁", NATURE, 10.0, false, |w, s| call_cloud(w, s, 0)),
        hand("dissipar", "☀", NATURE, 24.0, false, |w, s| {
            w.clouds.retain(|n| js::hypot(n.x - s.x, n.y - s.y) > s.radius)
        }),
        hand("virar_vento", "⟳", NATURE, 0.0, false, turn_wind),
        hand("apagar_fogo", "⌫", NATURE, 12.0, true, put_out),
        hand("desmatar", "✂", NATURE, 6.0, true, |w, s| {
            each_tile(w, s, |w, t| w.grid.clear_resource(t.i))
        }),
        hand("capim", "⁂", NATURE, 6.0, true, grass),
        hand("estiagem", "⌁", NATURE, 10.0, true, drought),
        hand("cardume", "⚲", NATURE, 6.0, false, |w, s| release(w, s, "peixe", 10)),
        hand("revoada", "⩗", NATURE, 6.0, false, |w, s| release(w, s, "passaro", 8)),
        hand("matilha", "⩙", NATURE, 5.0, false, |w, s| release(w, s, "lobo", 5)),
        hand("rebanho", "⏣", NATURE, 6.0, false, |w, s| {
            release(w, s, "ovelha", 6);
            release(w, s, "veado", 4);
        }),
        hand("envelhecer", "⏳", LIFE, 6.0, false, |w, s| {
            each_creature(w, s, |w, i, _| {
                let c = &mut w.creatures;
                c.age[i] = (c.age[i] as f64 + c.longevity[i] as f64 * 0.35) as f32;
            })
        }),
        hand("rejuvenescer", "⏲", LIFE, 6.0, false, |w, s| {
            each_creature(w, s, |w, i, _| {
                let c = &mut w.creatures;
                c.age[i] = 0f64.max(c.age[i] as f64 - c.longevity[i] as f64 * 0.45) as f32;
            })
        }),
        hand("saciar", "✻", LIFE, 8.0, true, |w, s| {
            each_creature(w, s, |w, i, _| w.creatures.hunger[i] = 0.0)
        }),
        hand("esfomear", "☓", LIFE, 8.0, true, |w, s| {
            each_creature(w, s, |w, i, _| w.creatures.hunger[i] = 99.0)
        }),
        hand("enfurecer", "⚔", LIFE, 7.0, false, enrage),
        hand("acalmar", "☮", LIFE, 10.0, false, calm),
        hand("fecundar", "♁", LIFE, 7.0, false, |w, s| {
            each_creature(w, s, |w, i, _| w.creatures.child_wait[i] = 0.0)
        }),
        hand("estancar", "⊘", LIFE, 7.0, false, |w, s| {
            each_creature(w, s, |w, i, _| w.creatures.child_wait[i] = 1e6)
        }),
        hand("espantar", "⤢", LIFE, 10.0, false, scare),
        hand("demolir", "⌧", BUILD, 5.0, true, |w, s| {
            each_tile(w, s, |w, t| demolish(w, t.i, false))
        }),
        hand("arruinar", "⚱", BUILD, 5.0, true, |w, s| {
            each_tile(w, s, |w, t| demolish(w, t.i, true))
        }),
        hand("chuva_de_meteoros", "⁂", DESTRUCTION, 22.0, false, meteor_shower),
        hand("abismo", "⧗", DESTRUCTION, 7.0, false, chasm),
        hand("era_do_gelo", "❆", DESTRUCTION, 20.0, false, ice_age),
        hand("desertificar", "⌛", DESTRUCTION, 16.0, false, desertify),
        hand("queimada", "♨", DESTRUCTION, 14.0, false, burn),
        hand("pestilencia", "☣", DESTRUCTION, 14.0, false, |w, s| {
            each_creature(w, s, |w, i, _| {
                w.creatures.marks[i] |= MARK_SICK;
                w.creatures.hunger[i] = w.creatures.hunger[i].max(85.0);
            })
        }),
        hand("dizimar", "☠", DESTRUCTION, 12.0, false, |w, s| {
            each_creature(w, s, |w, i, _| {
                if w.rng.chance(0.5) {
                    w.kill(i, Cause::Player, None);
                }
            })
        }),
        hand("fome_geral", "⊖", DESTRUCTION, 20.0, false, |w, s| {
            each_village(w, s, |v| {
                v.stock[material::FOOD] = 0.0;
                v.morale = 0f64.max(v.morale - 25.0);
            })
        }),
        hand("arrasar", "⌦", DESTRUCTION, 8.0, false, |w, s| {
            for v in villages_in(w, s) {
                w.destroy_village(v, true);
            }
        }),
        hand("apagar_reino", "⚑", DESTRUCTION, 10.0, false, |w, s| {
            for r in realms_in(w, s) {
                if w.realms[r].active {
                    for v in w.realms[r].villages.clone() {
                        w.destroy_village(v, true);
                    }
                }
            }
        }),
        hand("maldicao", "☾", DESTRUCTION, 14.0, false, |w, s| {
            each_village(w, s, |v| v.morale = 0f64.max(v.morale * 0.5));
            each_creature(w, s, |w, i, _| {
                w.creatures.loyalty[i] = 0f64.max(w.creatures.loyalty[i] as f64 * 0.5) as f32
            });
        }),
        hand("enriquecer", "⛁", REALM, 12.0, false, |w, s| {
            each_realm(w, s, |r| r.treasury += 2000.0)
        }),
        hand("confiscar", "⛃", REALM, 12.0, false, |w, s| {
            each_realm(w, s, |r| r.treasury = 0.0);
            each_creature(w, s, |w, i, _| w.creatures.wealth[i] = 0.0);
        }),
        hand("coroar", "♛", REALM, 5.0, false, crown),
        hand("desanimar", "☹", REALM, 12.0, false, |w, s| {
            each_village(w, s, |v| v.morale = 0f64.max(v.morale - 45.0))
        }),
        hand("expandir", "⇱", REALM, 14.0, false, expand),
        hand("retrair", "⇲", REALM, 14.0, false, shrink),
        hand("novo_cla", "⚭", REALM, 6.0, false, new_clan),
        hand("unir", "⚯", REALM, 16.0, false, |w, s| {
            each_pair(w, s, |w, a, b| {
                w.make_peace(a, b);
                w.change_relation(a, b, 100.0);
                w.sign_alliance(a, b);
            })
        }),
        hand("separar", "⚡", REALM, 16.0, false, |w, s| {
            for r in realms_in(w, s) {
                if w.realms[r].active {
                    for friend in w.realms[r].allies.as_slice().to_vec() {
                        w.break_alliance(r as i32, friend);
                    }
                }
            }
        }),
        hand("guerra_geral", "⚒", REALM, 16.0, false, |w, s| {
            each_pair(w, s, |w, a, b| w.declare_war(a, b, Motive::WillOfAGod))
        }),
        hand("povoar_vila", "⚏", REALM, 8.0, false, settle_village),
        hand("esquecer", "⊗", KNOWLEDGE, 12.0, false, forget),
        hand("sabedoria", "❃", KNOWLEDGE, 12.0, false, |w, s| {
            each_realm(w, s, |r| r.knowledge += 120.0)
        }),
        hand("ignorancia", "⊙", KNOWLEDGE, 12.0, false, |w, s| {
            each_realm(w, s, |r| r.knowledge = 0.0)
        }),
    ];
    let mut derived = |id: String, icon, category, radius, continuous, effect| {
        all.push(Power { id, icon, category, radius, continuous, effect })
    };
    for (b, def) in BIOMES.iter().enumerate() {
        let (lowest, highest) = altitude_band(def);
        let effect = Effect::Paint { biome: b, lowest, highest };
        derived(format!("bioma_{}", def.id), biome_icon(def.id), BIOME, 5.0, true, effect);
    }
    for (r, def) in RESOURCES.iter().enumerate() {
        let icon = match def.yields as usize {
            material::FOOD => "❋",
            material::WOOD => "♠",
            _ => "◈",
        };
        derived(format!("plantar_{}", def.id), icon, NATURE, 4.0, true, Effect::Plant(r));
    }
    for (k, def) in BUILDINGS.iter().enumerate().filter(|(_, d)| !d.natural && d.id != "ruina") {
        derived(format!("erguer_{}", def.id), "⌂", BUILD, 3.0, false, Effect::Raise(k));
    }
    for (t, def) in TRAITS.iter().enumerate() {
        derived(format!("dom_{}", def.id), "✧", LIFE, 4.0, false, Effect::Gift(t));
    }
    for (t, def) in TECHS.iter().enumerate().filter(|(_, d)| d.cost > 0.0) {
        derived(format!("ensinar_{}", def.id), "❧", KNOWLEDGE, 12.0, false, Effect::Teach(t));
    }
    all
}

fn biome_icon(id: &str) -> &'static str {
    match id {
        "oceano_profundo" => "≣",
        "oceano" => "≋",
        "raso" => "≈",
        "rio" => "⌇",
        "lago" => "◍",
        "praia" => "⌓",
        "deserto" => "░",
        "savana" => "⁙",
        "planicie" => "❞",
        "floresta" => "♣",
        "selva" => "❦",
        "pantano" => "⋓",
        "taiga" => "⇞",
        "tundra" => "⌾",
        "neve" => "❄",
        "montanha" => "⛰",
        "pico" => "△",
        "lava" => "🜂",
        "cinzas" => "▒",
        "campo_fertil" => "❁",
        "mangue" => "⋔",
        "oasis" => "◉",
        "terra_rachada" => "⌗",
        "gelo" => "❆",
        "vulcao" => "⌂",
        _ => "▩",
    }
}

/// Heights at which a biome makes sense. The brush fits the relief too: ocean painted on top of a range
/// without sinking the ground would be undone by the first look at the terrain.
fn altitude_band(def: &Biome) -> (u8, u8) {
    if def.water {
        return (SEA_LEVEL - 30, SEA_LEVEL - 4);
    }
    match def.id {
        "pico" => (242, 255),
        "montanha" | "vulcao" => (MOUNTAIN_LEVEL + 6, 236),
        "gelo" => (SEA_LEVEL - 8, SEA_LEVEL - 1),
        "praia" | "mangue" => (SEA_LEVEL + 1, SEA_LEVEL + 6),
        "pantano" | "oasis" => (SEA_LEVEL + 2, SEA_LEVEL + 12),
        "lava" => (SEA_LEVEL + 2, 255),
        _ => (SEA_LEVEL + 6, MOUNTAIN_LEVEL - 10),
    }
}

// -------------------------------------------------------------------------- who and what is in the circle

struct Tile {
    i: usize,
    x: i32,
    y: i32,
    /// 1 in the center, 0 at the edge.
    force: f64,
}

fn each_tile(w: &mut World, s: Shot, mut f: impl FnMut(&mut World, Tile)) {
    let r = s.radius.max(0.0);
    let x0 = 0f64.max((s.x - r).floor()) as i32;
    let x1 = ((w.grid.width - 1) as f64).min((s.x + r).ceil()) as i32;
    let y0 = 0f64.max((s.y - r).floor()) as i32;
    let y1 = ((w.grid.height - 1) as f64).min((s.y + r).ceil()) as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 - s.x, y as f64 - s.y);
            let d2 = dx * dx + dy * dy;
            if d2 > r * r {
                continue;
            }
            let force = if r == 0.0 { 1.0 } else { 1.0 - d2.sqrt() / r };
            let i = w.grid.idx(x, y);
            f(w, Tile { i, x, y, force });
        }
    }
}

/// Everyone alive in the circle, with the force there. Sweeps the whole pool on purpose: whoever is indoors
/// leaves the spatial index, and a bolt does not respect roofs.
fn each_creature(w: &mut World, s: Shot, mut f: impl FnMut(&mut World, usize, f64)) {
    for i in 0..w.creatures.limit() {
        if w.creatures.alive[i] == 0 {
            continue;
        }
        let (dx, dy) = (w.creatures.x[i] as f64 - s.x, w.creatures.y[i] as f64 - s.y);
        let d2 = dx * dx + dy * dy;
        if d2 <= s.radius * s.radius {
            f(w, i, if s.radius == 0.0 { 1.0 } else { 1.0 - d2.sqrt() / s.radius });
        }
    }
}

/// Active realms with ground or people in the circle. Both count: ground alone would leave out an army on
/// the march, people alone would leave out the empty middle of an empire.
fn realms_in(w: &mut World, s: Shot) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    let mut add = |w: &World, owner: i16| {
        if w.active_realm(owner as i32).is_some() && !found.contains(&(owner as usize)) {
            found.push(owner as usize);
        }
    };
    each_tile(w, s, |w, t| add(w, w.grid.territory[t.i]));
    each_creature(w, s, |w, i, _| add(w, w.creatures.realm[i]));
    found
}

fn each_realm(w: &mut World, s: Shot, mut f: impl FnMut(&mut crate::world::Realm)) {
    for r in realms_in(w, s) {
        f(&mut w.realms[r]);
    }
}

fn each_pair(w: &mut World, s: Shot, mut f: impl FnMut(&mut World, i32, i32)) {
    let here = realms_in(w, s);
    for (k, &a) in here.iter().enumerate() {
        for &b in &here[k + 1..] {
            f(w, a as i32, b as i32);
        }
    }
}

/// Active villages with the plaza in the circle.
fn villages_in(w: &World, s: Shot) -> Vec<usize> {
    let near = |v: &&crate::world::Village| {
        v.active && js::hypot(v.x as f64 - s.x, v.y as f64 - s.y) <= s.radius
    };
    w.villages.iter().filter(near).map(|v| v.id).collect()
}

fn each_village(w: &mut World, s: Shot, mut f: impl FnMut(&mut crate::world::Village)) {
    for v in villages_in(w, s) {
        f(&mut w.villages[v]);
    }
}

// -------------------------------------------------------------------------- small pieces

fn redo_biome(w: &mut World, i: usize) {
    let g = &mut w.grid;
    g.biome[i] = biome_for(g.alt[i] as i32, g.temp[i] as i32, g.humidity[i] as i32) as u8;
    g.mark_dirty_at(i);
}

fn paint(w: &mut World, i: usize, biome: usize, lowest: u8, highest: u8) {
    let g = &mut w.grid;
    g.alt[i] = g.alt[i].max(lowest).min(highest);
    g.biome[i] = biome as u8;
    g.mark_dirty_at(i);
}

fn quench(w: &mut World, i: usize) {
    w.grid.fire[i] = 0;
    w.flames.remove(i);
}

fn demolish(w: &mut World, i: usize, leave_ruin: bool) {
    if let Some(anchor) = building_anchor(&w.grid, i) {
        knock_down(&mut w.grid, anchor, leave_ruin);
    }
}

fn hurt(w: &mut World, i: usize, much: f64, cause: Cause) {
    let life = &mut w.creatures.life[i];
    *life = (*life as f64 - much) as f32;
    if *life <= 0.0 {
        w.kill(i, cause, None);
    }
}

// -------------------------------------------------------------------------- terrain

fn lift(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.alt[t.i] = js::u8_of(255f64.min(w.grid.alt[t.i] as f64 + 5.0 * t.force + 1.0));
        redo_biome(w, t.i);
    });
}

fn lower(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.alt[t.i] = js::u8_of(0f64.max(w.grid.alt[t.i] as f64 - 5.0 * t.force - 1.0));
        redo_biome(w, t.i);
    });
}

fn flood(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.alt[t.i] = SEA_LEVEL - 14;
        quench(w, t.i);
        redo_biome(w, t.i);
    });
}

fn cover(w: &mut World, s: Shot, biome: usize, lowest: u8, vegetation: u8) {
    each_tile(w, s, |w, t| {
        paint(w, t.i, biome, lowest, MOUNTAIN_LEVEL - 10);
        w.grid.vegetation[t.i] = vegetation;
    });
}

fn desert(w: &mut World, s: Shot) {
    cover(w, s, biome::DESERT, SEA_LEVEL + 4, 10);
    each_tile(w, s, |w, t| w.grid.humidity[t.i] = 30);
}

fn mountain(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        // The edge must pass the limit of what can be walked too, or the wall has holes in its border. In
        // the center it goes past 255 and wraps around, as it always did: a mountain with a hole of sea.
        let height = (w.grid.alt[t.i] as f64).max((MOUNTAIN_LEVEL + 42) as f64 + t.force * 30.0);
        w.grid.alt[t.i] = js::u8_of(height);
        w.grid.clear_resource(t.i);
        redo_biome(w, t.i);
    });
}

fn lava(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        paint(w, t.i, biome::LAVA, SEA_LEVEL + 2, 255);
        w.grid.vegetation[t.i] = 0;
    });
}

fn snow(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.temp[t.i] = w.grid.temp[t.i].saturating_sub(60);
        quench(w, t.i);
        if w.grid.is_land(t.i) {
            paint(w, t.i, biome::SNOW, SEA_LEVEL + 2, 255);
        } else {
            paint(w, t.i, biome::ICE, 0, SEA_LEVEL - 1);
        }
        w.grid.vegetation[t.i] = 0;
    });
}

fn swamp(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.humidity[t.i] = 240;
        paint(w, t.i, biome::SWAMP, SEA_LEVEL + 1, SEA_LEVEL + 12);
        w.grid.vegetation[t.i] = 150;
    });
}

fn clear(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.clear_resource(t.i);
        w.grid.road[t.i] = 0;
        demolish(w, t.i, false);
    });
}

fn level(w: &mut World, s: Shot) {
    let (mut sum, mut n) = (0.0, 0.0);
    each_tile(w, s, |w, t| {
        sum += w.grid.alt[t.i] as f64;
        n += 1.0;
    });
    if n == 0.0 {
        return;
    }
    let mean = sum / n;
    each_tile(w, s, |w, t| {
        let alt = w.grid.alt[t.i] as f64;
        w.grid.alt[t.i] = js::u8_of(js::round(alt + (mean - alt) * 0.5));
        redo_biome(w, t.i);
    });
}

fn erode(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        let around = w.grid.neighbors8(t.x, t.y);
        if around.is_empty() {
            return;
        }
        let sum: f64 = around.as_slice().iter().map(|k| w.grid.alt[*k as usize] as f64).sum();
        let mean = sum / around.len() as f64;
        w.grid.alt[t.i] = js::u8_of(js::round(w.grid.alt[t.i] as f64 * 0.45 + mean * 0.55));
        redo_biome(w, t.i);
    });
}

fn island(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        // `force` goes from 1 in the center to 0 at the edge: the profile of the dome, ready
        let target = (SEA_LEVEL + 2) as f64 + t.force * t.force * 46.0;
        if (w.grid.alt[t.i] as f64) < target {
            w.grid.alt[t.i] = js::u8_of(js::round(target));
        }
        redo_biome(w, t.i);
    });
}

fn basin(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        let deep = js::round(w.grid.alt[t.i] as f64 - t.force * t.force * 55.0);
        w.grid.alt[t.i] = js::u8_of(0f64.max(deep));
        redo_biome(w, t.i);
    });
}

fn climate(w: &mut World, s: Shot, humidity: f64, heat: f64) {
    each_tile(w, s, |w, t| {
        let g = &mut w.grid;
        g.humidity[t.i] = js::u8_of(js::clamp(g.humidity[t.i] as f64 + humidity, 0.0, 255.0));
        g.temp[t.i] = js::u8_of(js::clamp(g.temp[t.i] as f64 + heat, 0.0, 255.0));
        redo_biome(w, t.i);
    });
}

fn pave(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.grid.is_water(t.i) || w.grid.building[t.i] != 0 {
            return;
        }
        w.grid.road[t.i] = 1;
        w.grid.clear_resource(t.i);
        w.grid.mark_dirty_at(t.i);
    });
}

fn unpave(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.grid.road[t.i] != 0 {
            w.grid.road[t.i] = 0;
            w.grid.vegetation[t.i] = 60;
            w.grid.mark_dirty_at(t.i);
        }
    });
}

// -------------------------------------------------------------------------- nature

/// A cloud put by the hand of the player is born at full strength: whoever asks for rain wants it now. The
/// rest is equal to the others, so it behaves as weather.
fn call_cloud(w: &mut World, s: Shot, kind: u8) {
    let speed = 0.001f64.max(js::hypot(w.wind_x, w.wind_y));
    let crossing = js::hypot(w.grid.width as f64, w.grid.height as f64) + 40.0;
    let life = crossing / speed * w.rng.range(1.05, 1.5);
    let radius = s.radius.max(4.0);
    w.clouds.push(Cloud { x: s.x, y: s.y, radius, vx: w.wind_x, vy: w.wind_y, kind, strength: 1.0, age: 0.0, life });
}

fn turn_wind(w: &mut World, _: Shot) {
    (w.wind_x, w.wind_y) = (-w.wind_y, w.wind_x);
    for n in &mut w.clouds {
        (n.vx, n.vy) = (w.wind_x, w.wind_y);
    }
}

fn put_out(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.grid.fire[t.i] != 0 {
            quench(w, t.i);
            w.grid.mark_dirty_at(t.i);
        }
    });
}

fn grass(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if !w.grid.is_water(t.i) {
            w.grid.vegetation[t.i] = 255;
            w.grid.mark_dirty_at(t.i);
        }
    });
}

fn drought(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.vegetation[t.i] = 0;
        w.grid.humidity[t.i] = w.grid.humidity[t.i].saturating_sub(40);
        w.grid.mark_dirty_at(t.i);
    });
}

/// Releases some animals where the ground suits them.
fn release(w: &mut World, s: Shot, id: &str, count: i32) {
    let Some(species) = species_by_id(id) else { return };
    let def = &SPECIES[species];
    for _ in 0..count {
        let px = s.x + w.rng.range(-s.radius, s.radius);
        let py = s.y + w.rng.range(-s.radius, s.radius);
        let (tx, ty) = (js::int(px), js::int(py));
        if !w.grid.inside(tx, ty) {
            continue;
        }
        let water = w.grid.is_water(w.grid.idx(tx, ty));
        if def.domain != Domain::Air && water != (def.domain == Domain::Water) {
            continue;
        }
        w.spawn(species, px, py, def.longevity[0] * 0.25, Origin::Natural);
    }
}

// -------------------------------------------------------------------------- life

fn create_beings(w: &mut World, s: Shot) {
    let count = 1f64.max(js::round(s.radius * 0.8)) as i32;
    for _ in 0..count {
        let px = s.x + w.rng.range(-s.radius, s.radius);
        let py = s.y + w.rng.range(-s.radius, s.radius);
        if px < 0.0 || py < 0.0 || px >= w.grid.width as f64 || py >= w.grid.height as f64 {
            continue;
        }
        w.spawn(s.species, px, py, SPECIES[s.species].longevity[0] * 0.25, Origin::Natural);
    }
}

fn heal(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, _| {
        let c = &mut w.creatures;
        c.life[i] = SP_LIFE[c.species[i] as usize];
        c.hunger[i] = 0.0;
        c.marks[i] &= !MARK_SICK;
    });
    each_tile(w, s, |w, t| {
        quench(w, t.i);
        w.grid.mark_dirty_at(t.i);
    });
}

fn found(w: &mut World, s: Shot) {
    let (x, y) = (js::round(s.x) as i32, js::round(s.y) as i32);
    if !w.grid.inside(x, y) {
        return;
    }
    let i = w.grid.idx(x, y);
    if !w.grid.is_land(i) || w.grid.is_mountain(i) || SPECIES[s.species].category != Category::Civilized {
        return;
    }
    let village = settle_people(w, s.species, x, y, true);
    seat_chiefs(w, village);
}

fn fertilize(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        let g = &mut w.grid;
        if g.is_water(t.i) {
            return;
        }
        g.vegetation[t.i] = 255;
        g.humidity[t.i] = g.humidity[t.i].saturating_add(40);
        if g.resource[t.i] != 0 {
            g.resource_amount[t.i] = RES_AMOUNT[g.resource[t.i] as usize - 1];
        }
        g.mark_dirty_at(t.i);
    });
}

fn mutate(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, _| {
        let species = w.creatures.species[i] as usize;
        if SP_INTELLIGENT[species] == 0 {
            return;
        }
        let before = w.creatures.traits[i];
        let now = genetics::with_drawn_trait(&mut w.rng, before);
        w.creatures.traits[i] = now;
        if now == before {
            return;
        }
        cap_life(w, i);
        let rare = now & MASK_RARE;
        if rare != 0 {
            w.emit(Event::Prodigy { id: i, species, trait_id: rare.ilog2() as usize });
        }
    });
}

/// Life follows from the traits, so it changes with them.
fn cap_life(w: &mut World, i: usize) {
    let most = genetics::max_life(&w.creatures, i);
    w.creatures.life[i] = (w.creatures.life[i] as f64).min(most) as f32;
}

fn tame(w: &mut World, s: Shot) {
    let Some(v) = w.nearest_village(s.x, s.y, 60.0, |_| true) else { return };
    let realm = w.villages[v].realm as i16;
    each_creature(w, s, |w, i, _| {
        let c = &mut w.creatures;
        if SP_INTELLIGENT[c.species[i] as usize] != 1 {
            c.marks[i] |= MARK_TAMED;
            c.realm[i] = realm;
        }
    });
}

fn convert(w: &mut World, s: Shot) {
    let Some(v) = w.nearest_village(s.x, s.y, 80.0, |_| true) else { return };
    let realm = w.villages[v].realm as i16;
    each_creature(w, s, |w, i, _| {
        let old = w.creatures.village[i];
        if SP_INTELLIGENT[w.creatures.species[i] as usize] == 0 || old == v as i16 {
            return;
        }
        if let Some(from) = w.active_village_mut(old as i32) {
            from.population = 0.max(from.population - 1);
        }
        w.creatures.village[i] = v as i16;
        w.creatures.realm[i] = realm;
        w.villages[v].population += 1;
    });
}

fn enrage(w: &mut World, s: Shot) {
    let mut near = Vec::new();
    each_creature(w, s, |_, i, _| near.push(i));
    let c = &mut w.creatures;
    for &i in &near {
        let mut target = None;
        let mut best = f64::INFINITY;
        for &other in near.iter().filter(|o| **o != i) {
            let (dx, dy) = (c.x[other] as f64 - c.x[i] as f64, c.y[other] as f64 - c.y[i] as f64);
            let d = dx * dx + dy * dy;
            if d < best {
                best = d;
                target = Some(other);
            }
        }
        if let Some(target) = target {
            c.target[i] = target as i32;
            c.state[i] = state::ATTACKING;
        }
    }
}

fn calm(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, _| {
        let c = &mut w.creatures;
        c.target[i] = -1;
        c.dest_x[i] = -1;
        c.state[i] = state::WANDERING;
        c.marks[i] &= !MARK_SOLDIER;
    });
}

/// Unit vector from the point to a creature. On top of it there is no direction.
fn away(w: &World, s: Shot, i: usize) -> (f64, f64) {
    let (dx, dy) = (w.creatures.x[i] as f64 - s.x, w.creatures.y[i] as f64 - s.y);
    let d = js::hypot(dx, dy);
    let d = if d == 0.0 { 1.0 } else { d };
    (dx / d, dy / d)
}

fn scare(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, _| {
        let (ux, uy) = away(w, s, i);
        let (c, g) = (&mut w.creatures, &w.grid);
        c.dest_x[i] = g.clamp_x(js::round(c.x[i] as f64 + ux * 26.0) as i32) as i16;
        c.dest_y[i] = g.clamp_y(js::round(c.y[i] as f64 + uy * 26.0) as i32) as i16;
        c.state[i] = state::FLEEING;
        c.target[i] = -1;
    });
}

// -------------------------------------------------------------------------- destruction

fn burn(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| ignite(w, t.i));
}

fn lightning(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, force| hurt(w, i, 120.0 * force, Cause::Player));
    burn(w, s);
}

fn meteor(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.alt[t.i] = js::u8_of(0f64.max(w.grid.alt[t.i] as f64 - 45.0 * t.force));
        w.grid.vegetation[t.i] = 0;
        if t.force > 0.3 {
            demolish(w, t.i, false);
        }
        redo_biome(w, t.i);
        if t.force < 0.55 && t.force > 0.15 {
            ignite(w, t.i);
        }
    });
    each_creature(w, s, |w, i, force| hurt(w, i, 400.0 * force, Cause::Disaster));
}

fn meteor_shower(w: &mut World, s: Shot) {
    for _ in 0..7 {
        let angle = w.rng.f() * std::f64::consts::PI * 2.0;
        let d = w.rng.f() * s.radius;
        meteor(w, Shot { x: s.x + js::cos(angle) * d, y: s.y + js::sin(angle) * d, radius: 7.0, ..s });
    }
}

fn earthquake(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.rng.chance(t.force * 0.5) {
            let shift = w.rng.int_range(-22, 12);
            w.grid.alt[t.i] = (w.grid.alt[t.i] as i32 + shift).clamp(0, 255) as u8;
            redo_biome(w, t.i);
        }
        if w.rng.chance(t.force * 0.7) {
            demolish(w, t.i, false);
        }
    });
    each_creature(w, s, |w, i, force| {
        if w.rng.chance(force * 0.35) {
            hurt(w, i, 60.0, Cause::Disaster);
        }
    });
}

fn tsunami(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.alt[t.i] = js::u8_of(0f64.max(w.grid.alt[t.i] as f64 - 60.0 * t.force));
        quench(w, t.i);
        if w.grid.alt[t.i] < SEA_LEVEL {
            w.grid.clear_resource(t.i);
            w.grid.road[t.i] = 0;
            demolish(w, t.i, false);
        }
        redo_biome(w, t.i);
    });
    each_creature(w, s, |w, i, force| {
        if SP_DOMAIN[w.creatures.species[i] as usize] != 1 && w.rng.chance(force) {
            w.kill(i, Cause::Drowned, None);
        }
    });
}

fn tornado(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.rng.chance(t.force * 0.8) {
            w.grid.clear_resource(t.i);
        }
        if w.rng.chance(t.force * 0.6) {
            demolish(w, t.i, false);
        }
        let v = &mut w.grid.vegetation[t.i];
        *v = js::u8_of(0f64.max(*v as f64 - 120.0 * t.force));
    });
    each_creature(w, s, |w, i, force| {
        let (ux, uy) = away(w, s, i);
        let (right, bottom) = (w.grid.width as f64 - 0.01, w.grid.height as f64 - 0.01);
        let c = &mut w.creatures;
        c.x[i] = 0f64.max(right.min(c.x[i] as f64 + ux * 9.0 * force)) as f32;
        c.y[i] = 0f64.max(bottom.min(c.y[i] as f64 + uy * 9.0 * force)) as f32;
        hurt(w, i, 45.0 * force, Cause::Disaster);
    });
}

fn chasm(w: &mut World, s: Shot) {
    each_creature(w, s, |w, i, _| w.kill(i, Cause::Disaster, None));
    each_tile(w, s, |w, t| {
        let deep = js::round(w.grid.alt[t.i] as f64 - 120.0 * t.force);
        w.grid.alt[t.i] = js::u8_of(0f64.max(deep));
        w.grid.clear_resource(t.i);
        w.grid.road[t.i] = 0;
        demolish(w, t.i, false);
        redo_biome(w, t.i);
    });
}

fn ice_age(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        w.grid.temp[t.i] = w.grid.temp[t.i].saturating_sub(110);
        w.grid.vegetation[t.i] = 0;
        quench(w, t.i);
        w.grid.clear_resource(t.i);
        redo_biome(w, t.i);
    });
    each_creature(w, s, |w, i, force| {
        // whoever was indoors escapes
        if w.creatures.shelter[i] < 0 {
            hurt(w, i, 70.0 * force, Cause::Disaster);
        }
    });
}

fn desertify(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        if w.grid.is_water(t.i) {
            return;
        }
        w.grid.humidity[t.i] = 12;
        w.grid.temp[t.i] = w.grid.temp[t.i].saturating_add(40);
        w.grid.vegetation[t.i] = 0;
        w.grid.clear_resource(t.i);
        redo_biome(w, t.i);
    });
}

// -------------------------------------------------------------------------- realms

fn enlighten(w: &mut World, s: Shot) {
    for r in realms_in(w, s) {
        if !w.realms[r].active {
            continue;
        }
        if let Some(tech) = next_discovery(&w.realms[r]) {
            learn(w, r, tech);
        }
        // and a push, so the next one does not wait half an era
        w.realms[r].knowledge += 60.0;
    }
}

fn incite(w: &mut World, s: Shot) {
    // First the loyalty of the people: even where the revolt does not break out now the discontent stays,
    // and a village left near the edge falls by itself in the first crisis.
    each_creature(w, s, |w, i, force| {
        w.creatures.loyalty[i] = 0f64.max(w.creatures.loyalty[i] as f64 - 70.0 * force) as f32;
    });
    for v in villages_in(w, s) {
        try_rebel(w, v, true);
    }
}

fn reveal(w: &mut World, s: Shot) {
    for r in realms_in(w, s) {
        for other in 0..w.realms.len() {
            if w.realms[other].active {
                w.introduce(r as i32, other as i32, -1);
            }
        }
    }
}

fn sow_hatred(w: &mut World, s: Shot) {
    for r in realms_in(w, s) {
        for other in w.realms[r].known.as_slice().to_vec() {
            if w.active_realm(other).is_some() {
                w.change_relation(r as i32, other, -55.0);
                // Not only relation: that climbs back by itself, a grudge does not.
                w.add_grudge(r as i32, other, 35.0);
            }
        }
    }
}

fn truce(w: &mut World, s: Shot) {
    each_pair(w, s, |w, a, b| {
        w.make_peace(a, b);
        w.realms[a as usize].grudges.remove(b);
        w.realms[b as usize].grudges.remove(a);
        w.change_relation(a, b, 45.0);
    });
}

fn plenty(w: &mut World, s: Shot) {
    let Some(v) = w.nearest_village(s.x, s.y, 40.0, |_| true) else { return };
    let v = &mut w.villages[v];
    for m in 0..MATERIAL_COUNT {
        v.stock[m] = v.cap_of(m).min(v.stock[m] + v.stock_cap * 0.5);
    }
    v.morale = 100f64.min(v.morale + 15.0);
}

fn inspire(w: &mut World, s: Shot) {
    let wide = Shot { radius: s.radius + 6.0, ..s };
    each_village(w, wide, |v| v.morale = 100f64.min(v.morale + 30.0));
    each_creature(w, s, |w, i, _| {
        let c = &mut w.creatures;
        c.life[i] = SP_LIFE[c.species[i] as usize];
        c.hunger[i] = 0f64.max(c.hunger[i] as f64 - 40.0) as f32;
    });
}

/// The richest one here becomes king of their own realm.
fn crown(w: &mut World, s: Shot) {
    let mut chosen = None;
    let mut wealth = -1.0;
    each_creature(w, s, |w, i, _| {
        let c = &w.creatures;
        if SP_CIVILIZED[c.species[i] as usize] != 0 && c.realm[i] >= 0 && c.wealth[i] > wealth {
            wealth = c.wealth[i];
            chosen = Some(i);
        }
    });
    let Some(i) = chosen else { return };
    let Some(realm) = w.active_realm(w.creatures.realm[i] as i32).map(|r| r.id) else { return };
    if w.creatures.family[i] < 0 {
        w.creatures.family[i] = w.new_family() as i16;
    }
    let house = w.creatures.family[i] as i32;
    let r = &mut w.realms[realm];
    r.king = i as i32;
    r.king_gen = w.creatures.generation[i];
    r.royal_house = house;
    w.emit(Event::Crowned { realm, who: i as i32, house, before: -1 });
}

fn expand(w: &mut World, s: Shot) {
    let Some(v) = w.nearest_village(s.x, s.y, s.radius + 10.0, |_| true) else { return };
    each_tile(w, s, |w, t| {
        let (g, a) = (&mut w.grid, &mut w.villages[v]);
        // the ground of another village is not taken this way
        if g.is_water(t.i) || g.village[t.i] >= 0 || a.territory >= a.territory_limit {
            return;
        }
        g.village[t.i] = v as i16;
        g.territory[t.i] = a.realm as i16;
        a.territory += 1;
        g.mark_dirty(t.x, t.y);
    });
    w.villages[v].fringe.clear();
}

fn shrink(w: &mut World, s: Shot) {
    each_tile(w, s, |w, t| {
        let owner = w.grid.village[t.i];
        if owner < 0 || w.grid.building[t.i] != 0 {
            return;
        }
        if let Some(v) = w.active_village_mut(owner as i32) {
            v.territory = 0.max(v.territory - 1);
        }
        w.grid.village[t.i] = -1;
        w.grid.territory[t.i] = -1;
        w.grid.mark_dirty(t.x, t.y);
    });
}

fn new_clan(w: &mut World, s: Shot) {
    let mut clan = None;
    each_creature(w, s, |w, i, _| {
        let species = w.creatures.species[i] as usize;
        if SP_CIVILIZED[species] != 0 {
            let id = *clan.get_or_insert_with(|| w.create_clan(species));
            w.creatures.clan[i] = id as i16;
        }
    });
}

/// People come from outside to the village here, up to the room it has.
fn settle_village(w: &mut World, s: Shot) {
    let Some(v) = w.nearest_village(s.x, s.y, s.radius + 8.0, |_| true) else { return };
    let (species, realm) = (w.villages[v].species, w.villages[v].realm);
    let (x, y) = (w.villages[v].x as f64, w.villages[v].y as f64);
    for _ in 0..12 {
        if w.villages[v].population >= w.villages[v].capacity {
            break;
        }
        let px = x + w.rng.range(-3.0, 3.0);
        let py = y + w.rng.range(-3.0, 3.0);
        let age = SPECIES[species].longevity[0] * 0.2;
        let Some(i) = w.spawn(species, px, py, age, Origin::Immigration) else { break };
        let family = w.new_family();
        w.creatures.village[i] = v as i16;
        w.creatures.realm[i] = realm as i16;
        w.creatures.family[i] = family as i16;
        w.villages[v].population += 1;
    }
    seat_chiefs(w, v);
}

/// The realms here lose the most expensive thing they know, and what needed it.
fn forget(w: &mut World, s: Shot) {
    each_realm(w, s, |r| {
        let mut target = -1;
        let mut most = -1.0;
        for t in r.techs.iter() {
            if TECH_COST[t as usize] as f64 > most {
                most = TECH_COST[t as usize] as f64;
                target = t;
            }
        }
        if target < 0 || most <= 0.0 {
            return;
        }
        r.techs.remove(target);
        for t in r.techs.as_slice().to_vec() {
            if TECHS[t as usize].requires.contains(&(target as usize)) {
                r.techs.remove(t);
            }
        }
        r.era = r.techs.iter().map(|t| TECH_ERA[t as usize]).max().unwrap_or(0);
    });
}

// -------------------------------------------------------------------------- the five derived families

fn paint_biome(w: &mut World, s: Shot, biome: usize, lowest: u8, highest: u8) {
    let def = &BIOMES[biome];
    // the starting grass comes from the fertility: a fertile field is born green, a desert bare
    let grass = js::u8_of(js::round(def.fertility * 220.0));
    each_tile(w, s, |w, t| {
        paint(w, t.i, biome, lowest, highest);
        w.grid.vegetation[t.i] = grass;
        if def.water || def.fertility == 0.0 {
            w.grid.clear_resource(t.i);
            w.grid.road[t.i] = 0;
        }
        if def.water {
            quench(w, t.i);
        }
    });
}

/// The hand of the player ignores the biome on purpose: a palm tree in the snow is their decision. What it
/// respects is what has no fix: water and ground already taken.
fn plant(w: &mut World, s: Shot, resource: usize) {
    each_tile(w, s, |w, t| {
        let g = &mut w.grid;
        if g.is_water(t.i) || g.building[t.i] != 0 || g.occupancy[t.i] != -1 || !w.rng.chance(0.55) {
            return;
        }
        g.resource[t.i] = resource as u8 + 1;
        g.resource_amount[t.i] = RES_AMOUNT[resource];
        g.mark_dirty_at(t.i);
    });
}

/// The nearest village raises that here, for free. It goes through the same door as any other work, so the
/// lot must fit, the port needs water and the mine needs rock.
fn raise_work(w: &mut World, s: Shot, kind: usize) {
    let Some(v) = w.nearest_village(s.x, s.y, 60.0, |_| true) else { return };
    let (x, y) = (js::round(s.x) as i32, js::round(s.y) as i32);
    if !w.grid.inside(x, y) || !lot_fits(&w.grid, v, x, y, kind) {
        return;
    }
    let material = best_material(w.active_realm(w.villages[v].realm)).max(BD_MIN_MATERIAL[kind]);
    let anchor = w.grid.idx(x, y);
    raise(w, v, anchor, kind, material);
    w.recompute_capacity(v);
}

/// Whoever is here gets the trait. The opposite one leaves: choosing a side is choosing against the other.
fn gift(w: &mut World, s: Shot, t: usize) {
    each_creature(w, s, |w, i, _| {
        if SP_INTELLIGENT[w.creatures.species[i] as usize] != 0 {
            w.creatures.traits[i] = (w.creatures.traits[i] & !TRAIT_OPPOSITES[t]) | (1 << t);
            cap_life(w, i);
        }
    });
}
