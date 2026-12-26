//! Births in the open: the animals. The intelligent have children at home, in `housing`.

use crate::balance as bal;
use crate::creatures::state;
use crate::data::*;
use crate::events::Origin;
use crate::world::World;

pub fn run(w: &mut World) {
    let limit = w.creatures.limit();
    for i in 0..limit {
        let c = &w.creatures;
        if c.alive[i] == 0
            || SP_INTELLIGENT[c.species[i] as usize] == 1
            || c.state[i] != state::MATING
            || c.child_wait[i] > 0.0
        {
            continue;
        }
        // only one of the two leads the birth, or there would be twice the children
        let Ok(mate) = usize::try_from(c.target[i]) else { continue };
        if c.alive[mate] == 0 || mate <= i || c.species[mate] != c.species[i] || c.child_wait[mate] > 0.0 {
            continue;
        }
        let dx = c.x[mate] as f64 - c.x[i] as f64;
        let dy = c.y[mate] as f64 - c.y[i] as f64;
        if dx * dx + dy * dy > bal::MATE_DISTANCE * bal::MATE_DISTANCE || c.is_full() {
            continue;
        }

        let species = c.species[i] as usize;
        let [min, max] = SPECIES[species].litter;
        for _ in 0..w.rng.int_range(min, max) {
            let x = w.creatures.x[i] as f64 + w.rng.range(-0.8, 0.8);
            let y = w.creatures.y[i] as f64 + w.rng.range(-0.8, 0.8);
            let Some(child) = w.spawn(species, x, y, 0.0, Origin::Natural) else { break };
            // the cub inherits the home of the parents
            let c = &mut w.creatures;
            c.village[child] = c.village[i];
            c.realm[child] = c.realm[i];
            let village = c.village[i] as i32;
            if let Some(v) = w.active_village_mut(village) {
                v.population += 1;
            }
        }

        let c = &mut w.creatures;
        for p in [i, mate] {
            c.child_wait[p] = SP_CHILD_WAIT[species];
            c.hunger[p] = (c.hunger[p] as f64 + 12.0) as f32;
            c.state[p] = state::WANDERING;
            c.target[p] = -1;
        }
    }
}
