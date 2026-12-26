//! Maps and sets that remember insertion order.
//!
//! The iteration order of a set decides who draws a random number first, so it is part of what makes a world
//! reproducible. Realms know a few dozen others at most: a plain vector is faster than hashing here.

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrdMap<V> {
    items: Vec<(i32, V)>,
}

impl<V: Copy> OrdMap<V> {
    pub const fn new() -> Self {
        OrdMap { items: Vec::new() }
    }

    pub fn from_pairs(pairs: impl IntoIterator<Item = (i32, V)>) -> Self {
        let mut m = Self::new();
        for (k, v) in pairs {
            m.set(k, v);
        }
        m
    }

    pub fn get(&self, key: i32) -> Option<V> {
        self.items.iter().find(|e| e.0 == key).map(|e| e.1)
    }

    /// An existing key keeps its place; a new one goes to the end.
    pub fn set(&mut self, key: i32, value: V) {
        match self.items.iter_mut().find(|e| e.0 == key) {
            Some(e) => e.1 = value,
            None => self.items.push((key, value)),
        }
    }

    pub fn remove(&mut self, key: i32) -> bool {
        match self.items.iter().position(|e| e.0 == key) {
            Some(p) => {
                self.items.remove(p);
                true
            }
            None => false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (i32, V)> + '_ {
        self.items.iter().copied()
    }

    /// Keeps what `keep` answers true for; it may change the value.
    pub fn retain(&mut self, mut keep: impl FnMut(i32, &mut V) -> bool) {
        self.items.retain_mut(|e| keep(e.0, &mut e.1));
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OrdSet {
    items: Vec<i32>,
}

impl OrdSet {
    pub const fn new() -> Self {
        OrdSet { items: Vec::new() }
    }

    pub fn has(&self, key: i32) -> bool {
        self.items.contains(&key)
    }

    pub fn add(&mut self, key: i32) {
        if !self.has(key) {
            self.items.push(key);
        }
    }

    pub fn remove(&mut self, key: i32) -> bool {
        match self.items.iter().position(|k| *k == key) {
            Some(p) => {
                self.items.remove(p);
                true
            }
            None => false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.items.iter().copied()
    }

    pub fn as_slice(&self) -> &[i32] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl FromIterator<i32> for OrdSet {
    fn from_iter<T: IntoIterator<Item = i32>>(iter: T) -> Self {
        let mut s = OrdSet::new();
        for k in iter {
            s.add(k);
        }
        s
    }
}

/// Set of tiles in insertion order, with constant time for everything: thousands of tiles may burn at once.
///
/// Removing leaves a hole, so walking by position while the set changes behaves like a JavaScript `Set`:
/// what is added meanwhile is visited, what is removed is skipped. `compact` closes the holes.
#[derive(Clone, Debug)]
pub struct TileSet {
    order: Vec<i32>,
    /// Position in `order` plus one, by tile.
    place: Vec<u32>,
    count: usize,
}

impl TileSet {
    pub fn new(tiles: usize) -> Self {
        TileSet { order: Vec::new(), place: vec![0; tiles], count: 0 }
    }

    pub fn has(&self, tile: usize) -> bool {
        self.place[tile] != 0
    }

    pub fn add(&mut self, tile: usize) {
        if self.place[tile] == 0 {
            self.order.push(tile as i32);
            self.place[tile] = self.order.len() as u32;
            self.count += 1;
        }
    }

    pub fn remove(&mut self, tile: usize) {
        let p = self.place[tile];
        if p != 0 {
            self.order[p as usize - 1] = -1;
            self.place[tile] = 0;
            self.count -= 1;
        }
    }

    pub fn clear(&mut self) {
        for &t in &self.order {
            if t >= 0 {
                self.place[t as usize] = 0;
            }
        }
        self.order.clear();
        self.count = 0;
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// How many positions there are to walk, holes included.
    pub fn slots(&self) -> usize {
        self.order.len()
    }

    /// The tile at a position, or `None` for a hole.
    pub fn at(&self, slot: usize) -> Option<usize> {
        let t = self.order[slot];
        (t >= 0).then_some(t as usize)
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.order.iter().filter(|t| **t >= 0).map(|t| *t as usize)
    }

    /// Never call while walking the set.
    pub fn compact(&mut self) {
        if self.count == self.order.len() {
            return;
        }
        self.order.retain(|t| *t >= 0);
        for (k, t) in self.order.iter().enumerate() {
            self.place[*t as usize] = k as u32 + 1;
        }
    }
}
