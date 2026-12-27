//! Boats: who leaves the port and what they do at sea.
//!
//! The fishing boat gathers fish and comes back when the hold is full. The warship carries people: it is what
//! founds villages across the sea, and without it an archipelago condemned each people to its island. There
//! is no path search: the boat goes straight, and only picks a destination when the line there is all water.

use crate::balance as bal;
use crate::creatures::state;
use crate::data::*;
use crate::events::{Cause, Event, Origin};
use crate::grid::Grid;
use crate::js::{self, int};
use crate::rng::Rng;
use crate::systems::politics::seat_chiefs;
use crate::systems::urbanism::pave;
use crate::world::{Boat, Course, World};

pub fn run(w: &mut World) {
    launch(w);
    for k in (0..w.boats.len()).rev() {
        let mut b = w.boats[k];
        // port destroyed: the boat is lost
        let stands = usize::try_from(b.port)
            .ok()
            .and_then(|p| w.grid.building.get(p))
            .is_some_and(|e| *e as usize == building::PORT + 1);
        if !stands {
            w.boats.remove(k);
            continue;
        }
        steer(w, &mut b);
        w.boats[k] = b;
    }
}

/// Each port keeps a fleet; when a boat is missing it builds one more.
fn launch(w: &mut World) {
    if w.tick % bal::SHIPYARD_INTERVAL != 0 {
        return;
    }
    for id in 0..w.villages.len() {
        let v = &w.villages[id];
        if !v.active || v.buildings[building::PORT] == 0 {
            continue;
        }
        let fleet = w.boats.iter().filter(|b| b.village == id).count();
        if fleet as f64 >= bal::BOATS_PER_PORT || v.stock[material::WOOD] < bal::WOOD_PER_BOAT {
            continue;
        }
        let g = &w.grid;
        let Some(port) = find_port(g, id, v.x, v.y, v.radius + 6) else { continue };
        let Some(water) = water_by_port(g, port) else { continue };

        // a fishing boat first: food before war; then they alternate, and a village at war prefers warships
        let fishing = w.boats.iter().filter(|b| b.village == id && b.kind == 0).count();
        let at_war = usize::try_from(v.realm).ok().and_then(|r| w.realms.get(r)).is_some_and(|r| !r.wars.is_empty());
        let kind = (fishing != 0 && (at_war || fishing as f64 > fleet as f64 / 2.0)) as u8;

        let (x, y) = g.xy(water);
        w.villages[id].stock[material::WOOD] -= bal::WOOD_PER_BOAT;
        w.boats.push(Boat {
            kind,
            x: x as f64 + 0.5,
            y: y as f64 + 0.5,
            dest_x: -1.0,
            dest_y: -1.0,
            village: id,
            port: port as i32,
            course: Course::Docked,
            load: 0.0,
            crew: 0,
            dir: 1,
            wait: 0.0,
            legs: 0,
        });
        w.emit(Event::BoatLaunched { village: id, kind });
    }
}

fn find_port(g: &Grid, village: usize, x: i32, y: i32, r: i32) -> Option<usize> {
    for y in (y - r).max(0)..=(y + r).min(g.height as i32 - 1) {
        for x in (x - r).max(0)..=(x + r).min(g.width as i32 - 1) {
            let i = g.idx(x, y);
            if g.building[i] as usize == building::PORT + 1 && g.village[i] as i32 == village as i32 {
                return Some(i);
            }
        }
    }
    None
}

/// A tile of water for boats next to the port.
fn water_by_port(g: &Grid, port: usize) -> Option<usize> {
    let (px, py) = g.xy(port);
    for dy in -2..=5 {
        for dx in -2..=6 {
            if g.inside(px + dx, py + dy) && navigable(g, g.idx(px + dx, py + dy)) {
                return Some(g.idx(px + dx, py + dy));
            }
        }
    }
    None
}

/// Boats go on sea and lake; a river is too narrow.
fn navigable(g: &Grid, i: usize) -> bool {
    g.is_water(i) && g.biome[i] as usize != biome::RIVER
}

