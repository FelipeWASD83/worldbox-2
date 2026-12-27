//! What every sound is made of: noise, filters, strings, bells, throats and a room for them to ring in.

use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 44_100;
const RATE_F: f32 = RATE as f32;

/// White noise that is always the same.
pub struct Hiss(pub u32);

impl Hiss {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// Between 0 and 1.
    pub fn chance(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }

    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.chance()
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Band {
    Low,
    Middle,
    High,
}

/// A filter whose frequency can move.
#[derive(Default, Clone, Copy)]
pub struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    pub fn step(&mut self, x: f32, freq: f32, q: f32, band: Band) -> f32 {
        let g = (PI * (freq / RATE_F).min(0.45)).tan();
        let k = 1.0 / q.max(0.1);
        let a = 1.0 / (1.0 + g * (g + k));
        let high = (x - self.low - (g + k) * self.band) * a;
        let mid = g * high + self.band;
        let low = g * mid + self.low;
        self.band = g * high + mid;
        self.low = g * mid + low;
        match band {
            Band::Low => low,
            Band::Middle => mid * k,
            Band::High => high,
        }
    }
}

/// How a noise changes while it lasts.
#[derive(Clone, Copy)]
pub struct Breath {
    pub at: f32,
    pub long: f32,
    pub loud: f32,
    pub rise: f32,
    pub band: Band,
    pub from: f32,
    pub to: f32,
    pub q: f32,
    /// 0 is the same in both ears, 1 is one noise for each.
    pub wide: f32,
}

impl Default for Breath {
    fn default() -> Self {
        Self { at: 0.0, long: 0.5, loud: 1.0, rise: 0.004, band: Band::Low, from: 800.0, to: 200.0, q: 0.8, wide: 0.6 }
    }
}

/// One syllable of a throat.
#[derive(Clone, Copy)]
pub struct Cry {
    pub at: f32,
    pub long: f32,
    pub loud: f32,
    /// The note at the start, in the middle and at the end.
    pub pitch: [f32; 3],
    /// Three resonances of the mouth.
    pub mouth: [f32; 3],
    /// How much the note trembles, and how many times a second.
    pub shiver: (f32, f32),
    /// Air mixed with the voice, 0 to 1.
    pub air: f32,
    /// How broken the voice is, 0 to 1.
    pub rough: f32,
    pub rise: f32,
}

impl Default for Cry {
    fn default() -> Self {
        Self { at: 0.0, long: 0.3, loud: 1.0, pitch: [220.0; 3], mouth: [600.0, 1200.0, 2600.0], shiver: (0.0, 6.0), air: 0.1, rough: 0.0, rise: 0.03 }
    }
}

/// A recording in the making, one row for each ear.
pub struct Tape {
    pub ears: [Vec<f32>; 2],
    pub hiss: Hiss,
}

/// Rises fast and dies away until the end.
fn fade(t: f32, rise: f32, long: f32) -> f32 {
    if t < rise { t / rise } else { 0.001f32.powf((t - rise) / (long - rise).max(0.001)) * ((long - t) / 0.01).clamp(0.0, 1.0) }
}

