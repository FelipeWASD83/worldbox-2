//! Migration: brings back species on the brink of the end.
//!
//! A closed ecosystem swings, and at the bottom of each swing someone reaches zero, from where there is no way
//! back. Here the map is a cutout of a larger world: when a species gets too rare a small group arrives.

use crate::balance as bal;
use crate::data::*;
use crate::events::{Event, Origin};
use crate::systems::politics::seat_chiefs;
use crate::world::World;

pub fn run(w: &mut World) {
    if !w.migration || w.creatures.is_full() {
        return;
    }
    for species in WILD_SPECIES {
        if w.stats.by_species[species] as f64 >= bal::SPECIES_FLOOR || !w.rng.chance(bal::MIGRATION_CHANCE) {
            continue;
        }
        let def = &SPECIES[species];
        let Some(place) = draw_place(w, def.biomes) else { continue };
        let (x, y) = w.grid.xy(place);
        let mut arrived = 0;
        for _ in 0..w.rng.int_range(3, 6) {
            let cx = x as f64 + w.rng.range(-2.5, 2.5);
            let cy = y as f64 + w.rng.range(-2.5, 2.5);
            if w.spawn(species, cx, cy, def.longevity[0] * 0.2, Origin::Natural).is_none() {
                break;
            }
            arrived += 1;
        }
        if arrived > 0 {
            w.emit(Event::Migration { species, x, y, count: arrived });
        }
    }
    refound_peoples(w);
}

/// A people wiped off the map may settle again somewhere else: wars tend to end with one winner, and every
/// long game ended with a single people over the whole world.
fn refound_peoples(w: &mut World) {
    for species in FOUNDING_SPECIES {
        if w.stats.by_species[species] > 0 || !w.rng.chance(bal::REFOUNDING_CHANCE) {
            continue;
        }
        let people = SPECIES[species].people.as_ref();
        let preferred = people.map_or(SPECIES[species].biomes, |p| p.prefers_biomes);
        let mut best = None;
        let mut best_score = 0.6;
        for _ in 0..600 {
            let i = w.rng.int(w.grid.total);
            let g = &w.grid;
            if !g.is_land(i) || g.is_mountain(i) || g.territory[i] >= 0 {
                continue;
            }
            let (x, y) = g.xy(i);
            if w.nearest_village(x as f64, y as f64, bal::VILLAGE_DISTANCE, |_| true).is_some() {
                continue;
            }
            let mut score = BIOME_HABITABLE[g.biome[i] as usize] as f64;
            if score <= 0.1 {
                continue;
            }
            if preferred.contains(&(g.biome[i] as usize)) {
                score += 1.2;
            }
            if score > best_score {
                best_score = score;
                best = Some((x, y));
            }
        }
        let Some((x, y)) = best else { continue };
        let village = settle_people(w, species, x, y, false);
        seat_chiefs(w, village);
        let count = w.villages[village].population;
        w.emit(Event::Migration { species, x, y, count });
    }
}

/// Founds a realm with nine people. It is born with what the first realms of the world have: a royal house, a
/// rival one and a clan, or the crown would have no lineage to follow. Returns the village.
///
/// `age_first`: the hand of the player draws the age before the place. It only matters to give the same world
/// for the same seed.
pub(crate) fn settle_people(w: &mut World, species: usize, x: i32, y: i32, age_first: bool) -> usize {
    let def = &SPECIES[species];
    let name = names::realm(&mut w.rng, species);
    let realm = w.create_realm(species, name, def.people.as_ref().map_or(0x999999, |p| p.realm_color));
    let name = names::village(&mut w.rng, species);
    let village = w.create_village(realm as i32, species, x, y, name);
    w.realms[realm].capital = village as i32;
    let royal = w.new_family();
    let rival = w.new_family();
    let clan = w.create_clan(species);
    w.realms[realm].royal_house = royal;
    for k in 0..9 {
        let ages = (def.longevity[0] * 0.16, def.longevity[0] * 0.34);
        let early = age_first.then(|| w.rng.range(ages.0, ages.1));
        let cx = x as f64 + w.rng.range(-2.0, 2.0);
        let cy = y as f64 + w.rng.range(-2.0, 2.0);
        let age = early.unwrap_or_else(|| w.rng.range(ages.0, ages.1));
        let Some(i) = w.spawn(species, cx, cy, age, Origin::Natural) else { break };
        let wealth = if k < 3 { w.rng.range(18.0, 30.0) } else { w.rng.range(2.0, 10.0) };
        let c = &mut w.creatures;
        c.village[i] = village as i16;
        c.realm[i] = realm as i16;
        c.family[i] = if k < 3 { royal } else { rival } as i16;
        c.clan[i] = clan as i16;
        c.wealth[i] = wealth as f32;
        w.villages[village].population += 1;
    }
    village
}

/// Any tile that suits the species. Draws points instead of sweeping the map.
fn draw_place(w: &mut World, biomes: &[usize]) -> Option<usize> {
    if biomes.is_empty() {
        return None;
    }
    let g = &w.grid;
    (0..300)
        .map(|_| w.rng.int(g.total))
        .find(|&i| biomes.contains(&(g.biome[i] as usize)) && g.fire[i] == 0)
}
