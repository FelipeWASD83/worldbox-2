//! Runs a world and reports what became of it: the way to check that it does not die, explode or get slow
//! without opening the game.

use crate::args::Args;
use sim::data::*;
use sim::systems::{self, professions};
use sim::systems::seasons::season_of;
use sim::{EventKind, World, balance as bal, creatures::MARK_SOLDIER, save};
use std::time::Instant;

const PROFESSIONS: [&str; 8] = ["none", "farmer", "woodcutter", "miner", "builder", "smith", "merchant", "scholar"];
const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];

pub fn run(args: &Args) {
    let ticks: i64 = args.number("ticks", 12000);
    let start = Instant::now();
    let mut w = crate::new_world(args);
    w.recompute_stats();
    println!("world: {} {}x{}, seed \"{}\"", w.size.id, w.grid.width, w.grid.height, w.seed);
    println!(
        "generation: {:.0} ms, {} creatures, {} villages\n",
        start.elapsed().as_secs_f64() * 1000.0,
        w.creatures.count(),
        w.villages.len()
    );

    let step = (ticks / args.number("reports", 6).max(1)).max(1);
    let start = Instant::now();
    let mut costs = vec![0.0; w.systems.len()];
    let mut peak = 0;
    let mut extinct = None;
    println!("  tick  population  villages  realms  wars  fires");
    for t in 1..=ticks {
        // `World::advance`, with every run of every system timed
        w.tick += 1;
        for (k, spent) in costs.iter_mut().enumerate() {
            let start = Instant::now();
            systems::run_entry(&mut w, k);
            *spent += start.elapsed().as_secs_f64() * 1000.0;
        }
        w.events.clear();
        peak = peak.max(w.creatures.count());
        if extinct.is_none() && w.creatures.count() == 0 {
            extinct = Some(t);
        }
        if t % step == 0 || t == ticks {
            w.recompute_stats();
            let s = &w.stats;
            println!(
                "{:>6}  {:>10}  {:>8}  {:>6}  {:>4}  {:>5}",
                w.tick, s.population, s.villages, s.realms, s.wars, s.fires
            );
        }
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    println!("\n{ticks} ticks in {:.1} s", ms / 1000.0);
    println!("average: {:.3} ms per tick, {:.0} ticks/s", ms / ticks as f64, ticks as f64 / ms * 1000.0);
    println!("peak population: {peak}");

    println!("\ncost per system (average per tick):");
    let mut costs: Vec<_> = w.systems.iter().map(|s| s.id).zip(costs.iter().map(|c| c / ticks as f64)).collect();
    costs.sort_by(|a, b| b.1.total_cmp(&a.1));
    costs.iter().for_each(|(id, ms)| println!("  {id:<14} {ms:.4} ms"));

    living(&w);
    realms(&w);
    economy(&w);
    people(&w);

    let mut problems = check(&w);
    if let Some(t) = extinct {
        problems.push(format!("all life ended at tick {t}"));
    }
    if !args.flag("no-save") {
        let file = save::pack(&w);
        let to = args.text("write", "");
        if !to.is_empty() {
            std::fs::write(to, &file).expect("write the save");
        }
        let same = save::unpack(&file).is_ok_and(|b| {
            b.tick == w.tick
                && b.creatures.count() == w.creatures.count()
                && b.villages.iter().filter(|v| v.active).count() == w.villages.iter().filter(|v| v.active).count()
        });
        println!("\nsave: {:.2} MB, round trip {}", file.len() as f64 / 1048576.0, if same { "ok" } else { "DIFFERS" });
        if !same {
            problems.push("the save does not come back the same".into());
        }
    }
    if problems.is_empty() {
        println!("\nno problem found.");
    } else {
        println!("\nPROBLEMS:");
        problems.iter().for_each(|p| println!("  - {p}"));
        std::process::exit(1);
    }
}

/// `name n` of whatever is not zero, the largest first.
fn ranking(names: impl Fn(usize) -> &'static str, counts: &[i32]) -> Vec<(&'static str, i32)> {
    let mut out: Vec<_> = counts.iter().enumerate().filter(|c| *c.1 > 0).map(|(k, n)| (names(k), *n)).collect();
    out.sort_by_key(|c| -c.1);
    out
}

fn in_line(list: &[(&str, i32)]) -> String {
    list.iter().map(|(id, n)| format!("{id} {n}")).collect::<Vec<_>>().join(", ")
}

fn living(w: &World) {
    println!("\nliving species:");
    for (id, n) in ranking(|s| SPECIES[s].id, &w.stats.by_species) {
        println!("  {id:<18} {n}");
    }
    let gone: Vec<_> =
        (0..SPECIES_COUNT).filter(|s| w.stats.by_species[*s] == 0 && SPECIES[*s].frequency > 0.0).collect();
    if !gone.is_empty() {
        println!("  EXTINCT: {}", gone.iter().map(|s| SPECIES[*s].id).collect::<Vec<_>>().join(", "));
    }
}

fn realms(w: &World) {
    println!("\nrealms:");
    for r in w.realms.iter().filter(|r| r.active) {
        println!(
            "  {:<28} pop {:>4}, {} villages, era {}, {} wars, {} allies",
            r.name,
            r.population,
            r.villages.len(),
            r.era,
            r.wars.len(),
            r.allies.len()
        );
    }
    if !w.realms.iter().any(|r| r.active) {
        println!("  none");
    }
}

fn economy(w: &World) {
    let villages: Vec<_> = w.villages.iter().filter(|v| v.active).collect();
    if !villages.is_empty() {
        println!("\nstock of the villages (average, largest):");
        for (m, id) in MATERIAL_IDS.iter().enumerate() {
            let sum: f64 = villages.iter().map(|v| v.stock[m]).sum();
            let most = villages.iter().map(|v| v.stock[m]).fold(0.0, f64::max);
            println!("  {id:<10} {:>8.1} {most:>7.0}", sum / villages.len() as f64);
        }
        println!("  tiles with a resource: {}", w.grid.resource.iter().filter(|r| **r != 0).count());
        let mut count = [0; BUILDING_COUNT];
        villages.iter().for_each(|v| v.buildings.iter().zip(&mut count).for_each(|(n, c)| *c += n));
        println!("\nbuildings:");
        ranking(|b| BUILDINGS[b].id, &count).iter().for_each(|(id, n)| println!("  {id:<18} {n}"));
    }
    println!();
    for (label, kind) in [
        ("trades", EventKind::Trade),
        ("alliances", EventKind::AllianceSigned),
        // how thick the fog is, how loose the casus belli is, and whether wars end
        ("first contacts", EventKind::RealmsMet),
        ("wars declared", EventKind::WarDeclared),
        ("peaces signed", EventKind::PeaceSigned),
        ("rebellions", EventKind::Rebellion),
        ("mixed births", EventKind::HybridBorn),
    ] {
        println!("{label}: {}", w.count_of(kind));
    }
    println!("clans: {}", w.clans.len());
    let prices: Vec<_> = (0..MATERIAL_COUNT)
        .filter(|m| *m != material::GOLD)
        .map(|m| format!("{} {:.0}%", MATERIAL_IDS[m], w.prices[m] * 100.0))
        .collect();
    println!("prices: {}", prices.join(", "));
    println!("season: {}, snow line {}", SEASONS[season_of(w.tick)], w.snow_line);
}

fn people(w: &World) {
    let c = &w.creatures;
    let (mut traits, mut jobs) = ([0; TRAIT_COUNT], [0; professions::PROFESSIONS]);
    let mut gear = [0; EQUIPMENT.len()];
    let (mut all, mut with_trait, mut soldiers, mut skill) = (0, 0, 0, 0.0);
    for i in (0..c.limit()).filter(|i| c.is_alive(*i)) {
        soldiers += (c.marks[i] & MARK_SOLDIER != 0) as i32;
        if c.weapon[i] != 0 {
            gear[c.weapon[i] as usize - 1] += 1;
        }
        if !SPECIES[c.species[i] as usize].intelligent {
            continue;
        }
        all += 1;
        with_trait += (c.traits[i] != 0) as i32;
        (0..TRAIT_COUNT).filter(|t| c.traits[i] & (1 << t) != 0).for_each(|t| traits[t] += 1);
        if c.village[i] >= 0 && c.age[i] as f64 >= c.longevity[i] as f64 * bal::ADULT_FRACTION {
            jobs[c.profession(i) as usize] += 1;
            skill += c.skill[i] as f64;
        }
    }
    // The thermometer of genetics: if this goes flat there is no selection, and if one vanishes mutation is
    // too weak.
    println!("\ntraits: {with_trait} of {all} people have one");
    println!("  {}", in_line(&ranking(|t| TRAITS[t].id, &traits)));
    let adults: i32 = jobs.iter().sum();
    println!("professions ({adults} adults, average skill {:.0}%):", skill / adults.max(1) as f64 * 100.0);
    println!("  {}", in_line(&ranking(|j| PROFESSIONS[j], &jobs)));
    println!("equipment: {} armed, {soldiers} soldiers", gear.iter().sum::<i32>());
    println!("  {}", in_line(&ranking(|e| EQUIPMENT[e].id, &gear)));
}

fn check(w: &World) -> Vec<String> {
    let mut out = Vec::new();
    // a progression deadlock: a cap of residents below what the next level asks
    for n in 1..bal::LEVEL_UP_POPULATION.len() {
        let (cap, asked) = (bal::LEVEL_CAP[n - 1], bal::LEVEL_UP_POPULATION[n]);
        if cap > 0.0 && asked > cap {
            out.push(format!("a village of level {} holds {cap} but needs {asked} to grow", n - 1));
        }
    }
    let c = &w.creatures;
    if c.count() == 0 {
        out.push("the world ended with no living creature".into());
    }
    let map = (0.0..w.grid.width as f32, 0.0..w.grid.height as f32);
    if let Some(i) = (0..c.limit())
        .find(|i| c.is_alive(*i) && !(map.0.contains(&c.x[*i]) && map.1.contains(&c.y[*i]) && c.life[*i] > 0.0))
    {
        out.push(format!("creature {i} at ({}, {}) with life {}", c.x[i], c.y[i], c.life[i]));
    }
    for v in w.villages.iter().filter(|v| v.active) {
        if v.population < 0 || !v.stock[material::FOOD].is_finite() {
            out.push(format!("village {}: population {}, food {}", v.name, v.population, v.stock[material::FOOD]));
        }
    }
    for r in w.realms.iter().filter(|r| r.active) {
        if r.villages.iter().any(|v| !w.villages[*v].active) {
            out.push(format!("realm {} points to a village that is gone", r.name));
        }
        if r.wars.iter().any(|e| w.active_realm(e).is_none()) {
            out.push(format!("realm {} at war with a fallen realm", r.name));
        }
    }
    out
}
