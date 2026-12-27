//! Active volcanoes: a crater throws bombs of lava that fly a few tiles and leave new lava where they fall.
//! While in the air they affect nothing, so they can be seen passing over the ground.

use crate::balance as bal;
use crate::data::*;
use crate::events::{Cause, Event};
use crate::grid::SEA_LEVEL;
use crate::js::{self, int};
use crate::systems::ecology::ignite;
use crate::systems::urbanism::{building_anchor, knock_down};
use crate::world::{Bomb, World};

pub fn run(w: &mut World) {
    erupt(w);
    fly(w);
}

fn erupt(w: &mut World) {
    if w.volcanoes.is_empty()
        || w.tick % bal::ERUPTION_INTERVAL != 0
        || !w.rng.chance(bal::ERUPTION_CHANCE)
        || w.bombs.len() as f64 > bal::MAX_BOMBS
    {
        return;
    }
    let center = w.volcanoes[w.rng.int(w.volcanoes.len())];
    let [min, max] = bal::BOMBS_PER_ERUPTION;
    let count = w.rng.int_range(min, max);
    erupt_at(w, center, count);
}

pub fn erupt_at(w: &mut World, center: usize, count: i32) {
    let (x, y) = w.grid.xy(center);
    for _ in 0..count {
        let angle = w.rng.f() * std::f64::consts::PI * 2.0;
        let force = w.rng.range(0.06, 0.2);
        w.bombs.push(Bomb {
            x: x as f64 + 0.5,
            y: y as f64 + 0.5,
            vx: js::cos(angle) * force,
            vy: js::sin(angle) * force,
            z: 0.0,
            vz: w.rng.range(0.12, 0.26),
        });
    }
    w.emit(Event::Eruption { x, y, bombs: count });
}

fn fly(w: &mut World) {
    for k in (0..w.bombs.len()).rev() {
        let b = &mut w.bombs[k];
        b.x += b.vx;
        b.y += b.vy;
        b.z += b.vz;
        b.vz -= bal::BOMB_GRAVITY;
        let b = *b;
        let g = &w.grid;
        let off_map = b.x < 0.0 || b.y < 0.0 || b.x >= g.width as f64 || b.y >= g.height as f64;
        if b.z > 0.0 && !off_map {
            continue;
        }
        w.bombs.remove(k);
        if !off_map {
            land(w, w.grid.idx(int(b.x), int(b.y)));
        }
    }
}

/// What the lava does where it hits.
fn land(w: &mut World, i: usize) {
    let g = &mut w.grid;
    if g.is_water(i) {
        // lava in the sea becomes new rock: the island grows
        g.alt[i] = SEA_LEVEL + 2;
        g.biome[i] = biome::VOLCANO as u8;
        g.mark_dirty_at(i);
        return;
    }
    if let Some(anchor) = building_anchor(g, i) {
        knock_down(g, anchor, false);
    }
    g.clear_resource(i);
    g.biome[i] = biome::LAVA as u8;
    g.vegetation[i] = 0;
    g.fire[i] = 0;
    w.flames.remove(i);
    g.mark_dirty_at(i);

    let (x, y) = g.xy(i);
    for &j in g.neighbors8(x, y).as_slice() {
        if w.rng.chance(0.12) {
            ignite(w, j as usize);
        }
    }
    strike_around(w, x as f64 + 0.5, y as f64 + 0.5, 1.6, bal::BOMB_DAMAGE, Cause::Disaster);
}

/// Hurts everyone alive within the radius.
fn strike_around(w: &mut World, x: f64, y: f64, radius: f64, damage: f64, cause: Cause) {
    let mut near = std::mem::take(&mut w.near);
    w.spatial.collect_around(&w.creatures, x, y, radius, &mut near);
    for &id in &near {
        let id = id as usize;
        if w.creatures.alive[id] == 0 {
            continue;
        }
        w.creatures.life[id] = (w.creatures.life[id] as f64 - damage) as f32;
        if w.creatures.life[id] <= 0.0 {
            w.kill(id, cause, None);
        }
    }
    w.near = near;
}
