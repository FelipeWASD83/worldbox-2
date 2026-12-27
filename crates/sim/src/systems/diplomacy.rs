//! Relations between realms: why they fight and when they stop.
//!
//! War needs a motive. Each pair of realms has a list of them, weighed from the state of the world at that
//! moment, and war breaks out when the sum passes `CASUS_BELLI`. Peace is not the mirror of that: the motives
//! that hold a war grow while it lasts, so asking for them to cool made eternal wars. What ends one is
//! weariness. Whoever does not know the other is skipped entirely (see `contact`).

use crate::balance as bal;
use crate::data::*;
use crate::events::Motive;
use crate::world::{Realm, World};
use std::collections::HashMap;

type Pairs = HashMap<(i32, i32), i32>;

pub fn run(w: &mut World) {
    let active: Vec<usize> = w.realms.iter().filter(|r| r.active).map(|r| r.id).collect();
    if active.len() < 2 {
        return;
    }
    for &r in &active {
        // Grudges cool slowly: it takes a generation for a slaughter to become old history.
        w.realms[r].grudges.retain(|_, much| {
            *much -= bal::GRUDGE_FADES;
            *much > 0.0
        });
    }
    spread_among_allies(w, &active);

    let borders = measure_borders(w);
    let neighborhood = measure_neighborhood(w);
    for (k, &a) in active.iter().enumerate() {
        for &b in &active[k + 1..] {
            if !w.realms[a].known.has(b as i32) {
                continue;
            }
            let key = pair(a as i32, b as i32);
            let contact = borders.get(&key).copied().unwrap_or(0);
            // the territories may not touch and the peoples already bother each other
            let neighbors = neighborhood.get(&key).copied().unwrap_or(0);
            let friction = (contact + neighbors * 25) as f64;
            derive_relation(w, a, b, friction);
            decide(w, a, b, friction);
        }
    }
}

/// Allies tell each other what they know: the only knowledge that crosses the map without anyone walking.
fn spread_among_allies(w: &mut World, active: &[usize]) {
    for &r in active {
        for friend in w.realms[r].allies.as_slice().to_vec() {
            if w.active_realm(friend).is_none() {
                continue;
            }
            for known in w.realms[r].known.as_slice().to_vec() {
                if known != friend && !w.realms[friend as usize].known.has(known) {
                    w.introduce(friend, known, -1);
                }
            }
        }
    }
}

fn hatred(a: &Realm, b: &Realm) -> f64 {
    PEOPLE_HATRED[a.species * SPECIES_COUNT + b.species] as f64
}

fn belligerence(r: &Realm) -> f64 {
    SPECIES[r.species].people.as_ref().map_or(0.5, |p| p.belligerence)
}

fn mean_belligerence(a: &Realm, b: &Realm) -> f64 {
    (belligerence(a) + belligerence(b)) / 2.0
}

/// The relation walks on its own between one decision and the next.
fn derive_relation(w: &mut World, a: usize, b: usize, friction: f64) {
    let (ra, rb) = (&w.realms[a], &w.realms[b]);
    let hate = hatred(ra, rb);
    let warlike = mean_belligerence(ra, rb);
    let common_enemies = ra.wars.iter().filter(|k| rb.wars.has(*k)).count();
    let (a, b) = (a as i32, b as i32);
    if friction > 0.0 {
        // A border is dispute, and it is smaller between kin than between strangers. Blind to the people of
        // the neighbor, two sister realms drifted to -100 only for being next to each other.
        let dispute =
            bal::BORDER_FRICTION * 3f64.min(friction / 40.0) * warlike * 2.0 * (0.3 + hate * 1.4);
        w.change_relation(a, b, dispute);
        // and the neighborhood itself: sour between those who hate each other, company between kin
        let company = if hate > 0.0 { -hate * bal::HATRED_ON_RELATION } else { bal::KINSHIP_AT_BORDER };
        w.change_relation(a, b, company);
    } else {
        let approach = bal::NATURAL_APPROACH * (1.0 - warlike) * 0f64.max(1.0 - hate * 1.6);
        w.change_relation(a, b, approach);
    }
    // the enemy of my enemy
    if common_enemies > 0 && !w.at_war(a, b) {
        w.change_relation(a, b, bal::COMMON_ENEMY);
    }
}