fn navigable_at(g: &Grid, x: i32, y: i32) -> bool {
    g.inside(x, y) && navigable(g, g.idx(x, y))
}

fn steer(w: &mut World, b: &mut Boat) {
    if w.active_village(b.village as i32).is_none() {
        b.course = Course::Docked;
        return;
    }
    if b.wait > 0.0 {
        b.wait -= 2.0;
        return;
    }
    if b.course == Course::Docked {
        // back from a voyage without a landing, or from a port that lost its water
        if b.crew > 0 {
            disembark(w, b, b.village);
        }
        if b.kind == 0 {
            if choose_fishing_ground(w, b) {
                b.course = Course::Fishing;
            }
        } else if board_settlers(w, b) {
            b.course = Course::Colonizing;
        } else if choose_patrol(w, b) {
            b.course = Course::Patrolling;
            b.legs = bal::PATROL_LEGS as i32;
        }
        return;
    }
    if sail(&w.grid, b) {
        return;
    }
    // it arrived
    match b.course {
        Course::Docked => {}
        Course::Fishing => {
            fish(w, b);
            if b.load >= bal::BOAT_HOLD || !choose_fishing_ground(w, b) {
                head_home(w, b);
            }
        }
        Course::Returning => {
            unload(w, b);
            b.course = Course::Docked;
            // the warship rests less: it is the one waiting for the village to gather people
            b.wait = if b.kind == 0 { bal::PORT_WAIT } else { bal::PORT_WAIT * 0.4 };
        }
        Course::Colonizing => {
            land_settlers(w, b);
            head_home(w, b);
        }
        Course::Patrolling => {
            b.legs -= 1;
            if b.legs <= 0 || !choose_patrol(w, b) {
                head_home(w, b);
            }
        }
    }
}

/// Moves toward the destination. False when it arrived, or ran aground and gives up: without that a hull in
/// the corner of a bay pushed the coast forever.
fn sail(g: &Grid, b: &mut Boat) -> bool {
    if b.dest_x < 0.0 {
        return false;
    }
    let dx = b.dest_x + 0.5 - b.x;
    let dy = b.dest_y + 0.5 - b.y;
    let dist = js::hypot(dx, dy);
    if dist < 1.2 {
        b.dest_x = -1.0;
        return false;
    }
    let speed = if b.kind == 0 { bal::FISHING_BOAT_SPEED } else { bal::SHIP_SPEED } * 2.0;
    let nx = b.x + (dx / dist) * speed;
    let ny = b.y + (dy / dist) * speed;
    b.dir = if dx < 0.0 { 0 } else { 1 };
    let free = |x: f64, y: f64| navigable_at(g, int(x), int(y));
    if free(nx, ny) {
        (b.x, b.y) = (nx, ny);
    } else if free(nx, b.y) {
        b.x = nx;
    } else if free(b.x, ny) {
        b.y = ny;
    } else {
        b.dest_x = -1.0;
        return false;
    }
    true
}

/// Is the straight line all navigable? It may touch the coast at the very end.
fn clear_line(g: &Grid, x0: f64, y0: f64, x1: i32, y1: i32) -> bool {
    let (dx, dy) = (x1 as f64 - x0, y1 as f64 - y0);
    let steps = js::hypot(dx, dy).ceil() as i32;
    for k in 1..=steps {
        let t = k as f64 / steps as f64;
        let x = js::round(x0 + dx * t) as i32;
        let y = js::round(y0 + dy * t) as i32;
        if !g.inside(x, y) {
            return false;
        }
        if !navigable(g, g.idx(x, y)) {
            return k == steps;
        }
    }
    true
}

/// A point around the boat, at a drawn angle and distance.
fn draw_point(rng: &mut Rng, b: &Boat, min: f64, max: f64) -> (i32, i32) {
    let angle = rng.f() * std::f64::consts::PI * 2.0;
    let d = rng.range(min, max);
    (js::round(b.x + js::cos(angle) * d) as i32, js::round(b.y + js::sin(angle) * d) as i32)
}

