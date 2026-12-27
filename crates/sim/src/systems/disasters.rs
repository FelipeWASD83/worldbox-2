//! Disasters that last: a meteor takes time to fall, a tornado walks, a wave runs inland. The powers only put
//! them on the list; what they do happens here, tick by tick, so there is time to see it coming.

use crate::balance as bal;
use crate::creatures::{MARK_SICK, state};
use crate::data::*;
use crate::events::{Cause, Event};
use crate::generation::raise_volcano;
use crate::grid::{MOUNTAIN_LEVEL, SEA_LEVEL};
use crate::js;
use crate::powers::{Shot, away, demolish, each_creature, each_tile, lightning, quench, redo_biome};
use crate::systems::ecology::ignite;
use crate::systems::volcanoes::erupt_at;
use crate::world::World;
use std::f64::consts::TAU;

/// What each kind is called in the save file; its place here is `Disaster::kind`.
pub const KINDS: [&str; 16] = [
    "meteoro", "tornado", "terremoto", "tsunami", "abismo", "era_do_gelo", "desertificar", "bomba_atomica", "radiacao", "buraco_negro",
    "raio_orbital", "chuva_acida", "granizo", "gafanhotos", "tempestade", "vulcao_novo",
];
pub const METEOR: u8 = 0;
pub const TORNADO: u8 = 1;
pub const QUAKE: u8 = 2;
pub const TSUNAMI: u8 = 3;
pub const CHASM: u8 = 4;
pub const ICE_AGE: u8 = 5;
pub const DROUGHT: u8 = 6;
pub const NUKE: u8 = 7;
pub const FALLOUT: u8 = 8;
pub const BLACK_HOLE: u8 = 9;
pub const RAY: u8 = 10;
pub const ACID: u8 = 11;
pub const HAIL: u8 = 12;
pub const LOCUSTS: u8 = 13;
pub const STORM: u8 = 14;
pub const NEW_VOLCANO: u8 = 15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Disaster {
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub radius: f64,
    /// Ticks since it began. Below zero it is still to come.
    pub age: f64,
    pub life: f64,
    /// A number of its own, for the shape of a crack or the way a tornado turns.
    pub seed: f64,
    pub dead: i32,
    pub wrecked: i32,
}

/// How long each kind lasts, by its radius.
fn life_of(kind: u8, radius: f64) -> f64 {
    match kind {
        METEOR => 26.0,
        TORNADO => 260.0 + radius * 12.0,
        QUAKE => 90.0,
        TSUNAMI => 30.0 + radius * 2.4,
        CHASM => 44.0,
        ICE_AGE | DROUGHT => 40.0 + radius * 2.0,
        NUKE => 46.0,
        FALLOUT => 900.0,
        BLACK_HOLE => 190.0,
        RAY => 170.0,
        ACID => 420.0,
        HAIL => 240.0,
        LOCUSTS => 700.0,
        STORM => 460.0,
        _ => 70.0,
    }
}

pub fn start(w: &mut World, kind: u8, x: f64, y: f64, radius: f64, wait: f64) {
    if w.disasters.len() >= bal::MAX_DISASTERS {
        return;
    }
    let angle = w.rng.f() * TAU;
    let speed = match kind {
        TORNADO => 0.12,
        RAY => 0.13,
        LOCUSTS => 0.14,
        _ => 0.0,
    };
    let seed = w.rng.f() * 1000.0;
    let life = life_of(kind, radius);
    w.disasters.push(Disaster { kind, x, y, vx: js::cos(angle) * speed, vy: js::sin(angle) * speed, radius: radius.max(1.0), age: -wait, life, seed, dead: 0, wrecked: 0 });
}

pub fn run(w: &mut World) {
    if w.disasters.is_empty() {
        return;
    }
    let mut list = std::mem::take(&mut w.disasters);
    list.retain_mut(|d| {
        d.age += 1.0;
        if d.age <= 0.0 {
            return true;
        }
        step(w, d);
        d.age < d.life
    });
    // what a disaster left behind (the dust of a bomb) was put on the empty list
    list.append(&mut w.disasters);
    w.disasters = list;
}

