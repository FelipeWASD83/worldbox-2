//! Path search: A* in a window around the creature.
//!
//! Movement is still in a straight line, which is what lets tens of thousands move per tick. The search only
//! comes in when the straight line hits something. A cap per tick, a window, and typed buffers reused with a
//! generation stamp keep the cost down.

use crate::balance as bal;
use crate::creatures::Creatures;
use crate::data::BIOME_WATER;
use crate::grid::{Grid, MOUNTAIN_LEVEL, SEA_LEVEL};
use crate::js;
use std::f64::consts::SQRT_2;

/// Waypoints that fit in the route of a creature.
pub const POINTS: usize = 12;

const MAX_RADIUS: i32 = 64;
const MAX_SIDE: usize = 2 * MAX_RADIUS as usize + 1;
const NODES: usize = MAX_SIDE * MAX_SIDE;

/// The routes of every creature, in arrays parallel to the pool. Passing state: not in the save.
#[derive(Clone)]
pub struct Routes {
    /// Waypoints in tiles: `POINTS` per creature.
    pub x: Vec<i16>,
    pub y: Vec<i16>,
    /// How many points the route has, and which one the creature is at. 0 is no route.
    pub n: Vec<u8>,
    pub k: Vec<u8>,
    /// Destination tile the route was made for.
    pub to: Vec<i32>,
    /// Tick until which it does not ask again.
    pub wait: Vec<i32>,
    /// 1 when the normal search failed and the next uses the large window.
    pub large: Vec<u8>,
    /// Most searches in one tick, for everyone. 0 turns the search off.
    pub per_tick: i32,
    pub searches_this_tick: i32,
    pub tick_of_searches: i64,
    pub total_searches: u64,
    pub total_found: u64,
    search: Search,
}

impl Routes {
    pub fn new(capacity: usize) -> Self {
        Routes {
            x: vec![0; capacity * POINTS],
            y: vec![0; capacity * POINTS],
            n: vec![0; capacity],
            k: vec![0; capacity],
            to: vec![-1; capacity],
            wait: vec![0; capacity],
            large: vec![0; capacity],
            per_tick: bal::PATHS_PER_TICK,
            searches_this_tick: 0,
            tick_of_searches: -1,
            total_searches: 0,
            total_found: 0,
            search: Search::new(),
        }
    }

    #[inline]
    pub fn forget(&mut self, i: usize) {
        self.n[i] = 0;
        self.k[i] = 0;
        self.to[i] = -1;
    }

    /// Finds and keeps the route of creature `i` to the tile. The caller already knows that the straight
    /// line hits something.
    pub fn find(&mut self, g: &Grid, c: &Creatures, i: usize, domain: u8, dest_x: i32, dest_y: i32) -> bool {
        self.total_searches += 1;
        // First the normal window, which solves the lake and the bay. If there is no way in it, the next try
        // of the same creature uses the large one. Not in the same call: two searches for one creature in
        // one tick blew the budget of the movement.
        let large = self.large[i] == 1;
        let found = if large {
            self.search(g, c, i, domain, dest_x, dest_y, MAX_RADIUS, bal::PATH_NODES_LARGE)
        } else {
            self.search(g, c, i, domain, dest_x, dest_y, bal::PATH_WINDOW, bal::PATH_NODES)
        };
        self.large[i] = (!found && !large) as u8;
        found
    }

