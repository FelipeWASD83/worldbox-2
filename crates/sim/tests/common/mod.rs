//! What the test files share.
#![allow(dead_code)]

use sim::data::{building, finish_material};
use sim::generation::{Options, new_world, size_by_id};
use sim::world::Village;
use sim::{Grid, World, save};

/// A world after generation, with this many realms.
pub fn world(size: &str, seed: &str, civilizations: usize) -> World {
    with(size, seed, Options { civilizations, ..Options::default() })
}

pub fn with(size: &str, seed: &str, options: Options) -> World {
    new_world(size_by_id(size), seed, &options)
}

pub use sim::parity::teach_everything;

/// Medium world, four realms that know everything.
pub fn civilized(seed: &str) -> World {
    let mut w = world("medio", seed, 4);
    teach_everything(&mut w);
    w
}

pub fn run(w: &mut World, ticks: usize) {
    for _ in 0..ticks {
        w.advance();
        w.events.clear();
    }
}

pub fn reload(w: &World) -> World {
    save::unpack(&save::pack(w)).expect("the save opens")
}

/// Tiles where the test holds.
pub fn tiles(g: &Grid, test: impl Fn(usize) -> bool) -> usize {
    (0..g.total).filter(|i| test(*i)).count()
}

/// Anchors of one kind of building.
pub fn buildings(g: &Grid, kind: usize) -> Vec<usize> {
    (0..g.total).filter(|i| g.building[*i] as usize == kind + 1).collect()
}

pub fn active(w: &World) -> impl Iterator<Item = &Village> {
    w.villages.iter().filter(|v| v.active)
}

pub fn first_active(w: &World) -> usize {
    active(w).next().expect("an active village").id
}

/// The realm that owns the building on this tile.
pub fn realm_of_tile(w: &World, i: usize) -> Option<usize> {
    let v = w.active_village(w.grid.village[i] as i32)?;
    w.active_realm(v.realm).map(|r| r.id)
}

pub fn material_at(w: &World, i: usize) -> usize {
    finish_material(w.grid.finish[i])
}

/// A village that could leave its realm: not the capital, with people and land.
pub fn could_rebel(w: &World, land: i32) -> Option<usize> {
    active(w)
        .find(|v| {
            v.population >= 2
                && v.territory > land
                && w.active_realm(v.realm).is_some_and(|r| r.villages.len() > 1 && r.capital != v.id as i32)
        })
        .map(|v| v.id)
}

/// Puts a building on the map as if the village had raised it, and counts the village again.
pub fn plant(w: &mut World, village: usize, kind: usize) {
    assert_ne!(kind, building::RUIN);
    let (vx, vy) = (w.villages[village].x, w.villages[village].y);
    for r in 1..30 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (vx + dx, vy + dy);
                if !w.grid.inside(x, y) {
                    continue;
                }
                let g = &mut w.grid;
                let i = g.idx(x, y);
                if g.village[i] as usize != village || g.building[i] != 0 || g.occupancy[i] != -1 || !g.is_land(i) {
                    continue;
                }
                g.building[i] = kind as u8 + 1;
                g.occupancy[i] = i as i32;
                w.recompute_capacity(village);
                return;
            }
        }
    }
    panic!("no room for the building");
}
