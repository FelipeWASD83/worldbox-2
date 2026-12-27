//! Making a world: terrain, climate, biomes, resources, wildlife and the first realms.

use crate::balance as bal;
use crate::data::*;
use crate::events::Origin;
use crate::grid::{Grid, MOUNTAIN_LEVEL, SEA_LEVEL};
use crate::js;
use crate::noise::Noise;
use crate::rivers;
use crate::rng::Rng;
use crate::systems::weather::fill_sky;
use crate::world::{MAP_SIZES, MapSize, World};
use std::f64::consts::PI;

/// How the lands are laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    /// A few lands of different sizes, far from each other.
    #[default]
    Continents,
    /// One land for everybody.
    Pangea,
    Archipelago,
    /// Land all around a sea.
    InnerSea,
    /// Two lands and a strait.
    TwoLands,
}

pub const SHAPES: [Shape; 5] = [Shape::Continents, Shape::Pangea, Shape::Archipelago, Shape::InnerSea, Shape::TwoLands];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub shape: Shape,
    /// Share of the map that is dry land, 0 to 1.
    pub land: f64,
    /// Rain that feeds the rivers. 1 is the default, 0 leaves the map almost dry.
    pub rivers: f64,
    pub wildlife: f64,
    /// Realms at the start. 0 is a virgin world.
    pub civilizations: usize,
    /// Rare species receive newcomers from outside.
    pub migration: bool,
    /// 0 is gentle ground, 1 is full of ranges.
    pub mountains: f64,
    /// 0 is a single continent, 1 an archipelago. Low by default: on islands the peoples never meet.
    pub islands: f64,
    /// -1 frozen, 0 temperate, 1 scorching.
    pub climate: f64,
    /// 0 desert, 1 very wet.
    pub humidity: f64,
    /// Multiplies ore and forest.
    pub richness: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            shape: Shape::Continents,
            land: 0.4,
            rivers: 1.0,
            wildlife: 1.0,
            civilizations: 4,
            migration: true,
            mountains: 0.3,
            islands: 0.15,
            climate: 0.0,
            humidity: 0.5,
            richness: 1.0,
        }
    }
}

/// The size by id (`pequeno`, `medio`...), or the medium one.
pub fn size_by_id(id: &str) -> MapSize {
    MAP_SIZES.into_iter().find(|s| s.id == id).unwrap_or(MAP_SIZES[1])
}

/// A whole new world, ready to run.
pub fn new_world(size: MapSize, seed: &str, options: &Options) -> World {
    let mut w = World::new(size, seed);
    w.migration = options.migration;
    generate_terrain(&mut w, options);
    populate(&mut w, options);
    w.recompute_stats();
    w
}

/// A seed one can read aloud. `entropy` comes from the caller (the clock, for instance).
pub fn random_seed(entropy: u64) -> String {
    const SYLLABLES: [&str; 12] = ["ka", "mor", "ith", "la", "ven", "dro", "sun", "gar", "nel", "tor", "ys", "bra"];
    let mut rng = Rng::from_u32((entropy ^ (entropy >> 32)) as u32);
    let n = 3 + rng.int(2);
    (0..n).map(|_| *rng.pick(&SYLLABLES)).collect()
}

/// How far above the sea the coast is still beach. With 3 it was a thread of sand that vanished in the zoom.
const BEACH_BAND: i32 = 8;

