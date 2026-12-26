//! Aging, hunger, healing, what the ground does to whoever is on it, and the plague.

use crate::balance as bal;
use crate::creatures::MARK_SICK;
use crate::data::*;
use crate::events::{Cause, Origin};
use crate::grid::SEA_LEVEL;
use crate::systems::genetics::{factor, max_life};
use crate::world::World;

/// Every creature, every tick. Plain O(n) with no spatial query, so it fits even in a full world.
pub fn run(w: &mut World) {
    let World { creatures: c, grid: g, deaths, .. } = w;
    deaths.clear();
    for i in 0..c.limit() {
        if c.alive[i] == 0 {
            continue;
        }
        c.age[i] += 1.0;
        if c.child_wait[i] > 0.0 {
            c.child_wait[i] -= 1.0;
        }
        if c.strike_wait[i] > 0.0 {
            c.strike_wait[i] -= 1.0;
        }

        // Old age does not reach the immortal: the only trait that cancels a cause of death.
        if c.age[i] >= c.longevity[i] && c.traits[i] & MASK_IMMORTAL == 0 {
            deaths.push((i as u32, Cause::OldAge));
            continue;
        }

        let species = c.species[i] as usize;
        let hunger = bal::HUNGER_PER_TICK * SP_METABOLISM[species] as f64 * factor(c.traits[i], Field::Hunger);
        c.hunger[i] = (c.hunger[i] as f64 + hunger) as f32;

        let mut cause = None;
        if c.hunger[i] as f64 >= bal::HUNGER_CRITICAL {
            c.hunger[i] = bal::HUNGER_CRITICAL as f32;
            c.life[i] = (c.life[i] as f64 - bal::HUNGER_DAMAGE) as f32;
            cause = Some(Cause::Hunger);
        } else {
            let cap = max_life(c, i);
            if c.hunger[i] < 50.0 && (c.life[i] as f64) < cap {
                c.life[i] = cap.min(c.life[i] as f64 + bal::HEAL_PER_TICK) as f32;
            }
        }

        let (tx, ty) = c.tile(i);
        if g.inside(tx, ty) {
            let t = g.idx(tx, ty);
            let domain = SP_DOMAIN[species];
            if g.biome[t] as usize == biome::LAVA {
                c.life[i] = (c.life[i] as f64 - bal::LAVA_DAMAGE) as f32;
                cause = Some(Cause::Fire);
            } else if g.fire[t] > 0 && domain != 2 {
                c.life[i] = (c.life[i] as f64 - bal::FIRE_DAMAGE) as f32;
                cause = Some(Cause::Fire);
            }
            if domain == 0 && g.alt[t] < SEA_LEVEL - 10 {
                // a land creature drowns in deep water
                c.life[i] = (c.life[i] as f64 - bal::DROWNING_DAMAGE) as f32;
                cause = Some(Cause::Drowned);
            } else if domain == 1 && g.alt[t] >= SEA_LEVEL {
                c.life[i] = (c.life[i] as f64 - 4.0) as f32;
                cause = Some(Cause::Drowned);
            }
        }

        if c.life[i] <= 0.0 {
            deaths.push((i as u32, cause.unwrap_or(Cause::Hunger)));
        }
    }

    for k in 0..w.deaths.len() {
        let (i, cause) = w.deaths[k];
        w.kill(i as usize, cause, None);
    }
}

pub const PLAGUE_INTERVAL: i64 = 8;

/// Eats whoever is infected and passes to whoever comes near. A civilized one who dies of it may rise as a
/// zombie: that is what turns a small outbreak into an epidemic that brings down a realm.
pub fn plague(w: &mut World) {
    let mut sick = std::mem::take(&mut w.scratch);
    sick.clear();
    let c = &w.creatures;
    sick.extend((0..c.limit()).filter(|i| c.alive[*i] != 0 && c.marks[*i] & MARK_SICK != 0).map(|i| i as u32));

    let mut rising = Vec::new();
    for &i in &sick {
        let i = i as usize;
        let c = &mut w.creatures;
        c.life[i] = (c.life[i] as f64 - 1.6 * PLAGUE_INTERVAL as f64) as f32;
        c.hunger[i] = (c.hunger[i] as f64 + 0.4 * PLAGUE_INTERVAL as f64) as f32;

        if c.life[i] <= 0.0 {
            let civilized = SP_CIVILIZED[c.species[i] as usize] == 1;
            let at = (c.x[i] as f64, c.y[i] as f64);
            w.kill(i, Cause::Plague, None);
            if civilized && w.rng.chance(0.4) {
                rising.push(at);
            }
            continue;
        }

        let World { spatial, creatures: c, rng, near, .. } = w;
        spatial.collect_around(c, c.x[i] as f64, c.y[i] as f64, 2.2, near);
        for &id in near.iter() {
            let id = id as usize;
            if c.alive[id] == 0 || id == i || c.marks[id] & MARK_SICK != 0 {
                continue;
            }
            if rng.chance(0.05) {
                c.marks[id] |= MARK_SICK;
            }
        }
    }
    w.scratch = sick;

    for (x, y) in rising {
        if let Some(z) = w.spawn(species::ZOMBIE, x, y, 0.0, Origin::Natural) {
            w.creatures.marks[z] &= !MARK_SICK;
        }
    }
}
