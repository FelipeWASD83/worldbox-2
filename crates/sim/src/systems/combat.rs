//! Blows between creatures already next to their target. Deciding to fight is up to the AI.

use crate::balance as bal;
use crate::creatures::{MARK_SOLDIER, state};
use crate::data::*;
use crate::events::Cause;
use crate::systems::genetics::factor;
use crate::world::World;

pub fn run(w: &mut World) {
    for i in 0..w.creatures.limit() {
        let c = &w.creatures;
        if c.alive[i] == 0 || !matches!(c.state[i], state::ATTACKING | state::HUNTING) || c.strike_wait[i] > 0.0 {
            continue;
        }
        if c.target[i] < 0 || c.alive[c.target[i] as usize] == 0 {
            continue;
        }
        let target = c.target[i] as usize;

        // a long weapon reaches farther; the bow shoots from seven tiles
        let weapon = c.weapon[i] as usize;
        let reach =
            if weapon != 0 { bal::STRIKE_REACH.max(EQ_REACH[weapon - 1] as f64) } else { bal::STRIKE_REACH };
        let dx = c.x[target] as f64 - c.x[i] as f64;
        let dy = c.y[target] as f64 - c.y[i] as f64;
        if dx * dx + dy * dy > reach * reach {
            continue;
        }

        let species = c.species[i] as usize;
        let mut damage = SP_DAMAGE[species] as f64 * SP_MARTIAL[species] as f64 * factor(c.traits[i], Field::Damage);
        if weapon != 0 {
            damage += EQ_DAMAGE[weapon - 1] as f64;
        }
        // each fight leaves the creature a bit better, up to +50%
        damage *= 1.0 + (c.xp[i] as f64 * 0.02).min(0.5);
        if c.marks[i] & MARK_SOLDIER != 0
            && w.active_village(c.village[i] as i32).is_some_and(|v| v.buildings[building::BARRACKS] > 0)
        {
            damage *= bal::BARRACKS_DAMAGE;
        }
        if c.realm[i] >= 0 && c.realm[target] >= 0 && w.at_war(c.realm[i] as i32, c.realm[target] as i32) {
            damage *= bal::WAR_BONUS;
        }

        // shield and armor take from the blow, but never all of it
        let mut defense = 0.0;
        for piece in [c.shield[target], c.armor[target]] {
            if piece != 0 {
                defense += EQ_DEFENSE[piece as usize - 1] as f64;
            }
        }
        let suffered = (damage * 0.15).max(damage - defense);

        let c = &mut w.creatures;
        c.life[target] = (c.life[target] as f64 - suffered) as f32;
        c.strike_wait[i] = bal::STRIKE_WAIT as f32;
        c.xp[i] += 1.0;

        // whoever takes the blow strikes back or flees
        let theirs = c.species[target] as usize;
        if c.target[target] < 0 {
            let eats = SP_HUNTS[theirs * SPECIES_COUNT + species] == 1;
            c.target[target] = i as i32;
            c.state[target] = if eats || SP_DAMAGE[theirs] as f64 > SP_DAMAGE[species] as f64 * 0.6 {
                state::ATTACKING
            } else {
                state::FLEEING
            };
        }

        if c.life[target] <= 0.0 {
            let ate = SP_HUNTS[species * SPECIES_COUNT + theirs] == 1;
            if ate {
                c.hunger[i] = 0f64.max(c.hunger[i] as f64 - bal::MEAT_SATES) as f32;
                // a village hunter takes part home, unless the load is of something else
                if c.village[i] >= 0 && (c.load[i] == 0.0 || c.load_material[i] as usize == material::FOOD) {
                    c.load_material[i] = material::FOOD as u8;
                    c.load[i] = (c.load[i] as f64 + bal::WORK_LOAD * 0.6) as f32;
                }
            }
            w.kill(target, if ate { Cause::Preyed } else { Cause::Combat }, Some(i));
            w.creatures.target[i] = -1;
            w.creatures.state[i] = state::WANDERING;
        }
    }
}