fn decide(w: &mut World, a: usize, b: usize, friction: f64) {
    let (ia, ib) = (a as i32, b as i32);
    let relation = w.relation(ia, ib);
    if w.at_war(ia, ib) {
        end_war(w, a, b, friction, relation);
        return;
    }
    // without reach there is no war, however much they hate each other
    if friction > 0.0 && !w.allied(ia, ib) {
        start_war(w, a, b, friction);
        if w.at_war(ia, ib) {
            return;
        }
    }
    if relation > bal::ALLIANCE_ABOVE && !w.allied(ia, ib) {
        if w.rng.chance(0.3) {
            w.sign_alliance(ia, ib);
        }
    } else if relation < bal::ALLIANCE_BREAKS_BELOW && w.allied(ia, ib) {
        w.break_alliance(ia, ib);
    }
}

/// A war ends when it tires, not when the motive goes away. Motives cooling only hurry the peace.
fn end_war(w: &mut World, a: usize, b: usize, friction: f64, relation: f64) {
    let (ia, ib) = (a as i32, b as i32);
    if w.realms[a].population < 6 || w.realms[b].population < 6 {
        w.make_peace(ia, ib);
        return;
    }
    let weariness = 1f64.min(w.situation_time(ia, ib) / bal::WAR_WEARY_TICKS);
    let motives = sum(&motives(w, a, b, friction)).max(sum(&motives(w, b, a, friction)));
    let mut chance = weariness * weariness * bal::WEARY_PEACE_CHANCE;
    if motives < bal::CASUS_BELLI * bal::PEACE_FRACTION {
        chance += 0.25;
    }
    if relation > bal::PEACE_ABOVE {
        chance += 0.15;
    }
    if w.rng.chance(chance) {
        w.make_peace(ia, ib);
    }
}

/// One of the two declares war, if it has enough motive. Two guards besides: the truce, or the same war began
/// again right after the peace; and the open front, or everyone fought every neighbor at once.
fn start_war(w: &mut World, a: usize, b: usize, friction: f64) {
    if w.situation_time(a as i32, b as i32) < bal::TRUCE {
        return;
    }
    let of_a = motives(w, a, b, friction);
    let of_b = motives(w, b, a, friction);
    let (sum_a, sum_b) = (sum(&of_a), sum(&of_b));
    let (attacker, target, list) = if sum_a >= sum_b { (a, b, of_a) } else { (b, a, of_b) };
    let fronts = w.realms[attacker].wars.len() as f64;
    if sum_a.max(sum_b) < bal::CASUS_BELLI * (1.0 + fronts * bal::OPEN_FRONT_WEIGHT) {
        return;
    }
    // the belligerence of a people decides the hurry to act, not whether there is a motive
    let hurry = 0.15 + mean_belligerence(&w.realms[attacker], &w.realms[target]) * 0.55;
    if !w.rng.chance(hurry) {
        return;
    }
    let mut main = (Motive::Undeclared, f64::NEG_INFINITY);
    for m in list {
        if m.1 > main.1 {
            main = m;
        }
    }
    w.declare_war(attacker as i32, target as i32, main.0);
}

fn sum(motives: &[(Motive, f64)]) -> f64 {
    motives.iter().fold(0.0, |s, m| s + m.1)
}

