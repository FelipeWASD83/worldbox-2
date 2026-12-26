//! Deterministic random numbers (xoshiro128**).
//!
//! The whole simulation hangs on this: same seed and same sequence of calls, same world. Nothing inside a
//! system may draw from anywhere else; purely visual effects use a generator of their own.

#[derive(Clone, Debug)]
pub struct Rng {
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

impl Rng {
    pub fn from_u32(seed: u32) -> Self {
        // splitmix32 spreads the seed over the four words
        let mut x = seed;
        let mut next = || {
            x = x.wrapping_add(0x9e37_79b9);
            let mut z = x;
            z = (z ^ (z >> 16)).wrapping_mul(0x21f0_aaad);
            z = (z ^ (z >> 15)).wrapping_mul(0x735a_2d97);
            z ^ (z >> 15)
        };
        let mut r = Rng { a: next(), b: next(), c: next(), d: next() };
        if r.a | r.b | r.c | r.d == 0 {
            r.a = 1;
        }
        r
    }

    pub fn from_text(seed: &str) -> Self {
        Self::from_u32(Self::hash_text(seed))
    }

    /// FNV-1a over UTF-16 units, as the original did, so seeds with accents give the same world.
    pub fn hash_text(text: &str) -> u32 {
        text.encode_utf16().fold(2_166_136_261, |h, u| (h ^ u as u32).wrapping_mul(16_777_619))
    }

    #[inline]
    pub fn u32(&mut self) -> u32 {
        let t = self.b << 9;
        let r = self.b.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        self.c ^= self.a;
        self.d ^= self.b;
        self.b ^= self.c;
        self.a ^= self.d;
        self.c ^= t;
        self.d = self.d.rotate_left(11);
        r
    }

    /// In [0, 1).
    #[inline]
    pub fn f(&mut self) -> f64 {
        self.u32() as f64 / 4_294_967_296.0
    }

    /// In [min, max).
    #[inline]
    pub fn range(&mut self, min: f64, max: f64) -> f64 {
        min + self.f() * (max - min)
    }

    /// Integer in [0, n).
    #[inline]
    pub fn int(&mut self, n: usize) -> usize {
        (self.u32() % n as u32) as usize
    }

    /// Integer in [min, max], both included.
    #[inline]
    pub fn int_range(&mut self, min: i32, max: i32) -> i32 {
        min + self.int((max - min + 1) as usize) as i32
    }

    #[inline]
    pub fn chance(&mut self, p: f64) -> bool {
        self.f() < p
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.int(items.len())]
    }

    /// Fisher-Yates from the end.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.int(i + 1);
            items.swap(i, j);
        }
    }

    /// The four words as the original wrote them to the save: the first three come out signed there.
    pub fn state(&self) -> [i64; 4] {
        [self.a as i32 as i64, self.b as i32 as i64, self.c as i32 as i64, self.d as i64]
    }

    pub fn restore(state: [i64; 4]) -> Self {
        Rng { a: state[0] as u32, b: state[1] as u32, c: state[2] as u32, d: state[3] as u32 }
    }
}
