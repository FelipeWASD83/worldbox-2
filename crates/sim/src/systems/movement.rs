//! Moves each creature toward what it decided.
//!
//! In a straight line, which on open tiles is nearly always the way and lets tens of thousands move per tick.
//! When the line hits something it asks for a route (`paths`) and follows its points; until the route comes
//! out it slides along the axis that is still free. Whoever flees does not ask: nobody running from a wolf
//! chooses a way. And whoever flies does not need to.

use crate::balance as bal;
use crate::creatures::{Creatures, state};
use crate::data::*;
use crate::grid::Grid;
use crate::js::int;
use crate::systems::genetics::factor;
use crate::systems::paths::{POINTS, Routes, can_step};
use crate::world::World;

/// Who has a reason to ask for a route. Whoever only strolls does not: those strolls were most of the
/// searches, and the movement cost three times the rest of the simulation together.
const WANTS_ROUTE: [bool; 10] = {
    let mut t = [false; 10];
    t[state::SEEKING_FOOD as usize] = true;
    t[state::HUNTING as usize] = true;
    t[state::MATING as usize] = true;
    t[state::ATTACKING as usize] = true;
    t[state::RETURNING as usize] = true;
    t[state::WORKING as usize] = true;
    t
};

/// Squared distance at which a point of the route counts as reached. The line is only clear from center to center:
/// turning half a tile early cut the corner it was going around.
const ROUTE_POINT_REACHED: f64 = 0.04;

/// Going around a hill along one axis has to keep at least this share of the step. With nothing left of it the
/// walker stood still in front of the slope, and never asked for a route.
const SLIDE_WORTH: f64 = 0.35;

pub fn run(w: &mut World) {
    let World { creatures: c, grid: g, routes, tick, .. } = w;
    let (max_x, max_y) = (g.width as f64 - 0.01, g.height as f64 - 0.01);

    for i in 0..c.limit() {
        // inside a house nobody walks
        if c.alive[i] == 0 || c.shelter[i] >= 0 {
            continue;
        }
        let state = c.state[i];
        if state == state::IDLE || state == state::SLEEPING {
            continue;
        }

        let species = c.species[i] as usize;
        let mut speed = SP_SPEED[species] as f64 * factor(c.traits[i], Field::Speed);
        // iron weighs
        for piece in [c.armor[i], c.shield[i], c.weapon[i]] {
            if piece != 0 {
                speed *= EQ_WEIGHT[piece as usize - 1] as f64;
            }
        }

        let domain = SP_DOMAIN[species];
        let (x, y) = (c.x[i] as f64, c.y[i] as f64);
        let (mut dest_x, mut dest_y);
        let target = c.target[i];
        let has_target = target >= 0;
        if has_target && c.alive[target as usize] != 0 {
            dest_x = c.x[target as usize] as f64;
            dest_y = c.y[target as usize] as f64;
            if state == state::FLEEING {
                dest_x = x * 2.0 - dest_x;
                dest_y = y * 2.0 - dest_y;
                // Small on purpose: with a large bonus slightly slower prey became unreachable, and the
                // predators all starved in a field full of game.
                speed *= 1.05;
            } else if state == state::HUNTING {
                speed *= 1.08;
            }
        } else if c.dest_x[i] >= 0 {
            dest_x = c.dest_x[i] as f64 + 0.5;
            dest_y = c.dest_y[i] as f64 + 0.5;
        } else {
            continue;
        }

        if domain == 0 && is_hill(g, x, y) {
            speed *= bal::CLIMB_SPEED;
        }

        // With a route for this destination the immediate goal is its next point. A destination that changed
        // drops the route.
        let mut on_route = false;
        if routes.n[i] > 0 && state != state::FLEEING {
            let tile = int(dest_y).wrapping_mul(g.width as i32).wrapping_add(int(dest_x));
            if routes.to[i] != tile && !(has_target && still_serves(routes, i, g.width as i32, dest_x, dest_y)) {
                routes.forget(i);
            } else {
                let k = i * POINTS + routes.k[i] as usize;
                let (px, py) = (routes.x[k] as f64 + 0.5, routes.y[k] as f64 + 0.5);
                let (dx, dy) = (px - x, py - y);
                if dx * dx + dy * dy < ROUTE_POINT_REACHED {
                    routes.k[i] += 1;
                    if routes.k[i] >= routes.n[i] {
                        routes.forget(i);
                    }
                } else {
                    (dest_x, dest_y) = (px, py);
                    on_route = true;
                }
            }
        }

        let (dx, dy) = (dest_x - x, dest_y - y);
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 0.0001 || !has_target && !on_route && dist < 0.6 {
            c.dest_x[i] = -1;
            continue;
        }
        let (dx, dy) = ((dx / dist) * speed, (dy / dist) * speed);
        c.dir[i] = if dx < 0.0 { 0 } else { 1 };

        let (nx, ny) = (x + dx, y + dy);

        // The tile under the feet always holds: rounding a position may drop someone a hair inside the water, and
        // whoever could not even take a step there stayed until they starved.
        let here = (int(x), int(y));
        let stand = |nx: f64, ny: f64| (int(nx), int(ny)) == here || can_stand(g, domain, nx, ny);

        // Before taking a step up the hill it tries each axis alone: going around costs nothing. Without it
        // the herds crossed mountain ranges in a straight line as if they were open fields. Whoever follows a
        // route does not: the route already weighed the climb, and refusing it left people sliding along the
        // foot of a hill until they starved in sight of their own granary.
        if domain == 0 && routes.n[i] == 0 && !g.is_mountain_near(int(x), int(y)) && is_hill(g, nx, ny) {
            if dx.abs() > speed * SLIDE_WORTH && stand(nx, y) && !is_hill(g, nx, y) {
                c.x[i] = nx as f32;
                continue;
            }
            if dy.abs() > speed * SLIDE_WORTH && stand(x, ny) && !is_hill(g, x, ny) {
                c.y[i] = ny as f32;
                continue;
            }
        }

        if stand(nx, ny) {
            c.x[i] = nx as f32;
            c.y[i] = ny as f32;
        } else if domain != 2
            && WANTS_ROUTE[state as usize]
            && routes.n[i] == 0
            && ask_route(
                g,
                c,
                routes,
                *tick,
                i,
                domain,
                if has_target { dest_x } else { c.dest_x[i] as f64 + 0.5 },
                if has_target { dest_y } else { c.dest_y[i] as f64 + 0.5 },
            )
        {
            // the route came out: the next tick already follows it
        } else if routes.n[i] > 0 {
            // the map changed under the route: asks for another
            routes.forget(i);
        } else if stand(nx, y) {
            c.x[i] = nx as f32;
        } else if stand(x, ny) {
            c.y[i] = ny as f32;
        } else {
            // cornered: gives up and thinks again on its next AI turn
            c.dest_x[i] = -1;
            c.target[i] = -1;
        }

        // never leaves the map
        if c.x[i] < 0.0 {
            c.x[i] = 0.0;
        } else if c.x[i] as f64 > max_x {
            c.x[i] = max_x as f32;
        }
        if c.y[i] < 0.0 {
            c.y[i] = 0.0;
        } else if c.y[i] as f64 > max_y {
            c.y[i] = max_y as f32;
        }
    }
}