fn step(w: &mut World, d: &mut Disaster) {
    let last = d.age >= d.life;
    match d.kind {
        METEOR if last => crater(w, d),
        NUKE if last => atomic(w, d),
        METEOR | NUKE => {}
        TORNADO => tornado(w, d),
        QUAKE => quake(w, d),
        TSUNAMI => wave(w, d),
        CHASM => chasm(w, d),
        ICE_AGE => freeze(w, d),
        DROUGHT => dry(w, d),
        FALLOUT => fallout(w, d),
        BLACK_HOLE => black_hole(w, d, last),
        RAY => ray(w, d),
        ACID => acid(w, d),
        HAIL => hail(w, d),
        LOCUSTS => locusts(w, d),
        STORM => storm(w, d),
        _ => new_volcano(w, d, last),
    }
    if last && d.dead + d.wrecked > 0 {
        let (x, y) = (js::int(d.x), js::int(d.y));
        w.emit(Event::DisasterOver { kind: d.kind, x, y, dead: d.dead, wrecked: d.wrecked });
    }
}

// -------------------------------------------------------------------------- small pieces

fn shot(d: &Disaster, radius: f64) -> Shot {
    Shot::at(d.x, d.y, radius)
}

fn hurt(w: &mut World, d: &mut Disaster, i: usize, much: f64, cause: Cause) {
    let life = &mut w.creatures.life[i];
    *life = (*life as f64 - much) as f32;
    if *life <= 0.0 {
        w.kill(i, cause, None);
        d.dead += 1;
    }
}

fn wreck(w: &mut World, d: &mut Disaster, i: usize, leave_ruin: bool) {
    if demolish(w, i, leave_ruin) {
        d.wrecked += 1;
    }
}

/// Everybody around runs from it.
fn panic(w: &mut World, s: Shot, far: f64) {
    each_creature(w, s, |w, i, _| {
        let (ux, uy) = away(w, s, i);
        let (c, g) = (&mut w.creatures, &w.grid);
        if c.shelter[i] >= 0 || SP_DOMAIN[c.species[i] as usize] == 1 {
            return;
        }
        c.dest_x[i] = g.clamp_x(js::round(c.x[i] as f64 + ux * far) as i32) as i16;
        c.dest_y[i] = g.clamp_y(js::round(c.y[i] as f64 + uy * far) as i32) as i16;
        c.state[i] = state::FLEEING;
        c.target[i] = -1;
    });
}

fn shove(w: &mut World, i: usize, dx: f64, dy: f64) {
    let (right, bottom) = (w.grid.width as f64 - 0.01, w.grid.height as f64 - 0.01);
    let c = &mut w.creatures;
    c.x[i] = js::clamp(c.x[i] as f64 + dx, 0.0, right) as f32;
    c.y[i] = js::clamp(c.y[i] as f64 + dy, 0.0, bottom) as f32;
}

/// Moves it by its own speed and keeps it inside the map, turning back at the border.
fn walk(w: &World, d: &mut Disaster) {
    d.x += d.vx;
    d.y += d.vy;
    let (right, bottom) = (w.grid.width as f64 - 1.0, w.grid.height as f64 - 1.0);
    if d.x < 0.0 || d.x > right {
        d.vx = -d.vx;
        d.x = js::clamp(d.x, 0.0, right);
    }
    if d.y < 0.0 || d.y > bottom {
        d.vy = -d.vy;
        d.y = js::clamp(d.y, 0.0, bottom);
    }
}

/// Turns the way it goes a little to one side.
fn turn(d: &mut Disaster, by: f64) {
    let (sin, cos) = (js::sin(by), js::cos(by));
    (d.vx, d.vy) = (d.vx * cos - d.vy * sin, d.vx * sin + d.vy * cos);
}

