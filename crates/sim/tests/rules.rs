//! Tests of the rules that came with 3.2: the end of the needless famine, sieges that take villages, trade that
//! happens, and the old defects that were kept until then.

mod common;

use common::*;
use sim::creatures::{MARK_SOLDIER, state};
use sim::data::*;
use sim::events::Origin;
use sim::generation::Options;
use sim::grid::{MOUNTAIN_LEVEL, SEA_LEVEL};
use sim::systems::{boats, civilization, movement};
use sim::world::{Boat, Course};
use sim::{Cause, Event, EventKind, Motive, World, powers, save};

/// People used to die by the hundred with food at home: stuck on the way, or all of them after the same beast.
#[test]
fn few_starve_with_food_at_home() {
    let mut w = world("medio", "chk-fome", 4);
    let (mut starved, mut old) = (0, 0);
    for _ in 0..15000 {
        w.advance();
        for e in std::mem::take(&mut w.events) {
            let Event::Died { id, species, cause, .. } = e else { continue };
            if SP_CIVILIZED[species] == 0 {
                continue;
            }
            let home = w.active_village(w.creatures.village[id] as i32);
            starved += (cause == Cause::Hunger && home.is_some_and(|v| v.stock[material::FOOD] > 3.0)) as i32;
            old += (cause == Cause::OldAge) as i32;
        }
    }
    w.recompute_stats();
    let people: i32 = (0..SPECIES_COUNT).filter(|s| SP_CIVILIZED[*s] == 1).map(|s| w.stats.by_species[s]).sum();
    assert!(people > 200, "{people} people");
    assert!(starved < 40 && starved < old, "{starved} starved with food at home, {old} died of old age");
}

/// Two villages of realms at war, with nobody in the second but the ones given.
fn at_war(w: &mut World) -> (i32, usize) {
    let a = active(w).next().unwrap().realm;
    let target = active(w).find(|v| v.realm != a).expect("another realm").id;
    let b = w.villages[target].realm;
    w.introduce(a, b, -1);
    w.declare_war(a, b, Motive::Border { realm: b });
    assert!(w.at_war(a, b));
    (a, target)
}

fn soldiers(w: &mut World, realm: i32, village: usize, how_many: usize) {
    let (x, y) = (w.villages[village].x as f64 + 0.5, w.villages[village].y as f64 + 0.5);
    let species = w.realms[realm as usize].species;
    for _ in 0..how_many {
        let i = w.spawn(species, x, y, 800.0, Origin::Natural).unwrap();
        w.creatures.realm[i] = realm as i16;
        w.creatures.marks[i] |= MARK_SOLDIER;
    }
}

#[test]
fn siege_takes_the_village_with_its_people() {
    let mut w = world("medio", "chk-cerco", 4);
    run(&mut w, 1500);
    let (a, target) = at_war(&mut w);
    let loser = w.villages[target].realm;
    let people = w.villages[target].population;
    assert!(people > 0);
    let land = tiles(&w.grid, |i| w.grid.village[i] as usize == target);

    // too few do not take it
    soldiers(&mut w, a, target, 1);
    (0..100).for_each(|_| civilization::siege(&mut w));
    assert_eq!(w.villages[target].realm, loser);

    soldiers(&mut w, a, target, 30);
    (0..100).for_each(|_| civilization::siege(&mut w));
    assert_eq!(w.villages[target].realm, a, "the village changed flag");
    assert_eq!(w.villages[target].population, people, "and nobody vanished");
    assert!(w.realms[a as usize].villages.contains(&target) && !w.realms[loser as usize].villages.contains(&target));
    assert_eq!(w.count_of(EventKind::VillageConquered), 1);
    let c = &w.creatures;
    let of_there = |i: &usize| c.is_alive(*i) && c.village[*i] as usize == target;
    assert!((0..c.limit()).filter(of_there).all(|i| c.realm[i] as i32 == a));
    assert_eq!(tiles(&w.grid, |i| w.grid.village[i] as usize == target && w.grid.territory[i] as i32 == a), land);
    assert!(w.realms[loser as usize].villages.len() > 0 || !w.realms[loser as usize].active, "no realm without land");
    run(&mut w, 500);
    reload(&w);
}

#[test]
fn markets_trade() {
    let mut w = world("medio", "chk-comercio", 4);
    run(&mut w, 20000);
    assert!(w.realms.iter().any(|r| r.active && r.techs.has(tech::COINAGE as i32)));
    assert!(!buildings(&w.grid, building::MARKET).is_empty());
    assert!(w.count_of(EventKind::Trade) > 0);
}

#[test]
fn mountains_slow_whoever_climbs() {
    let mut walked = [0.0, 0.0];
    for (k, height) in [SEA_LEVEL + 20, MOUNTAIN_LEVEL + 5].into_iter().enumerate() {
        let mut w = World::new(sim::MAP_SIZES[0], "chk-subida");
        w.grid.alt.fill(height);
        w.grid.biome.fill(biome::PLAINS as u8);
        let i = w.spawn(species::DEER, 50.5, 50.5, 0.0, Origin::Natural).unwrap();
        (w.creatures.dest_x[i], w.creatures.dest_y[i]) = (90, 50);
        w.creatures.state[i] = state::SEEKING_FOOD;
        (0..100).for_each(|_| movement::run(&mut w));
        walked[k] = w.creatures.x[i] as f64 - 50.5;
    }
    assert!(walked[1] > 1.0 && walked[1] < walked[0] * 0.75, "{walked:?}");
}