/// The biome of a tile. The terrain brush of the player uses the same table.
pub fn biome_for(alt: i32, temp: i32, humidity: i32) -> usize {
    const SEA: i32 = SEA_LEVEL as i32;
    if alt < SEA {
        // sea that freezes at the cold ends
        return match alt {
            _ if temp < 30 => biome::ICE,
            _ if alt < SEA - 34 => biome::DEEP_OCEAN,
            _ if alt < SEA - 12 => biome::OCEAN,
            _ => biome::SHALLOWS,
        };
    }
    if alt >= 238 {
        return biome::PEAK;
    }
    if alt >= MOUNTAIN_LEVEL as i32 {
        return biome::MOUNTAIN;
    }
    if alt < SEA + BEACH_BAND {
        return if temp > 165 && humidity > 190 { biome::MANGROVE } else { biome::BEACH };
    }
    if humidity > 205 && alt < SEA + 14 && temp > 105 {
        return biome::SWAMP;
    }
    if temp > 178 && humidity > 100 && humidity < 112 {
        return biome::OASIS;
    }
    if temp < 58 {
        return if humidity > 118 { biome::SNOW } else { biome::TUNDRA };
    }
    if temp < 96 {
        return if humidity > 112 { biome::TAIGA } else { biome::TUNDRA };
    }
    if temp < 152 {
        return match humidity {
            201.. => biome::FERTILE_FIELD,
            153.. => biome::FOREST,
            93.. => biome::PLAINS,
            _ => biome::SAVANNA,
        };
    }
    if temp < 198 {
        return match humidity {
            193.. => biome::JUNGLE,
            149.. => biome::FOREST,
            107.. => biome::PLAINS,
            69.. => biome::SAVANNA,
            _ => biome::DESERT,
        };
    }
    match humidity {
        199.. => biome::JUNGLE,
        113.. => biome::SAVANNA,
        // dry and scorching cracks the ground
        ..40 => biome::CRACKED_EARTH,
        _ => biome::DESERT,
    }
}

const FRESH_WATER_REACH: f64 = 24.0;
/// Much smaller: salt water waters nothing.
const SEA_REACH: f64 = 10.0;
/// These three were set so the mean of the factor over dry land is about 1: the idea is to move the woods to
/// the water, not to make more of them.
const PLANTS_IN_DRY: f64 = 0.4;
const FRESH_WATER_GAIN: f64 = 1.05;
const SEA_GAIN: f64 = 0.2;

/// How much a point favors trees and bushes for the water it has near. The same curve serves the making of
/// the world and the regrowth of the woods.
pub fn water_factor(fresh_distance: f64, sea_distance: f64) -> f64 {
    let fresh = 0f64.max(1.0 - fresh_distance / FRESH_WATER_REACH);
    let sea = 0f64.max(1.0 - sea_distance / SEA_REACH);
    // squared: falls fast near the bank and slowly far away, as a riverside wood does
    PLANTS_IN_DRY + fresh * fresh * FRESH_WATER_GAIN + sea * sea * SEA_GAIN
}

fn byte(v: f64) -> u8 {
    js::clamp(js::round(v), 0.0, 255.0) as u8
}

/// Where the lands of a world are, before the noise bites their coasts.
struct Lands {
    /// Center, half axes, and the sine and cosine of the lean. All in shares of the height of the map.
    blobs: Vec<[f64; 6]>,
    /// How much they weigh next to the noise.
    weight: f64,
    /// A sea in the middle.
    hollow: bool,
}