/// Why `from` would attack `against`, and how much each reason weighs today. Every weight comes from something
/// measurable in the world: the motive the chronicle writes is literally the one that weighed the most.
fn motives(w: &World, from: usize, against: usize, friction: f64) -> Vec<(Motive, f64)> {
    let (f, t) = (&w.realms[from], &w.realms[against]);
    let (from, against) = (from as i32, against as i32);
    let mut list = Vec::with_capacity(8);

    if friction > 0.0 {
        list.push((Motive::Border { realm: against }, bal::MOTIVE_BORDER.min(friction * 0.3)));
    }
    let hate = hatred(f, t);
    if hate > 0.05 {
        list.push((Motive::Hatred { species: t.species }, hate * bal::MOTIVE_HATRED));
    }
    let relation = w.relation(from, against);
    if relation < 0.0 {
        list.push((Motive::Enmity { realm: against }, bal::MOTIVE_ENMITY.min(-relation * 0.35)));
    }
    let grudge = w.grudge(from, against);
    if grudge > 4.0 {
        list.push((Motive::Grudge { realm: against }, bal::MOTIVE_GRUDGE.min(grudge * 0.4)));
    }
    // per head: what presses is not a small map, it is more people than ground
    let my_ground = f.territory as f64 / f.population.max(1) as f64;
    let their_ground = t.territory as f64 / t.population.max(1) as f64;
    if their_ground > my_ground * 1.5 && f.population > 10 {
        list.push((Motive::Land { realm: against }, bal::MOTIVE_LAND.min((their_ground / 0.1f64.max(my_ground) - 1.5) * 9.0)));
    }
    let my_food = food_per_head(w, f);
    let their_food = food_per_head(w, t);
    if my_food < 6.0 && their_food > my_food * 2.0 {
        list.push((Motive::Hunger { realm: against }, bal::MOTIVE_HUNGER.min((6.0 - my_food) * 2.6)));
    }
    // a weak neighbor is a motive in itself, for whoever has the stomach
    if t.population > 0 && (t.population as f64) < f.population as f64 * 0.6 {
        list.push((Motive::Weakness { realm: against }, bal::MOTIVE_WEAKNESS * belligerence(f)));
    }
    if let Some(friend) = f.allies.iter().find(|a| t.wars.has(*a)) {
        list.push((Motive::Ally { realm: friend }, bal::MOTIVE_ALLY));
    }
    list
}

fn food_per_head(w: &World, r: &Realm) -> f64 {
    let mut food = 0.0;
    let mut people = 0;
    for v in r.villages.iter().filter_map(|v| w.active_village(*v as i32)) {
        food += v.stock[material::FOOD];
        people += v.population;
    }
    food / people.max(1) as f64
}

/// How many tiles of each pair of realms touch, in one sweep looking right and down.
fn measure_borders(w: &World) -> Pairs {
    let g = &w.grid;
    let mut count = Pairs::new();
    for y in 0..g.height {
        for x in 0..g.width {
            let i = y * g.width + x;
            let owner = g.territory[i];
            if owner < 0 {
                continue;
            }
            if x + 1 < g.width {
                add(&mut count, owner as i32, g.territory[i + 1] as i32);
            }
            if y + 1 < g.height {
                add(&mut count, owner as i32, g.territory[i + g.width] as i32);
            }
        }
    }
    count
}

/// How many pairs of villages of different realms are near enough to dispute land and game.
fn measure_neighborhood(w: &World) -> Pairs {
    let near = bal::FRICTION_DISTANCE * bal::FRICTION_DISTANCE;
    let active: Vec<_> = w.villages.iter().filter(|v| v.active).collect();
    let mut count = Pairs::new();
    for (k, a) in active.iter().enumerate() {
        for b in &active[k + 1..] {
            let (dx, dy) = ((a.x - b.x) as f64, (a.y - b.y) as f64);
            if dx * dx + dy * dy <= near {
                add(&mut count, a.realm, b.realm);
            }
        }
    }
    count
}

fn add(count: &mut Pairs, a: i32, b: i32) {
    if b >= 0 && a != b {
        *count.entry(pair(a, b)).or_insert(0) += 1;
    }
}

fn pair(a: i32, b: i32) -> (i32, i32) {
    (a.min(b), a.max(b))
}
