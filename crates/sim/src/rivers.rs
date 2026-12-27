//! The fresh water of the world: springs, streams, wide rivers and lakes.
//!
//! Flow accumulation, as geography does it: each tile of land gets its share of rain and the water runs to
//! the lowest neighbor. Going from the highest point to the lowest, one pass solves the whole map, and
//! springs, tributaries, big rivers and lakes come out with no extra rule.

use crate::data::biome;
use crate::grid::{Grid, SEA_LEVEL};
use crate::js;
use crate::noise::Noise;
use crate::rng::Rng;

const BASE_RAIN: f64 = 1.0;
/// Weight of the local humidity: puts the great rivers where they make sense.
const RAIN_PER_HUMIDITY: f64 = 2.2;
/// Flow from which the course becomes a river, per thousand land tiles, so a small world
/// has rivers too.
const MIN_FLOW_PER_THOUSAND: f64 = 3.2;
/// Land tiles of the medium map, the one the numbers here were tuned on.
const MEDIUM_LAND: f64 = 33000.0;
/// Flow that widens the river. The smaller, the wider.
const FLOW_TO_WIDEN: f64 = 900.0;
const MAX_RADIUS: f64 = 3.4;
/// How far the water must have risen above the ground for it to be a lake and not a puddle.
const LAKE_MIN_DEPTH: f64 = 1.5;
/// Share of a river's flow that is enough to fill a lake.
const LAKE_FLOW_SHARE: f64 = 0.35;

/// Runs with height and humidity ready and before the resources: the river changes the height of its bed and
/// wets the banks.
pub fn carve(g: &mut Grid, rng: &mut Rng, strength: f64) {
    let total = g.total;
    // The heights come in whole steps, and on a wide step the water ran straight to the sea, one river beside the
    // other. A slight unevenness that the eye does not see gives it a way to wander.
    let uneven = Noise::new(rng.u32());
    let ground: Vec<f32> = (0..total)
        .map(|i| {
            let (x, y) = ((i % g.width) as f64, (i / g.width) as f64);
            let bump = uneven.fbm(x / 9.0, y / 9.0, 3, 0.6, 2.0) + 0.5;
            (g.alt[i] as f64 + if g.is_water(i) { 0.0 } else { bump * 2.6 }) as f32
        })
        .collect();
    let (level, order) = fill_depressions(g, &ground);

    // The water follows the surface of the water and not the ground: it crosses a full hole instead of
    // dying in it.
    let mut drains: Vec<i32> = vec![-1; total];
    let mut flow: Vec<f32> = vec![0.0; total];
    let mut land = 0.0;
    for i in 0..total {
        if g.is_water(i) {
            continue;
        }
        land += 1.0;
        flow[i] = ((BASE_RAIN + (g.humidity[i] as f64 / 255.0) * RAIN_PER_HUMIDITY) * strength * rng.range(0.85, 1.15)) as f32;
        let (x, y) = g.xy(i);
        let mut lowest = level[i];
        for j in g.neighbors8(x, y) {
            if level[j] < lowest {
                lowest = level[j];
                drains[i] = j as i32;
            }
        }
    }
    if land == 0.0 {
        return;
    }

    for &i in order.iter().rev() {
        let to = drains[i as usize];
        if to < 0 || g.is_water(to as usize) {
            continue;
        }
        flow[to as usize] = (flow[to as usize] as f64 + flow[i as usize] as f64) as f32;
    }

    // lakes: where the water had to rise above the ground to find a way out
    // A bigger world has longer rivers and also more of them: by share alone a planet had a dozen.
    let bigger = (land / MEDIUM_LAND).max(1.0);
    let limit = (MIN_FLOW_PER_THOUSAND * land) / 1000.0 / bigger.powf(0.5);
    let widest = MAX_RADIUS * bigger.powf(0.12);
    for i in 0..total {
        if g.is_water(i) {
            continue;
        }
        let depth = level[i] as f64 - ground[i] as f64;
        if depth < LAKE_MIN_DEPTH || (flow[i] as f64) < limit * LAKE_FLOW_SHARE {
            continue;
        }
        g.biome[i] = biome::LAKE as u8;
        // The ground sinks too: here water is height below the sea level, and a lake at the height of a slope
        // was still firm ground for the rest of the game.
        g.alt[i] = SEA_LEVEL - 1 - js::round(depth).min(4.0) as u8;
        g.humidity[i] = 255;
    }

    // The beds after the lakes, on purpose: the course enters one side of the lake and leaves by the other.
    for &i in &order {
        let i = i as usize;
        if g.is_water(i) || (flow[i] as f64) < limit {
            continue;
        }
        // the width comes from the root of the flow: with direct proportion every basin ended in an inner sea
        let radius = widest.min((flow[i] as f64 / FLOW_TO_WIDEN / bigger.powf(0.3)).sqrt());
        dig(g, i, radius);
    }
}

