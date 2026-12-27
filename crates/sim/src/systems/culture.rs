//! Culture, clan and rebellion: why a people breaks in two.
//!
//! Each person belongs to a clan with values of its own, and the distance between what the clan wants and what
//! the realm does shows up as loyalty. When the average loyalty of a village collapses it secedes: takes the
//! territory it holds, founds a realm of the same people and is born at war with the old one. It is the only
//! way two neighboring realms of the same species come to be, and so the only way to an alliance.

use crate::balance as bal;
use crate::creatures::{MARK_SOLDIER, state};
use crate::data::*;
use crate::events::{Event, Motive};
use crate::js;
use crate::systems::genetics::factor;
use crate::world::{GRUDGE_MAX, World};

pub fn run(w: &mut World) {
    let average = update_loyalty(w);
    for v in 0..w.villages.len() {
        if w.villages[v].active && average[v] < bal::REBEL_BELOW {
            try_rebel(w, v, false);
        }
    }
}

/// What holds for a whole village, computed once.
#[derive(Clone, Copy, Default)]
struct Mood {
    alive: bool,
    of_village: f64,
    ruler_clan: i32,
    king_clan: i32,
    at_war: bool,
}

/// Pulls the loyalty of everyone toward each one's target, in one sweep, and returns the average of each
/// village. The way to the target is slow on purpose: a rebellion has to come from a bad period and not from a
/// bad moment.
fn update_loyalty(w: &mut World) -> Vec<f64> {
    let mut moods = vec![Mood { ruler_clan: -1, king_clan: -1, ..Mood::default() }; w.villages.len()];
    for v in w.villages.iter().filter(|v| v.active) {
        let Some(r) = w.active_realm(v.realm) else { continue };
        let food_each = v.stock[material::FOOD] / v.population.max(1) as f64;
        let m = &mut moods[v.id];
        m.alive = true;
        m.of_village = (v.morale - 50.0) * 0.25
            + bal::LOYALTY_PLENTY.min(food_each * 1.2)
            + (v.level - 1) as f64 * 3.0;
        if w.same_person(v.ruler, v.ruler_gen) {
            m.ruler_clan = w.creatures.clan[v.ruler as usize] as i32;
        }
        if w.same_person(r.king, r.king_gen) {
            m.king_clan = w.creatures.clan[r.king as usize] as i32;
        }
        m.at_war = !r.wars.is_empty();
    }

    let mut sum = vec![0.0; moods.len()];
    let mut people = vec![0; moods.len()];
    let World { creatures: c, clans, .. } = w;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.village[i] < 0 {
            continue;
        }
        let id = c.village[i] as usize;
        let Some(m) = moods.get(id).filter(|m| m.alive) else { continue };
        if SP_CIVILIZED[c.species[i] as usize] == 0 {
            continue;
        }
        let mut target = bal::LOYALTY_BASE + m.of_village;
        if let Some(clan) = usize::try_from(c.clan[i]).ok().and_then(|k| clans.get(k)) {
            // whoever accepts hierarchy is loyal for less
            target += (clan.submission - 0.5) * bal::LOYALTY_SUBMISSION;
            // Being ruled by people of another clan is the engine of the rebellion.
            if m.ruler_clan >= 0 && m.ruler_clan != clan.id as i32 {
                target -= clan.closedness * bal::LOYALTY_FOREIGN_GOVERNOR;
            }
            if m.king_clan >= 0 && m.king_clan != clan.id as i32 {
                target -= clan.closedness * bal::LOYALTY_FOREIGN_KING;
            }
            if m.at_war {
                target += (clan.martial - 0.5) * bal::LOYALTY_WAR;
            }
        }
        if c.hunger[i] > 60.0 {
            target -= (c.hunger[i] as f64 - 60.0) * bal::LOYALTY_HUNGER;
        }
        // the temper comes last and multiplies the rest
        target *= factor(c.traits[i], Field::Loyalty);
        let target = target.clamp(0.0, 100.0);

        let now = c.loyalty[i] as f64;
        c.loyalty[i] = (now + (target - now) * bal::LOYALTY_TIDE) as f32;
        sum[id] += c.loyalty[i] as f64;
        people[id] += 1;
    }
    // an empty village does not rebel
    sum.iter().zip(&people).map(|(s, n)| if *n == 0 { 100.0 } else { s / *n as f64 }).collect()
}

