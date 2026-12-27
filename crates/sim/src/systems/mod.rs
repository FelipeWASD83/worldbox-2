//! The systems, in the order they run each tick.
//!
//! A new mechanic is a new file and one more line in `pipeline`. The golden rule: whoever reads positions
//! comes after the spatial index; whoever kills comes after whoever decides.

pub mod ai;
pub mod boats;
pub mod bonds;
pub mod breeding;
pub mod civilization;
pub mod combat;
pub mod contact;
pub mod culture;
pub mod diplomacy;
pub mod disasters;
pub mod ecology;
pub mod economy;
pub mod equip;
pub mod gathering;
pub mod genetics;
pub mod housing;
pub mod knowledge;
pub mod life;
pub mod migration;
pub mod movement;
pub mod paths;
pub mod politics;
pub mod professions;
pub mod seasons;
pub mod urbanism;
pub mod volcanoes;
pub mod walls;
pub mod weather;

use crate::balance as bal;
use crate::world::World;
use std::time::Instant;

/// One system in the pipeline, with its own clock.
#[derive(Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    /// Runs every this many ticks.
    pub interval: i64,
    pub run: fn(&mut World),
    /// Turned off, it does not run. For tests.
    pub on: bool,
    pub runs: u64,
    /// Milliseconds of the last measured run. One in thirty of its own runs is timed.
    pub cost_ms: f64,
}

const fn entry(id: &'static str, interval: i64, run: fn(&mut World)) -> Entry {
    Entry { id, interval, run, on: true, runs: 0, cost_ms: 0.0 }
}

pub fn pipeline() -> Vec<Entry> {
    vec![
        // First: everyone else asks "who is near", and the answer must hold for the positions of now.
        entry("spatial", 1, |w| w.spatial.rebuild(&w.creatures)),
        entry("life", 1, life::run),
        entry("plague", life::PLAGUE_INTERVAL, life::plague),
        entry("ai", 1, ai::run),
        entry("movement", 1, movement::run),
        entry("combat", 1, combat::run),
        entry("breeding", 1, breeding::run),
        entry("housing", 1, housing::run),
        entry("seasons", 5, seasons::run),
        entry("ecology", 1, ecology::run),
        entry("volcanoes", 1, volcanoes::run),
        entry("disasters", 1, disasters::run),
        entry("weather", 2, weather::run),
        entry("boats", 2, boats::run),
        entry("gathering", 1, gathering::run),
        entry("residents", 1, civilization::residents),
        entry("villages", civilization::MANAGEMENT_INTERVAL, civilization::villages),
        entry("professions", bal::PROFESSIONS_INTERVAL, professions::run),
        entry("politics", bal::POLITICS_INTERVAL, politics::run),
        entry("culture", bal::CULTURE_INTERVAL, culture::run),
        entry("knowledge", bal::KNOWLEDGE_INTERVAL, knowledge::run),
        entry("equip", 40, equip::run),
        entry("siege", 20, civilization::siege),
        entry("economy", bal::TRADE_INTERVAL, economy::run),
        entry("contact", bal::CONTACT_INTERVAL, contact::run),
        entry("diplomacy", bal::DIPLOMACY_INTERVAL, diplomacy::run),
        entry("stats", 30, World::recompute_stats),
        entry("migration", 500, migration::run),
    ]
}

/// Runs the system at position `k` of the pipeline if this tick is one of its own.
#[inline]
pub fn run_entry(w: &mut World, k: usize) {
    let s = &mut w.systems[k];
    if !s.on || w.tick % s.interval != 0 {
        return;
    }
    s.runs += 1;
    let run = s.run;
    if s.runs % 30 == 1 {
        let start = Instant::now();
        run(w);
        w.systems[k].cost_ms = start.elapsed().as_secs_f64() * 1000.0;
    } else {
        run(w);
    }
}