/// The tick when what spreads from the middle gets to a tile. The hue of the ground makes its edge uneven.
fn arrival(d: &Disaster, force: f64, hue: u8) -> f64 {
    d.life * (0.88 * (1.0 - force) + 0.12 * hue as f64 / 255.0)
}

/// The tiles the front reached in this tick.
fn front(w: &mut World, d: &mut Disaster, mut f: impl FnMut(&mut World, &mut Disaster, usize, f64)) {
    let s = shot(d, d.radius);
    each_tile(w, s, |w, t| {
        let at = arrival(d, t.force, w.grid.hue[t.i]);
        if at > d.age - 1.0 && at <= d.age {
            f(w, d, t.i, t.force);
        }
    });
}

/// Whoever the front reached in this tick.
fn front_beings(w: &mut World, d: &mut Disaster, mut f: impl FnMut(&mut World, &mut Disaster, usize, f64)) {
    let s = shot(d, d.radius);
    each_creature(w, s, |w, i, force| {
        let at = arrival(d, force, 128);
        if at > d.age - 1.0 && at <= d.age {
            f(w, d, i, force);
        }
    });
}

/// A tile drawn inside the radius.
fn drawn_tile(w: &mut World, d: &Disaster, radius: f64) -> Option<usize> {
    let (angle, far) = (w.rng.f() * TAU, w.rng.f().sqrt() * radius);
    let (x, y) = (js::int(d.x + js::cos(angle) * far), js::int(d.y + js::sin(angle) * far));
    w.grid.inside(x, y).then(|| w.grid.idx(x, y))
}

fn bare(w: &mut World, i: usize) {
    w.grid.clear_resource(i);
    w.grid.vegetation[i] = 0;
    w.grid.road[i] = 0;
    w.grid.mark_dirty_at(i);
}

/// What the villages with their plaza here had kept. Without it a town flattened in one tick was standing again in the next.
fn spoil(w: &mut World, s: Shot, share: f64) {
    for v in w.villages.iter_mut().filter(|v| v.active && js::hypot(v.x as f64 - s.x, v.y as f64 - s.y) <= s.radius) {
        v.stock.iter_mut().for_each(|k| *k *= 1.0 - share);
        v.morale = 0f64.max(v.morale - 60.0 * share);
    }
}

// -------------------------------------------------------------------------- what falls

fn crater(w: &mut World, d: &mut Disaster) {
    let s = shot(d, d.radius);
    each_tile(w, s, |w, t| {
        if t.force > 0.12 {
            wreck(w, d, t.i, false);
            bare(w, t.i);
        }
        let g = &mut w.grid;
        let before = g.alt[t.i] as f64;
        // a bowl with a raised lip, and rock still melted at the bottom of the big ones
        let after = if t.force > 0.24 { before - 46.0 * (t.force - 0.16) } else { before + 9.0 * t.force * 4.0 };
        g.alt[t.i] = js::clamp(after, 0.0, 255.0) as u8;
        redo_biome(w, t.i);
        if w.grid.is_water(t.i) {
            return;
        }
        if t.force > 0.8 && d.radius >= 4.0 {
            w.grid.biome[t.i] = biome::LAVA as u8;
        } else if t.force > 0.24 {
            w.grid.biome[t.i] = biome::ASHES as u8;
        } else if w.rng.chance(0.5) {
            ignite(w, t.i);
        }
        w.grid.mark_dirty_at(t.i);
    });
    each_creature(w, s, |w, i, force| hurt(w, d, i, 460.0 * force, Cause::Disaster));
    panic(w, shot(d, d.radius * 2.4), 18.0);
    spoil(w, shot(d, d.radius * 0.7), 0.8);
    w.emit(Event::Impact { kind: d.kind, x: d.x, y: d.y, radius: d.radius });
}