impl Lands {
    fn draw(rng: &mut Rng, op: &Options, ratio: f64) -> Lands {
        let mut blobs = Vec::new();
        let mut put = |rng: &mut Rng, x: f64, y: f64, big: f64, long: f64| {
            let lean = rng.range(0.0, PI);
            blobs.push([x, y, big * long, big / long, js::sin(lean), js::cos(lean)]);
        };
        match op.shape {
            Shape::Continents => {
                // Far from one another, each with its own size and lean. Trying a few places for each and keeping the
                // loneliest spreads them without a grid.
                let count = 3 + rng.int(4);
                let mut centers: Vec<(f64, f64)> = Vec::new();
                for n in 0..count {
                    let mut best = (0.0, 0.0);
                    let mut room = -1.0;
                    for _ in 0..12 {
                        let (x, y) = (rng.range(0.16, ratio - 0.16), rng.range(0.16, 0.84));
                        let near = centers.iter().map(|c| js::hypot(c.0 - x, c.1 - y)).fold(9.0, f64::min);
                        if near > room {
                            (room, best) = (near, (x, y));
                        }
                    }
                    centers.push(best);
                    let big = if n == 0 { rng.range(0.40, 0.52) } else { rng.range(0.20, 0.40) };
                    let long = rng.range(1.0, 1.5);
                    put(rng, best.0, best.1, big, long);
                }
            }
            Shape::Pangea => {
                let (x, y) = (ratio * rng.range(0.44, 0.56), rng.range(0.44, 0.56));
                put(rng, x, y, 0.5, 1.3);
                for _ in 0..4 {
                    let (dx, dy) = (rng.range(-0.6, 0.6), rng.range(-0.3, 0.3));
                    let big = rng.range(0.2, 0.36);
                    put(rng, x + dx, y + dy, big, 1.2);
                }
            }
            Shape::Archipelago => {
                for _ in 0..26 {
                    let (x, y, big, long) = (rng.range(0.1, ratio - 0.1), rng.range(0.1, 0.9), rng.range(0.07, 0.17), rng.range(1.0, 1.6));
                    put(rng, x, y, big, long);
                }
            }
            Shape::InnerSea => {}
            Shape::TwoLands => {
                for side in [0.25, 0.75] {
                    let (x, y, big, long) = (ratio * (side + rng.range(-0.03, 0.03)), rng.range(0.42, 0.58), rng.range(0.44, 0.52), rng.range(1.0, 1.25));
                    put(rng, x, y, big, long);
                }
            }
        }
        let weight = match op.shape {
            // the more islands are asked for, the less there is of a continent
            Shape::Continents => 0.62 * (1.0 - op.islands * 0.85),
            Shape::Archipelago => 0.6,
            Shape::InnerSea => 0.62,
            _ => 0.9 - op.islands * 0.4,
        };
        Lands { blobs, weight, hollow: op.shape == Shape::InnerSea }
    }

    /// From -1, open sea, to 1, the heart of a land. In shares of the height of the map.
    fn at(&self, x: f64, y: f64, ratio: f64) -> f64 {
        if self.hollow {
            let d = js::hypot((x - ratio * 0.5) / ratio * 2.0, (y - 0.5) * 2.0);
            return 0.75 - ((d - 0.66) / 0.40).powi(2).min(2.0);
        }
        let mut best = -1f64;
        for [cx, cy, a, b, sin, cos] in &self.blobs {
            let (dx, dy) = (x - cx, y - cy);
            let (u, v) = ((dx * cos + dy * sin) / a, (dy * cos - dx * sin) / b);
            best = best.max(1.0 - js::hypot(u, v));
        }
        best
    }
}

/// One value for each tile, worked out by a few threads. `f` only looks at the tile, so the order does not matter.
fn by_rows<T: Send + Clone + Default>(width: usize, height: usize, f: impl Fn(usize, usize) -> T + Sync) -> Vec<T> {
    let mut out = vec![T::default(); width * height];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 8);
    let band = height.div_ceil(threads);
    std::thread::scope(|s| {
        for (n, rows) in out.chunks_mut(band * width).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (k, v) in rows.iter_mut().enumerate() {
                    *v = f(k % width, n * band + k / width);
                }
            });
        }
    });
    out
}

