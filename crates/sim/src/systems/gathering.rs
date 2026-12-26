//! Resources taken by the intelligent beings.
//!
//! It is what separates a civilization from a pack: the animal eats what it finds; the intelligent goes after
//! what its village needs and takes it home. What to look for is chosen by the AI; here is the arrival.

use crate::balance as bal;
use crate::commands::focus;
use crate::creatures::state;
use crate::data::*;
use crate::js::{self, int};
use crate::world::{Village, World};

/// What the village needs the most now. The order is that of a real community: eat, then build, and only
/// then the ore that becomes tool, weapon and wealth.
pub fn what_is_missing(v: &Village) -> Option<usize> {
    use material::*;
    let people = v.population.max(1) as f64;
    let cap = v.stock_cap;
    let has = |m: usize| v.stock[m];

    // the player may pull to one side, but hunger comes first: an army without food goes nowhere
    if has(FOOD) < people * 6.0 + 25.0 || v.focus == focus::FOOD && has(FOOD) < cap {
        return Some(FOOD);
    }
    if v.focus == focus::ARMY && v.level >= 2 {
        if has(IRON) < cap {
            return Some(IRON);
        }
        if has(COAL) < cap * 0.6 {
            return Some(COAL);
        }
    }
    if v.focus == focus::WORKS {
        if has(WOOD) < cap {
            return Some(WOOD);
        }
        if v.level >= 2 && has(STONE) < cap {
            return Some(STONE);
        }
    }

    // [material, level, per head, extra]
    const NEEDS: [(usize, i32, f64, f64); 6] = [
        (FOOD, 0, 12.0, 60.0),
        (WOOD, 0, 6.0, 40.0),
        (STONE, 2, 4.0, 25.0),
        (IRON, 2, 3.0, 20.0),
        (COAL, 2, 2.0, 12.0),
        (GOLD, 3, 1.5, 0.0),
    ];
    // With everything in order nobody goes out. Without this exit the village piled up tens of thousands.
    NEEDS
        .iter()
        .find(|(m, level, each, extra)| v.level >= *level && has(*m) < cap.min(people * each + extra))
        .map(|n| n.0)
}

/// Looks for a tile with that material and sends the creature there. Draws points instead of sweeping: the
/// whole village asks this all the time.
pub fn look_for(w: &mut World, i: usize, material: usize, radius: f64, level: i32) -> bool {
    let World { creatures: c, grid: g, rng, .. } = w;
    let (cx, cy) = (c.x[i] as f64, c.y[i] as f64);
    let mut best = None;
    let mut best_score = 0.0;
    for _ in 0..16 {
        let x = g.clamp_x(int(cx + rng.range(-radius, radius)));
        let y = g.clamp_y(int(cy + rng.range(-radius, radius)));
        let t = g.idx(x, y);
        let r = g.resource[t] as usize;
        if r == 0 || g.resource_amount[t] < 4 || g.fire[t] > 0 {
            continue;
        }
        // iron and gold ask for an organized village
        if RES_MATERIAL[r - 1] != material || RES_LEVEL[r - 1] as i32 > level {
            continue;
        }
        let dist = js::hypot(x as f64 - cx, y as f64 - cy);
        let score = g.resource_amount[t] as f64 - dist * 1.5;
        if score > best_score {
            best_score = score;
            best = Some((x, y));
        }
    }
    let Some((x, y)) = best else { return false };
    c.dest_x[i] = x as i16;
    c.dest_y[i] = y as i16;
    c.state[i] = state::WORKING;
    c.target[i] = -1;
    true
}

/// Whoever reached the resource works it.
pub fn run(w: &mut World) {
    let World { creatures: c, grid: g, villages, .. } = w;
    for i in 0..c.limit() {
        if c.alive[i] == 0
            || SP_INTELLIGENT[c.species[i] as usize] == 0
            || c.state[i] != state::WORKING
            || c.load[i] as f64 >= bal::WORK_LOAD
        {
            continue;
        }
        let (tx, ty) = c.tile(i);
        if !g.inside(tx, ty) {
            continue;
        }
        let t = g.idx(tx, ty);
        let r = g.resource[t] as usize;
        if r == 0 || g.resource_amount[t] == 0 {
            continue;
        }
        let material = RES_MATERIAL[r - 1] as u8;
        // a load is of one material only
        if c.load[i] > 0.0 && c.load_material[i] != material {
            continue;
        }
        let taken = g.harvest(t, RES_PER_HARVEST[r - 1] as f64);
        if taken <= 0.0 {
            continue;
        }
        c.load_material[i] = material;
        c.load[i] = (c.load[i] as f64 + taken) as f32;
        if c.load[i] as f64 >= bal::WORK_LOAD
            && c.village[i] >= 0
            && let Some(v) = villages.get(c.village[i] as usize)
            && v.active
        {
            c.dest_x[i] = v.x as i16;
            c.dest_y[i] = v.y as i16;
            c.state[i] = state::RETURNING;
        }
    }
}