fn atomic(w: &mut World, d: &mut Disaster) {
    let s = shot(d, d.radius);
    each_tile(w, s, |w, t| {
        let edge = t.force + (w.grid.hue[t.i] as f64 / 255.0 - 0.5) * 0.12;
        if edge < 0.05 {
            return;
        }
        // near, nothing is left; farther, the shell of the houses stands
        if edge > 0.45 || w.rng.chance(edge * 1.8) {
            wreck(w, d, t.i, edge < 0.6);
        }
        if w.grid.is_water(t.i) {
            return;
        }
        if edge > 0.72 {
            w.grid.alt[t.i] = js::u8_of(((SEA_LEVEL + 2) as f64).max(w.grid.alt[t.i] as f64 - 34.0 * (edge - 0.72) / 0.28));
        }
        if edge > 0.3 {
            quench(w, t.i);
            bare(w, t.i);
            w.grid.biome[t.i] = biome::ASHES as u8;
        } else if w.rng.chance(0.7) {
            ignite(w, t.i);
        }
        w.grid.mark_dirty_at(t.i);
    });
    each_creature(w, s, |w, i, force| {
        let roof = if w.creatures.shelter[i] >= 0 { 0.5 } else { 1.0 };
        hurt(w, d, i, 900.0 * force * roof, Cause::Disaster);
    });
    panic(w, shot(d, d.radius * 1.8), 26.0);
    spoil(w, shot(d, d.radius * 0.8), 1.0);
    w.emit(Event::Impact { kind: d.kind, x: d.x, y: d.y, radius: d.radius });
    start(w, FALLOUT, d.x, d.y, d.radius * 0.8, 0.0);
}

/// The ground that stays sick for a while: whoever crosses it falls ill.
fn fallout(w: &mut World, d: &mut Disaster) {
    if d.age % 10.0 != 0.0 {
        return;
    }
    let left = 1.0 - d.age / d.life;
    each_creature(w, shot(d, d.radius), |w, i, force| {
        if SP_MONSTER[w.creatures.species[i] as usize] != 0 {
            return;
        }
        if w.rng.chance(0.05 * left) {
            w.creatures.marks[i] |= MARK_SICK;
        }
        hurt(w, d, i, 2.4 * force * left, Cause::Disaster);
    });
    for _ in 0..js::round(d.radius * 0.6 * left) as i32 {
        if let Some(i) = drawn_tile(w, d, d.radius)
            && w.grid.is_land(i)
            && w.grid.vegetation[i] > 0
        {
            w.grid.vegetation[i] /= 2;
            w.grid.mark_dirty_at(i);
        }
    }
}

// -------------------------------------------------------------------------- what walks

fn tornado(w: &mut World, d: &mut Disaster) {
    turn(d, js::sin(d.age * 0.021 + d.seed) * 0.05 + w.rng.range(-0.05, 0.05));
    walk(w, d);
    // it is born thin, and dies thin
    let strong = (d.age / 24.0).min((d.life - d.age) / 40.0).clamp(0.0, 1.0);
    let reach = d.radius * 0.42 * strong;
    if d.age % 2.0 == 0.0 {
        each_tile(w, shot(d, reach), |w, t| {
            if w.grid.is_water(t.i) {
                return;
            }
            if w.rng.chance(0.2 + 0.3 * t.force) {
                w.grid.clear_resource(t.i);
            }
            if w.rng.chance(0.06 + 0.2 * t.force) {
                wreck(w, d, t.i, w.grid.hue[t.i] % 3 == 0);
            }
            if w.rng.chance(0.3) {
                w.grid.vegetation[t.i] = w.grid.vegetation[t.i].saturating_sub(60);
                w.grid.mark_dirty_at(t.i);
            }
            if w.grid.fire[t.i] > 0 {
                quench(w, t.i);
            }
        });
    }
    // it drags people around itself before it lets go of them
    let s = shot(d, d.radius * strong);
    let (vx, vy) = (d.vx, d.vy);
    each_creature(w, s, |w, i, force| {
        if w.creatures.shelter[i] >= 0 {
            return;
        }
        let (ux, uy) = away(w, s, i);
        let pull = 0.34 * force + 0.05;
        shove(w, i, vx - uy * pull - ux * pull * 0.35, vy + ux * pull - uy * pull * 0.35);
        if force > 0.55 {
            hurt(w, d, i, 5.0 * force, Cause::Disaster);
        }
    });
    if d.age % 30.0 == 0.0 {
        panic(w, shot(d, d.radius * 2.2), 14.0);
    }
}

