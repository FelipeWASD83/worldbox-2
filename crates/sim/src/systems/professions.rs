//! Every adult of a village has a profession.
//!
//! The outdoor ones (farmer, woodcutter, miner) fetch their material and deliver more the more skill they
//! have; the ones at home (builder, smith, merchant, scholar) work for the whole village. Hunger goes over
//! everything. The change is little by little: only whoever is in excess moves, and loses two thirds of the
//! skill. A soldier is not a profession, it is the mobilization of whoever has one.

use crate::balance as bal;
use crate::commands::focus;
use crate::creatures::{Creatures, MARK_SOLDIER, PROFESSION_MASK, PROFESSION_SHIFT, state};
use crate::data::*;
use crate::js;
use crate::systems::gathering::what_is_missing;
use crate::world::{Village, World};

pub const NONE: u8 = 0;
pub const FARMER: u8 = 1;
pub const WOODCUTTER: u8 = 2;
pub const MINER: u8 = 3;
pub const BUILDER: u8 = 4;
pub const SMITH: u8 = 5;
pub const MERCHANT: u8 = 6;
pub const SCHOLAR: u8 = 7;
pub const PROFESSIONS: usize = 8;

pub fn set_profession(c: &mut Creatures, i: usize, profession: u8) {
    c.marks[i] = (c.marks[i] & !PROFESSION_MASK) | ((profession & 7) << PROFESSION_SHIFT);
}

pub fn is_outdoor(profession: u8) -> bool {
    (FARMER..=MINER).contains(&profession)
}

/// Is that the material of the profession? It decides the skill bonus at the delivery.
pub fn is_material_of(profession: u8, m: usize) -> bool {
    match profession {
        FARMER => m == material::FOOD,
        WOODCUTTER => m == material::WOOD,
        MINER => m != material::FOOD && m != material::WOOD,
        _ => false,
    }
}

/// What a worker of that profession goes out for now. `None`: nobody works for nothing.
pub fn what_to_fetch(v: &Village, profession: u8) -> Option<usize> {
    let people = v.population.max(1) as f64;
    let cap = v.stock_cap;
    let has = |m: usize| v.stock[m];
    // hunger: everyone goes for food
    if has(material::FOOD) < people * 6.0 + 25.0 {
        return Some(material::FOOD);
    }
    // The outdoor professions go up to about twice the minimum of the village: with only the minimum the
    // woodcutter left the woods at once and never gained skill; up to a full granary he spent his life at
    // work and no children were born in the houses.
    match profession {
        FARMER if has(material::FOOD) < (cap * 0.9).min(people * 24.0 + 120.0) => return Some(material::FOOD),
        WOODCUTTER if has(material::WOOD) < (cap * 0.85).min(people * 12.0 + 80.0) => return Some(material::WOOD),
        MINER if v.level >= 2 => {
            if has(material::STONE) < (cap * 0.8).min(people * 8.0 + 60.0) {
                return Some(material::STONE);
            }
            if has(material::IRON) < (cap * 0.6).min(people * 4.0 + 30.0) {
                return Some(material::IRON);
            }
            if has(material::COAL) < (cap * 0.6).min(people * 3.0 + 20.0) {
                return Some(material::COAL);
            }
            if v.level >= 3 && has(material::GOLD) < v.gold_cap.min(people * 2.0) {
                return Some(material::GOLD);
            }
        }
        NONE..=MINER => {}
        // a home profession only goes out when the village is hungry
        _ => return None,
    }
    what_is_missing(v)
}

/// How many of each profession the village wants, from the adults it has.
pub fn quotas(v: &Village, adults: i32) -> [f64; PROFESSIONS] {
    let mut out = [0.0; PROFESSIONS];
    if adults <= 0 {
        return out;
    }
    let adults = adults as f64;
    let people = v.population.max(1) as f64;
    let mut left = adults;
    let mut reserve = |profession: u8, amount: f64| {
        let n = 0f64.max(left.min(amount.floor()));
        out[profession as usize] = n;
        left -= n;
    };

    if adults >= 5.0 {
        reserve(BUILDER, 1f64.max(adults * bal::BUILDER_SHARE));
    }
    let forges = v.buildings[building::FORGE].min(BD_MAX[building::FORGE]) as f64;
    if forges > 0.0 {
        reserve(SMITH, (forges * bal::SMITHS_PER_FORGE).min(1f64.max(adults * bal::SMITH_SHARE)));
    }
    if v.buildings[building::MARKET] > 0 {
        reserve(MERCHANT, bal::MERCHANTS_MAX.min(1f64.max(adults * bal::MERCHANT_SHARE)));
    }
    let halls = v.buildings[building::LIBRARY] as f64 * bal::SCHOLARS_PER_LIBRARY
        + v.buildings[building::TOWN_HALL] as f64
        + v.buildings[building::TEMPLE] as f64;
    if halls > 0.0 {
        reserve(SCHOLAR, halls.min(1f64.max(adults * bal::SCHOLAR_SHARE)));
    }

    // The outdoor ones by what is missing: each weight has a base and grows with the hole in the granary.
    let lack = |m: usize, want: f64| 0f64.max(1.0 - v.stock[m] / 1f64.max(want));
    let farm =
        1.0 + 3.0 * lack(material::FOOD, people * 12.0 + 60.0) + if v.focus == focus::FOOD { 2.0 } else { 0.0 };
    let mut wood =
        0.7 + 2.0 * lack(material::WOOD, people * 6.0 + 40.0) + if v.focus == focus::WORKS { 1.2 } else { 0.0 };
    let mut mine = 0.0;
    if v.level >= 2 {
        // Iron weighs little: it is nearly always missing, and at full weight half the village went to a mine
        // that found no vein.
        mine = 0.4
            + 1.2 * lack(material::STONE, people * 4.0 + 25.0)
            + 0.4 * lack(material::IRON, people * 3.0 + 20.0)
            + if v.focus == focus::ARMY { 1.2 } else { 0.0 }
            + if v.focus == focus::WORKS { 0.6 } else { 0.0 };
    }
    let sum = farm + wood + mine;
    wood /= sum;
    mine /= sum;
    let woodcutters = js::round(left * wood);
    let miners = js::round(left * mine);
    out[WOODCUTTER as usize] = woodcutters;
    out[MINER as usize] = miners;
    out[FARMER as usize] = 0f64.max(left - woodcutters - miners);
    out
}

