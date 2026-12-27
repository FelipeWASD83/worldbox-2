//! Vegetation growing, animals grazing and fire spreading.
//!
//! The growth sweeps the map in bands: each tick a few rows, so no tick pays for the whole map.

use crate::balance as bal;
use crate::creatures::state;
use crate::data::*;
use crate::events::Event;
use crate::generation::water_factor;
use crate::generation::biome_for;
use crate::grid::Grid;
use crate::js;
use crate::systems::seasons::{self, by_season, season_of, under_snow};
use crate::systems::urbanism::{building_anchor, knock_down};
use crate::world::{FAMILY_FOOD, FAMILY_STONE, FAMILY_WOOD, World};

const BANDS: usize = 12;

/// The three families the ground is measured in: all metals count as stone, since they take the same space.
fn family(resource: u8) -> usize {
    match RES_MATERIAL[resource as usize - 1] {
        material::WOOD => FAMILY_WOOD,
        material::FOOD => FAMILY_FOOD,
        _ => FAMILY_STONE,
    }
}

pub fn run(w: &mut World) {
    census_of_the_ground(w);
    grow(w);
    graze(w);
    burn(w);
    if w.summer_lightning && season_of(w.tick) == seasons::SUMMER && w.tick % bal::SUMMER_FIRE_INTERVAL == 0 {
        summer_fire(w);
    }
    cool_lava(w);
    clear_ruins(w);
}

/// Counts what covers the ground and says which families are already full. Without a cap the regrowth closes
/// every clearing, and a world left running became a carpet of trees and stones.
fn census_of_the_ground(w: &mut World) {
    if w.tick % bal::GROUND_CENSUS_INTERVAL != 0 {
        return;
    }
    let g = &w.grid;
    let mut land = 0;
    let mut count = [0; 3];
    for i in 0..g.total {
        if g.is_land(i) {
            land += 1;
            if g.resource[i] != 0 {
                count[family(g.resource[i])] += 1;
            }
        }
    }
    if land == 0 {
        return;
    }
    for f in 0..3 {
        w.ground_full[f] = count[f] as f64 / land as f64 >= bal::GROUND_CAP[f];
    }
}

/// The tiles of the slice due now, for what has no hurry and sweeps an eighth of the map at a time.
fn slice(w: &World, interval: i64) -> std::ops::Range<usize> {
    if w.tick % interval != 0 {
        return 0..0;
    }
    let step = w.grid.total.div_ceil(8);
    let start = (w.tick / interval) as usize % 8 * step;
    start..w.grid.total.min(start + step)
}

/// Lava cools into dark rock. Without it a volcano ends the map: each bomb left a tile lit forever.
fn cool_lava(w: &mut World) {
    for i in slice(w, bal::LAVA_COOL_INTERVAL) {
        if w.grid.biome[i] as usize == biome::LAVA && w.rng.chance(bal::LAVA_COOL_CHANCE) {
            w.grid.biome[i] = biome::VOLCANO as u8;
            w.grid.vegetation[i] = 0;
            w.grid.mark_dirty_at(i);
        }
    }
}

/// Old ruins crumble and the grass comes back.
fn clear_ruins(w: &mut World) {
    for i in slice(w, bal::RUINS_INTERVAL) {
        if w.grid.building[i] as usize == building::RUIN + 1 && w.rng.chance(bal::RUIN_CRUMBLE_CHANCE) {
            knock_down(&mut w.grid, i, false);
            w.grid.vegetation[i] = 40;
        }
    }
}

