//! What is worth telling, out of everything that happens.

use std::collections::HashSet;

use sim::data::{SPECIES, TECHS, TRAITS};
use sim::events::{Event, Motive};
use sim::world::World;

use crate::word::{Word, fill, key, num, raw};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Plain,
    Good,
    Bad,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub year: i64,
    pub text: Word,
    pub mood: Mood,
    pub icon: &'static str,
    pub place: Option<[f32; 2]>,
    /// Worth interrupting whoever is playing.
    pub loud: bool,
}

/// Lines kept, as in the first version of the game.
pub const LONGEST: usize = 220;

#[derive(Default)]
pub struct Writer {
    /// Mixed peoples that already had their line.
    seen: HashSet<usize>,
}

impl Writer {
    pub fn write(&mut self, w: &World, e: &Event) -> Option<Line> {
        let realm = |i: usize| w.realms.get(i).map_or_else(|| raw("?"), |r| raw(&r.name));
        let village = |i: usize| w.villages.get(i).map_or_else(|| raw("?"), |v| raw(&v.name));
        let at_village = |i: usize| w.villages.get(i).map(|v| [v.x as f32 + 0.5, v.y as f32 + 0.5]);
        let at_realm = |i: usize| w.realms.get(i).and_then(|r| at_village(r.capital.max(0) as usize));
        let plural = |i: usize| key(format!("species.{}.plural", SPECIES[i].id));
        let person = |i: i32| if i >= 0 { raw(w.creature_name(i as usize)) } else { raw("?") };
        let line = |text: Word, mood, icon, place, loud| Some(Line { year: w.year(), text, mood, icon, place, loud });
        use Mood::*;
        match *e {
            Event::WorldCreated {} => line(fill("tale.created", vec![("seed", raw(&w.seed))]), Plain, "mundo", None, false),
            Event::RealmFounded { realm: r } => line(fill("tale.realm_founded", vec![("a", realm(r))]), Good, "reinos", at_realm(r), false),
            Event::RealmFell { realm: r } => line(fill("tale.realm_fell", vec![("a", realm(r))]), Bad, "apagar_reino", at_realm(r), true),
            Event::WarDeclared { a, b, motive } => {
                let mut holes = vec![("a", realm(a)), ("b", realm(b))];
                holes.push(("motive", why(w, motive)));
                line(fill("tale.war", holes), Bad, "guerra_geral", at_realm(b), true)
            }
            Event::RealmsMet { a, b, .. } => line(fill("tale.met", vec![("a", realm(a)), ("b", realm(b))]), Plain, "revelar", at_realm(a), false),
            Event::PeaceSigned { a, b } => line(fill("tale.peace", vec![("a", realm(a)), ("b", realm(b))]), Good, "tregua", at_realm(a), true),
            Event::HybridBorn { species, father, mother, .. } => {
                if !self.seen.insert(species) {
                    return None;
                }
                let holes = vec![("who", key(format!("species.{}", SPECIES[species].id))), ("a", plural(father)), ("b", plural(mother))];
                line(fill("tale.hybrid", holes), Good, "mutar", None, false)
            }
            Event::Prodigy { id, trait_id, .. } => {
                let c = &w.creatures;
                let holes = vec![("who", person(id as i32)), ("trait", key(format!("trait.{}", TRAITS[trait_id].id)))];
                line(fill("tale.prodigy", holes), Good, "dom_imortal", Some([c.x[id], c.y[id]]), true)
            }
            Event::TechDiscovered { realm: r, tech } => {
                line(fill("tale.tech", vec![("a", realm(r)), ("tech", key(format!("tech.{}", TECHS[tech].id)))]), Plain, "saber", at_realm(r), false)
            }
            Event::NewEra { realm: r, era } => line(fill("tale.era", vec![("a", realm(r)), ("era", key(format!("era.{era}")))]), Good, "iluminar", at_realm(r), true),
            Event::VillageFounded { village: v, .. } => line(fill("tale.village_founded", vec![("v", village(v))]), Plain, "aldeia", at_village(v), false),
            Event::VillageDestroyed { village: v, .. } => line(fill("tale.village_fell", vec![("v", village(v))]), Bad, "arruinar", at_village(v), false),
            Event::VillageConquered { village: v, to, .. } => {
                line(fill("tale.conquered", vec![("v", village(v)), ("a", realm(to.max(0) as usize))]), Bad, "reinos", at_village(v), true)
            }
            Event::VillageJoined { village: v, to, .. } => {
                line(fill("tale.joined", vec![("v", village(v)), ("a", realm(to.max(0) as usize))]), Good, "unir", at_village(v), false)
            }
            Event::VillageGrew { village: v, level } => {
                line(fill("tale.grew", vec![("v", village(v)), ("level", key(format!("level.{}", level.clamp(1, 5))))]), Plain, "expandir", at_village(v), false)
            }
            Event::Crowned { realm: r, who, house, before } => {
                let other_house = before >= 0 && house != w.creatures.family[before as usize] as i32;
                let k = if other_house { "tale.new_house" } else { "tale.crowned" };
                line(fill(k, vec![("a", realm(r)), ("who", person(who))]), if other_house { Bad } else { Plain }, "coroar", at_realm(r), other_house)
            }
            Event::Rebellion { new, old, village: v, villages } => {
                let k = if villages > 1 { "tale.rebellion_many" } else { "tale.rebellion" };
                let holes = vec![("v", village(v)), ("n", num(villages - 1)), ("old", realm(old)), ("new", realm(new))];
                line(fill(k, holes), Bad, "revoltar", at_village(v), true)
            }
            Event::AllianceSigned { a, b } => line(fill("tale.alliance", vec![("a", realm(a)), ("b", realm(b))]), Good, "unir", at_realm(a), false),
            Event::AllianceBroken { a, b } => line(fill("tale.alliance_broken", vec![("a", realm(a)), ("b", realm(b))]), Plain, "separar", at_realm(a), false),
            Event::Eruption { x, y, .. } => line(key("tale.eruption"), Bad, "meteoro", Some([x as f32, y as f32]), true),
            Event::DisasterOver { kind, x, y, dead, wrecked } => {
                let id = sim::systems::disasters::KINDS[kind as usize];
                let k = if dead == 0 { "tale.toll_wrecked" } else if wrecked == 0 { "tale.toll_dead" } else { "tale.toll" };
                let holes = vec![("what", key(format!("disaster.{id}"))), ("dead", num(dead)), ("wrecked", num(wrecked))];
                let icon = if id == "radiacao" { "bomba_atomica" } else { id };
                line(fill(k, holes), Bad, icon, Some([x as f32, y as f32]), dead >= 20)
            }
            Event::Migration { species, x, y, .. } => line(fill("tale.migration", vec![("who", plural(species))]), Plain, "natureza", Some([x as f32, y as f32]), false),
            _ => None,
        }
    }
}

fn why(w: &World, m: Motive) -> Word {
    let realm = |id: i32| vec![("realm", w.realms.get(id.max(0) as usize).map_or_else(|| raw("?"), |r| raw(&r.name)))];
    let holes = match m {
        Motive::Undeclared | Motive::WillOfAGod => vec![],
        Motive::Hatred { species } => vec![("people", key(format!("species.{}.plural", SPECIES[species].id)))],
        Motive::Rebellion { village } => vec![("village", w.villages.get(village.max(0) as usize).map_or_else(|| raw("?"), |v| raw(&v.name)))],
        Motive::Border { realm: r }
        | Motive::Enmity { realm: r }
        | Motive::Grudge { realm: r }
        | Motive::Land { realm: r }
        | Motive::Hunger { realm: r }
        | Motive::Weakness { realm: r }
        | Motive::Ally { realm: r }
        | Motive::Alliance { realm: r } => realm(r),
    };
    fill(format!("motive.{}", m.id()), holes)
}
