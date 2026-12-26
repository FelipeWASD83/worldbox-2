//! Why creatures die and how many are born, by species. `run` says the population fell; this says of what.

use crate::args::Args;
use sim::data::{SPECIES, SPECIES_COUNT};
use sim::{Cause, Event};

const CAUSES: usize = Cause::ALL.len();

pub fn run(args: &Args) {
    let ticks: i64 = args.number("ticks", 12000);
    let mut w = crate::new_world(args);
    w.events.clear();
    let mut born = [0; SPECIES_COUNT];
    let mut died = [[0; CAUSES]; SPECIES_COUNT];
    let mut killers = [[0; SPECIES_COUNT]; SPECIES_COUNT];
    let mut start = [0; SPECIES_COUNT];
    w.creatures.count_by_species(&mut start);
    for _ in 0..ticks {
        w.advance();
        for e in w.events.drain(..) {
            match e {
                Event::Born { species, .. } => born[species] += 1,
                Event::Died { species, cause, by_species, .. } => {
                    died[species][cause as usize] += 1;
                    if by_species >= 0 {
                        killers[species][by_species as usize] += 1;
                    }
                }
                _ => {}
            }
        }
    }
    w.recompute_stats();

    let g = &w.grid;
    let grass: Vec<f64> = (0..g.total).filter(|i| !g.is_water(*i)).map(|i| g.vegetation[i] as f64).collect();
    let share = |n: f64| n / grass.len().max(1) as f64 * 100.0;
    println!("{ticks} ticks\n\nvegetation: {:.1}% of the most, {:.1}% of the land has pasture\n",
        share(grass.iter().sum::<f64>() / 255.0), share(grass.iter().filter(|v| **v > 40.0).count() as f64));

    print!("{:<16}{:>9}{:>9}{:>9}", "species", "start", "end", "born");
    Cause::ALL.iter().for_each(|c| print!("{:>9}", c.id()));
    println!();
    for s in (0..SPECIES_COUNT).filter(|s| start[*s] > 0 || born[*s] > 0) {
        print!("{:<16}{:>9}{:>9}{:>9}", SPECIES[s].id, start[s], w.stats.by_species[s], born[s]);
        died[s].iter().for_each(|n| print!("{n:>9}"));
        println!();
    }

    println!("\nwho killed whom (victim <- killer):");
    for (victim, by) in killers.iter().enumerate() {
        let mut list: Vec<_> = by.iter().enumerate().filter(|k| *k.1 > 0).collect();
        if list.is_empty() {
            continue;
        }
        list.sort_by_key(|k| -k.1);
        let list: Vec<_> = list.iter().map(|(s, n)| format!("{} {n}", SPECIES[*s].id)).collect();
        println!("  {:<16} <- {}", SPECIES[victim].id, list.join(", "));
    }
}