fn grow(w: &mut World) {
    let season = by_season(w.tick, &bal::SEASON_VEGETATION);
    let snow_line = w.snow_line;
    let with_snow = snow_line > bal::SNOW_TEMPERATURE;
    let g = &mut w.grid;
    let rows = g.height.div_ceil(BANDS);
    let y0 = w.tick as usize % BANDS * rows;
    let y1 = g.height.min(y0 + rows);
    let gain = bal::VEGETATION_GROWTH * BANDS as f64 * season;

    for y in y0..y1 {
        for x in 0..g.width {
            let i = y * g.width + x;
            if g.fire[i] > 0 {
                continue;
            }
            let fertility = BIOME_FERTILITY[g.biome[i] as usize] as f64;
            if fertility <= 0.0 || with_snow && under_snow(snow_line, g.temp[i], g.biome[i]) {
                continue;
            }
            let cap = fertility * 255.0;
            let before = g.vegetation[i];
            // Burnt ground heals once the grass is back, each tile at its own time. It used to stay ashes for
            // good, and an old world ended up dark brown.
            if g.biome[i] as usize == biome::ASHES && before as f64 >= cap * (0.4 + g.hue[i] as f64 / 430.0) {
                g.biome[i] = biome_for(g.alt[i] as i32, g.temp[i] as i32, g.humidity[i] as i32) as u8;
                g.mark_dirty(x as i32, y as i32);
                continue;
            }
            if before as f64 >= cap {
                continue;
            }
            g.vegetation[i] = js::u8_of(cap.min(before as f64 + gain * fertility));
            // the chunk is only dirty when the color visibly changes
            if g.vegetation[i] >> 4 != before >> 4 {
                g.mark_dirty(x as i32, y as i32);
            }
        }
    }

    // trees and bushes fill up again; ore does not
    for y in y0..y1 {
        for x in 0..g.width {
            let i = y * g.width + x;
            let r = g.resource[i] as usize;
            if r == 0 || RES_REGROW[r - 1] <= 0.0 {
                continue;
            }
            let (before, cap) = (g.resource_amount[i], RES_AMOUNT[r - 1]);
            if before >= cap || with_snow && under_snow(snow_line, g.temp[i], g.biome[i]) {
                continue;
            }
            let grown = before as f64 + RES_REGROW[r - 1] as f64 * BANDS as f64 * season;
            g.resource_amount[i] = js::u8_of(grown.min(cap as f64));
            if g.resource_amount[i] >> 3 != before >> 3 {
                g.mark_dirty(x as i32, y as i32);
            }
        }
    }
    sprout(w, y0, y1, season, with_snow);
}

/// The woods come back: an empty tile of a biome that has trees may sprout, slowly, while there is a plant
/// nearby to seed it. A clearing in a forest closes; a desert does not become a wood.
fn sprout(w: &mut World, y0: usize, y1: usize, season: f64, with_snow: bool) {
    let World { grid: g, rng, ground_full: full, snow_line, .. } = w;
    if full[FAMILY_WOOD] && full[FAMILY_FOOD] {
        return;
    }
    let chance = bal::SPROUT_CHANCE * season;
    for y in y0..y1 {
        for x in 0..g.width {
            let i = y * g.width + x;
            if g.resource[i] != 0 || g.building[i] != 0 || g.occupancy[i] != -1 || g.road[i] == 1 || g.fire[i] > 0 {
                continue;
            }
            if !g.is_land(i) || g.is_mountain(i) {
                continue;
            }
            // relative to what the biome can have: with a fixed number savanna, tundra and burnt ground never
            // reached it, exactly where the woods had to come back
            if (g.vegetation[i] as f64) < BIOME_FERTILITY[g.biome[i] as usize] as f64 * 255.0 * 0.55 {
                continue;
            }
            if !rng.chance(chance) || with_snow && under_snow(*snow_line, g.temp[i], g.biome[i]) {
                continue;
            }
            // It comes back first where there is water, or the river basins drawn at the start would fade away.
            let (x, y) = (x as i32, y as i32);
            let near = water_factor(fresh_water_distance(g, x, y), 999.0);
            if !rng.chance((near / bal::SPROUT_NEAR_WATER).min(1.0)) {
                continue;
            }
            let seed = g.neighbors8(x, y).as_slice().iter().map(|k| g.resource[*k as usize]).find(|&r| {
                r != 0
                    && family(r) != FAMILY_STONE
                    && !full[family(r)]
                    // and it has to suit this ground: a bush at the border was enough for palms in the snow
                    && resource_accepts_biome(r as usize - 1, g.biome[i] as usize)
            });
            let Some(seed) = seed else { continue };
            g.resource[i] = seed;
            g.resource_amount[i] = js::u8_of(js::round(RES_AMOUNT[seed as usize - 1] as f64 * 0.25));
            g.mark_dirty(x, y);
        }
    }
}