/// Open sea, better with fish nearby: that is what makes the fleet gather over the shoal.
fn choose_fishing_ground(w: &mut World, b: &mut Boat) -> bool {
    let World { grid: g, rng, spatial, creatures: c, .. } = w;
    let mut best = None;
    let mut best_score = -1.0;
    for _ in 0..24 {
        let (x, y) = draw_point(rng, b, 6.0, bal::FISHING_RANGE);
        if !navigable_at(g, x, y) || !clear_line(g, b.x, b.y, x, y) {
            continue;
        }
        let mut score = rng.f();
        spatial.around(c, x as f64 + 0.5, y as f64 + 0.5, 5.0, |id, _| {
            if SP_INTELLIGENT[c.species[id] as usize] == 0 {
                score += 0.5;
            }
            false
        });
        if score > best_score {
            best_score = score;
            best = Some((x, y));
        }
    }
    let Some((x, y)) = best else { return false };
    (b.dest_x, b.dest_y) = (x as f64, y as f64);
    true
}

/// Pulls the net: takes real fish of the world, and the rest comes from the sea.
fn fish(w: &mut World, b: &mut Boat) {
    let mut near = std::mem::take(&mut w.near);
    w.spatial.collect_around(&w.creatures, b.x, b.y, 2.6, &mut near);
    let mut caught = 0;
    for &id in &near {
        let id = id as usize;
        if caught < 2 && w.creatures.alive[id] != 0 && SP_DOMAIN[w.creatures.species[id] as usize] == 1 {
            w.kill(id, Cause::Fished, None);
            caught += 1;
        }
    }
    w.near = near;
    b.load += bal::CATCH_PER_STOP + caught as f64 * bal::CATCH_PER_FISH;
    b.wait = bal::FISHING_WAIT;
}

fn head_home(w: &World, b: &mut Boat) {
    let Some(water) = water_by_port(&w.grid, b.port as usize) else {
        b.course = Course::Docked;
        return;
    };
    let (x, y) = w.grid.xy(water);
    (b.dest_x, b.dest_y) = (x as f64, y as f64);
    b.course = Course::Returning;
}

fn unload(w: &mut World, b: &mut Boat) {
    if b.load <= 0.0 {
        return;
    }
    let v = &mut w.villages[b.village];
    v.stock[material::FOOD] = v.stock_cap.min(v.stock[material::FOOD] + b.load);
    w.emit(Event::BoatDocked { village: b.village, load: js::round(b.load) });
    b.load = 0.0;
}

/// Fills the warship with settlers. It only sails with a destination: people aboard a ship going nowhere are
/// people who vanish from the village for nothing.
fn board_settlers(w: &mut World, b: &mut Boat) -> bool {
    let v = &w.villages[b.village];
    if (v.population as f64) < bal::POPULATION_TO_SAIL
        || v.stock[material::FOOD] < bal::FOOD_TO_SAIL
        || !w.rng.chance(bal::SAIL_CHANCE)
    {
        return false;
    }
    let Some((x, y)) = find_distant_coast(w, b) else { return false };
    (b.dest_x, b.dest_y) = (x as f64, y as f64);

    // the people leave the map and exist again when they land
    let quota = bal::SHIP_SEATS.min((w.villages[b.village].population as f64 * 0.3).floor()) as i32;
    let mut aboard = 0;
    let mut i = 0;
    while i < w.creatures.limit() && aboard < quota {
        let c = &w.creatures;
        if c.alive[i] != 0 && c.village[i] as i32 == b.village as i32 && c.shelter[i] < 0 {
            w.kill(i, Cause::Boarded, None);
            aboard += 1;
        }
        i += 1;
    }
    if aboard == 0 {
        return false;
    }
    b.crew = aboard;
    w.villages[b.village].stock[material::FOOD] -= bal::FOOD_TO_SAIL;
    w.emit(Event::BoatSailed { village: b.village, people: aboard });
    true
}

