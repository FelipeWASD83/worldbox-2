//! Sine and cosine as V8 computes them: the fdlibm of 1993, not the FreeBSD revision that the `libm` crate
//! and every C library follow. They differ in the last bit about once in a hundred, and one bit is enough to
//! split two worlds of the same seed.

const PIO2_1: f64 = f64::from_bits(0x3FF921FB54400000);
const PIO2_1T: f64 = f64::from_bits(0x3DD0B4611A626331);
const PIO2_2: f64 = f64::from_bits(0x3DD0B4611A600000);
const PIO2_2T: f64 = f64::from_bits(0x3BA3198A2E037073);
const PIO2_3: f64 = f64::from_bits(0x3BA3198A2E000000);
const PIO2_3T: f64 = f64::from_bits(0x397B839A252049C1);

const S1: f64 = f64::from_bits(0xBFC5555555555549);
const S2: f64 = f64::from_bits(0x3F8111111110F8A6);
const S3: f64 = f64::from_bits(0xBF2A01A019C161D5);
const S4: f64 = f64::from_bits(0x3EC71DE357B1FE7D);
const S5: f64 = f64::from_bits(0xBE5AE5E68A2B9CEB);
const S6: f64 = f64::from_bits(0x3DE5D93A5ACFD57C);

const C1: f64 = f64::from_bits(0x3FA555555555554C);
const C2: f64 = f64::from_bits(0xBF56C16C16C15177);
const C3: f64 = f64::from_bits(0x3EFA01A019CB1590);
const C4: f64 = f64::from_bits(0xBE927E4F809C52AD);
const C5: f64 = f64::from_bits(0x3E21EE9EBDB4B1C4);
const C6: f64 = f64::from_bits(0xBDA8FAE9BE8838D4);

fn high(x: f64) -> i32 {
    (x.to_bits() >> 32) as i32
}

pub fn sin(x: f64) -> f64 {
    let ix = high(x) & 0x7fffffff;
    if ix > 0x413921FB {
        return libm::sin(x); // past 2^19 quarter turns: no angle of the game gets there
    }
    if ix <= 0x3FE921FB {
        return if ix < 0x3E400000 { x } else { kernel_sin(x, None) };
    }
    let (n, y0, y1) = reduce(x);
    match n & 3 {
        0 => kernel_sin(y0, Some(y1)),
        1 => kernel_cos(y0, y1),
        2 => -kernel_sin(y0, Some(y1)),
        _ => -kernel_cos(y0, y1),
    }
}

pub fn cos(x: f64) -> f64 {
    let ix = high(x) & 0x7fffffff;
    if ix > 0x413921FB {
        return libm::cos(x);
    }
    if ix <= 0x3FE921FB {
        return kernel_cos(x, 0.0);
    }
    let (n, y0, y1) = reduce(x);
    match n & 3 {
        0 => kernel_cos(y0, y1),
        1 => -kernel_sin(y0, Some(y1)),
        2 => -kernel_cos(y0, y1),
        _ => kernel_sin(y0, Some(y1)),
    }
}

fn kernel_sin(x: f64, tail: Option<f64>) -> f64 {
    let z = x * x;
    let v = z * x;
    let r = S2 + z * (S3 + z * (S4 + z * (S5 + z * S6)));
    match tail {
        None => x + v * (S1 + z * r),
        Some(y) => x - ((z * (0.5 * y - v * r) - y) - v * S1),
    }
}

fn kernel_cos(x: f64, y: f64) -> f64 {
    let ix = high(x) & 0x7fffffff;
    if ix < 0x3E400000 {
        return 1.0;
    }
    let z = x * x;
    let r = z * (C1 + z * (C2 + z * (C3 + z * (C4 + z * (C5 + z * C6)))));
    if ix < 0x3FD33333 {
        return 1.0 - (0.5 * z - (z * r - x * y));
    }
    let qx = if ix > 0x3FE90000 { 0.28125 } else { f64::from_bits(((ix - 0x00200000) as u64) << 32) };
    let iz = 0.5 * z - qx;
    (1.0 - qx) - (iz - (z * r - x * y))
}

/// Which quarter turn, and what is left of the angle as a sum of two numbers.
fn reduce(x: f64) -> (i32, f64, f64) {
    let ix = high(x) & 0x7fffffff;
    let t = x.abs();
    let (n, y0, y1);
    if ix < 0x4002D97C {
        n = 1;
        let mut z = t - PIO2_1;
        let mut tail = PIO2_1T;
        if ix == 0x3FF921FB {
            z -= PIO2_2;
            tail = PIO2_2T;
        }
        y0 = z - tail;
        y1 = (z - y0) - tail;
    } else {
        n = (t * std::f64::consts::FRAC_2_PI + 0.5) as i32;
        let f = n as f64;
        let mut r = t - f * PIO2_1;
        let mut w = f * PIO2_1T;
        let mut y = r - w;
        if n >= 32 || ix == high(f * std::f64::consts::FRAC_PI_2) {
            let lost = |y: f64| (ix >> 20) - ((high(y) >> 20) & 0x7ff);
            if lost(y) > 16 {
                let before = r;
                w = f * PIO2_2;
                r = before - w;
                w = f * PIO2_2T - ((before - r) - w);
                y = r - w;
                if lost(y) > 49 {
                    let before = r;
                    w = f * PIO2_3;
                    r = before - w;
                    w = f * PIO2_3T - ((before - r) - w);
                    y = r - w;
                }
            }
        }
        y0 = y;
        y1 = (r - y) - w;
    }
    if x < 0.0 { (-n, -y0, -y1) } else { (n, y0, y1) }
}

#[cfg(test)]
mod tests {
    /// Values printed by V8, among the ones where the `libm` crate gives another last bit.
    #[test]
    fn as_v8() {
        for (x, sin, cos) in include!("../tests/golden/trig.txt") {
            assert_eq!(super::sin(x), sin, "sin {x}");
            assert_eq!(super::cos(x), cos, "cos {x}");
        }
    }
}