/// How far the sprouting looks for fresh water.
const PROBE: i32 = 12;

/// Distance to the nearest river or lake, in growing rings. Keeping a distance map up to date at every flood
/// would be dear and fragile for what this solves.
fn fresh_water_distance(g: &Grid, cx: i32, cy: i32) -> f64 {
    for r in 1..=PROBE {
        let (x0, x1) = ((cx - r).max(0), (cx + r).min(g.width as i32 - 1));
        let (y0, y1) = ((cy - r).max(0), (cy + r).min(g.height as i32 - 1));
        for y in y0..=y1 {
            // only the edge of the ring
            let step = if y == cy - r || y == cy + r { 1 } else { (x1 - x0).max(1) };
            for x in (x0..=x1).step_by(step as usize) {
                if matches!(g.biome[g.idx(x, y)] as usize, biome::RIVER | biome::LAKE) {
                    return r as f64;
                }
            }
        }
    }
    PROBE as f64 * 2.0
}

/// Whoever reached plant food helps itself. Fruit first: it feeds much more than grass.
fn graze(w: &mut World) {
    let World { creatures: c, grid: g, villages, .. } = w;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || !matches!(c.state[i], state::SEEKING_FOOD | state::WORKING) {
            continue;
        }
        let working = c.state[i] == state::WORKING;
        let (tx, ty) = c.tile(i);
        if !g.inside(tx, ty) {
            continue;
        }
        // Whoever went out to work only fills the load with what was asked (noted in `load_material`).
        // Without this the woodcutter picked grass on the way and the village never got any wood.
        if working {
            let home = usize::try_from(c.village[i]).ok().and_then(|v| villages.get(v));
            if !home.is_some_and(|v| v.active) || c.load_material[i] as usize != material::FOOD {
                continue;
            }
        }

        let t = g.idx(tx, ty);
        let r = g.resource[t] as usize;
        let food;
        if r != 0 && RES_FOOD[r - 1] == 1 && g.resource_amount[t] > 3 {
            let taken = g.harvest(t, bal::FRUIT_PER_MEAL);
            food = (taken / bal::FRUIT_PER_MEAL) * bal::FRUIT_SATES;
        } else if g.vegetation[t] >= 30 {
            let eaten = (g.vegetation[t] as f64).min(bal::GRASS_EATEN);
            g.vegetation[t] = js::u8_of(g.vegetation[t] as f64 - eaten);
            g.mark_dirty(tx, ty);
            food = (eaten / bal::GRASS_EATEN) * bal::GRASS_SATES;
        } else {
            continue;
        }

        let hunger = c.hunger[i] as f64;
        if working {
            // the worker keeps most of it for the village
            c.load[i] = (c.load[i] as f64 + (food / bal::GRASS_SATES) * bal::WORK_LOAD) as f32;
            c.hunger[i] = 0f64.max(hunger - 8.0) as f32;
        } else {
            c.hunger[i] = 0f64.max(hunger - food) as f32;
            c.state[i] = state::WANDERING;
        }
        c.dest_x[i] = -1;
    }
}