/// The village secedes, taking the ground and the equally unhappy neighbors. Not the capital (that would be a
/// coup) nor the only village. Age and size only hold for a spontaneous revolt, not for the hand of the player.
pub fn try_rebel(w: &mut World, village: usize, forced: bool) -> bool {
    let v = &w.villages[village];
    let Some(old) = w.active_realm(v.realm) else { return false };
    if old.villages.len() < 2 || old.capital == village as i32 {
        return false;
    }
    if !forced {
        if ((w.tick - v.founded_at) as f64) < bal::REBEL_MIN_AGE || (v.population as f64) < bal::REBEL_POPULATION {
            return false;
        }
    } else if v.population < 2 {
        return false;
    }

    // Unhappy neighbors come along: the rebellion of one village is a revolt, of a province a civil war.
    let mut together = vec![village];
    for &id in &old.villages {
        let Some(other) = w.active_village(id as i32) else { continue };
        if id == village
            || id as i32 == old.capital
            || js::hypot((other.x - v.x) as f64, (other.y - v.y) as f64) > bal::REBELLION_RANGE
            || average_loyalty(w, id) >= bal::JOIN_REBELLION_BELOW
        {
            continue;
        }
        together.push(id);
    }
    // it cannot take everything, or it would only be a change of flag
    together.truncate(old.villages.len() - 1);

    let old = old.id;
    let species = v.species;
    let color = dissident_color(w.realms[old].color);
    let name = names::realm(&mut w.rng, species);
    let new = w.create_realm(species, name, color);

    // the leader is the richest of the richest clan of the village, and their family becomes the royal house
    if let Some(leader) = leader_of_the_revolt(w, village) {
        if w.creatures.family[leader] < 0 {
            w.creatures.family[leader] = w.new_family() as i16;
        }
        let r = &mut w.realms[new];
        r.royal_house = w.creatures.family[leader] as i32;
        r.king = leader as i32;
        r.king_gen = w.creatures.generation[leader];
    }

    for &id in &together {
        w.realms[old].villages.retain(|v| *v != id);
        let r = &mut w.realms[new];
        r.villages.push(id);
        if r.capital < 0 {
            r.capital = id as i32;
        }
        let v = &mut w.villages[id];
        v.realm = new as i32;
        v.morale = 100f64.min(v.morale + 15.0);
    }
    let r = &mut w.realms[old];
    if !r.villages.iter().any(|v| *v as i32 == r.capital) {
        r.capital = r.villages.first().map_or(-1, |v| *v as i32);
    }

    change_flag(w, &together, new, 80.0);

    // It is born knowing everything the old realm knew: they are the same people.
    for known in w.realms[old].known.as_slice().to_vec() {
        w.introduce(new as i32, known, -1);
    }
    w.introduce(new as i32, old as i32, -1);
    w.realms[new].treasury = w.realms[old].treasury * 0.3;
    w.realms[old].treasury *= 0.7;
    for t in w.realms[old].techs.as_slice().to_vec() {
        w.realms[new].techs.add(t);
    }
    w.realms[new].era = w.realms[old].era;
    w.realms[new].knowledge = w.realms[old].knowledge * 0.3;
    w.realms[old].knowledge *= 0.7;

    // and it is born at war, with the bill open on both sides
    w.add_grudge(old as i32, new as i32, GRUDGE_MAX * 0.6);
    w.add_grudge(new as i32, old as i32, GRUDGE_MAX * 0.4);
    w.declare_war(new as i32, old as i32, Motive::Rebellion { village: village as i32 });
    w.emit(Event::Rebellion { new, old, village, villages: together.len() as i32 });
    true
}

/// The ground and the people of these villages pass to another realm. The lists of the realms are up to whoever
/// calls.
pub fn change_flag(w: &mut World, villages: &[usize], realm: usize, loyalty: f32) {
    // The whole map: territory in free form does not fit in a square nor is always contiguous.
    let mut leaves = vec![false; w.villages.len()];
    for &id in villages {
        leaves[id] = true;
    }
    let leaves = |v: i16| v >= 0 && leaves.get(v as usize) == Some(&true);
    for i in 0..w.grid.total {
        if leaves(w.grid.village[i]) {
            w.grid.territory[i] = realm as i16;
            w.grid.mark_dirty_at(i);
        }
    }
    let c = &mut w.creatures;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || !leaves(c.village[i]) {
            continue;
        }
        c.realm[i] = realm as i16;
        c.loyalty[i] = loyalty;
        c.news[i] = -1; // it was for a king who is no longer theirs
        c.marks[i] &= !MARK_SOLDIER;
        if matches!(c.state[i], state::WORKING | state::ATTACKING) {
            c.state[i] = state::WANDERING;
            c.target[i] = -1;
        }
    }
}

/// Average loyalty of the residents of a village.
pub fn average_loyalty(w: &World, village: usize) -> f64 {
    let c = &w.creatures;
    let mut sum = 0.0;
    let mut people = 0;
    for i in 0..c.limit() {
        if c.alive[i] != 0 && c.village[i] as i32 == village as i32 && SP_CIVILIZED[c.species[i] as usize] != 0 {
            sum += c.loyalty[i] as f64;
            people += 1;
        }
    }
    if people == 0 { 100.0 } else { sum / people as f64 }
}

fn leader_of_the_revolt(w: &World, village: usize) -> Option<usize> {
    let c = &w.creatures;
    let lives_here = |i: usize| c.alive[i] != 0 && c.village[i] as i32 == village as i32;
    let mut fortunes: Vec<(i16, f64)> = Vec::new();
    for i in (0..c.limit()).filter(|i| lives_here(*i) && c.clan[*i] >= 0) {
        match fortunes.iter_mut().find(|f| f.0 == c.clan[i]) {
            Some(f) => f.1 += c.wealth[i] as f64,
            None => fortunes.push((c.clan[i], c.wealth[i] as f64)),
        }
    }
    let mut clan = -1;
    let mut most = -1.0;
    for (id, sum) in fortunes {
        if sum > most {
            most = sum;
            clan = id;
        }
    }
    let mut leader = None;
    let mut most = -1.0;
    for i in (0..c.limit()).filter(|i| lives_here(*i) && (clan < 0 || c.clan[*i] == clan)) {
        if c.wealth[i] as f64 > most {
            most = c.wealth[i] as f64;
            leader = Some(i);
        }
    }
    leader
}

/// The color of the rebel realm: that of the old one, turned. Two kindred stains fighting tell the story of a
/// civil war; a purple stain out of nowhere tells nothing.
fn dissident_color(color: u32) -> u32 {
    let mix = |shift: u32, target: f64| js::round(((color >> shift) & 255) as f64 * 0.55 + target * 0.45) as u32;
    mix(16, 220.0) << 16 | mix(8, 200.0) << 8 | mix(0, 90.0)
}
