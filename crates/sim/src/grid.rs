//! The terrain: parallel arrays indexed by `y * width + x`, never one object per tile.
//! A new layer is one more array.

/// Height from which a tile is dry land.
pub const SEA_LEVEL: u8 = 96;
/// Height from which the ground is bare rock. It went from 178 to 202 because mountains took over a quarter
/// of the land, and rock is dead ground: nothing grows, nobody builds and animals avoid it.
pub const MOUNTAIN_LEVEL: u8 = 202;
/// Side of the chunk used to mark dirty regions for redrawing.
pub const CHUNK: usize = 16;

#[derive(Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub total: usize,

    /// 0..255; `SEA_LEVEL` splits sea and land.
    pub alt: Vec<u8>,
    pub biome: Vec<u8>,
    pub humidity: Vec<u8>,
    /// 0 is -30 °C, 255 is +50 °C.
    pub temp: Vec<u8>,
    /// Food of the herbivores and fuel of the fires.
    pub vegetation: Vec<u8>,
    /// Fire left on the tile, 0 when out.
    pub fire: Vec<u8>,
    /// Owner realm, or -1.
    pub territory: Vec<i16>,
    /// 0 nothing, otherwise building index + 1. Only on the anchor tile.
    pub building: Vec<u8>,
    /// Owner village, or -1.
    pub village: Vec<i16>,
    /// Anchor tile of the object covering this tile, or -1. A house of three tiles needs a single owner:
    /// without this, knocking down a piece left the rest standing.
    pub occupancy: Vec<i32>,
    pub road: Vec<u8>,
    /// 0 nothing, otherwise resource index + 1.
    pub resource: Vec<u8>,
    pub resource_amount: Vec<u8>,
    /// Build material (3 bits) and species of the builder (5 bits), see `data::finish_material`.
    /// Only means something where `building` is not zero.
    pub finish: Vec<u8>,
    /// Fixed noise per tile, only to vary the drawing.
    pub hue: Vec<u8>,

    /// One byte per chunk: 1 when something changed and it must be redrawn. The renderer clears it.
    pub dirty: Vec<u8>,
    pub chunks_w: usize,
    pub chunks_h: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let total = width * height;
        let (chunks_w, chunks_h) = (width.div_ceil(CHUNK), height.div_ceil(CHUNK));
        Grid {
            width,
            height,
            total,
            alt: vec![0; total],
            biome: vec![0; total],
            humidity: vec![0; total],
            temp: vec![0; total],
            vegetation: vec![0; total],
            fire: vec![0; total],
            territory: vec![-1; total],
            building: vec![0; total],
            village: vec![-1; total],
            occupancy: vec![-1; total],
            road: vec![0; total],
            resource: vec![0; total],
            resource_amount: vec![0; total],
            finish: vec![0; total],
            hue: vec![0; total],
            dirty: vec![1; chunks_w * chunks_h],
            chunks_w,
            chunks_h,
        }
    }

    #[inline(always)]
    pub fn idx(&self, x: i32, y: i32) -> usize {
        y as usize * self.width + x as usize
    }

    /// (x, y) of a tile.
    #[inline(always)]
    pub fn xy(&self, i: usize) -> (i32, i32) {
        ((i % self.width) as i32, (i / self.width) as i32)
    }

    #[inline(always)]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    #[inline(always)]
    pub fn clamp_x(&self, x: i32) -> i32 {
        x.clamp(0, self.width as i32 - 1)
    }

    #[inline(always)]
    pub fn clamp_y(&self, y: i32) -> i32 {
        y.clamp(0, self.height as i32 - 1)
    }

    #[inline(always)]
    pub fn is_water(&self, i: usize) -> bool {
        self.alt[i] < SEA_LEVEL
    }

    #[inline(always)]
    pub fn is_land(&self, i: usize) -> bool {
        self.alt[i] >= SEA_LEVEL
    }

    #[inline(always)]
    pub fn is_mountain(&self, i: usize) -> bool {
        self.alt[i] >= MOUNTAIN_LEVEL
    }

    /// Is there mountain where (x, y) falls in the array? For a position that may be off the map, where the
    /// original read whatever that index held.
    #[inline(always)]
    pub fn is_mountain_near(&self, x: i32, y: i32) -> bool {
        let i = y as i64 * self.width as i64 + x as i64;
        i >= 0 && self.alt.get(i as usize).is_some_and(|a| *a >= MOUNTAIN_LEVEL)
    }

    /// Ground a land creature can walk on.
    #[inline(always)]
    pub fn walkable(&self, i: usize) -> bool {
        self.alt[i] >= SEA_LEVEL && self.alt[i] < MOUNTAIN_LEVEL + 40
    }

    /// Marks an area as taken by the object that starts at `anchor`.
    pub fn occupy(&mut self, anchor: usize, width: i32, depth: i32) {
        let (ax, ay) = self.xy(anchor);
        for dy in 0..depth {
            for dx in 0..width {
                let (x, y) = (ax + dx, ay + dy);
                // an object from an old save may touch the edge: without this, `idx` would wrap around
                if !self.inside(x, y) {
                    continue;
                }
                let i = self.idx(x, y);
                self.occupancy[i] = anchor as i32;
                self.mark_dirty(x, y);
            }
        }
    }

    pub fn vacate(&mut self, anchor: usize, width: i32, depth: i32) {
        let (ax, ay) = self.xy(anchor);
        for dy in 0..depth {
            for dx in 0..width {
                let (x, y) = (ax + dx, ay + dy);
                if !self.inside(x, y) {
                    continue;
                }
                let i = self.idx(x, y);
                if self.occupancy[i] == anchor as i32 {
                    self.occupancy[i] = -1;
                }
                // tile by tile: a building across two chunks left one stale when only corners were marked
                self.mark_dirty(x, y);
            }
        }
    }

    /// Takes from the resource on the tile; returns how much came out.
    pub fn harvest(&mut self, i: usize, amount: f64) -> f64 {
        if self.resource[i] == 0 {
            return 0.0;
        }
        let taken = (self.resource_amount[i] as f64).min(amount);
        self.resource_amount[i] = crate::js::u8_of(self.resource_amount[i] as f64 - taken);
        if self.resource_amount[i] == 0 {
            self.resource[i] = 0;
        }
        self.mark_dirty_at(i);
        taken
    }

    pub fn clear_resource(&mut self, i: usize) {
        if self.resource[i] == 0 {
            return;
        }
        self.resource[i] = 0;
        self.resource_amount[i] = 0;
        self.mark_dirty_at(i);
    }

    #[inline]
    pub fn mark_dirty(&mut self, x: i32, y: i32) {
        // truncation toward zero, as the original: -15..-1 falls in chunk 0
        let (cx, cy) = (x / CHUNK as i32, y / CHUNK as i32);
        if cx < 0 || cy < 0 || cx as usize >= self.chunks_w || cy as usize >= self.chunks_h {
            return;
        }
        self.dirty[cy as usize * self.chunks_w + cx as usize] = 1;
    }

    #[inline]
    pub fn mark_dirty_at(&mut self, i: usize) {
        let (x, y) = self.xy(i);
        self.mark_dirty(x, y);
    }

    pub fn mark_all_dirty(&mut self) {
        self.dirty.fill(1);
    }

    /// The valid orthogonal neighbors: up, left, right, down.
    #[inline]
    pub fn neighbors4(&self, x: i32, y: i32) -> Neighbors {
        let mut n = Neighbors::default();
        let i = self.idx(x, y);
        if y > 0 {
            n.push(i - self.width);
        }
        if x > 0 {
            n.push(i - 1);
        }
        if (x as usize) < self.width - 1 {
            n.push(i + 1);
        }
        if (y as usize) < self.height - 1 {
            n.push(i + self.width);
        }
        n
    }

    /// The valid neighbors of the eight, row by row.
    #[inline]
    pub fn neighbors8(&self, x: i32, y: i32) -> Neighbors {
        let mut n = Neighbors::default();
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx != 0 || dy != 0) && self.inside(x + dx, y + dy) {
                    n.push(self.idx(x + dx, y + dy));
                }
            }
        }
        n
    }
}

/// Up to eight tile indices on the stack. Iterates by value, so the grid stays free to be changed.
#[derive(Clone, Copy, Default)]
pub struct Neighbors {
    items: [u32; 8],
    len: u8,
    at: u8,
}

impl Neighbors {
    #[inline(always)]
    fn push(&mut self, i: usize) {
        self.items[self.len as usize] = i as u32;
        self.len += 1;
    }

    pub fn as_slice(&self) -> &[u32] {
        &self.items[self.at as usize..self.len as usize]
    }

    pub fn len(&self) -> usize {
        (self.len - self.at) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == self.at
    }

    pub fn get(&self, k: usize) -> usize {
        self.as_slice()[k] as usize
    }
}

impl Iterator for Neighbors {
    type Item = usize;
    #[inline(always)]
    fn next(&mut self) -> Option<usize> {
        if self.at == self.len {
            return None;
        }
        self.at += 1;
        Some(self.items[self.at as usize - 1] as usize)
    }
}
