//! Who can have children with whom, and what the child takes from its parents.
//!
//! The species of the child says which people it belongs to; the traits say who it is inside that people.
//! Inheritance is what gives the world continuity: a line of strong people stays strong, and a family of
//! immortals is a problem that drags on for centuries.

use crate::balance as bal;
use crate::creatures::Creatures;
use crate::data::*;
use crate::rng::Rng;

/// The same species always can. Different ones, only two peoples whose hatred is under the limit. Hybrids
/// count too: asking for a registered hybrid of the pair made the first generation a dead end.
pub fn can_cross(a: usize, b: usize) -> bool {
    if a == b {
        return true;
    }
    if SP_CIVILIZED[a] == 0 || SP_CIVILIZED[b] == 0 {
        return false;
    }
    (PEOPLE_HATRED[a * SPECIES_COUNT + b] as f64) < bal::HATRED_TO_CROSS
}

/// Two peoples make a hybrid only in the first generation; after that the child takes one of the sides, or
/// eight generations would make hundreds of peoples nobody can read.
pub fn child_species(rng: &mut Rng, a: usize, b: usize) -> usize {
    if a == b {
        return a;
    }
    let hybrid = HYBRID_OF[a * SPECIES_COUNT + b];
    if hybrid >= 0 {
        return hybrid as usize;
    }
    if rng.chance(0.5) { a } else { b }
}

/// The traits someone is born with. Only for the intelligent: animals carry zero and pay nothing.
/// Without parents (newcomers, founders, the player's hand) there is only the draw.
pub fn child_traits(c: &Creatures, rng: &mut Rng, species: usize, father: Option<usize>, mother: Option<usize>) -> u32 {
    if SP_INTELLIGENT[species] == 0 {
        return 0;
    }
    let mut m = 0;
    if father.is_some() || mother.is_some() {
        let from_father = father.map_or(0, |p| c.traits[p]);
        let from_mother = mother.map_or(0, |p| c.traits[p]);
        for t in 0..TRAIT_COUNT {
            let bit = 1 << t;
            if (from_father | from_mother) & bit == 0 {
                continue;
            }
            // what both have passes much more easily: it is what gives a family its face
            let both = from_father & from_mother & bit != 0;
            let chance = if both { bal::TRAIT_INHERITANCE_BOTH } else { bal::TRAIT_INHERITANCE };
            if !rng.chance(chance) || m & TRAIT_OPPOSITES[t] != 0 {
                continue;
            }
            m |= bit;
        }
    }
    // without mutation the world could only lose traits with time
    if rng.chance(bal::MUTATION_CHANCE) {
        m = with_drawn_trait(rng, m);
    }
    if father.is_none() && mother.is_none() && rng.chance(bal::TRAIT_ON_ARRIVAL) {
        m = with_drawn_trait(rng, m);
    }
    m
}

fn fits(mask: u32, t: usize) -> bool {
    mask & (1 << t) == 0 && mask & TRAIT_OPPOSITES[t] == 0
}

/// Adds a trait drawn by weight, respecting the opposites.
pub fn with_drawn_trait(rng: &mut Rng, mask: u32) -> u32 {
    let mut available = 0.0;
    for t in (0..TRAIT_COUNT).filter(|t| fits(mask, *t)) {
        available += TRAIT_WEIGHT[t] as f64;
    }
    let mut draw = rng.f() * available;
    for t in (0..TRAIT_COUNT).filter(|t| fits(mask, *t)) {
        draw -= TRAIT_WEIGHT[t] as f64;
        if draw <= 0.0 {
            return mask | 1 << t;
        }
    }
    mask
}

/// Life ceiling of that creature with the traits in it. Whoever heals, compares or measures "how much is
/// missing" must come through here.
#[inline]
pub fn max_life(c: &Creatures, i: usize) -> f64 {
    SP_LIFE[c.species[i] as usize] as f64 * factor(c.traits[i], Field::Life)
}

/// How much the traits multiply a field. Nearly always there are none, and it leaves on the first line.
#[inline]
pub fn factor(mask: u32, field: Field) -> f64 {
    let mut f = 1.0;
    let mut m = mask;
    while m != 0 {
        f *= TRAIT_FACTOR[m.trailing_zeros() as usize * FIELDS + field as usize] as f64;
        m &= m - 1;
    }
    f
}