    #[allow(clippy::too_many_arguments)]
    fn search(&mut self, g: &Grid, c: &Creatures, i: usize, domain: u8, dest_x: i32, dest_y: i32, radius: i32, max_nodes: i32) -> bool {
        let radius = radius.min(MAX_RADIUS);
        let side = radius * 2 + 1;
        let (cx, cy) = (c.x[i] as i32, c.y[i] as i32);
        let win = Window { g, domain, ox: cx - radius, oy: cy - radius, side };
        let (sx, sy) = (radius, radius);

        // Destination out of the window: aims at the point of the edge in its direction.
        let (mut tx, mut ty) = (dest_x - win.ox, dest_y - win.oy);
        if tx < 0 || ty < 0 || tx >= side || ty >= side {
            let (ddx, ddy) = ((tx - sx) as f64, (ty - sy) as f64);
            let scale = (radius - 1) as f64 / ddx.abs().max(ddy.abs());
            tx = js::round(sx as f64 + ddx * scale) as i32;
            ty = js::round(sy as f64 + ddy * scale) as i32;
        }

        let s = &mut self.search;
        s.begin();

        // A destination in the water (for walkers) or on land (for fish) has no route: look for the nearest
        // walkable neighbor. Without it the woodcutter sent to a tree by the river never arrived.
        if !win.walkable(tx, ty) {
            let near = (1..=3)
                .flat_map(|r| (0..8).map(move |d| (DX[d] * r, DY[d] * r)))
                .find(|(dx, dy)| win.walkable(tx + dx, ty + dy));
            match near {
                Some((dx, dy)) => {
                    tx += dx;
                    ty += dy;
                }
                None => return false,
            }
        }

        let start = (sy * side + sx) as usize;
        let goal = (ty * side + tx) as usize;
        s.cost[start] = 0.0;
        s.from[start] = -1;
        s.stamp[start] = s.generation;
        s.push(start as i32, octile(tx - sx, ty - sy));

        let mut expanded = 0;
        let mut found = false;
        while !s.heap.is_empty() {
            let node = s.pop() as usize;
            if s.closed[node] == s.generation {
                continue;
            }
            s.closed[node] = s.generation;
            if node == goal {
                found = true;
                break;
            }
            expanded += 1;
            if expanded > max_nodes {
                break;
            }
            let (nx0, ny0) = (node as i32 % side, node as i32 / side);
            for d in 0..8 {
                let (nx, ny) = (nx0 + DX[d], ny0 + DY[d]);
                if !win.walkable(nx, ny) {
                    continue;
                }
                // a diagonal does not cut corners: both sides must be walkable
                if d >= 4 && (!win.walkable(nx, ny0) || !win.walkable(nx0, ny)) {
                    continue;
                }
                let next = (ny * side + nx) as usize;
                if s.closed[next] == s.generation {
                    continue;
                }
                let mut step = if d < 4 { 1.0 } else { SQRT_2 };
                if domain == 0 && g.alt[g.idx(nx + win.ox, ny + win.oy)] >= MOUNTAIN_LEVEL {
                    step *= bal::PATH_MOUNTAIN_COST;
                }
                let new = s.cost[node] as f64 + step;
                if s.stamp[next] == s.generation && s.cost[next] as f64 <= new {
                    continue;
                }
                s.stamp[next] = s.generation;
                s.cost[next] = new as f32;
                s.from[next] = node as i32;
                s.push(next as i32, new + octile(tx - nx, ty - ny));
            }
        }
        if !found {
            return false;
        }

        s.raw.clear();
        let mut node = goal as i32;
        while node != -1 {
            s.raw.push(node);
            node = s.from[node as usize];
        }

        // Stretches the route: from each point goes on while the next node is still in sight. It turns the
        // staircase of the A* into half a dozen straight lines.
        let base = i * POINTS;
        // First the center of its own tile: the stretches are clear from center to center, and whoever asks is
        // leaning on the very obstacle. Leaving from there it hit the same corner again, forever.
        self.x[base] = cx as i16;
        self.y[base] = cy as i16;
        let mut points = 1;
        let mut at = s.raw.len() - 1;
        while at > 0 && points < POINTS {
            let mut next = at - 1;
            for j in (0..at.saturating_sub(1)).rev() {
                if at - j > 40 || !win.sees(s.raw[at], s.raw[j]) {
                    break;
                }
                next = j;
            }
            self.x[base + points] = (s.raw[next] % side + win.ox) as i16;
            self.y[base + points] = (s.raw[next] / side + win.oy) as i16;
            points += 1;
            at = next;
        }
        self.n[i] = points as u8;
        self.k[i] = 0;
        self.to[i] = dest_y * g.width as i32 + dest_x;
        self.total_found += 1;
        points > 1
    }
}

/// How far from a corner, in tiles, a stretch of route has to pass.
const CORNER_ROOM: f64 = 0.25;

const DX: [i32; 8] = [1, -1, 0, 0, 1, 1, -1, -1];
const DY: [i32; 8] = [0, 0, 1, -1, 1, -1, 1, -1];

/// The exact cost of walking without obstacles in eight directions.
fn octile(dx: i32, dy: i32) -> f64 {
    let (ax, ay) = (dx.abs() as f64, dy.abs() as f64);
    if ax > ay { ax + (SQRT_2 - 1.0) * ay } else { ay + (SQRT_2 - 1.0) * ax }
}