/// Terrain, climate and biomes. Puts no creatures.
pub fn generate_terrain(w: &mut World, op: &Options) {
    let g = &mut w.grid;
    let (width, height) = (g.width, g.height);
    let mut rng = Rng::from_text(&w.seed);
    let height_noise = Noise::new(rng.u32());
    let continent_noise = Noise::new(rng.u32());
    let ridge_noise = Noise::new(rng.u32());
    let humidity_noise = Noise::new(rng.u32());
    let temp_noise = Noise::new(rng.u32());
    let warp_noise = Noise::new(rng.u32());

    let (fw, fh) = (width as f64, height as f64);
    let ratio = fw / fh;
    let islands = if op.shape == Shape::Archipelago { op.islands.max(0.7) } else { op.islands };
    // an archipelago is noise of higher frequency: many small pieces
    let scale = (3.2 + islands * 5.5) / fw.max(fh);
    // A planet is not a medium map seen through a magnifying glass: it gets bays and capes of its own size.
    let extra = js::round((fw / 420.0).log2()).max(0.0) as u32;
    let lands = Lands::draw(&mut rng, op, ratio);
    // Each world has its own wind, and the ranges keep the rain on the side it comes from.
    let angle = rng.f() * PI * 2.0;
    let (wind_x, wind_y) = (js::cos(angle), js::sin(angle));
    let equator = rng.range(-0.12, 0.12);

    // how far a tile is from the end of the world, in heights of the map
    let to_edge = |x: f64, y: f64| x.min(fw - 1.0 - x).min(y.min(fh - 1.0 - y)) / fh;

    // ---- 1. raw height
    let raw = by_rows(width, height, |x, y| {
            let (fx, fy) = (x as f64, y as f64);
            let (nx, ny) = (fx * scale, fy * scale);
            // the coordinates themselves are bent, so coasts curl into gulfs and peninsulas
            let bend_x = warp_noise.fbm(nx * 0.9 + 11.0, ny * 0.9 + 5.0, 3, 0.5, 2.0);
            let bend_y = warp_noise.fbm(nx * 0.9 + 90.0, ny * 0.9 + 61.0, 3, 0.5, 2.0);
            let (mx, my) = (nx + bend_x * 0.55, ny + bend_y * 0.55);
            let detail = height_noise.fbm(mx * 2.2, my * 2.2, 5 + extra, 0.52, 2.0);
            let continent = continent_noise.fbm(mx * 0.7 + 50.0, my * 0.7 + 50.0, 3, 0.55, 2.0);
            let (px, py) = (fx / fh + bend_x * 0.13, fy / fh + bend_y * 0.13);
            let mut h = lands.at(px, py, ratio).max(-0.55) * lands.weight;
            h += continent * (0.62 - islands * 0.3) + detail * (0.40 + islands * 0.3);
            // Only the last strip sinks, and by a line that wanders: the lands end in water without the sea drawing a
            // rectangle around them.
            let reach = 0.085 + (bend_x + bend_y) * 0.09;
            let border = js::clamp(to_edge(fx, fy) / reach.max(0.03), 0.0, 1.0);
            h -= (1.0 - border) * (1.0 - border) * 1.1;
            h as f32
    });

    // ---- 2. sea level from the share of land
    let mut samples: Vec<f32> = (0..4096).map(|_| raw[rng.int(g.total)]).collect();
    samples.sort_unstable_by(f32::total_cmp);
    let threshold = samples[((1.0 - op.land) * 4095.0).floor() as usize] as f64;

    // ---- 3. normalize and raise the ranges
    let highest = raw.iter().fold(0.0001f64, |m, h| m.max(*h as f64 - threshold));
    // The floor of the sea is what most of the deep water has. Measured by the deepest point, one hole of the border
    // left the whole ocean looking shallow.
    let lowest = (threshold - samples[(0.16 * 4095.0) as usize] as f64).max(0.05);
    let sea = SEA_LEVEL as f64;
    let heights = by_rows(width, height, |x, y| {
            let d = raw[y * width + x] as f64 - threshold;
            let alt = if d >= 0.0 {
                let (nx, ny) = (x as f64 * scale, y as f64 * scale);
                let mut t = d / highest;
                // Ridges only where there is land already, and in chains: a mask leaves wide plains between them.
                let ridge = ridge_noise.ridges(nx * 2.6 + 20.0, ny * 2.6 + 20.0, 4 + extra.min(2));
                let chain = ridge_noise.ridges(nx * 0.85 + 140.0, ny * 0.85 + 80.0, 2);
                let mask = js::clamp((chain - 0.62 + op.mountains * 0.25) / 0.22, 0.0, 1.0);
                // the coast does not climb at once
                let inland = js::clamp(t * 5.0, 0.0, 1.0);
                t = t * (0.62 - op.mountains * 0.2) + ridge * mask * inland * (0.10 + op.mountains * 0.95) * (0.45 + t);
                t = 1f64.min(t);
                // Small bumps, so the rivers wander instead of running straight down a perfect ramp.
                let bumps = height_noise.fbm(x as f64 / 11.0, y as f64 / 11.0, 2, 0.5, 2.3);
                sea + t * (255.0 - sea) + bumps * 5.0 * inland
            } else {
                // Towards the end of the world it gets shallow again: the deepest water is out in the open sea, and not
                // in a dark frame around the map.
                let (nx, ny) = (x as f64 * scale, y as f64 * scale);
                let swell = continent_noise.fbm(nx * 2.4 + 210.0, ny * 2.4 + 170.0, 3 + extra, 0.55, 2.0);
                let shelf = js::clamp((to_edge(x as f64, y as f64) + swell * 0.24) / 0.2, 0.0, 1.0);
                let t = 1f64.min(d / -lowest) * (0.2 + 0.8 * shelf) * (0.86 + swell * 0.4);
                sea - 1.0 - js::clamp(t, 0.0, 1.0) * (sea - 1.0)
            };
            byte(alt)
    });
    g.alt.copy_from_slice(&heights);

    // ---- 4 and 5. distance to water, temperature and humidity
    let water_distance = distance_to(g, |g, i| g.is_water(i));
    // The beach is a strip of the same width in every map size. By height alone, the gentle coasts of a planet were
    // sand for a whole village inland.
    for i in 0..g.total {
        if g.is_land(i) {
            let from_sea = (water_distance[i] - 3) as f64 + (warp_noise.at((i % width) as f64 / 7.0, (i / width) as f64 / 7.0)) * 3.0;
            g.alt[i] = g.alt[i].max(byte(sea + js::clamp(from_sea * 2.2, 0.0, (BEACH_BAND + 3) as f64)));
        }
    }
    // the breath of the sea reaches farther in a bigger world
    let sea_breath = 26.0 * (fw / 384.0).max(1.0).sqrt();
    let climate = by_rows(width, height, |x, y| {
            let i = y * width + x;
            let (nx, ny) = (x as f64 * scale, y as f64 * scale);
            // the bands of climate wander too, and the equator is not always in the middle
            let bend = temp_noise.fbm(nx * 0.8 + 300.0, ny * 0.8 + 300.0, 4 + extra, 0.5, 2.0);
            let latitude = js::clamp(((y as f64 / (fh - 1.0) - 0.5) * 2.0 + equator).abs() + bend * 0.42, 0.0, 1.15);
            let mut t = 1.0 - latitude;
            t = t * 0.86 + (temp_noise.fbm(nx * 2.2 + 30.0, ny * 2.2 + 30.0, 3, 0.5, 2.0) * 0.5 + 0.5) * 0.14;
            let above = 0f64.max(g.alt[i] as f64 - sea) / (255.0 - sea);
            t -= above * above * 0.5;
            t += op.climate * 0.3;
            // the sea does not freeze along a line: it breaks into floes
            if above == 0.0 {
                t += temp_noise.fbm(x as f64 / 13.0, y as f64 / 9.0, 3, 0.55, 2.2) * 0.14;
            }

            let mut u = 0.47 + humidity_noise.fbm(nx * 1.9 + 700.0, ny * 1.9 + 700.0, 4 + extra, 0.55, 2.0) * 0.72;
            u += 0f64.max(1.0 - water_distance[i] as f64 / sea_breath) * 0.17;
            u -= above * 0.18;
            // a range between here and where the wind comes from holds the rain
            if above > 0.0 {
                let mut wall = 0f64;
                for far in [5.0, 10.0, 17.0, 26.0] {
                    let (sx, sy) = (x as f64 - wind_x * far, y as f64 - wind_y * far);
                    let k = g.clamp_y(sy as i32) as usize * width + g.clamp_x(sx as i32) as usize;
                    wall = wall.max((g.alt[k] as f64 - sea) / (255.0 - sea) - above - far * 0.004);
                }
                u -= js::clamp(wall, 0.0, 0.5) * 0.55;
            }
            u += (op.humidity - 0.5) * 0.42;
            (byte(t * 255.0), byte(u * 255.0))
    });
    for (i, (temp, humidity)) in climate.into_iter().enumerate() {
        (g.temp[i], g.humidity[i]) = (temp, humidity);
    }

    // ---- 6 and 7. biomes and rivers
    for i in 0..g.total {
        g.biome[i] = biome_for(g.alt[i] as i32, g.temp[i] as i32, g.humidity[i] as i32) as u8;
    }
    rivers::carve(g, &mut rng, op.rivers);
    // the banks were wet by the rivers, and grow what a wet ground grows
    for i in 0..g.total {
        if g.is_land(i) {
            g.biome[i] = biome_for(g.alt[i] as i32, g.temp[i] as i32, g.humidity[i] as i32) as u8;
        }
    }

    // ---- 8. vegetation and variation
    for i in 0..g.total {
        g.hue[i] = rng.int(256) as u8;
        let fertility = BIOME_FERTILITY[g.biome[i] as usize] as f64;
        g.vegetation[i] = js::round(255f64.min(fertility * 255.0 * rng.range(0.45, 1.0))) as u8;
        g.fire[i] = 0;
        g.territory[i] = -1;
        g.building[i] = 0;
        g.village[i] = -1;
        g.resource[i] = 0;
        g.resource_amount[i] = 0;
    }

    // ---- 9. volcanoes, after the clearing above, or they would be erased by it
    w.wind_x = wind_x * bal::WIND_SPEED;
    w.wind_y = wind_y * bal::WIND_SPEED;
    w.clouds.clear();
    w.bombs.clear();
    let g_size = g.total as f64;
    w.volcanoes = open_volcanoes(g, &mut rng, js::round((1.0 + op.mountains * 3.0) * (g_size / 83000.0).max(1.0).sqrt()) as usize);

    // ---- 10. resources
    spread_resources(g, &mut rng, op.richness);
    g.mark_all_dirty();
    fill_sky(w);
}

