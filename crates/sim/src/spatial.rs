//! Answers "who is near me" without walking the whole world. Rebuilt every tick by counting sort, with no
//! allocation.

use crate::creatures::Creatures;
use crate::js::int;

#[derive(Clone)]
pub struct SpatialIndex {
    side: f64,
    columns: usize,
    rows: usize,
    start: Vec<u32>,
    cursor: Vec<u32>,
    ordered: Vec<u32>,
}

struct Cells {
    c0: usize,
    c1: i32,
    l0: usize,
    l1: i32,
}

impl SpatialIndex {
    pub fn new(world_width: usize, world_height: usize, capacity: usize) -> Self {
        let side = 8;
        let (columns, rows) = (world_width.div_ceil(side), world_height.div_ceil(side));
        SpatialIndex {
            side: side as f64,
            columns,
            rows,
            start: vec![0; columns * rows + 1],
            cursor: vec![0; columns * rows + 1],
            ordered: vec![0; capacity],
        }
    }

    #[inline(always)]
    fn cell_of(&self, x: f32, y: f32) -> usize {
        let cx = int(x as f64 / self.side).clamp(0, self.columns as i32 - 1);
        let cy = int(y as f64 / self.side).clamp(0, self.rows as i32 - 1);
        cy as usize * self.columns + cx as usize
    }

    /// Rebuilds the whole index. Once per tick, before the AI.
    pub fn rebuild(&mut self, c: &Creatures) {
        self.start.fill(0);
        for i in 0..c.limit() {
            // whoever is inside a house leaves the index: cannot be hunted, attacked or counted
            if c.alive[i] == 0 || c.shelter[i] >= 0 {
                continue;
            }
            let cell = self.cell_of(c.x[i], c.y[i]);
            self.start[cell + 1] += 1;
        }
        for k in 1..self.start.len() {
            self.start[k] += self.start[k - 1];
        }
        self.cursor.copy_from_slice(&self.start);
        for i in 0..c.limit() {
            if c.alive[i] == 0 || c.shelter[i] >= 0 {
                continue;
            }
            let cell = self.cell_of(c.x[i], c.y[i]);
            self.ordered[self.cursor[cell] as usize] = i as u32;
            self.cursor[cell] += 1;
        }
    }

    #[inline(always)]
    fn cells(&self, x: f64, y: f64, radius: f64) -> Cells {
        Cells {
            c0: int((x - radius) / self.side).max(0) as usize,
            c1: int((x + radius) / self.side).min(self.columns as i32 - 1),
            l0: int((y - radius) / self.side).max(0) as usize,
            l1: int((y + radius) / self.side).min(self.rows as i32 - 1),
        }
    }

    /// Visits whoever is within `radius` of (x, y), with the squared distance. Returning `true` stops.
    /// The cut is really circular: it was once square by mistake and the plague spread too far.
    #[inline]
    pub fn around(&self, c: &Creatures, x: f64, y: f64, radius: f64, mut visit: impl FnMut(usize, f64) -> bool) {
        let r2 = radius * radius;
        let b = self.cells(x, y, radius);
        for row in b.l0 as i32..=b.l1 {
            for col in b.c0 as i32..=b.c1 {
                let cell = row as usize * self.columns + col as usize;
                for k in self.start[cell]..self.start[cell + 1] {
                    let id = self.ordered[k as usize] as usize;
                    let dx = c.x[id] as f64 - x;
                    let dy = c.y[id] as f64 - y;
                    let d2 = dx * dx + dy * dy;
                    if d2 > r2 {
                        continue;
                    }
                    if visit(id, d2) {
                        return;
                    }
                }
            }
        }
    }

    /// Everyone within the radius, in visiting order. For callers that change the world as they go.
    pub fn collect_around(&self, c: &Creatures, x: f64, y: f64, radius: f64, out: &mut Vec<u32>) {
        out.clear();
        self.around(c, x, y, radius, |id, _| {
            out.push(id as u32);
            false
        });
    }

    /// Nearest that satisfies `accepts`, within `radius` of creature `from`.
    #[inline]
    pub fn nearest(&self, c: &Creatures, from: usize, radius: f64, accepts: impl Fn(usize) -> bool) -> Option<usize> {
        let (x, y) = (c.x[from] as f64, c.y[from] as f64);
        let mut best = None;
        let mut best_d = radius * radius;
        let b = self.cells(x, y, radius);
        for row in b.l0 as i32..=b.l1 {
            for col in b.c0 as i32..=b.c1 {
                let cell = row as usize * self.columns + col as usize;
                for k in self.start[cell]..self.start[cell + 1] {
                    let id = self.ordered[k as usize] as usize;
                    if id == from {
                        continue;
                    }
                    let dx = c.x[id] as f64 - x;
                    let dy = c.y[id] as f64 - y;
                    let d = dx * dx + dy * dy;
                    if d >= best_d || !accepts(id) {
                        continue;
                    }
                    best_d = d;
                    best = Some(id);
                }
            }
        }
        best
    }

    /// How many of a species are near, stopping as soon as it passes `cap`: counting a whole crowd per
    /// creature per tick would be the bottleneck of the game.
    pub fn crowding(&self, c: &Creatures, x: f64, y: f64, radius: f64, species: u8, cap: f64) -> i32 {
        let r2 = radius * radius;
        let mut n = 0;
        let b = self.cells(x, y, radius);
        for row in b.l0 as i32..=b.l1 {
            for col in b.c0 as i32..=b.c1 {
                let cell = row as usize * self.columns + col as usize;
                for k in self.start[cell]..self.start[cell + 1] {
                    let id = self.ordered[k as usize] as usize;
                    if c.species[id] != species {
                        continue;
                    }
                    let dx = c.x[id] as f64 - x;
                    let dy = c.y[id] as f64 - y;
                    if dx * dx + dy * dy >= r2 {
                        continue;
                    }
                    n += 1;
                    if n as f64 > cap {
                        return n;
                    }
                }
            }
        }
        n
    }
}
