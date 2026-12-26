//! Who rules, how they got there and what is lost when they die.
//!
//! Two rules of succession, different on purpose. The ruler of a village is its richest resident: local power
//! is money, disputed all the time. The crown stays in the family while anyone of it lives, even poor; only
//! when the royal house dies out does it go to the richest family of the realm, and that shakes the loyalty.

use crate::balance as bal;
use crate::data::*;
use crate::events::Event;
use crate::world::World;

pub fn run(w: &mut World) {
    // The crown before the rulers: a new king takes a slice of the treasury and is often the richest of his
    // village. The other way around that money only counted on the next pass.
    for r in 0..w.realms.len() {
        if w.realms[r].active {
            mind_the_crown(w, r);
        }
    }
    for v in 0..w.villages.len() {
        if w.villages[v].active {
            choose_ruler(w, v);
            collect_tax(w, v);
        }
    }
}

/// Gives a chief to a village and to its realm now. Whoever founds a village or a realm outside the
/// generation calls this next, or it stays up to a whole interval with nobody in charge.
pub fn seat_chiefs(w: &mut World, village: usize) {
    if !w.villages[village].active {
        return;
    }
    let realm = w.villages[village].realm;
    if w.active_realm(realm).is_some() {
        mind_the_crown(w, realm as usize);
    }
    choose_ruler(w, village);
}

fn choose_ruler(w: &mut World, village: usize) {
    let v = &w.villages[village];
    let c = &w.creatures;
    // `same_person` and not only alive: the slot of the dead is reused, and the office passed on its own to
    // the baby born in the place of the deceased
    let valid = w.same_person(v.ruler, v.ruler_gen) && c.village[v.ruler as usize] as i32 == village as i32;
    let before = if valid { v.ruler } else { -1 };
    let mut best = before;
    // the occupant has an advantage, or the office would swing between two neighbors with like pockets
    let mut most = if best >= 0 { c.wealth[best as usize] as f64 * (1.0 + bal::OFFICE_BONUS) } else { -1.0 };
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.village[i] as i32 != village as i32 || SP_CIVILIZED[c.species[i] as usize] == 0 {
            continue;
        }
        if c.wealth[i] as f64 > most {
            most = c.wealth[i] as f64;
            best = i as i32;
        }
    }
    let generation = if best >= 0 { c.generation[best as usize] } else { 0 };
    let v = &mut w.villages[village];
    v.ruler = before;
    if best != before && best >= 0 {
        v.ruler = best;
        v.ruler_gen = generation;
        w.emit(Event::NewRuler { village, who: best, before });
    }
}

/// The ruler collects from the residents; part stays with them, part goes up to the king.
fn collect_tax(w: &mut World, village: usize) {
    let World { creatures: c, villages, realms, clans, .. } = w;
    let v = &villages[village];
    let rate = v.tax;
    if rate <= 0.0 {
        return;
    }
    let mut collected = 0.0;
    for i in 0..c.limit() {
        if c.alive[i] == 0
            || c.village[i] as i32 != village as i32
            || SP_CIVILIZED[c.species[i] as usize] == 0
            || i as i32 == v.ruler
        {
            continue;
        }
        let share = c.wealth[i] as f64 * rate;
        if share <= 0.01 {
            continue;
        }
        c.wealth[i] = (c.wealth[i] as f64 - share) as f32;
        collected += share;

        // how much paying bothers depends on who pays: a greedy and proud clan feels every coin
        let clan = usize::try_from(c.clan[i]).ok().and_then(|k| clans.get(k));
        let raw = clan.map_or(1.0, |k| 0.6 + k.greed * 0.8 + (1.0 - k.submission) * 0.6);
        let touchy = 1.0 + (raw - 1.0) * bal::CLAN_WEIGHT_ON_TAX;
        c.loyalty[i] = 0f64.max(c.loyalty[i] as f64 - rate * bal::TAX_DISGUST * touchy) as f32;
    }
    if collected <= 0.0 {
        return;
    }
    let cut = collected * bal::GOVERNOR_SHARE;
    if let Ok(r) = usize::try_from(v.ruler) {
        c.wealth[r] = (c.wealth[r] as f64 + cut) as f32;
    }
    if let Some(r) = usize::try_from(v.realm).ok().and_then(|r| realms.get_mut(r)).filter(|r| r.active) {
        r.treasury += collected - cut;
    }
}

