//! What ties villages together, or undoes them: the roads between towns, the town that shrinks when its people
//! leave, the handful of survivors who move to the village next door and the tiny realm that joins a larger one.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::balance as bal;
use crate::creatures::state;
use crate::events::Event;
use crate::grid::Grid;
use crate::systems::civilization::change_owner;
use crate::systems::genetics::can_cross;
use crate::systems::urbanism::{pave, village_reach};
use crate::world::{World, territory_limit};

/// Once per pass of the village, after everything else. True when the village is no more.
pub fn run(w: &mut World, id: usize) -> bool {
    shrink(w, id);
    let v = &w.villages[id];
    let age = w.tick - v.founded_at;
    if v.population > 0 && v.population <= bal::HANDFUL && age > bal::HANDFUL_AFTER && w.rng.chance(bal::BOND_CHANCE) {
        return move_out(w, id);
    }
    let v = &w.villages[id];
    if v.population >= 10 && v.level >= 2 && w.rng.chance(bal::ROAD_CHANCE) {
        open_road(w, id);
    }
    if w.rng.chance(bal::BOND_CHANCE) {
        join_larger(w, id);
    }
    false
}

/// A village that lost half of what its level asks for goes down one, and its border comes back with it.
fn shrink(w: &mut World, id: usize) {
    let v = &w.villages[id];
    let level = v.level as usize;
    if level > 1 && (v.population as f64) < bal::LEVEL_UP_POPULATION[level] * 0.5 && w.rng.chance(bal::DECLINE_CHANCE) {
        let v = &mut w.villages[id];
        v.level -= 1;
        v.radius = bal::LEVEL_RADIUS[v.level as usize];
        w.recompute_capacity(id);
    }
    let v = &w.villages[id];
    let over = v.territory - territory_limit(v.level);
    if over <= 0 {
        return;
    }
    // the farthest go first; what is built stays with its owner
    let g = &w.grid;
    let reach = village_reach(v);
    let mut far = Vec::new();
    for y in (v.y - reach).max(0)..=(v.y + reach).min(g.height as i32 - 1) {
        for x in (v.x - reach).max(0)..=(v.x + reach).min(g.width as i32 - 1) {
            let i = g.idx(x, y);
            if g.village[i] as i32 == id as i32 && g.building[i] == 0 && g.occupancy[i] == -1 {
                far.push(((x - v.x).pow(2) + (y - v.y).pow(2), i));
            }
        }
    }
    let gone = (over as usize).min(bal::TILES_LEFT_PER_PASS).min(far.len());
    if gone == 0 {
        return;
    }
    far.sort_unstable_by(|a, b| b.cmp(a));
    let World { grid: g, villages, .. } = w;
    for &(_, i) in &far[..gone] {
        g.village[i] = -1;
        g.territory[i] = -1;
        g.mark_dirty_at(i);
    }
    villages[id].territory -= gone as i32;
    villages[id].fringe.clear();
}

/// Two or three people are not a village: they pack up and go to the nearest one of their realm.
fn move_out(w: &mut World, id: usize) -> bool {
    let (x, y, realm) = (w.villages[id].x, w.villages[id].y, w.villages[id].realm);
    let near = w.nearest_village(x as f64, y as f64, bal::NEIGHBOR_RANGE, |v| {
        v.id != id && v.realm == realm && v.population > bal::HANDFUL && v.population < v.capacity
    });
    let Some(new) = near else { return false };
    let (nx, ny) = (w.villages[new].x, w.villages[new].y);
    let c = &mut w.creatures;
    let mut moved = 0;
    for i in 0..c.limit() {
        if c.alive[i] != 0 && c.village[i] as i32 == id as i32 {
            c.village[i] = new as i16;
            c.target[i] = -1;
            c.dest_x[i] = nx as i16;
            c.dest_y[i] = ny as i16;
            c.state[i] = state::RETURNING;
            moved += 1;
        }
    }
    w.villages[new].population += moved;
    w.villages[id].population = 0;
    w.destroy_village(id, true);
    true
}