/// Fire spreading and going out.
fn burn(w: &mut World) {
    if w.flames.is_empty() {
        return;
    }
    let spread = bal::FIRE_SPREAD * by_season(w.tick, &bal::SEASON_FIRE);
    let mut light = std::mem::take(&mut w.scratch);
    light.clear();
    {
        let World { grid: g, flames, rng, villages, .. } = &mut *w;
        for slot in 0..flames.slots() {
            let Some(i) = flames.at(slot) else { continue };
            // a village with a well has a line of buckets
            let well = usize::try_from(g.village[i])
                .ok()
                .and_then(|v| villages.get(v))
                .is_some_and(|v| v.active && v.buildings[building::WELL] > 0);
            // a byte: taking 3 from a flame at 1 wrapped to 254 and the well made the fire last longer
            g.fire[i] = g.fire[i].saturating_sub(if well { bal::WELL_FIRE_BURNS_OUT as u8 } else { 1 });
            g.mark_dirty_at(i);

            if g.fire[i] == 0 {
                flames.remove(i);
                g.vegetation[i] = 0;
                // a burnt tree is gone; stone and ore stay
                if g.resource[i] != 0 && RES_FLAMMABLE[g.resource[i] as usize - 1] == 1 {
                    g.clear_resource(i);
                }
                if BIOME_FERTILITY[g.biome[i] as usize] as f64 > 0.3 {
                    g.biome[i] = biome::ASHES as u8;
                }
                if let Some(anchor) = building_anchor(g, i) {
                    knock_down(g, anchor, true);
                }
                continue;
            }

            // it consumes what feeds it, or the same tile would burn forever
            g.vegetation[i] = g.vegetation[i].saturating_sub(12);

            let (x, y) = g.xy(i);
            for &j in g.neighbors8(x, y).as_slice() {
                if g.fire[j as usize] > 0 {
                    continue;
                }
                let chance = fuel(g, j as usize) * spread * if well { bal::WELL_FIRE_SPREAD } else { 1.0 };
                if chance > 0.0 && rng.chance(chance) {
                    light.push(j);
                }
            }
        }
        flames.compact();
    }
    for &i in &light {
        if w.flames.len() > 6000 {
            break; // safety ceiling
        }
        ignite(w, i as usize);
    }
    w.scratch = light;
}

/// How much there is to burn on the tile, 0 to 1. When the biome alone was enough, the fire crossed bare
/// ground as if it were woods and one lightning consumed a third of the world.
fn fuel(g: &Grid, i: usize) -> f64 {
    if g.is_water(i) {
        return 0.0;
    }
    let of_biome = BIOME_FLAMMABLE[g.biome[i] as usize] as f64;
    if of_biome <= 0.0 {
        return 0.0;
    }
    let mut f = 0.0;
    if g.vegetation[i] > 55 {
        f += (g.vegetation[i] as f64 - 55.0) / 200.0;
    }
    if g.resource[i] != 0 && RES_FLAMMABLE[g.resource[i] as usize - 1] == 1 {
        f += 0.6;
    }
    if building_anchor(g, i).is_some() {
        f += 0.5;
    }
    f.min(1.0) * of_biome
}

/// Sets a tile on fire, if it can burn.
pub fn ignite(w: &mut World, i: usize) {
    let g = &mut w.grid;
    if g.fire[i] > 0 || fuel(g, i) <= 0.0 {
        return;
    }
    g.fire[i] = bal::FIRE_DURATION as u8;
    w.flames.add(i);
    g.mark_dirty_at(i);
    let (x, y) = g.xy(i);
    w.emit(Event::FireStarted { x, y });
}

/// The dry lightning of the summer: lights the first of a few drawn tiles that is hot, dry and has something
/// to burn. The summer of a cold wet world passes without a fire, as it should.
pub fn summer_fire(w: &mut World) {
    if !w.rng.chance(bal::SUMMER_FIRE_CHANCE) {
        return;
    }
    for _ in 0..12 {
        let i = w.rng.int(w.grid.total);
        let g = &w.grid;
        if !g.is_land(i)
            || (g.temp[i] as f64) < bal::SUMMER_FIRE_TEMPERATURE
            || g.humidity[i] as f64 > bal::SUMMER_FIRE_HUMIDITY
            || g.vegetation[i] < 90
        {
            continue;
        }
        ignite(w, i);
        if w.grid.fire[i] > 0 {
            let (x, y) = w.grid.xy(i);
            w.emit(Event::DryLightning { x, y });
            return;
        }
    }
}