/// The volcano is one object, like a tree: a tile of ground and a tall drawing, with a short ring of
/// scorched rock.
fn open_volcanoes(g: &mut Grid, rng: &mut Rng, count: usize) -> Vec<usize> {
    let mut centers = Vec::new();
    for _ in 0..count {
        // a slope and not a snowy peak: in the middle of the snow it is only a red smudge
        let found = (0..600).map(|_| rng.int(g.total)).find(|i| g.alt[*i] > MOUNTAIN_LEVEL && g.alt[*i] < 214);
        let Some(center) = found else { continue };
        centers.push(center);
        let radius = rng.int_range(1, 2);
        raise_volcano(g, center, radius);
    }
    centers
}

pub fn raise_volcano(g: &mut Grid, center: usize, radius: i32) {
    let (cx, cy) = g.xy(center);
    for y in cy - radius..=cy + radius {
        for x in cx - radius..=cx + radius {
            if !g.inside(x, y) || js::hypot((x - cx) as f64, (y - cy) as f64) > radius as f64 {
                continue;
            }
            let i = g.idx(x, y);
            g.alt[i] = g.alt[i].max(MOUNTAIN_LEVEL + 4);
            g.biome[i] = biome::VOLCANO as u8;
            g.vegetation[i] = 0;
            g.resource[i] = 0;
            g.building[i] = 0;
            g.occupancy[i] = -1;
            g.mark_dirty_at(i);
        }
    }
    g.building[center] = building::VOLCANO as u8 + 1;
    g.occupy(center, 1, 1);
}

