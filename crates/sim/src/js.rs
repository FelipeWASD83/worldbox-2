//! The JavaScript number rules the original relied on.
//!
//! The game was born in TypeScript and every world is reproducible from its seed. To keep the same seed
//! giving the same world, the arithmetic here is JavaScript's: `f64` everywhere, stored into typed arrays
//! with their wrapping rules, `Math.round` rounding halves up, and so on.

/// `x | 0`: truncates toward zero and wraps to 32 bits.
#[inline(always)]
pub fn int(x: f64) -> i32 {
    x as i64 as i32
}

/// Store into a `Uint8Array`.
#[inline(always)]
pub fn u8_of(x: f64) -> u8 {
    x as i64 as u8
}

/// Store into an `Int16Array`.
#[inline(always)]
pub fn i16_of(x: f64) -> i16 {
    x as i64 as i16
}

/// `Math.round`: halves go up, also for negatives.
#[inline(always)]
pub fn round(x: f64) -> f64 {
    let r = x.floor();
    if x - r >= 0.5 { r + 1.0 } else { r }
}

/// `Math.hypot` the way V8 computes it: scaled by the largest, with Kahan summation.
/// A plain `sqrt(x*x + y*y)` differs in the last bit, and one bit is enough to split two worlds.
#[inline]
pub fn hypot(x: f64, y: f64) -> f64 {
    let (a, b) = (x.abs(), y.abs());
    let max = if a > b { a } else { b };
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    let mut compensation = 0.0;
    for v in [a, b] {
        let n = v / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    f64::sqrt(sum) * max
}

pub use crate::trig::{cos, sin};

#[inline]
pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

/// `Math.max(lo, Math.min(hi, x))`.
#[inline(always)]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    lo.max(hi.min(x))
}