/// A ray from the sky that walks and melts the ground.
fn ray(w: &mut World, d: &mut Disaster) {
    if d.age < 14.0 {
        return;
    }
    turn(d, js::sin(d.age * 0.037 + d.seed) * 0.06);
    walk(w, d);
    let reach = (d.radius * 0.4).max(1.2);
    each_tile(w, shot(d, reach), |w, t| {
        wreck(w, d, t.i, false);
        if w.grid.is_water(t.i) {
            return;
        }
        bare(w, t.i);
        quench(w, t.i);
        if t.force > 0.3 {
            w.grid.alt[t.i] = w.grid.alt[t.i].saturating_sub(1).max(SEA_LEVEL + 2);
            w.grid.biome[t.i] = biome::LAVA as u8;
        } else {
            w.grid.biome[t.i] = biome::ASHES as u8;
        }
    });
    if let Some(i) = drawn_tile(w, d, reach + 2.5) {
        ignite(w, i);
    }
    each_creature(w, shot(d, reach + 0.6), |w, i, _| hurt(w, d, i, 120.0, Cause::Disaster));
    if d.age % 24.0 == 0.0 {
        panic(w, shot(d, reach + 9.0), 14.0);
    }
}

/// Goes after what is green, crops first, and eats until it gets tired.
fn locusts(w: &mut World, d: &mut Disaster) {
    if d.age % 16.0 == 1.0 {
        let mut best = (0.0, d.x, d.y);
        for _ in 0..18 {
            let Some(i) = drawn_tile(w, d, 26.0) else { continue };
            let crop = w.grid.building[i] as usize == building::FARM + 1;
            let food = w.grid.vegetation[i] as f64 + if crop { 400.0 } else { 0.0 };
            if w.grid.is_land(i) && food > best.0 {
                let (x, y) = w.grid.xy(i);
                best = (food, x as f64 + 0.5, y as f64 + 0.5);
            }
        }
        let (dx, dy) = (best.1 - d.x, best.2 - d.y);
        let far = js::hypot(dx, dy).max(0.5);
        (d.vx, d.vy) = (d.vx * 0.4 + dx / far * 0.09, d.vy * 0.4 + dy / far * 0.09);
    }
    walk(w, d);
    for _ in 0..js::round(d.radius * 1.4) as i32 {
        let Some(i) = drawn_tile(w, d, d.radius) else { continue };
        if w.grid.is_water(i) {
            continue;
        }
        w.grid.vegetation[i] = w.grid.vegetation[i].saturating_sub(70);
        w.grid.mark_dirty_at(i);
        if w.grid.building[i] as usize == building::FARM + 1 {
            let owner = w.grid.village[i] as i32;
            if let Some(v) = w.active_village_mut(owner) {
                v.stock[material::FOOD] = 0f64.max(v.stock[material::FOOD] - 6.0);
            }
            if w.rng.chance(0.04) {
                wreck(w, d, i, false);
            }
        }
    }
}

// -------------------------------------------------------------------------- what spreads