/// Trees, bushes, stone and ore. One pass over the map: the resources that accept a biome dispute each tile.
fn spread_resources(g: &mut Grid, rng: &mut Rng, richness: f64) {
    struct Candidate {
        resource: usize,
        density: f64,
        /// Open canopy: needs room, or the woods become one green stain.
        wide: bool,
        /// Only what grows roots follows the water.
        plant: bool,
    }
    let mut by_biome: Vec<Vec<Candidate>> = (0..BIOME_COUNT).map(|_| Vec::new()).collect();
    for (resource, def) in RESOURCES.iter().enumerate() {
        let wide = def.sprite[0] >= 2.0 && def.sprite[1] >= 3.0;
        let plant = matches!(RES_MATERIAL[resource], material::WOOD | material::FOOD);
        for (b, list) in by_biome.iter_mut().enumerate() {
            let density = RES_BIOME_DENSITY[resource * BIOME_COUNT + b] as f64;
            if !BIOMES[b].water && density > 0.0 {
                list.push(Candidate { resource, density, wide, plant });
            }
        }
    }
    // Drawn order, or the first of the list (the tree) always takes the place.
    for list in &mut by_biome {
        rng.shuffle(list);
    }

    let fresh = distance_to(g, |g, i| matches!(g.biome[i] as usize, biome::RIVER | biome::LAKE));
    let sea = distance_to(g, |g, i| g.is_water(i));
    for i in 0..g.total {
        if g.building[i] != 0 || g.occupancy[i] != -1 {
            continue;
        }
        let list = &by_biome[g.biome[i] as usize];
        if list.is_empty() {
            continue;
        }
        let near = water_factor(fresh[i] as f64, sea[i] as f64);
        for c in list {
            if !rng.chance(c.density * richness * if c.plant { near } else { 1.0 }) {
                continue;
            }
            if c.wide && has_wide_neighbor(g, i) {
                break;
            }
            g.resource[i] = c.resource as u8 + 1;
            g.resource_amount[i] = js::round(RES_AMOUNT[c.resource] as f64 * rng.range(0.55, 1.0)) as u8;
            break;
        }
    }
}

