//! Making and handing out equipment: where the economy becomes military power.

use crate::balance as bal;
use crate::creatures::MARK_SOLDIER;
use crate::data::*;
use crate::systems::professions::SMITH;
use crate::world::{Village, World};

pub fn run(w: &mut World) {
    for i in 0..w.creatures.limit() {
        let c = &w.creatures;
        if c.alive[i] == 0 || SP_INTELLIGENT[c.species[i] as usize] == 0 {
            continue;
        }
        let village = c.village[i] as i32;
        let Some(v) = w.active_village(village) else { continue };
        // a civilian gets only the basics; a soldier the best the forge reaches
        let soldier = c.marks[i] & MARK_SOLDIER != 0;
        let ceiling = if soldier { forge_level(v) as usize + 1 } else { 1 };
        let now = c.weapon[i];
        w.creatures.weapon[i] = improve(w, village as usize, now, &WEAPONS, ceiling);
        if soldier {
            let now = w.creatures.shield[i];
            w.creatures.shield[i] = improve(w, village as usize, now, &SHIELDS, ceiling);
            let now = w.creatures.armor[i];
            w.creatures.armor[i] = improve(w, village as usize, now, &ARMORS, ceiling);
        }
    }
}

/// Best forge level the village reaches. Without a forge, only the basics.
pub fn forge_level(v: &Village) -> i32 {
    if v.buildings[building::FORGE] > 0 { BUILDINGS[building::FORGE].forge.unwrap_or(1) } else { 1 }
}

/// The best piece the village can make and pay for now, paid. It only goes up.
fn improve(w: &mut World, village: usize, now: u8, options: &[usize], ceiling: usize) -> u8 {
    let v = &w.villages[village];
    let strength = |e: usize| EQUIPMENT[e].damage + EQUIPMENT[e].defense;
    let current = if now != 0 { strength(now as usize - 1) } else { -1.0 };
    // the plain count of smiths: summing skills per piece would be the dearest thing here
    let discount = 0.4f64.min(v.professions[SMITH as usize] as f64 * bal::DISCOUNT_PER_SMITH);
    let best = options.iter().copied().take(ceiling).rfind(|&e| {
        EQUIPMENT[e].min_level <= v.level
            // knowing how to forge comes before having what to forge with
            && w.realm_knows_tech(v.realm, EQ_TECH[e] as i32)
            && strength(e) > current
            && EQUIPMENT[e].cost.iter().all(|&(m, n)| v.stock[m] >= n * (1.0 - discount))
    });
    let Some(best) = best else { return now };
    let v = &mut w.villages[village];
    for &(m, n) in EQUIPMENT[best].cost {
        v.stock[m] -= n * (1.0 - discount);
    }
    best as u8 + 1
}