/// The ground splits along crooked lines and the shock runs from the middle to the edge, bringing down what it
/// meets. Halfway through there is an aftershock.
fn quake(w: &mut World, d: &mut Disaster) {
    front(w, d, |w, d, i, force| {
        if w.rng.chance(0.18 + force * 0.6) {
            wreck(w, d, i, w.grid.hue[i] % 2 == 0);
        }
        if w.rng.chance(force * 0.3) {
            let shift = w.rng.int_range(-14, 10);
            let g = &mut w.grid;
            let alt = (g.alt[i] as i32 + shift).clamp(0, 255) as u8;
            // it shakes the relief but does not move the coast
            if (alt < SEA_LEVEL) == (g.alt[i] < SEA_LEVEL) {
                g.alt[i] = alt;
                redo_biome(w, i);
            }
        }
    });
    front_beings(w, d, |w, d, i, force| {
        if w.rng.chance(0.1 + force * 0.35) {
            hurt(w, d, i, 60.0, Cause::Disaster);
        }
    });
    // four cracks, each following a line of its own
    let from = (d.age - 1.0) / d.life * d.radius;
    let to = d.age / d.life * d.radius;
    for k in 0..4 {
        let base = d.seed + k as f64 * (TAU / 4.0);
        let mut far = from;
        while far < to {
            let angle = base + js::sin(far * 0.55 + d.seed * 3.0 + k as f64 * 5.0) * 0.34;
            let (x, y) = (js::int(d.x + js::cos(angle) * far), js::int(d.y + js::sin(angle) * far));
            if w.grid.inside(x, y) {
                let i = w.grid.idx(x, y);
                if w.grid.is_land(i) {
                    wreck(w, d, i, false);
                    bare(w, i);
                    w.grid.biome[i] = biome::CRACKED_EARTH as u8;
                }
            }
            far += 0.45;
        }
    }
    if d.age == js::round(d.life * 0.6) {
        each_tile(w, shot(d, d.radius), |w, t| {
            if w.rng.chance(0.12 * t.force) {
                wreck(w, d, t.i, true);
            }
        });
    }
    if d.age == 1.0 {
        panic(w, shot(d, d.radius * 1.3), 16.0);
    }
}

/// The front runs from the middle. Low ground goes to the bottom of the sea; on the rest it takes what it finds.
fn wave(w: &mut World, d: &mut Disaster) {
    front(w, d, |w, d, i, force| {
        quench(w, i);
        if w.grid.is_water(i) {
            // ports and piers
            if w.rng.chance(0.4 * force) {
                wreck(w, d, i, false);
            }
            return;
        }
        let swallowed = (w.grid.alt[i] as f64) < SEA_LEVEL as f64 + 4.0 + 34.0 * force;
        if swallowed || w.rng.chance(0.25 + 0.6 * force) {
            wreck(w, d, i, !swallowed);
            let (x, y) = w.grid.xy(i);
            spoil(w, Shot::at(x as f64, y as f64, 0.5), 0.7);
            bare(w, i);
        }
        if swallowed {
            w.grid.alt[i] = SEA_LEVEL - 3 - (12.0 * force) as u8;
            redo_biome(w, i);
        } else {
            // what stays above is soaked, and it grows well afterwards
            w.grid.humidity[i] = w.grid.humidity[i].saturating_add(20);
        }
    });
    front_beings(w, d, |w, d, i, force| {
        if SP_DOMAIN[w.creatures.species[i] as usize] != 0 {
            return;
        }
        if w.rng.chance(0.25 + 0.65 * force) {
            w.kill(i, Cause::Drowned, None);
            d.dead += 1;
        } else {
            let (ux, uy) = away(w, shot(d, d.radius), i);
            shove(w, i, ux * 3.0, uy * 3.0);
        }
    });
    if d.age == 1.0 {
        panic(w, shot(d, d.radius * 1.4), 20.0);
    }
}

/// Opens from the middle to both ends, along a crooked line, down to the bottom.
fn chasm(w: &mut World, d: &mut Disaster) {
    let long = d.radius * 1.7;
    let (cos, sin) = (js::cos(d.seed), js::sin(d.seed));
    let (from, to) = ((d.age - 1.0) / d.life * long, d.age / d.life * long);
    let mut far = from;
    while far < to {
        for side in [-1.0, 1.0] {
            let along = far * side;
            let across = js::sin(along * 0.42 + d.seed * 7.0) * 1.7 + js::sin(along * 1.1 + d.seed) * 0.8;
            let (x, y) = (d.x + cos * along - sin * across, d.y + sin * along + cos * across);
            let wide = 0.7 + d.radius * 0.26 * (1.0 - far / long);
            let s = Shot::at(x, y, wide);
            each_creature(w, s, |w, i, _| {
                if SP_DOMAIN[w.creatures.species[i] as usize] == 0 {
                    w.kill(i, Cause::Disaster, None);
                    d.dead += 1;
                }
            });
            each_tile(w, s, |w, t| {
                wreck(w, d, t.i, false);
                bare(w, t.i);
                quench(w, t.i);
                w.grid.alt[t.i] = w.grid.alt[t.i].min(js::u8_of((SEA_LEVEL - 6) as f64 - 70.0 * t.force));
                redo_biome(w, t.i);
            });
        }
        far += 0.5;
    }
    if d.age == 1.0 {
        panic(w, shot(d, d.radius * 1.6), 14.0);
    }
}