/// A realm of one small village, next to a large one of a people it gets along with, joins it in peace. Without this
/// the map filled up with kingdoms of four subjects that never grew nor fell.
fn join_larger(w: &mut World, id: usize) {
    let v = &w.villages[id];
    let Some(r) = w.active_realm(v.realm) else { return };
    if r.villages.len() != 1 || v.population >= bal::JOINS_BELOW || w.tick - r.founded_at < bal::JOINS_AFTER || !r.wars.is_empty() {
        return;
    }
    let (mine, species, people) = (v.realm, v.species, v.population);
    let near = w.nearest_village(v.x as f64, v.y as f64, bal::NEIGHBOR_RANGE, |o| {
        o.realm != mine
            && (o.species == species || can_cross(o.species, species))
            && w.active_realm(o.realm).is_some_and(|r| r.population >= people * 4)
            && w.relation(mine, o.realm) > -30.0
    });
    let Some(near) = near else { return };
    let to = w.villages[near].realm;
    change_owner(w, id, to, bal::JOINED_LOYALTY);
    w.emit(Event::VillageJoined { village: id, from: mine, to });
    if w.active_realm(mine).is_some_and(|r| r.villages.is_empty()) {
        w.extinguish_realm(mine as usize);
    }
}

/// Opens the road to the nearest village of the same realm, plaza to plaza. What is already road is cheap, so the
/// roads of a realm join in a network.
pub fn open_road(w: &mut World, id: usize) {
    let v = &w.villages[id];
    let (x, y, realm) = (v.x, v.y, v.realm);
    let mut near: Vec<(i32, usize)> = w
        .villages
        .iter()
        .filter(|o| o.active && o.id != id && o.realm == realm && o.population > bal::HANDFUL)
        .map(|o| ((o.x - x).pow(2) + (o.y - y).pow(2), o.id))
        .filter(|(d, _)| (*d as f64) < bal::NEIGHBOR_RANGE * bal::NEIGHBOR_RANGE)
        .collect();
    near.sort_unstable();
    near.truncate(3);
    if near.is_empty() {
        return;
    }
    let (_, other) = near[w.rng.int(near.len())];
    let to = (w.villages[other].x, w.villages[other].y);
    let Some(path) = cheapest(&w.grid, (x, y), to) else { return };
    let g = &mut w.grid;
    for i in path {
        let (x, y) = g.xy(i);
        // a road between towns cuts the woods, a street does not
        if g.road[i] == 0 && g.resource[i] != 0 {
            g.resource[i] = 0;
            g.resource_amount[i] = 0;
        }
        pave(g, x, y);
    }
}

/// The cheapest way on foot between two places, inside the box that holds both with some slack.
fn cheapest(g: &Grid, a: (i32, i32), b: (i32, i32)) -> Option<Vec<usize>> {
    const SLACK: i32 = 14;
    let (x0, x1) = ((a.0.min(b.0) - SLACK).max(0), (a.0.max(b.0) + SLACK).min(g.width as i32 - 1));
    let (y0, y1) = ((a.1.min(b.1) - SLACK).max(0), (a.1.max(b.1) + SLACK).min(g.height as i32 - 1));
    let side = x1 - x0 + 1;
    let at = |x: i32, y: i32| ((y - y0) * side + x - x0) as usize;
    let mut cost = vec![u32::MAX; (side * (y1 - y0 + 1)) as usize];
    let mut from = vec![u32::MAX; cost.len()];
    let guess = |x: i32, y: i32| ((x - b.0).abs() + (y - b.1).abs()) as u32 * 3;
    let mut open = BinaryHeap::from([(Reverse(guess(a.0, a.1)), a.0, a.1)]);
    cost[at(a.0, a.1)] = 0;
    while let Some((Reverse(total), x, y)) = open.pop() {
        if (x, y) == b {
            break;
        }
        let here = cost[at(x, y)];
        if total > here + guess(x, y) {
            continue;
        }
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < x0 || ny < y0 || nx > x1 || ny > y1 {
                continue;
            }
            let i = g.idx(nx, ny);
            let plaza = (nx, ny) == b;
            if !plaza && (g.is_water(i) || g.is_mountain(i) || g.building[i] != 0 || g.occupancy[i] != -1) {
                continue;
            }
            let step = if g.road[i] == 1 { 3 } else if g.resource[i] != 0 { 16 } else { 9 };
            let k = at(nx, ny);
            if here + step < cost[k] {
                cost[k] = here + step;
                from[k] = i32::from(dx + 1) as u32 * 3 + (dy + 1) as u32;
                open.push((Reverse(here + step + guess(nx, ny)), nx, ny));
            }
        }
    }
    let (mut x, mut y) = b;
    let mut path = Vec::new();
    while (x, y) != a {
        let f = from[at(x, y)];
        if f == u32::MAX {
            return None;
        }
        path.push(g.idx(x, y));
        (x, y) = (x - (f as i32 / 3 - 1), y - (f as i32 % 3 - 1));
    }
    Some(path)
}