/// Asks for a route, within the searches of the tick and the wait of whoever has just failed.
#[allow(clippy::too_many_arguments)]
fn ask_route(
    g: &Grid,
    c: &Creatures,
    routes: &mut Routes,
    tick: i64,
    i: usize,
    domain: u8,
    dest_x: f64,
    dest_y: f64,
) -> bool {
    if tick < routes.wait[i] as i64 {
        return false;
    }
    if routes.tick_of_searches != tick {
        routes.tick_of_searches = tick;
        routes.searches_this_tick = 0;
    }
    if routes.searches_this_tick >= routes.per_tick {
        return false;
    }
    routes.searches_this_tick += 1;
    if routes.find(g, c, i, domain, g.clamp_x(int(dest_x)), g.clamp_y(int(dest_y))) {
        return true;
    }
    // failed in the normal window: tries the large one soon; failed in the large one: waits a good while
    let wait = if routes.large[i] == 1 { 20 } else { bal::PATH_FAIL_WAIT as i64 };
    routes.wait[i] = (tick + wait) as i32;
    false
}

/// A route after something that walks is still good while its end is a few tiles from the target.
fn still_serves(routes: &Routes, i: usize, width: i32, dest_x: f64, dest_y: f64) -> bool {
    let end = routes.to[i];
    if end < 0 {
        return false;
    }
    let (x, y) = ((end % width) as f64, (end / width) as f64);
    (x - dest_x).abs() + (y - dest_y).abs() < 6.0
}

fn is_hill(g: &Grid, x: f64, y: f64) -> bool {
    let (tx, ty) = (int(x), int(y));
    g.inside(tx, ty) && g.is_mountain(g.idx(tx, ty))
}

#[inline]
fn can_stand(g: &Grid, domain: u8, x: f64, y: f64) -> bool {
    let (tx, ty) = (int(x), int(y));
    g.inside(tx, ty) && (domain == 2 || can_step(g, domain, g.idx(tx, ty)))
}
