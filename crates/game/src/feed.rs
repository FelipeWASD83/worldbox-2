//! Copies the world of the simulation into what the drawing sees.

use sim::World;
use sim::creatures::{MARK_LEADER, MARK_SICK, MARK_SOLDIER, state};
use sim::data::{TICKS_PER_YEAR, building};

use crate::view::{Being, Boat, Bomb, CHUNK, Cloud, Disaster, Thing, View, mark};

/// What people made of the ground, as the shader reads it.
const ROAD: u8 = 1;
const TRODDEN: u8 = 2;
const TILLED: u8 = 3;

/// Brings `v` up to date. Only the chunks marked as changed are copied; the marks go on to `v.dirty`.
pub fn feed(v: &mut View, w: &mut World, world_id: u64) {
    let g = &mut w.grid;
    let fresh = v.world != world_id || v.width != g.width || v.height != g.height;
    if fresh {
        *v = View { width: g.width, height: g.height, world: world_id, ..Default::default() };
        v.base = vec![[0; 4]; g.total];
        v.extra = vec![[0; 4]; g.total];
        v.things = vec![Thing::default(); g.total];
        v.dirty = vec![true; g.dirty.len()];
        g.dirty.fill(1);
    }
    for c in 0..g.dirty.len() {
        if g.dirty[c] == 0 {
            continue;
        }
        g.dirty[c] = 0;
        v.dirty[c] = true;
        let (x0, y0) = (c % g.chunks_w * CHUNK, c / g.chunks_w * CHUNK);
        for y in y0..(y0 + CHUNK).min(g.height) {
            for x in x0..(x0 + CHUNK).min(g.width) {
                let i = y * g.width + x;
                let tree = if View::is_tree(g.resource[i]) { 255 } else { 0 };
                v.base[i] = [g.alt[i], g.biome[i], g.vegetation[i], g.temp[i]];
                let used = match usize::try_from(g.occupancy[i]).ok().and_then(|at| g.building.get(at)) {
                    _ if g.road[i] != 0 => ROAD,
                    Some(&k) if k as usize == building::FARM + 1 => TILLED,
                    Some(&k) if k != 0 && k as usize != building::VOLCANO + 1 => TRODDEN,
                    _ => 0,
                };
                v.extra[i] = [g.fire[i], used, tree, g.hue[i]];
                v.things[i] = Thing { building: g.building[i], finish: g.finish[i], resource: g.resource[i], amount: g.resource_amount[i] };
            }
        }
    }
    if v.territory.len() == g.territory.len() {
        v.territory.copy_from_slice(&g.territory);
    } else {
        v.territory = g.territory.clone();
    }

    // Where each one was before, by its slot: a slot that changed owner starts where it is.
    let steps = w.tick - v.tick as i64;
    let old = if fresh || !(0..=8).contains(&steps) { Vec::new() } else { std::mem::take(&mut v.beings) };
    let mut old = old.iter().peekable();
    let c = &w.creatures;
    v.beings = (0..c.limit())
        .filter(|&i| c.is_alive(i) && c.shelter[i] < 0)
        .map(|i| {
            let (x, y) = (c.x[i], c.y[i]);
            while old.next_if(|b| b.slot < i as u32).is_some() {}
            let from = old.next_if(|b| b.slot == i as u32 && b.generation == c.generation[i]).map_or([x, y], |b| [b.x, b.y]);
            let from = if (from[0] - x).abs() + (from[1] - y).abs() > 6.0 { [x, y] } else { from };
            let mut marks = 0;
            let mut set = |on: bool, bit: u8| marks |= if on { bit } else { 0 };
            set(c.marks[i] & MARK_SICK != 0, mark::SICK);
            set(c.marks[i] & MARK_SOLDIER != 0, mark::SOLDIER);
            set(c.state[i] == state::FLEEING, mark::FLEEING);
            set(c.state[i] == state::ATTACKING, mark::FIGHTING);
            set(c.state[i] == state::SLEEPING, mark::ASLEEP);
            set(c.state[i] == state::WORKING, mark::WORKING);
            set(c.marks[i] & MARK_LEADER != 0, mark::LEADER);
            set((from[0] - x).abs() + (from[1] - y).abs() > 0.002 || (fresh && !matches!(c.state[i], state::IDLE | state::SLEEPING)), mark::WALKING);
            Being { slot: i as u32, generation: c.generation[i], x, y, from, species: c.species[i], right: c.dir[i] == 1, marks, weapon: c.weapon[i], shield: c.shield[i], armour: c.armor[i], realm: c.realm[i], trade: c.profession(i) }
        })
        .collect();

    v.clouds = w
        .clouds
        .iter()
        .map(|c| {
            Cloud { x: c.x as f32, y: c.y as f32, radius: c.radius as f32, kind: c.kind, strength: c.strength as f32, seed: ((c.life * 0.137 + c.radius * 1.71) % 1.0) as f32 }
        })
        .collect();
    v.boats = w.boats.iter().map(|b| Boat { x: b.x as f32, y: b.y as f32, kind: b.kind, right: b.dir > 0 }).collect();
    v.bombs = w.bombs.iter().map(|b| Bomb { x: b.x as f32, y: b.y as f32, z: b.z as f32 }).collect();
    v.disasters = w
        .disasters
        .iter()
        .map(|d| Disaster { kind: d.kind, x: d.x as f32, y: d.y as f32, vx: d.vx as f32, vy: d.vy as f32, radius: d.radius as f32, age: d.age as f32, life: d.life as f32, seed: d.seed as f32 })
        .collect();
    v.volcanoes = w.volcanoes.iter().map(|&i| [(i % w.grid.width) as f32, (i / w.grid.width) as f32]).collect();
    v.realms = w.realms.iter().map(|r| [(r.color >> 16) as u8, (r.color >> 8) as u8, r.color as u8]).collect();
    v.wind = [w.wind_x as f32, w.wind_y as f32];
    v.snow_line = w.snow_line as f32;
    v.year = (w.tick % TICKS_PER_YEAR) as f32 / TICKS_PER_YEAR as f32;
    v.tick = w.tick as u64;
}