/// Counts, decides and moves, in two sweeps of the pool and never one per village.
pub fn run(w: &mut World) {
    let World { creatures: c, villages, rng, .. } = w;
    let mut count = vec![[0i32; PROFESSIONS]; villages.len()];
    let mut adults = vec![0i32; villages.len()];

    // 1. who is an adult, and what they do today
    for i in 0..c.limit() {
        if c.alive[i] == 0 || SP_INTELLIGENT[c.species[i] as usize] == 0 {
            continue;
        }
        let home = usize::try_from(c.village[i]).ok().filter(|v| villages.get(*v).is_some_and(|v| v.active));
        let adult = !((c.age[i] as f64) < c.longevity[i] as f64 * bal::ADULT_FRACTION);
        let Some(home) = home.filter(|_| adult) else {
            set_profession(c, i, NONE);
            continue;
        };
        adults[home] += 1;
        count[home][c.profession(i) as usize] += 1;
        // the barracks train the soldier up to the same ceiling as the veterans
        if c.marks[i] & MARK_SOLDIER != 0 && villages[home].buildings[building::BARRACKS] > 0 {
            c.xp[i] = 25f64.min(c.xp[i] as f64 + bal::BARRACKS_TRAINING) as f32;
        }
    }

    // 2. the quotas of each village
    let wanted: Vec<_> =
        villages.iter().map(|v| if v.active { quotas(v, adults[v.id]) } else { [0.0; PROFESSIONS] }).collect();

    // 3. whoever is in excess (or has none) goes to what is missing the most
    for i in 0..c.limit() {
        if c.alive[i] == 0 || SP_INTELLIGENT[c.species[i] as usize] == 0 || c.village[i] < 0 {
            continue;
        }
        let home = c.village[i] as usize;
        if adults.get(home).is_none_or(|n| *n == 0) || (c.age[i] as f64) < c.longevity[i] as f64 * bal::ADULT_FRACTION
        {
            continue;
        }
        let now = c.profession(i);

        // Slack before taking someone out: the quota swings with the granary, and without it nobody stayed
        // long enough in one profession to learn anything.
        let quota = wanted[home][now as usize];
        if now != NONE && count[home][now as usize] as f64 <= quota + 1f64.max(quota * 0.25) {
            // In the right place, learns by doing. The delivery gives more, but a trip takes hundreds of
            // ticks and alone it never took anyone past apprentice.
            if c.marks[i] & MARK_SOLDIER == 0 {
                let busy = !is_outdoor(now)
                    || c.state[i] == state::WORKING && is_material_of(now, c.load_material[i] as usize);
                if busy {
                    c.skill[i] = 1f64.min(c.skill[i] as f64 + bal::SKILL_PER_PASS) as f32;
                }
            }
            continue;
        }

        let mut best = NONE;
        let mut most = if now == NONE { 0.0 } else { 0.999 };
        for o in 1..PROFESSIONS {
            let lack = wanted[home][o] - count[home][o] as f64;
            if lack > most {
                most = lack;
                best = o as u8;
            }
        }
        if best == NONE {
            continue;
        }
        if now != NONE {
            if !rng.chance(1.0 - c.skill[i] as f64 * bal::PROFESSION_ATTACHMENT) {
                continue;
            }
            count[home][now as usize] -= 1;
            c.skill[i] = (c.skill[i] as f64 * bal::SKILL_KEPT_ON_CHANGE) as f32;
        }
        count[home][best as usize] += 1;
        set_profession(c, i, best);
    }

    // 4. the village knows how many it has of each
    for v in villages.iter_mut().filter(|v| v.active) {
        v.professions = count[v.id];
    }
}

/// Strength of a home profession in each village: the summed skill of whoever holds it.
pub fn strength(w: &World, profession: u8) -> Vec<f64> {
    let mut by_village = vec![0.0; w.villages.len()];
    let c = &w.creatures;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.village[i] < 0 || c.profession(i) != profession {
            continue;
        }
        if let Some(s) = by_village.get_mut(c.village[i] as usize) {
            *s += 0.5 + c.skill[i] as f64 * 0.5;
        }
    }
    by_village
}
