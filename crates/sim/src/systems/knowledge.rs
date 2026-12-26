//! What a realm learns, with what, and what that unlocks.
//!
//! The realm gathers points and spends them on discoveries, always the cheapest one it can already reach. The
//! population gives a thin stream; most of it comes from the landmarks: library, town hall, temple, tavern.

use crate::balance as bal;
use crate::data::*;
use crate::events::Event;
use crate::systems::genetics::factor;
use crate::systems::professions::SCHOLAR;
use crate::world::{Realm, World};

pub fn run(w: &mut World) {
    // one sweep of the pool for every realm
    let wisdom = count_wisdom(w);
    for id in 0..w.realms.len() {
        if !w.realms[id].active {
            continue;
        }
        let income = income(w, &w.realms[id]) + wisdom[id];
        w.realms[id].knowledge += income;
        discover(w, id);
    }
}

/// What the people of each realm produce for what they are, and not for what they built. A sage is worth
/// nearly a small library; a fool takes away.
fn count_wisdom(w: &World) -> Vec<f64> {
    let c = &w.creatures;
    let mut out = vec![0.0; w.realms.len()];
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.realm[i] < 0 || SP_CIVILIZED[c.species[i] as usize] == 0 {
            continue;
        }
        let Some(sum) = out.get_mut(c.realm[i] as usize) else { continue };
        if c.traits[i] != 0 {
            *sum += (factor(c.traits[i], Field::Knowledge) - 1.0) * bal::KNOWLEDGE_PER_SAGE;
        }
        if c.profession(i) == SCHOLAR {
            *sum += bal::KNOWLEDGE_PER_SCHOLAR * (1.0 + c.skill[i] as f64);
        }
    }
    out
}

fn income(w: &World, r: &Realm) -> f64 {
    let mut raw = bal::KNOWLEDGE_BASE + r.population as f64 * bal::KNOWLEDGE_PER_HEAD;
    for v in r.villages.iter().filter_map(|v| w.active_village(*v as i32)) {
        raw += v.buildings[building::LIBRARY] as f64 * bal::KNOWLEDGE_PER_LIBRARY;
        raw += v.buildings[building::TOWN_HALL] as f64 * bal::KNOWLEDGE_PER_TOWN_HALL;
        raw += v.buildings[building::TEMPLE] as f64 * bal::KNOWLEDGE_PER_TEMPLE;
        raw += v.buildings[building::TAVERN] as f64 * bal::KNOWLEDGE_PER_TAVERN;
    }
    // whoever writes does not lose what was learned when the old one dies
    if r.techs.has(tech::WRITING as i32) { raw * bal::KNOWLEDGE_OF_WRITING } else { raw }
}

/// Can the realm go for it now: does not have it, and has everything it asks?
pub fn within_reach(r: &Realm, tech: usize) -> bool {
    !r.techs.has(tech as i32) && TECHS[tech].requires.iter().all(|t| r.techs.has(*t as i32))
}

/// The cheapest discovery within reach, if any. The first one wins a tie.
pub fn next_discovery(r: &Realm) -> Option<usize> {
    let mut best = None;
    let mut cheapest = f64::INFINITY;
    for t in 0..TECH_COUNT {
        let cost = TECH_COST[t] as f64;
        if cost < cheapest && within_reach(r, t) {
            cheapest = cost;
            best = Some(t);
        }
    }
    best
}

/// One per pass, even with points for two: a discovery is an event, and two at once become noise.
fn discover(w: &mut World, id: usize) {
    let r = &mut w.realms[id];
    let Some(t) = next_discovery(r) else { return };
    let cost = TECH_COST[t] as f64;
    if r.knowledge < cost {
        return;
    }
    r.knowledge -= cost;
    learn(w, id, t);
}

/// Records the discovery and sets the era of the realm. Teaching for free does not skip what it asks: whoever
/// gets steel without metallurgy gets metallurgy along, or the tree would have a hole in the middle.
pub fn learn(w: &mut World, realm: usize, tech: usize) {
    if w.realms[realm].techs.has(tech as i32) {
        return;
    }
    for &t in TECHS[tech].requires {
        learn(w, realm, t);
    }
    w.realms[realm].techs.add(tech as i32);
    w.emit(Event::TechDiscovered { realm, tech });
    let era = TECH_ERA[tech];
    if era > w.realms[realm].era {
        w.realms[realm].era = era;
        w.emit(Event::NewEra { realm, era });
    }
}

/// The best building material the realm knows how to work.
pub fn best_material(r: Option<&Realm>) -> u8 {
    r.map_or(0, |r| r.techs.iter().filter_map(|t| TECHS[t as usize].build_material).max().unwrap_or(0))
}