fn has_wide_neighbor(g: &Grid, i: usize) -> bool {
    let (x, y) = g.xy(i);
    g.neighbors8(x, y).any(|j| g.resource[j] != 0 && RES_SPRITE[(g.resource[j] as usize - 1) * 2] >= 2.0)
}

/// For a world saved before the resources existed. Uses its own seed, so the result is stable.
pub fn sow_resources_in_old_world(w: &mut World) {
    let mut rng = Rng::from_text(&format!("{}:recursos", w.seed));
    spread_resources(&mut w.grid, &mut rng, 1.0);
    w.grid.mark_all_dirty();
}

/// Distance in tiles from each point to the nearest tile that passes the test.
pub fn distance_to(g: &Grid, source: impl Fn(&Grid, usize) -> bool) -> Vec<i32> {
    let mut distance = vec![i32::MAX; g.total];
    let mut queue = Vec::with_capacity(g.total);
    for i in 0..g.total {
        if source(g, i) {
            distance[i] = 0;
            queue.push(i as u32);
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let i = queue[head] as usize;
        head += 1;
        let (x, y) = g.xy(i);
        for j in g.neighbors4(x, y) {
            if distance[j] > distance[i] + 1 {
                distance[j] = distance[i] + 1;
                queue.push(j as u32);
            }
        }
    }
    distance
}

/// Spreads animals and, if asked, founds the first realms.
pub fn populate(w: &mut World, op: &Options) {
    w.set_fauna_caps(op.wildlife);
    let target = (w.creatures.capacity as f64 * 0.12).min((w.grid.total as f64 / 720.0) * op.wildlife * 10.0);
    let mut weight = 0.0;
    for s in WILD_SPECIES {
        weight += SPECIES[s].frequency;
    }
    for s in WILD_SPECIES {
        let def = &SPECIES[s];
        let quota = js::round((def.frequency / weight) * target) as usize;
        if def.biomes.is_empty() {
            continue;
        }
        for _ in 0..quota {
            let found = (0..120).map(|_| w.rng.int(w.grid.total)).find(|i| def.biomes.contains(&(w.grid.biome[*i] as usize)));
            // the biome of this species does not exist in this world
            let Some(i) = found else { break };
            let (tx, ty) = w.grid.xy(i);
            let x = tx as f64 + w.rng.f();
            let y = ty as f64 + w.rng.f();
            let age = w.rng.range(0.0, def.longevity[0] * 0.4);
            w.spawn(s, x, y, age, Origin::Natural);
        }
    }
    if op.civilizations > 0 {
        found_first_civilizations(w, op.civilizations);
    }
}

/// Picks good places and founds a realm of each people.
fn found_first_civilizations(w: &mut World, count: usize) {
    let mut peoples = FOUNDING_SPECIES;
    w.rng.shuffle(&mut peoples);
    let mut used: Vec<(i32, i32)> = Vec::new();
    let min_distance = w.grid.width.min(w.grid.height) as f64 * 0.28;

    for n in 0..count {
        let species = peoples[n % peoples.len()];
        let def = &SPECIES[species];
        let preferred = def.people.as_ref().map_or(def.biomes, |p| p.prefers_biomes);
        let g = &w.grid;
        let mut best = None;
        let mut best_score = -1.0;
        for _ in 0..3000 {
            let i = w.rng.int(g.total);
            if !g.is_land(i) || g.is_mountain(i) {
                continue;
            }
            let (x, y) = g.xy(i);
            if used.iter().any(|(ux, uy)| js::hypot((ux - x) as f64, (uy - y) as f64) < min_distance) {
                continue;
            }
            let b = g.biome[i] as usize;
            let mut score = if preferred.contains(&b) { 3.0 } else { 0.4 };
            score += BIOME_FERTILITY[b] as f64;
            score += w.rng.f() * 0.5;
            if score > best_score {
                best_score = score;
                best = Some((x, y));
            }
        }
        let Some((x, y)) = best else { continue };
        used.push((x, y));
        found_realm(w, species, x, y, &Founding::FIRST);
    }
}

/// How a founding party is made up. The founders are two families, and one is the royal house: it gives the
/// succession something to dispute from the first minute.
pub(crate) struct Founding {
    pub people: (i32, i32),
    pub spread: f64,
    /// Age as a share of the shortest longevity. With a fixed value in ticks the orcs, who live less, began
    /// the game already old.
    pub age: (f64, f64),
    pub loyalty: f32,
    pub royal_gold: (f64, f64),
    pub other_gold: (f64, f64),
}

impl Founding {
    const FIRST: Founding = Founding {
        people: (8, 12),
        spread: 2.0,
        age: (0.16, 0.34),
        loyalty: 80.0,
        royal_gold: (18.0, 30.0),
        other_gold: (2.0, 10.0),
    };
}

pub(crate) fn found_realm(w: &mut World, species: usize, x: i32, y: i32, how: &Founding) -> usize {
    let def = &SPECIES[species];
    let name = names::realm(&mut w.rng, species);
    let realm = w.create_realm(species, name, def.people.as_ref().map_or(0x888888, |p| p.realm_color));
    let name = names::village(&mut w.rng, species);
    let village = w.create_village(realm as i32, species, x, y, name);
    w.realms[realm].capital = village as i32;

    let royal = w.new_family();
    let rival = w.new_family();
    let clan = w.create_clan(species);
    w.realms[realm].royal_house = royal;

    let count = w.rng.int_range(how.people.0, how.people.1);
    for k in 0..count {
        let cx = x as f64 + w.rng.range(-how.spread, how.spread);
        let cy = y as f64 + w.rng.range(-how.spread, how.spread);
        let age = w.rng.range(def.longevity[0] * how.age.0, def.longevity[0] * how.age.1);
        let Some(i) = w.spawn(species, cx, cy, age, Origin::Natural) else { continue };
        let c = &mut w.creatures;
        c.village[i] = village as i16;
        c.realm[i] = realm as i16;
        c.family[i] = if k < 3 { royal } else { rival } as i16;
        c.clan[i] = clan as i16;
        c.loyalty[i] = how.loyalty;
        // the royal house starts with some gold: it is what makes it be born in command
        let (lo, hi) = if k < 3 { how.royal_gold } else { how.other_gold };
        c.wealth[i] = w.rng.range(lo, hi) as f32;
        let generation = c.generation[i];
        w.villages[village].population += 1;
        if k == 0 {
            let r = &mut w.realms[realm];
            if r.king < 0 {
                (r.king, r.king_gen) = (i as i32, generation);
            }
            let v = &mut w.villages[village];
            if v.ruler < 0 {
                (v.ruler, v.ruler_gen) = (i as i32, generation);
            }
        }
    }
    village
}