/// Lands the crew and founds the colony.
fn land_settlers(w: &mut World, b: &mut Boat) {
    if b.crew <= 0 {
        return;
    }
    let Some(mother) = w.active_village(b.village as i32) else {
        b.crew = 0;
        return;
    };
    let (realm, species) = (mother.realm, mother.species);
    // nowhere to land: the crew goes home with the ship
    let Some((x, y)) = firm_ground(&w.grid, int(b.x), int(b.y)) else { return };

    let name = names::village(&mut w.rng, species);
    let colony = w.create_village(realm, species, x, y, name);
    pave(&mut w.grid, x, y);
    w.villages[colony].stock[material::FOOD] = 40.0;
    w.villages[colony].stock[material::WOOD] = 30.0;

    disembark(w, b, colony);
    seat_chiefs(w, colony);
    w.emit(Event::BoatColonized { village: colony, realm, x, y });
}

/// The crew exists again, as residents of the village.
fn disembark(w: &mut World, b: &mut Boat, village: usize) {
    let v = &w.villages[village];
    let (realm, species, x, y) = (v.realm, v.species, v.x, v.y);
    // Whoever went aboard left the pool, so lineage and clan cannot be followed; without any clan they would
    // stay out of the loyalty, so they come back with one of their own.
    let clan = w.create_clan(species) as i16;
    for _ in 0..b.crew {
        let cx = x as f64 + w.rng.range(-1.5, 1.5);
        let cy = y as f64 + w.rng.range(-1.5, 1.5);
        let Some(i) = w.spawn(species, cx, cy, 0.0, Origin::Immigration) else { break };
        let family = w.new_family() as i16;
        let c = &mut w.creatures;
        c.village[i] = village as i16;
        c.realm[i] = realm as i16;
        c.state[i] = state::WANDERING;
        c.clan[i] = clan;
        c.family[i] = family;
        w.villages[village].population += 1;
    }
    b.crew = 0;
}

/// Free land right next to the landing point.
fn firm_ground(g: &Grid, cx: i32, cy: i32) -> Option<(i32, i32)> {
    for r in 1..=5 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (cx + dx, cy + dy);
                if !g.inside(x, y) {
                    continue;
                }
                let i = g.idx(x, y);
                if g.is_land(i) && !g.is_mountain(i) && g.building[i] == 0 && g.occupancy[i] == -1 {
                    return Some((x, y));
                }
            }
        }
    }
    None
}

/// A coast far from here, across a navigable crossing, with free land next to it.
fn find_distant_coast(w: &mut World, b: &Boat) -> Option<(i32, i32)> {
    let farthest = bal::CROSSING_MAX.max(w.grid.width as f64 * bal::CROSSING_SHARE);
    for k in 0..320 {
        // near coasts first
        let max = if k < 160 { bal::CROSSING_MAX } else { farthest };
        let (x, y) = draw_point(&mut w.rng, b, bal::CROSSING_MIN, max);
        let g = &w.grid;
        if x < 3 || y < 3 || x >= g.width as i32 - 3 || y >= g.height as i32 - 3 || !navigable(g, g.idx(x, y)) {
            continue;
        }
        let has_land = (-2..=2).any(|dy| {
            (-2..=2).any(|dx| {
                let (jx, jy) = (x + dx, y + dy);
                g.inside(jx, jy)
                    && g.is_land(g.idx(jx, jy))
                    && !g.is_mountain(g.idx(jx, jy))
                    && w.nearest_village(jx as f64, jy as f64, 12.0, |_| true).is_none()
            })
        });
        if has_land && clear_line(g, b.x, b.y, x, y) {
            return Some((x, y));
        }
    }
    None
}

fn choose_patrol(w: &mut World, b: &mut Boat) -> bool {
    for _ in 0..18 {
        let (x, y) = draw_point(&mut w.rng, b, 8.0, bal::PATROL_RANGE);
        if navigable_at(&w.grid, x, y) && clear_line(&w.grid, b.x, b.y, x, y) {
            (b.dest_x, b.dest_y) = (x as f64, y as f64);
            return true;
        }
    }
    false
}