fn dig(g: &mut Grid, center: usize, radius: f64) {
    let (cx, cy) = g.xy(center);
    let reach = radius.ceil().max(0.0) as i32;
    for y in cy - reach..=cy + reach {
        for x in cx - reach..=cx + reach {
            if !g.inside(x, y) {
                continue;
            }
            let d = js::hypot((x - cx) as f64, (y - cy) as f64);
            if d > radius && !(x == cx && y == cy) {
                continue;
            }
            let i = g.idx(x, y);
            if g.is_water(i) {
                continue;
            }
            g.alt[i] = SEA_LEVEL - 2;
            g.biome[i] = biome::RIVER as u8;
            g.humidity[i] = g.humidity[i].saturating_add(70);
        }
    }
    // the bank gets wet: the river crosses the desert with a green strip on both sides
    let bank = reach + 1;
    for y in cy - bank..=cy + bank {
        for x in cx - bank..=cx + bank {
            if !g.inside(x, y) {
                continue;
            }
            let i = g.idx(x, y);
            let d = js::hypot((x - cx) as f64, (y - cy) as f64);
            if g.is_water(i) || d > bank as f64 {
                continue;
            }
            g.humidity[i] = g.humidity[i].saturating_add(js::round(55.0 / (1.0 + d)) as u8);
        }
    }
}

/// The slope a full hole gets. Without it the hole is a perfect plateau, the water stops there and the map
/// comes out with no river at all.
const EPSILON: f64 = 1e-4;

/// Priority flood: starts at the sea and walks inland always by the lowest point not yet visited, raising
/// whoever is below the level the water had to pass. Returns the height of the surface of the water and the
/// tiles in exact rising order of it.
fn fill_depressions(g: &Grid, ground: &[f32]) -> (Vec<f32>, Vec<u32>) {
    let mut level: Vec<f32> = vec![0.0; g.total];
    let mut visited = vec![false; g.total];
    let mut order = Vec::with_capacity(g.total);
    let mut heap = Heap::with_capacity(g.total + 1);

    for i in 0..g.total {
        if g.is_water(i) {
            level[i] = g.alt[i] as f32;
            visited[i] = true;
            heap.push(i as u32, level[i]);
        }
    }
    // a world without sea has nowhere to drain
    if heap.is_empty() {
        for i in 0..g.total {
            level[i] = g.alt[i] as f32;
            order.push(i as u32);
        }
        return (level, order);
    }
    while let Some(i) = heap.pop() {
        order.push(i);
        let (x, y) = g.xy(i as usize);
        for j in g.neighbors8(x, y) {
            if visited[j] {
                continue;
            }
            visited[j] = true;
            level[j] = (ground[j] as f64).max(level[i as usize] as f64 + EPSILON) as f32;
            heap.push(j as u32, level[j]);
        }
    }
    (level, order)
}

/// Binary heap from position 1, written out because the order of ties is part of the result.
struct Heap {
    items: Vec<(f32, u32)>,
}

impl Heap {
    fn with_capacity(n: usize) -> Self {
        let mut items = Vec::with_capacity(n);
        items.push((0.0, 0));
        Heap { items }
    }

    fn is_empty(&self) -> bool {
        self.items.len() == 1
    }

    fn push(&mut self, item: u32, key: f32) {
        self.items.push((key, item));
        let mut at = self.items.len() - 1;
        while at > 1 {
            let parent = at >> 1;
            if self.items[parent].0 <= self.items[at].0 {
                break;
            }
            self.items.swap(parent, at);
            at = parent;
        }
    }

    fn pop(&mut self) -> Option<u32> {
        if self.is_empty() {
            return None;
        }
        let top = self.items.swap_remove(1).1;
        let size = self.items.len() - 1;
        let mut at = 1;
        loop {
            let left = at << 1;
            if left > size {
                break;
            }
            let right = left + 1;
            let least = if right <= size && self.items[right].0 < self.items[left].0 { right } else { left };
            if self.items[at].0 <= self.items[least].0 {
                break;
            }
            self.items.swap(at, least);
            at = least;
        }
        Some(top)
    }
}