struct Window<'a> {
    g: &'a Grid,
    domain: u8,
    ox: i32,
    oy: i32,
    side: i32,
}

impl Window<'_> {
    #[inline(always)]
    fn walkable(&self, lx: i32, ly: i32) -> bool {
        if lx < 0 || ly < 0 || lx >= self.side || ly >= self.side {
            return false;
        }
        let (x, y) = (lx + self.ox, ly + self.oy);
        self.g.inside(x, y) && can_step(self.g, self.domain, self.g.idx(x, y))
    }

    /// Can one go from a node to the other in a straight line? Visits every tile the line between the two
    /// centers crosses. The Bresenham that was here skipped the ones it only grazed, and whoever followed the
    /// route stopped against that corner and stayed there until they starved.
    fn sees(&self, a: i32, b: i32) -> bool {
        let (mut x, mut y) = (a % self.side, a / self.side);
        let (x1, y1) = (b % self.side, b / self.side);
        let (nx, ny) = ((x1 - x).abs(), (y1 - y).abs());
        let px = if x < x1 { 1 } else { -1 };
        let py = if y < y1 { 1 } else { -1 };
        let (mut ix, mut iy) = (0, 0);
        // nobody walks exactly on the line: a corner this near to it counts as in the way
        let graze = 2.0 * CORNER_ROOM * ((nx * nx + ny * ny) as f64).sqrt();
        while ix < nx || iy < ny {
            let side = (1 + 2 * ix) * ny - (1 + 2 * iy) * nx;
            if side.abs() as f64 <= graze && ix < nx && iy < ny {
                if !self.walkable(x + px, y) || !self.walkable(x, y + py) {
                    return false;
                }
            }
            if side <= 0 {
                x += px;
                ix += 1;
            }
            if side >= 0 {
                y += py;
                iy += 1;
            }
            if !self.walkable(x, y) {
                return false;
            }
        }
        true
    }
}

/// Domain: 0 land, 1 water. Fliers never ask.
#[inline(always)]
pub fn can_step(g: &Grid, domain: u8, i: usize) -> bool {
    if domain == 1 {
        return BIOME_WATER[g.biome[i] as usize] == 1;
    }
    g.alt[i] >= SEA_LEVEL && g.alt[i] < MOUNTAIN_LEVEL + 40
}

#[derive(Clone)]
struct Search {
    cost: Vec<f32>,
    from: Vec<i32>,
    stamp: Vec<u32>,
    closed: Vec<u32>,
    generation: u32,
    heap: Vec<(i32, f32)>,
    raw: Vec<i32>,
}

impl Search {
    fn new() -> Self {
        Search {
            cost: vec![0.0; NODES],
            from: vec![0; NODES],
            stamp: vec![0; NODES],
            closed: vec![0; NODES],
            generation: 0,
            heap: Vec::with_capacity(NODES),
            raw: Vec::with_capacity(NODES),
        }
    }

    fn begin(&mut self) {
        self.heap.clear();
        self.generation += 1;
        if self.generation == u32::MAX {
            self.stamp.fill(0);
            self.closed.fill(0);
            self.generation = 1;
        }
    }

    // The keys are compared in f64 on the way up and in f32 on the way down, as in the original: the order
    // of ties decides which of two equal routes comes out.
    fn push(&mut self, node: i32, f: f64) {
        let mut k = self.heap.len();
        self.heap.push((node, f as f32));
        while k > 0 {
            let parent = (k - 1) >> 1;
            if self.heap[parent].1 as f64 <= f {
                break;
            }
            self.heap[k] = self.heap[parent];
            k = parent;
        }
        self.heap[k] = (node, f as f32);
    }

    fn pop(&mut self) -> i32 {
        let top = self.heap[0].0;
        let last = self.heap.pop().unwrap();
        let size = self.heap.len();
        if size == 0 {
            return top;
        }
        let mut k = 0;
        loop {
            let mut child = k * 2 + 1;
            if child >= size {
                break;
            }
            if child + 1 < size && self.heap[child + 1].1 < self.heap[child].1 {
                child += 1;
            }
            if self.heap[child].1 >= last.1 {
                break;
            }
            self.heap[k] = self.heap[child];
            k = child;
        }
        self.heap[k] = last;
        top
    }
}
