//! The balance between the peoples over many seeds at once. One seed says nothing: the same change that saves
//! the dwarves on one map drowns them on the next.
//!
//! Look first at the average dominance and at how many times each people vanished: in a balanced world the
//! largest people has much less than half of everyone and nobody vanishes in more than one or two seeds.

use crate::args::Args;
use sim::data::{FOUNDING_SPECIES, SPECIES};
use sim::events::Origin;
use sim::generation::{Options, new_world, size_by_id};
use sim::{Event, EventKind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

const PEOPLES: usize = FOUNDING_SPECIES.len();

struct Outcome {
    seed: String,
    /// People of each founding species at the end.
    people: [i32; PEOPLES],
    /// In how many samples each had nobody.
    absent: [i32; PEOPLES],
    /// Share of the largest people, average over the game.
    dominance: f64,
    at_home: i32,
    from_outside: i32,
    mixed: u64,
    trades: u64,
    wars: u64,
    realms: usize,
    ms: f64,
}

pub fn run(args: &Args) {
    let ticks: i64 = args.number("ticks", 30000);
    let size = args.text("size", "medio");
    let prefix = args.text("prefix", "eq");
    let seeds: usize = args.number("seeds", 8).max(1);
    println!("{seeds} seeds, {ticks} ticks, map {size}\n");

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
                    let outcome = one(format!("{prefix}-{}", k + 1), ticks, &size);
                    done.lock().unwrap().push((k, outcome));
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap();
    all.sort_by_key(|o| o.0);
    let all: Vec<Outcome> = all.into_iter().map(|o| o.1).collect();
    report(&all, ticks);
}

fn one(seed: String, ticks: i64, size: &str) -> Outcome {
    let mut w = new_world(size_by_id(size), &seed, &Options::default());
    w.events.clear();
    let (mut at_home, mut from_outside) = (0, 0);
    let mut absent = [0; PEOPLES];
    let mut shares = Vec::new();
    let start = Instant::now();
    for t in 1..=ticks {
        w.advance();
        for e in w.events.drain(..) {
            if let Event::Born { species, origin, .. } = e
                && SPECIES[species].intelligent
            {
                at_home += (origin == Origin::House) as i32;
                from_outside += (origin == Origin::Immigration) as i32;
            }
        }
        if t % 1000 == 0 {
            w.recompute_stats();
            let now = FOUNDING_SPECIES.map(|s| w.stats.by_species[s]);
            let total: i32 = now.iter().sum();
            now.iter().zip(&mut absent).for_each(|(n, a)| *a += (*n == 0) as i32);
            if total > 0 {
                shares.push(*now.iter().max().unwrap() as f64 / total as f64);
            }
        }
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / ticks as f64;
    w.recompute_stats();
    Outcome {
        seed,
        people: FOUNDING_SPECIES.map(|s| w.stats.by_species[s]),
        absent,
        dominance: if shares.is_empty() { 1.0 } else { shares.iter().sum::<f64>() / shares.len() as f64 },
        at_home,
        from_outside,
        mixed: w.count_of(EventKind::HybridBorn),
        trades: w.count_of(EventKind::Trade),
        wars: w.count_of(EventKind::WarDeclared),
        realms: w.realms.iter().filter(|r| r.active).count(),
        ms,
    }
}

fn report(all: &[Outcome], ticks: i64) {
    print!("{:<11}", "seed");
    FOUNDING_SPECIES.iter().for_each(|s| print!("{:>7}", SPECIES[*s].id));
    println!("{:>8}{:>6}{:>8}{:>6}{:>7}{:>6}{:>7}", "domin.", "home", "outside", "mixed", "trades", "wars", "realms");
    for o in all {
        print!("{:<11}", o.seed);
        o.people.iter().for_each(|n| print!("{n:>7}"));
        println!(
            "{:>7.0}%{:>6}{:>8}{:>6}{:>7}{:>6}{:>7}",
            o.dominance * 100.0, o.at_home, o.from_outside, o.mixed, o.trades, o.wars, o.realms
        );
    }
    println!();
    let average = |f: &dyn Fn(&Outcome) -> f64| all.iter().map(f).sum::<f64>() / all.len() as f64;
    let samples = (ticks / 1000).max(1) as f64;
    for (k, s) in FOUNDING_SPECIES.iter().enumerate() {
        println!(
            "{:<7} average share {:>3.0}%, gone at the end in {} of {}, off the map {:.0}% of the time",
            SPECIES[*s].id,
            average(&|o| o.people[k] as f64 / o.people.iter().sum::<i32>().max(1) as f64) * 100.0,
            all.iter().filter(|o| o.people[k] == 0).count(),
            all.len(),
            average(&|o| o.absent[k] as f64) / samples * 100.0
        );
    }
    println!("\naverage dominance: {:.0}% (share of the largest people)", average(&|o| o.dominance) * 100.0);
    println!(
        "born at home: {:.0}, from outside: {:.0}",
        average(&|o| o.at_home as f64),
        average(&|o| o.from_outside as f64)
    );
    println!(
        "mixed: {:.1}, trades: {:.1}, wars: {:.1}",
        average(&|o| o.mixed as f64),
        average(&|o| o.trades as f64),
        average(&|o| o.wars as f64)
    );
    println!("cost: {:.3} ms per tick", average(&|o| o.ms));
}