fn freeze(w: &mut World, d: &mut Disaster) {
    front(w, d, |w, _, i, _| {
        w.grid.temp[i] = w.grid.temp[i].saturating_sub(110);
        w.grid.vegetation[i] = 0;
        quench(w, i);
        w.grid.clear_resource(i);
        redo_biome(w, i);
    });
    front_beings(w, d, |w, d, i, force| {
        // whoever was indoors escapes
        if w.creatures.shelter[i] < 0 {
            hurt(w, d, i, 30.0 + 50.0 * force, Cause::Disaster);
        }
    });
}

fn dry(w: &mut World, d: &mut Disaster) {
    front(w, d, |w, _, i, _| {
        if w.grid.is_water(i) {
            return;
        }
        w.grid.humidity[i] = 12;
        w.grid.temp[i] = w.grid.temp[i].saturating_add(40);
        w.grid.vegetation[i] = 0;
        w.grid.clear_resource(i);
        redo_biome(w, i);
    });
}

/// The ground swells for a while, and at the end the crater opens.
fn new_volcano(w: &mut World, d: &mut Disaster, last: bool) {
    if d.age % 4.0 == 0.0 {
        let reach = d.radius * (d.age / d.life).max(0.3);
        each_tile(w, shot(d, reach), |w, t| {
            let top = MOUNTAIN_LEVEL as f64 + 10.0 + 22.0 * t.force;
            let alt = w.grid.alt[t.i] as f64;
            let goal = if t.force > 0.35 { top } else { (SEA_LEVEL + 8) as f64 + (top - SEA_LEVEL as f64) * t.force };
            if alt < goal {
                w.grid.alt[t.i] = js::u8_of(goal.min(alt + 14.0));
                if t.force > 0.3 {
                    wreck(w, d, t.i, false);
                    w.grid.clear_resource(t.i);
                }
                redo_biome(w, t.i);
            }
        });
        each_creature(w, shot(d, reach * 0.6), |w, i, _| hurt(w, d, i, 8.0, Cause::Disaster));
    }
    if d.age == 1.0 {
        panic(w, shot(d, d.radius * 2.0), 18.0);
    }
    if last {
        let (x, y) = (js::int(d.x), js::int(d.y));
        if w.grid.inside(x, y) {
            let center = w.grid.idx(x, y);
            wreck(w, d, center, false);
            raise_volcano(&mut w.grid, center, 2);
            if !w.volcanoes.contains(&center) {
                w.volcanoes.push(center);
            }
            erupt_at(w, center, 22);
        }
    }
}

// -------------------------------------------------------------------------- what stays