/// Is the king alive? If not, hands the crown to whom it belongs: the royal family first, and only then the
/// richest family of the realm.
fn mind_the_crown(w: &mut World, realm: usize) {
    let r = &w.realms[realm];
    let of_realm = |v: i16| v as i32 == realm as i32;
    if w.same_person(r.king, r.king_gen) && of_realm(w.creatures.realm[r.king as usize]) {
        return;
    }
    let before = r.king;
    let house = r.royal_house;
    w.realms[realm].king = -1;
    let c = &w.creatures;
    let mut heir = None;

    // 1. the eldest of the royal family
    if house >= 0 {
        let mut eldest = -1.0;
        for i in 0..c.limit() {
            if c.alive[i] != 0 && of_realm(c.realm[i]) && c.family[i] as i32 == house && c.age[i] as f64 > eldest {
                eldest = c.age[i] as f64;
                heir = Some(i);
            }
        }
    }

    // 2. the royal house is over
    if heir.is_none() {
        let mut fortunes: Vec<(i16, f64)> = Vec::new();
        let mut slot = std::collections::HashMap::new();
        let mut richest = None;
        let mut most = -1.0;
        for i in 0..c.limit() {
            if c.alive[i] == 0 || !of_realm(c.realm[i]) || SP_CIVILIZED[c.species[i] as usize] == 0 {
                continue;
            }
            let wealth = c.wealth[i] as f64;
            if wealth > most {
                most = wealth;
                richest = Some(i);
            }
            if c.family[i] >= 0 {
                let k = *slot.entry(c.family[i]).or_insert(fortunes.len());
                if k == fortunes.len() {
                    fortunes.push((c.family[i], 0.0));
                }
                fortunes[k].1 += wealth;
            }
        }
        let mut new_house = -1;
        let mut greatest = -1.0;
        for &(family, sum) in &fortunes {
            if sum > greatest {
                greatest = sum;
                new_house = family;
            }
        }
        if new_house >= 0 {
            // the richest of that family takes over, and it becomes the royal house
            let mut most = -1.0;
            for i in 0..c.limit() {
                if c.alive[i] != 0
                    && of_realm(c.realm[i])
                    && c.family[i] == new_house
                    && c.wealth[i] as f64 > most
                {
                    most = c.wealth[i] as f64;
                    heir = Some(i);
                }
            }
            if heir.is_some() {
                w.realms[realm].royal_house = new_house as i32;
                // the cost of a succession that leaves the lineage, and the start of the way to rebellion
                let c = &mut w.creatures;
                for i in 0..c.limit() {
                    if c.alive[i] != 0 && of_realm(c.realm[i]) {
                        c.loyalty[i] = 0f64.max(c.loyalty[i] as f64 - bal::DYNASTY_SHOCK) as f32;
                    }
                }
            }
        } else if let Some(i) = richest {
            // nobody has a family: the richest founds one
            heir = Some(i);
            let family = w.new_family();
            w.realms[realm].royal_house = family;
            w.creatures.family[i] = family as i16;
        }
    }

    let Some(heir) = heir else { return };
    let r = &mut w.realms[realm];
    let c = &mut w.creatures;
    r.king = heir as i32;
    r.king_gen = c.generation[heir];
    c.wealth[heir] = (c.wealth[heir] as f64 + r.treasury * bal::INHERITANCE) as f32;
    r.treasury *= 1.0 - bal::INHERITANCE;
    let house = r.royal_house;
    w.emit(Event::Crowned { realm, who: heir as i32, house, before });
}
