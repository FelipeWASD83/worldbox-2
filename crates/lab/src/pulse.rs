//! Is the game alive? Follows the peoples over several seeds and says where they get stuck: who starves and with
//! how much in the granary, how far the villages get, whether trade, forges, wars and alliances happen at all.

use crate::args::Args;
use sim::creatures::{MARK_SOLDIER, state};
use sim::data::*;
use sim::generation::{Options, new_world, size_by_id};
use sim::{Cause, Event, EventKind as K, World};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Sums over a world, by name, in the order they are printed.
type Tally = BTreeMap<&'static str, f64>;

pub fn run(args: &Args) {
    let ticks: i64 = args.number("ticks", 20000);
    let size = args.text("size", "medio");
    let prefix = args.text("prefix", "eq");
    let seeds: usize = args.number("seeds", 8).max(1);
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..args.number("threads", 4).clamp(1, seeds) {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= seeds {
                        return;
                    }
                    let one = follow(&format!("{prefix}-{}", k + 1), ticks, &size);
                    done.lock().unwrap().push((k, one));
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap();
    all.sort_by_key(|o| o.0);
    println!("{seeds} seeds, {ticks} ticks, map {size}: average, then each seed\n");
    for name in all[0].1.keys() {
        let each: Vec<f64> = all.iter().map(|(_, t)| t[name]).collect();
        print!("{name:<34}{:>8.1}  |", each.iter().sum::<f64>() / seeds as f64);
        each.iter().for_each(|n| print!("{n:>7.0}"));
        println!();
    }
}

fn follow(seed: &str, ticks: i64, size: &str) -> Tally {
    let mut w = new_world(size_by_id(size), seed, &Options::default());
    w.events.clear();
    let mut t = Tally::new();
    for name in [
        "a1 starved, granary empty", "a2 starved, granary with food", "a3 starved, soldier", "a4 starved, homeless",
        "a5 starved on the way home", "a6 starved, village under 1500", "b1 conquered villages", "b2 villages lost", 
        "b3 lost before age 3000", "c1 killed in combat", "c2 killed by beasts", "c3 old age",
    ] {
        t.insert(name, 0.0);
    }
    let mut samples = 0.0;
    let mut empty = 0.0;
    let mut seen = 0.0;
    for tick in 1..=ticks {
        w.advance();
        for e in std::mem::take(&mut w.events) {
            count(&w, &e, &mut t);
        }
        if tick % 200 == 0 {
            for v in w.villages.iter().filter(|v| v.active) {
                seen += 1.0;
                empty += (v.stock[material::FOOD] <= 1.0) as i32 as f64;
            }
            samples += 1.0;
            *t.entry("d1 realms at war, average").or_default() +=
                w.realms.iter().filter(|r| r.active && !r.wars.is_empty()).count() as f64;
            *t.entry("d2 alliances standing, average").or_default() +=
                w.realms.iter().filter(|r| r.active).map(|r| r.allies.iter().count()).sum::<usize>() as f64 / 2.0;
        }
    }
    for name in ["d1 realms at war, average", "d2 alliances standing, average"] {
        *t.entry(name).or_default() /= samples;
    }
    w.recompute_stats();
    t.insert("a7 % of time with empty granary", empty / f64::max(seen, 1.0) * 100.0);
    let people = FOUNDING_SPECIES.map(|s| w.stats.by_species[s]);
    let civil: i32 = (0..SPECIES_COUNT).filter(|s| SP_CIVILIZED[*s] == 1).map(|s| w.stats.by_species[s]).sum();
    t.insert("e1 people at the end", civil as f64);
    t.insert("e2 % of the largest people", *people.iter().max().unwrap() as f64 / civil.max(1) as f64 * 100.0);
    t.insert("e3 people of the smallest", *people.iter().min().unwrap() as f64);
    for (name, kind) in [
        ("f1 trades", K::Trade), ("f2 alliances signed", K::AllianceSigned), ("f3 wars", K::WarDeclared),
        ("f4 rebellions", K::Rebellion), ("f5 ships with settlers", K::BoatSailed), ("f6 mixed births", K::HybridBorn),
    ] {
        t.insert(name, w.count_of(kind) as f64);
    }
    let villages: Vec<_> = w.villages.iter().filter(|v| v.active).collect();
    let level = |n: i32| villages.iter().filter(|v| v.level >= n).count() as f64;
    t.insert("g1 villages", villages.len() as f64);
    t.insert("g2 villages of level 3 or more", level(3));
    t.insert("g3 villages of level 4 or more", level(4));
    t.insert("g4 villages under 6 people", villages.iter().filter(|v| v.population < 6).count() as f64);
    let count = |kind: usize| villages.iter().map(|v| v.buildings[kind]).sum::<i32>() as f64;
    t.insert("h1 markets", count(building::MARKET));
    t.insert("h2 forges", count(building::FORGE));
    t.insert("h3 landmarks", [building::LIBRARY, building::TEMPLE, building::CASTLE, building::BANK, building::BARRACKS,
        building::TOWN_HALL].map(count).iter().sum());
    let realms: Vec<_> = w.realms.iter().filter(|r| r.active).collect();
    t.insert("i1 realms", realms.len() as f64);
    t.insert("i2 best era", realms.iter().map(|r| r.era).max().unwrap_or(0) as f64);
    let c = &w.creatures;
    let (mut best, mut armed) = (0.0, 0.0);
    for i in (0..c.limit()).filter(|i| c.alive[*i] != 0 && c.weapon[*i] > 0) {
        armed += 1.0;
        best += (EQUIPMENT[c.weapon[i] as usize - 1].damage > EQUIPMENT[WEAPONS[1]].damage) as i32 as f64;
    }
    t.insert("j1 armed", armed);
    t.insert("j2 armed beyond the second weapon", best);
    t
}

fn count(w: &World, e: &Event, t: &mut Tally) {
    let mut add = |name| *t.get_mut(name).unwrap() += 1.0;
    match *e {
        Event::Died { id, species, cause, by_species, .. } if SP_CIVILIZED[species] == 1 => match cause {
            Cause::Hunger => {
                let c = &w.creatures;
                match w.active_village(c.village[id] as i32) {
                    Some(v) => {
                        add(if v.stock[material::FOOD] <= 3.0 { "a1 starved, granary empty" } else { "a2 starved, granary with food" });
                        if w.tick - v.founded_at < 1500 {
                            add("a6 starved, village under 1500");
                        }
                    }
                    None => add("a4 starved, homeless"),
                }
                if c.marks[id] & MARK_SOLDIER != 0 {
                    add("a3 starved, soldier");
                }
                if c.state[id] == state::RETURNING {
                    add("a5 starved on the way home");
                }
            }
            Cause::Combat | Cause::Preyed => {
                add(if by_species >= 0 && SP_CIVILIZED[by_species as usize] == 1 { "c1 killed in combat" } else { "c2 killed by beasts" })
            }
            Cause::OldAge => add("c3 old age"),
            _ => {}
        },
        Event::VillageConquered { .. } => add("b1 conquered villages"),
        Event::VillageDestroyed { village, .. } => {
            add("b2 villages lost");
            if w.tick - w.villages[village].founded_at < 3000 {
                add("b3 lost before age 3000");
            }
        }
        _ => {}
    }
}