/// Pulls everything to its middle, eats the ground under it and at the end lets go of it all at once.
fn black_hole(w: &mut World, d: &mut Disaster, last: bool) {
    let grown = (d.age / (d.life * 0.7)).min(1.0);
    let mouth = 0.8 + d.radius * 0.34 * grown;
    let s = shot(d, d.radius * 1.5);
    each_creature(w, s, |w, i, force| {
        if w.creatures.shelter[i] >= 0 {
            return;
        }
        let (ux, uy) = away(w, s, i);
        let pull = 0.04 + 0.42 * force * force;
        shove(w, i, -ux * pull - uy * pull * 0.7, -uy * pull + ux * pull * 0.7);
        let (dx, dy) = (w.creatures.x[i] as f64 - d.x, w.creatures.y[i] as f64 - d.y);
        if js::hypot(dx, dy) < mouth {
            w.kill(i, Cause::Disaster, None);
            d.dead += 1;
        }
    });
    if d.age % 2.0 == 0.0 {
        each_tile(w, shot(d, mouth), |w, t| {
            wreck(w, d, t.i, false);
            bare(w, t.i);
            quench(w, t.i);
            w.grid.alt[t.i] = w.grid.alt[t.i].saturating_sub(9);
            redo_biome(w, t.i);
        });
        // around it things come loose one at a time
        for _ in 0..js::round(d.radius * 0.5) as i32 {
            if let Some(i) = drawn_tile(w, d, d.radius * 1.2) {
                w.grid.clear_resource(i);
                if w.rng.chance(0.3) {
                    wreck(w, d, i, false);
                }
            }
        }
    }
    if last {
        let s = shot(d, d.radius * 1.4);
        each_creature(w, s, |w, i, force| {
            let (ux, uy) = away(w, s, i);
            shove(w, i, ux * 6.0 * force, uy * 6.0 * force);
            hurt(w, d, i, 90.0 * force, Cause::Disaster);
        });
        w.emit(Event::Impact { kind: d.kind, x: d.x, y: d.y, radius: d.radius });
    }
}

/// The weather goes where the wind goes, faster than the clouds do.
fn drift(w: &World, d: &mut Disaster) {
    d.x = js::clamp(d.x + w.wind_x * 2.0, 0.0, w.grid.width as f64 - 1.0);
    d.y = js::clamp(d.y + w.wind_y * 2.0, 0.0, w.grid.height as f64 - 1.0);
}

fn acid(w: &mut World, d: &mut Disaster) {
    drift(w, d);
    for _ in 0..js::round(d.radius * 1.2) as i32 {
        let Some(i) = drawn_tile(w, d, d.radius) else { continue };
        if w.grid.is_water(i) {
            continue;
        }
        w.grid.vegetation[i] = w.grid.vegetation[i].saturating_sub(24);
        w.grid.mark_dirty_at(i);
        if w.rng.chance(0.04) {
            w.grid.clear_resource(i);
        }
        if w.rng.chance(0.012) {
            wreck(w, d, i, true);
        }
    }
    if d.age % 5.0 == 0.0 {
        each_creature(w, shot(d, d.radius), |w, i, _| {
            if w.creatures.shelter[i] < 0 && SP_DOMAIN[w.creatures.species[i] as usize] != 1 {
                hurt(w, d, i, 2.6, Cause::Disaster);
            }
        });
    }
}

fn hail(w: &mut World, d: &mut Disaster) {
    drift(w, d);
    for _ in 0..js::round(d.radius * 1.2) as i32 {
        let Some(i) = drawn_tile(w, d, d.radius) else { continue };
        if w.grid.fire[i] > 0 {
            quench(w, i);
        }
        w.grid.vegetation[i] = w.grid.vegetation[i].saturating_sub(8);
        w.grid.mark_dirty_at(i);
        // it breaks the crops, not the houses
        if w.grid.building[i] as usize == building::FARM + 1 && w.rng.chance(0.08) {
            wreck(w, d, i, false);
        }
    }
    each_creature(w, shot(d, d.radius), |w, i, _| {
        if w.creatures.shelter[i] < 0 && SP_DOMAIN[w.creatures.species[i] as usize] != 1 && w.rng.chance(0.02) {
            hurt(w, d, i, 16.0, Cause::Disaster);
        }
    });
}

fn storm(w: &mut World, d: &mut Disaster) {
    drift(w, d);
    if d.age < 20.0 || !w.rng.chance(0.03 + 0.006 * d.radius) {
        return;
    }
    let Some(i) = drawn_tile(w, d, d.radius) else { return };
    let (x, y) = w.grid.xy(i);
    d.dead += lightning(w, Shot::at(x as f64 + 0.5, y as f64 + 0.5, 1.6));
    w.emit(Event::DryLightning { x, y });
}