#[test]
fn raised_mountain_has_no_hole() {
    let mut w = world("pequeno", "chk-montanha", 0);
    let (x, y) = (w.grid.width as i32 / 2, w.grid.height as i32 / 2);
    let power = powers::POWERS.iter().position(|p| p.id == "montanha").unwrap();
    (0..4).for_each(|_| powers::use_power(&mut w, power, x as f64, y as f64, 6.0, 0));
    for dy in -3..=3 {
        for dx in -3..=3 {
            let i = w.grid.idx(x + dx, y + dy);
            assert!(w.grid.is_mountain(i) && !w.grid.is_water(i), "{dx},{dy}: {}", w.grid.alt[i]);
        }
    }
}

/// The people aboard come home when there is nowhere to land.
#[test]
fn settlers_without_a_landing_go_home() {
    let op = Options { islands: 0.85, land: 0.32, ..Options::default() };
    let mut w = with("medio", "chk-mar", op);
    teach_everything(&mut w);
    let mut port = None;
    for _ in 0..60 {
        run(&mut w, 500);
        port = w.boats.iter().find(|b| w.active_village(b.village as i32).is_some()).copied();
        if port.is_some() {
            break;
        }
    }
    let home = port.expect("a boat in the world");
    // in the middle of the widest water, far from any shore
    let g = &w.grid;
    let open = |x: i32, y: i32| (-6..=6).all(|dy| (-6..=6).all(|dx| g.inside(x + dx, y + dy) && g.is_water(g.idx(x + dx, y + dy))));
    let (x, y) = (0..g.total).map(|i| g.xy(i)).find(|(x, y)| open(*x, *y)).expect("open sea");
    let before = w.villages[home.village].population;
    let ship = Boat { kind: 1, x: x as f64 + 0.5, y: y as f64 + 0.5, dest_x: -1.0, crew: 5, course: Course::Colonizing, wait: 0.0, ..home };
    w.boats = vec![ship];
    w.tick = 1; // the shipyard stays closed
    boats::run(&mut w);
    assert_eq!((w.boats[0].crew, w.boats[0].course), (5, Course::Returning));
    w.boats[0].dest_x = -1.0; // as if it had arrived
    boats::run(&mut w);
    boats::run(&mut w);
    w.boats[0].wait = 0.0;
    boats::run(&mut w);
    // a rich village may send the ship out again at once, with others aboard
    assert_eq!(w.villages[home.village].population + w.boats[0].crew, before + 5);
}

/// The population of the village stays the number of its people, ships or no ships.
#[test]
fn boarding_counts_each_person_once() {
    let op = Options { islands: 0.85, land: 0.32, ..Options::default() };
    let mut w = with("medio", "chk-mar", op);
    teach_everything(&mut w);
    let mut sailed = 0;
    for _ in 0..30000 {
        w.advance();
        for e in std::mem::take(&mut w.events) {
            if let Event::BoatSailed { village, .. } = e {
                sailed += 1;
                let c = &w.creatures;
                let real = (0..c.limit()).filter(|i| c.is_alive(*i) && c.village[*i] as usize == village).count();
                assert_eq!(w.villages[village].population as usize, real);
            }
        }
        if sailed >= 3 {
            return;
        }
    }
    assert!(sailed > 0, "no ship left");
}

#[test]
fn save_keeps_the_family_counter() {
    let mut w = world("pequeno", "chk-familia", 3);
    run(&mut w, 1000);
    w.next_family += 7;
    assert_eq!(reload(&w).next_family, w.next_family);
    // a file from before the counter goes on from the highest in use
    let mut file: serde_json::Value = serde_json::from_str(&save::pack(&w)).unwrap();
    file.as_object_mut().unwrap().remove("proximaFamilia").unwrap();
    let old = save::unpack(&file.to_string()).unwrap();
    let highest = *old.creatures.family.iter().max().unwrap() as i32;
    assert_eq!(old.next_family, highest + 1);
}

/// A save written with the species in another order gives the same peoples back.
#[test]
fn save_translates_the_species_of_everyone() {
    let mut w = world("pequeno", "chk-ordem", 4);
    run(&mut w, 300);
    let mut file: serde_json::Value = serde_json::from_str(&save::pack(&w)).unwrap();
    let list = file["registros"]["especies"].as_array_mut().unwrap();
    list.swap(species::HUMAN, species::ORC);
    let other = save::unpack(&file.to_string()).unwrap();
    let swapped = |s: usize| match s {
        species::HUMAN => species::ORC,
        species::ORC => species::HUMAN,
        s => s,
    };
    assert!(w.villages.iter().zip(&other.villages).all(|(a, b)| swapped(a.species) == b.species));
    assert!(w.realms.iter().zip(&other.realms).all(|(a, b)| swapped(a.species) == b.species));
    assert!(w.clans.iter().zip(&other.clans).all(|(a, b)| swapped(a.species) == b.species));
}

/// The table the game reads by the million is the same as the list each species declares.
#[test]
fn who_hunts_whom_is_said_once() {
    for (a, s) in SPECIES.iter().enumerate() {
        for b in 0..SPECIES_COUNT {
            let at = a * SPECIES_COUNT + b;
            assert_eq!(SP_HUNTS[at] == 1, s.prey.contains(&b), "{} hunts {}", s.id, SPECIES[b].id);
            assert_eq!(SP_FEARS[at] == 1, s.fears.contains(&b), "{} fears {}", s.id, SPECIES[b].id);
        }
    }
}