/// Loudness of each ear for a side from -1 to 1.
pub fn sides(side: f32) -> [f32; 2] {
    let a = (side.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    [a.cos() * 1.2, a.sin() * 1.2]
}

impl Tape {
    pub fn new(seconds: f32, seed: u32) -> Self {
        let n = (seconds * RATE_F) as usize;
        Self { ears: [vec![0.0; n], vec![0.0; n]], hiss: Hiss(seed.wrapping_mul(0x9E37_79B1) | 1) }
    }

    pub fn len(&self) -> usize {
        self.ears[0].len()
    }

    #[inline]
    fn add(&mut self, k: usize, v: [f32; 2]) {
        if k < self.ears[0].len() {
            self.ears[0][k] += v[0];
            self.ears[1][k] += v[1];
        }
    }

    pub fn noise(mut self, b: Breath) -> Self {
        let mut f = [Filter::default(); 2];
        let start = (b.at * RATE_F) as usize;
        for k in 0..(b.long * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            let freq = b.from * (b.to.max(20.0) / b.from).powf(t / b.long);
            let same = self.hiss.next();
            let v = std::array::from_fn(|e| {
                let own = same * (1.0 - b.wide) + self.hiss.next() * b.wide;
                f[e].step(own, freq, b.q, b.band) * b.loud * fade(t, b.rise, b.long)
            });
            self.add(start + k, v);
        }
        self
    }

    /// Sines that die each in its own time: (times the note, loudness, seconds). Bells, bars, glass, drums.
    pub fn partials(mut self, at: f32, freq: f32, loud: f32, side: f32, parts: &[(f32, f32, f32)]) -> Self {
        self.ring(at, freq, loud, side, 0.002, parts);
        self
    }

    pub fn ring(&mut self, at: f32, freq: f32, loud: f32, side: f32, rise: f32, parts: &[(f32, f32, f32)]) {
        let ears = sides(side);
        let start = (at * RATE_F) as usize;
        for &(times, own, long) in parts {
            let f = freq * times;
            if f > 15_000.0 {
                continue;
            }
            // a sine by turning a vector: much cheaper than asking for each one
            let (sn, cs) = (TAU * f / RATE_F).sin_cos();
            let (mut x, mut y) = (1.0f32, 0.0f32);
            let falls = 0.001f32.powf(1.0 / (long * RATE_F));
            let mut level = own * loud;
            for k in 0..(long * RATE_F) as usize {
                (x, y) = (x * cs - y * sn, x * sn + y * cs);
                let v = y * level * ((k as f32 / RATE_F) / rise).min(1.0);
                level *= falls;
                self.add(start + k, [v * ears[0], v * ears[1]]);
            }
        }
    }

    /// A note that slides, round like a whistle.
    pub fn slide(mut self, at: f32, long: f32, loud: f32, from: f32, to: f32, side: f32) -> Self {
        let ears = sides(side);
        let mut phase = 0.0;
        let start = (at * RATE_F) as usize;
        for k in 0..(long * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            phase += TAU * from * (to / from).powf(t / long) / RATE_F;
            let v = (phase.sin() + 0.18 * (phase * 2.0).sin()) * loud * (PI * t / long).sin().powf(0.7);
            self.add(start + k, [v * ears[0], v * ears[1]]);
        }
        self
    }

    /// A skin hit: the note falls as it stops trembling.
    pub fn drum(mut self, at: f32, freq: f32, loud: f32, long: f32, side: f32) -> Self {
        self.beat(at, freq, loud, long, side);
        self
    }

    pub fn beat(&mut self, at: f32, freq: f32, loud: f32, long: f32, side: f32) {
        let ears = sides(side);
        let start = (at * RATE_F) as usize;
        let mut phase = 0.0;
        let mut f = Filter::default();
        for k in 0..(long * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            phase += TAU * freq * (1.0 + 1.6 * (-t * 38.0).exp()) / RATE_F;
            let skin = f.step(self.hiss.next(), freq * 9.0, 0.9, Band::Low) * (-t * 60.0).exp() * 1.4;
            let v = (phase.sin() * fade(t, 0.002, long) + skin) * loud;
            self.add(start + k, [v * ears[0], v * ears[1]]);
        }
    }

    /// A string pulled by a finger. `bright` 0 to 1.
    pub fn pluck(&mut self, at: f32, freq: f32, loud: f32, long: f32, bright: f32, side: f32) {
        let ears = sides(side);
        let start = (at * RATE_F) as usize;
        let size = RATE_F / freq - 0.5;
        let whole = size.floor().max(2.0) as usize;
        let part = size - whole as f32;
        // the finger: noise made round, with the place where it pulls missing
        let mut line = vec![0.0f32; whole];
        let mut soft = 0.0;
        for v in &mut line {
            soft += (self.hiss.next() - soft) * (0.25 + bright * 0.7);
            *v = soft;
        }
        let shift = (whole / 5).max(1);
        let copy = line.clone();
        for (k, v) in line.iter_mut().enumerate() {
            *v -= copy[(k + shift) % copy.len()] * 0.7;
        }
        let mean = line.iter().sum::<f32>() / line.len() as f32;
        let peak = line.iter().fold(0.01f32, |a, v| a.max((v - mean).abs()));
        line.iter_mut().for_each(|v| *v = (*v - mean) / peak);
        let keep = 0.001f32.powf(1.0 / (long * freq));
        let (mut at_, mut last, mut before) = (0usize, 0.0f32, 0.0f32);
        for k in 0..(long * RATE_F) as usize {
            let now = line[at_];
            // the average of two is the string losing its brightness; the part of a sample keeps it in tune
            let mean = (now + last) * 0.5;
            last = now;
            let tuned = mean + (before - mean) * part;
            before = mean;
            line[at_] = tuned * keep;
            at_ = (at_ + 1) % line.len();
            let end = ((long - k as f32 / RATE_F) / 0.05).min(1.0);
            let v = now * loud * end * (k as f32 / 40.0).min(1.0);
            self.add(start + k, [v * ears[0], v * ears[1]]);
        }
    }

    /// Bows: three strings a little out of tune in each ear, through a filter that opens.
    pub fn bow(&mut self, at: f32, freq: f32, loud: f32, long: f32, rise: f32, bright: f32) {
        let start = (at * RATE_F) as usize;
        let tail = (long * 0.35).clamp(0.12, 1.2);
        let mut phase: [[f32; 3]; 2] = std::array::from_fn(|_| std::array::from_fn(|_| self.hiss.chance()));
        let off = [[-0.0042, 0.0011, 0.0050], [-0.0055, -0.0008, 0.0036]];
        let mut f = [Filter::default(); 2];
        for k in 0..((long + tail) * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            let env = (t / rise).min(1.0) * if t > long { 1.0 - (t - long) / tail } else { 1.0 };
            let sway = 1.0 + 0.0022 * (TAU * 4.7 * t).sin() * (t / 0.6).min(1.0);
            let cut = (freq * (2.0 + 4.0 * bright) + 500.0) * (0.55 + 0.45 * env);
            let v: [f32; 2] = std::array::from_fn(|e| {
                let mut s = 0.0;
                for n in 0..3 {
                    let step = freq * (1.0 + off[e][n]) * sway / RATE_F;
                    phase[e][n] = (phase[e][n] + step).fract();
                    s += saw(phase[e][n], step);
                }
                f[e].step(s / 3.0, cut, 0.6, Band::Low) * loud * env * env
            });
            // in a room each ear also hears the other side
            self.add(start + k, [v[0] * 0.8 + v[1] * 0.35, v[1] * 0.8 + v[0] * 0.35]);
        }
    }

    /// Breath over a hole: nearly a sine, with some air and a tremble that comes late.
    pub fn flute(&mut self, at: f32, freq: f32, loud: f32, long: f32, side: f32) {
        let ears = sides(side);
        let start = (at * RATE_F) as usize;
        let tail = 0.12;
        let (mut phase, mut f) = (0.0f32, Filter::default());
        for k in 0..((long + tail) * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            let env = (t / 0.055).min(1.0) * if t > long { 1.0 - (t - long) / tail } else { 1.0 };
            let late = ((t - 0.22) / 0.4).clamp(0.0, 1.0);
            let bend = 1.0 - 0.012 * (-t * 40.0).exp() + 0.0045 * late * (TAU * 5.1 * t).sin();
            phase = (phase + freq * bend / RATE_F).fract();
            let p = phase * TAU;
            let air = f.step(self.hiss.next(), freq * 2.0, 2.0, Band::Middle) * (0.05 + 0.25 * (-t * 30.0).exp());
            let v = (p.sin() + 0.22 * (p * 2.0).sin() + 0.07 * (p * 3.0).sin() + air) * loud * env * (1.0 + 0.08 * late * (TAU * 5.1 * t).sin());
            self.add(start + k, [v * ears[0], v * ears[1]]);
        }
    }

    /// Brass: the louder it gets, the more of its high part is heard.
    pub fn horn(&mut self, at: f32, freq: f32, loud: f32, long: f32, side: f32) {
        let ears = sides(side);
        let start = (at * RATE_F) as usize;
        let tail = 0.22;
        let (mut phase, mut f) = (0.0f32, Filter::default());
        for k in 0..((long + tail) * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            let env = (t / 0.09).min(1.0) * (0.75 + 0.25 * (-t * 3.0).exp()) * if t > long { 1.0 - (t - long) / tail } else { 1.0 };
            let step = freq * (1.0 - 0.02 * (-t * 25.0).exp() + 0.002 * (TAU * 4.6 * t).sin()) / RATE_F;
            phase = (phase + step).fract();
            let v = f.step(saw(phase, step), freq * (1.5 + 5.5 * env * env), 0.9, Band::Low) * loud * env;
            self.add(start + k, [v * ears[0], v * ears[1]]);
        }
    }

    /// The voice of somebody or of an animal: pulses of a throat through the shape of a mouth.
    pub fn cry(mut self, c: Cry) -> Self {
        let start = (c.at * RATE_F) as usize;
        let mut mouth = [Filter::default(); 3];
        let (mut phase, mut wobble) = (0.0f32, 0.0f32);
        for k in 0..(c.long * RATE_F) as usize {
            let t = k as f32 / RATE_F;
            let at = t / c.long;
            let [a, b, z] = c.pitch;
            let note = if at < 0.5 { a * (b / a).powf(at * 2.0) } else { b * (z / b).powf(at * 2.0 - 1.0) };
            wobble += (self.hiss.next() - wobble) * 0.02;
            let step = note * (1.0 + c.shiver.0 * (TAU * c.shiver.1 * t).sin() + wobble * c.rough * 1.6) / RATE_F;
            phase += step;
            // a broken voice skips some of its pulses
            let skip = if c.rough > 0.0 && (phase.floor() as u32 * 7919) % 10 < (c.rough * 5.0) as u32 { 0.35 } else { 1.0 };
            let throat = saw(phase.fract(), step) * skip * (1.0 - c.air) + self.hiss.next() * c.air * 0.8;
            let v: f32 = mouth.iter_mut().zip(c.mouth).zip([1.0, 0.7, 0.35]).map(|((f, freq), l)| f.step(throat, freq, 4.5, Band::Middle) * l).sum();
            let env = (t / c.rise).min(1.0) * ((c.long - t) / (c.long * 0.35)).min(1.0).powf(1.3);
            self.add(start + k, [v * c.loud * env * 0.6; 2]);
        }
        self
    }

    /// Lets it ring in a room. `big` 0 to 1 is how long, `wet` how much of it is heard.
    pub fn room(mut self, big: f32, wet: f32) -> Self {
        const COMBS: [usize; 6] = [1116, 1188, 1277, 1356, 1422, 1557];
        const PASSES: [usize; 3] = [556, 441, 341];
        let back = 0.72 + big * 0.24;
        let mono: Vec<f32> = self.ears[0].iter().zip(&self.ears[1]).map(|(a, b)| (a + b) * 0.5).collect();
        for (e, ear) in self.ears.iter_mut().enumerate() {
            let shift = e * 23;
            let mut out = vec![0.0f32; mono.len()];
            for n in COMBS {
                let mut line = vec![0.0f32; n + shift];
                let (mut at, mut dull) = (0, 0.0f32);
                for (o, x) in out.iter_mut().zip(&mono) {
                    let y = line[at];
                    dull += (y - dull) * 0.62;
                    line[at] = x + dull * back;
                    at = if at + 1 == line.len() { 0 } else { at + 1 };
                    *o += y;
                }
            }
            for n in PASSES {
                let mut line = vec![0.0f32; n + shift];
                let mut at = 0;
                for o in &mut out {
                    let y = line[at];
                    let x = *o + y * 0.5;
                    line[at] = x;
                    at = if at + 1 == line.len() { 0 } else { at + 1 };
                    *o = y - x * 0.5;
                }
            }
            ear.iter_mut().zip(&out).for_each(|(v, o)| *v += o * wet * 0.16);
        }
        self
    }

    /// Takes away what is below, so that nothing pushes the speaker without being heard.
    pub fn clear_below(mut self, freq: f32) -> Self {
        for ear in &mut self.ears {
            let mut f = Filter::default();
            ear.iter_mut().for_each(|v| *v = f.step(*v, freq, 0.7, Band::High));
        }
        self
    }

    /// Brings forward what comes after the hit. `amount` 0 to 1.
    pub fn press(mut self, amount: f32) -> Self {
        let top = self.ears.iter().flatten().fold(1e-6f32, |a, v| a.max(v.abs()));
        let falls = 0.001f32.powf(1.0 / (0.9 * RATE_F));
        let mut env = 0.0f32;
        for k in 0..self.len() {
            let v = self.ears[0][k].abs().max(self.ears[1][k].abs()) / top;
            env = (env * falls).max(v);
            let gain = env.max(0.03).powf(-amount);
            self.ears[0][k] *= gain;
            self.ears[1][k] *= gain;
        }
        self
    }

    /// Every sound leaves here as loud as the others of its kind, soft at the top and closed at both ends.
    pub fn end(self, peak: f32) -> [Vec<f32>; 2] {
        let mut out = self.clear_below(28.0).ears;
        let top = out.iter().flatten().fold(1e-6f32, |a, v| a.max(v.abs()));
        let n = out[0].len();
        for ear in &mut out {
            for (k, v) in ear.iter_mut().enumerate() {
                // pressed a little, as a tape does: the hit stays and the body comes forward
                let x = *v / top * 1.5;
                let close = ((n - k) as f32 / 900.0).min(1.0) * (k as f32 / 16.0).min(1.0);
                *v = x.tanh() / 1.5f32.tanh() * peak * close;
            }
        }
        out
    }
}

/// A saw with its corner made round, so it does not hiss.
fn saw(phase: f32, step: f32) -> f32 {
    let mut v = 2.0 * phase - 1.0;
    let d = step.abs().max(1e-6);
    if phase < d {
        let t = phase / d;
        v -= t + t - t * t - 1.0;
    } else if phase > 1.0 - d {
        let t = (phase - 1.0) / d;
        v -= t * t + t + t + 1.0;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far from the note, in cents, the loudest of its neighbours is.
    fn off(sound: &[f32], freq: f32) -> f32 {
        let power = |f: f32| {
            let (mut a, mut b) = (0.0f64, 0.0f64);
            for (k, v) in sound.iter().enumerate() {
                let hann = 0.5 - 0.5 * (TAU as f64 * k as f64 / sound.len() as f64).cos();
                let p = std::f64::consts::TAU * f as f64 * k as f64 / RATE as f64;
                a += *v as f64 * hann * p.cos();
                b += *v as f64 * hann * p.sin();
            }
            a * a + b * b
        };
        let cents = (-30..=30).map(|k| k as f32 * 2.0);
        cents.max_by(|a, b| power(freq * 2f32.powf(a / 1200.0)).total_cmp(&power(freq * 2f32.powf(b / 1200.0)))).unwrap()
    }

    #[test]
    fn every_instrument_is_in_tune() {
        for freq in [82.4, 146.8, 261.6, 440.0, 659.3, 987.8] {
            let mut all = vec![];
            for k in 0..5 {
                let mut t = Tape::new(1.2, 3);
                match k {
                    0 => t.pluck(0.0, freq, 1.0, 2.0, 0.6, 0.0),
                    1 => t.bow(0.0, freq, 1.0, 1.0, 0.05, 0.6),
                    2 => t.flute(0.0, freq, 1.0, 1.0, 0.0),
                    3 => t.horn(0.0, freq, 1.0, 1.0, 0.0),
                    _ => t.ring(0.0, freq, 1.0, 0.0, 0.002, &[(1.0, 1.0, 1.7)]),
                }
                let heard: Vec<f32> = t.ears[0][6000..36_000].to_vec();
                all.push(off(&heard, freq));
            }
            println!("{freq}: {all:?}");
            assert!(all.iter().all(|c| c.abs() <= 8.0), "{freq}: {all:?}");
        }
    }
}
