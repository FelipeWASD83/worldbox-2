//! Sounds made by code, with no file: filtered noise for the world, short voices for what happens and for the
//! buttons. Photos and tests never create a [`Sound`], so they never touch the speakers.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::Arc;
use std::time::{Duration, Instant};

use game_ui_kit::Cue;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame, Panning, Tween};
use sim::data::biome;

use crate::app::{App, Fx, Noise};

pub const RATE: u32 = 44_100;

/// White noise that is always the same.
struct Hiss(u32);

impl Hiss {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32 * 2.0 - 1.0
    }

    /// Between 0 and 1.
    fn chance(&mut self) -> f32 {
        self.next() * 0.5 + 0.5
    }
}

#[derive(Clone, Copy)]
enum Band {
    Low,
    Middle,
    High,
}

/// A filter whose frequency can move.
#[derive(Default)]
struct Filter {
    low: f32,
    band: f32,
}

impl Filter {
    fn step(&mut self, x: f32, freq: f32, q: f32, band: Band) -> f32 {
        let g = (std::f32::consts::PI * (freq / RATE as f32).min(0.45)).tan();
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

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
    /// Without its highest part, so that nothing hurts in a headphone.
    Saw,
}

struct Tape {
    samples: Vec<f32>,
    hiss: Hiss,
}

impl Tape {
    fn new(seconds: f32, seed: u32) -> Self {
        Self { samples: vec![0.0; (seconds * RATE as f32) as usize], hiss: Hiss(seed.wrapping_mul(0x9E37_79B1) | 1) }
    }

    fn add(&mut self, at: f32, k: usize, v: f32) {
        if let Some(s) = self.samples.get_mut((at * RATE as f32) as usize + k) {
            *s += v;
        }
    }

    /// Rises fast and dies away until the end.
    fn shape(t: f32, rise: f32, long: f32) -> f32 {
        if t < rise { t / rise } else { 0.0001f32.powf((t - rise) / (long - rise).max(0.001)) }
    }

    fn noise(mut self, at: f32, loud: f32, long: f32, band: Band, from: f32, to: f32, q: f32) -> Self {
        let mut f = Filter::default();
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            let freq = from * (to.max(20.0) / from).powf(t / long);
            let v = f.step(self.hiss.next(), freq, q, band);
            self.add(at, k, v * loud * Self::shape(t, 0.02f32.min(long * 0.1), long));
        }
        self
    }

    fn tone(mut self, at: f32, loud: f32, freq: f32, long: f32, wave: Wave, rise: f32) -> Self {
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            let p = TAU * freq * t;
            let v = match wave {
                Wave::Sine => p.sin(),
                Wave::Triangle => p.sin() - (p * 3.0).sin() / 9.0 + (p * 5.0).sin() / 25.0,
                Wave::Saw => (1..=12).map(|n| n as f32).filter(|n| freq * n < 3200.0).map(|n| (p * n).sin() / n).sum::<f32>() * 0.6,
            };
            self.add(at, k, v * loud * Self::shape(t, rise, long));
        }
        self
    }

    fn chirp(mut self, at: f32, loud: f32, from: f32, to: f32, long: f32) -> Self {
        let mut phase = 0.0;
        for k in 0..(long * RATE as f32) as usize {
            let t = k as f32 / RATE as f32;
            phase += TAU * from * (to / from).powf(t / long) / RATE as f32;
            self.add(at, k, phase.sin() * loud * (std::f32::consts::PI * t / long).sin());
        }
        self
    }

    fn end(self) -> Vec<f32> {
        let mut out = self.samples;
        let peak = out.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        if peak > 0.95 {
            out.iter_mut().for_each(|v| *v *= 0.95 / peak);
        }
        // never cut in the middle of a wave
        let n = out.len();
        for (k, v) in out.iter_mut().rev().take(220.min(n)).enumerate() {
            *v *= k as f32 / 220.0;
        }
        out
    }
}

/// What the sounds of the world are made of. `seed` gives the same kind of sound with another grain.
pub fn noise(n: Noise, seed: u32) -> Vec<f32> {
    use Band::{High, Low, Middle};
    use Wave::{Saw, Sine, Triangle};
    let tape = |s| Tape::new(s, seed + 7);
    let mut luck = Hiss(seed * 977 + 5);
    let chord = |notes: &[f32]| notes.iter().enumerate().fold(tape(2.0), |t, (k, f)| t.tone(k as f32 * 0.06, 0.4, *f, 1.6, Sine, 0.02));
    match n {
        Noise::Thunder => tape(2.3).noise(0.0, 0.9, 0.12, High, 3000.0, 1500.0, 1.0).noise(0.0, 1.6, 2.2, Low, 900.0, 60.0, 0.7),
        Noise::Boom => tape(1.7).noise(0.0, 1.8, 1.6, Low, 600.0, 55.0, 0.8).tone(0.0, 0.6, 55.0, 1.2, Sine, 0.01),
        Noise::Eruption => tape(1.9).noise(0.0, 1.9, 1.8, Low, 500.0, 70.0, 0.8).tone(0.0, 0.6, 62.0, 1.5, Sine, 0.02),
        Noise::Rumble => tape(1.9).noise(0.0, 2.6, 1.8, Low, 140.0, 40.0, 1.2),
        Noise::Crackle => (0..4).fold(tape(0.3), |t, k| {
            let (at, loud) = (k as f32 * 0.045 + luck.chance() * 0.03, 0.5 + luck.chance() * 0.5);
            t.noise(at, loud, 0.05, High, 2500.0, 1800.0, 1.0)
        }),
        Noise::Hit => tape(0.14).noise(0.0, 1.0, 0.09, Middle, 900.0, 300.0, 2.0).tone(0.0, 0.3, 1400.0 + luck.chance() * 600.0, 0.12, Triangle, 0.005),
        // partials of a bell: each one dies in its own time
        Noise::Bell => tape(2.3).tone(0.0, 0.6, 523.0, 2.2, Sine, 0.005).tone(0.0, 0.27, 523.0 * 2.76, 1.2, Sine, 0.005).tone(0.0, 0.12, 523.0 * 5.4, 0.6, Sine, 0.005),
        Noise::Crumble => (0..5).fold(tape(1.5).noise(0.0, 1.3, 1.4, Low, 1200.0, 80.0, 0.8), |t, k| t.noise(0.12 + k as f32 * 0.14, 0.6, 0.15, Middle, 700.0, 200.0, 3.0)),
        Noise::Fanfare => [523.0, 659.0, 784.0].iter().enumerate().fold(tape(0.7), |t, (k, f)| t.tone(k as f32 * 0.11, 0.6, *f, 0.35, Triangle, 0.01)),
        Noise::Splash => tape(0.65).noise(0.0, 1.0, 0.6, Middle, 1400.0, 300.0, 0.9),
        Noise::Gust => tape(1.5).noise(0.0, 1.0, 1.4, Middle, 300.0, 900.0, 1.5),
        Noise::Earth => tape(0.3).noise(0.0, 1.5, 0.25, Low, 400.0, 120.0, 1.0),
        Noise::Tap => tape(0.08).tone(0.0, 0.8, 880.0, 0.06, Triangle, 0.005),
        // two low notes of a horn: the fifth below, then the octave
        Noise::Horn => tape(2.1).tone(0.0, 0.5, 110.0, 0.9, Saw, 0.12).tone(0.0, 0.3, 165.0, 0.9, Saw, 0.12).tone(0.7, 0.5, 110.0, 1.3, Saw, 0.12).tone(0.7, 0.3, 220.0, 1.3, Saw, 0.12),
        Noise::Drum => (0..3).fold(tape(1.0), |t, k| t.tone(k as f32 * 0.22, 0.8, 70.0, 0.4, Sine, 0.003).noise(k as f32 * 0.22, 0.6, 0.15, Low, 400.0, 100.0, 1.0)),
        Noise::Peace => chord(&[392.0, 494.0, 587.0]),
        Noise::Alliance => chord(&[440.0, 554.0, 659.0, 880.0]),
        Noise::Discovery => chord(&[1047.0, 1319.0]),
    }
    .end()
}

fn bird(seed: u32) -> Vec<f32> {
    let mut luck = Hiss(seed * 7919 + 3);
    let base = 2600.0 + luck.chance() * 1400.0;
    let mut t = Tape::new(0.8, seed);
    let mut at = 0.0;
    for _ in 0..2 + (luck.chance() * 3.0) as usize {
        t = t.chirp(at, 0.8, base, base * (1.3 + luck.chance() * 0.4), 0.08);
        at += 0.11 + luck.chance() * 0.05;
    }
    t.end()
}

/// Plastic molds knocking on a tray.
fn cue(c: Cue) -> Vec<f32> {
    use Band::Middle;
    use Wave::{Sine, Triangle};
    let t = |s| Tape::new(s, 31);
    match c {
        Cue::Move => t(0.05).tone(0.0, 0.3, 620.0, 0.045, Triangle, 0.002),
        Cue::Confirm => t(0.14).noise(0.0, 0.5, 0.03, Middle, 1800.0, 900.0, 1.0).tone(0.0, 0.5, 330.0, 0.07, Triangle, 0.002).tone(0.045, 0.45, 495.0, 0.09, Triangle, 0.002),
        Cue::Back => t(0.14).noise(0.0, 0.4, 0.03, Middle, 1400.0, 700.0, 1.0).tone(0.0, 0.5, 440.0, 0.06, Triangle, 0.002).tone(0.045, 0.45, 294.0, 0.09, Triangle, 0.002),
        Cue::Change => t(0.06).tone(0.0, 0.4, 740.0, 0.055, Triangle, 0.002),
        Cue::Denied => t(0.2).tone(0.0, 0.5, 147.0, 0.08, Triangle, 0.003).tone(0.09, 0.5, 131.0, 0.1, Triangle, 0.003),
        Cue::Notice => t(0.5).tone(0.0, 0.4, 659.0, 0.4, Sine, 0.005).tone(0.08, 0.35, 988.0, 0.4, Sine, 0.005),
    }
    .end()
}

const LONG: f32 = 14.0;

/// Wind, sea, rain and fire: noise through a filter that breathes, and whose end meets its beginning.
fn ambient(kind: usize) -> Vec<f32> {
    let (band, freq, q) = [(Band::Middle, 420.0, 0.6), (Band::Low, 520.0, 0.7), (Band::High, 2600.0, 0.4), (Band::Middle, 1800.0, 1.4)][kind];
    let mut hiss = Hiss(0x51ED_270B ^ (kind as u32 * 7_919_113));
    let mut f = Filter::default();
    let (n, cross) = ((LONG * RATE as f32) as usize, RATE as usize);
    let mut out: Vec<f32> = (0..n + cross)
        .map(|k| {
            // whole turns in the length of the loop
            let breath = (TAU * k as f32 / n as f32 * (1.0 + kind as f32 % 2.0)).sin();
            f.step(hiss.next(), freq * (1.0 + breath * 0.35), q, band)
        })
        .collect();
    for k in 0..cross {
        let t = k as f32 / cross as f32;
        out[k] = out[k] * t.sqrt() + out[n + k] * (1.0 - t).sqrt();
    }
    out.truncate(n);
    out
}

fn data(samples: Vec<f32>) -> StaticSoundData {
    let frames: Arc<[Frame]> = samples.into_iter().map(|v| Frame::from_mono(v.clamp(-1.0, 1.0))).collect();
    StaticSoundData { sample_rate: RATE, frames, settings: StaticSoundSettings::default(), slice: None }
}

fn loud(v: f32) -> Decibels {
    if v < 0.001 { Decibels::SILENCE } else { Decibels(20.0 * v.log10()) }
}

const NOISES: [Noise; 18] = [
    Noise::Thunder, Noise::Boom, Noise::Eruption, Noise::Rumble, Noise::Crackle, Noise::Hit, Noise::Bell, Noise::Crumble, Noise::Fanfare,
    Noise::Splash, Noise::Gust, Noise::Earth, Noise::Tap, Noise::Horn, Noise::Drum, Noise::Peace, Noise::Alliance, Noise::Discovery,
];

/// Milliseconds between two of the same kind: what keeps a great fire from becoming a hiss.
fn rest(n: Noise) -> u64 {
    match n {
        Noise::Crackle => 350,
        Noise::Hit => 140,
        Noise::Tap => 90,
        Noise::Earth => 160,
        Noise::Splash => 220,
        Noise::Discovery => 900,
        Noise::Bell => 600,
        _ => 60,
    }
}

/// How loud each of the four sounds of the place should be: wind, sea, rain, fire. And whether a bird may sing.
pub fn surroundings(app: &App) -> ([f32; 4], bool) {
    let s = app.worker.lock();
    let v = &s.view;
    if v.width == 0 {
        return ([0.0; 4], false);
    }
    let [x0, y0, x1, y1] = app.camera.area();
    let (mut water, mut fire, mut seen) = (0.0, 0.0, 0.0f32);
    // a net of points over the screen: what is water, what burns
    for j in 0..24 {
        for i in 0..36 {
            let (x, y) = (x0 + (x1 - x0) * (i as f32 + 0.5) / 36.0, y0 + (y1 - y0) * (j as f32 + 0.5) / 24.0);
            if x < 0.0 || y < 0.0 || x >= v.width as f32 || y >= v.height as f32 {
                continue;
            }
            let k = v.idx(x as usize, y as usize);
            seen += 1.0;
            let b = v.base[k][1] as usize;
            water += f32::from(u8::from(b <= biome::LAKE));
            fire += f32::from(u8::from(v.extra[k][0] > 0));
        }
    }
    let water = water / seen.max(1.0);
    let rain: f32 = v.clouds.iter().filter(|c| c.kind == 1 && c.strength >= 0.3 && c.x + c.radius > x0 && c.x - c.radius < x1 && c.y + c.radius > y0 && c.y - c.radius < y1).map(|c| c.strength * 0.35).sum();
    let near = ((app.camera.scale - 5.0) / 20.0).clamp(0.0, 1.0);
    let still = if app.speed == 0 { 0.35 } else { 1.0 };
    let winter = if app.facts.season == 3 { 1.8 } else { 1.0 };
    let levels = [(0.05 + (1.0 - near) * 0.09) * winter, water * (0.08 + near * 0.1), (rain * (0.6 + near * 0.6)).min(0.22), (fire * 0.03 * (0.3 + near)).min(0.25)];
    (levels.map(|v| v * still), app.speed > 0 && near > 0.35 && water < 0.6 && app.facts.season < 2)
}

pub struct Sound {
    manager: AudioManager<DefaultBackend>,
    noises: Vec<[StaticSoundData; 3]>,
    cues: Vec<(Cue, StaticSoundData)>,
    birds: Vec<StaticSoundData>,
    loops: Vec<StaticSoundHandle>,
    set: [f32; 4],
    last: HashMap<Noise, Instant>,
    looked: Instant,
    luck: Hiss,
}

impl Sound {
    /// None when the computer has no way to play.
    pub fn new() -> Option<Self> {
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok()?;
        let loops = (0..4).filter_map(|k| manager.play(data(ambient(k)).loop_region(0.0..).volume(Decibels::SILENCE)).ok()).collect();
        Some(Self {
            manager,
            noises: NOISES.iter().map(|n| std::array::from_fn(|k| data(noise(*n, k as u32)))).collect(),
            cues: [Cue::Move, Cue::Confirm, Cue::Back, Cue::Change, Cue::Denied, Cue::Notice].into_iter().map(|c| (c, data(cue(c)))).collect(),
            birds: (0..6).map(|k| data(bird(k))).collect(),
            loops,
            set: [-1.0; 4],
            last: HashMap::new(),
            looked: Instant::now(),
            luck: Hiss(0x1234_5678),
        })
    }

    /// Plays what was heard in this frame and follows the place that is on the screen.
    pub fn update(&mut self, app: &mut App, awake: bool) {
        let c = &app.choices;
        let master = if awake { c.master } else { 0.0 };
        let (effects, quiet) = (master * c.effects, master * c.ambient);
        for fx in std::mem::take(&mut app.sounds) {
            match fx {
                Fx::Interface(c) => {
                    if let Some((_, d)) = self.cues.iter().find(|(k, _)| *k == c) {
                        let _ = self.manager.play(d.clone().volume(loud(effects * 0.5)));
                    }
                }
                Fx::World(n, side, volume) => {
                    let now = Instant::now();
                    if self.last.get(&n).is_some_and(|t| now - *t < Duration::from_millis(rest(n))) {
                        continue;
                    }
                    self.last.insert(n, now);
                    if let Some(k) = NOISES.iter().position(|k| *k == n) {
                        let one = &self.noises[k][(self.luck.chance() * 2.99) as usize];
                        let _ = self.manager.play(one.clone().volume(loud(effects * volume * 1.6)).panning(Panning(side)));
                    }
                }
            }
        }
        if self.looked.elapsed() < Duration::from_millis(250) {
            return;
        }
        self.looked = Instant::now();
        let (levels, sings) = if app.playing.is_some() { surroundings(app) } else { ([0.03, 0.03, 0.0, 0.0], false) };
        for (k, l) in self.loops.iter_mut().enumerate() {
            let wanted = levels[k] * quiet * 2.4;
            if (wanted - self.set[k]).abs() > 0.002 {
                self.set[k] = wanted;
                l.set_volume(loud(wanted), Tween { duration: Duration::from_millis(900), ..Default::default() });
            }
        }
        if sings && self.luck.chance() < 0.18 {
            let k = (self.luck.chance() * 5.99) as usize;
            let side = self.luck.next() * 0.7;
            let _ = self.manager.play(self.birds[k].clone().volume(loud(quiet * 0.16)).panning(Panning(side)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_and_none_hurts() {
        let mut all: Vec<(String, Vec<f32>)> = NOISES.iter().map(|n| (format!("{n:?}"), noise(*n, 1))).collect();
        all.extend((0..4).map(|k| (format!("ambient {k}"), ambient(k))));
        all.extend((0..6).map(|k| (format!("bird {k}"), bird(k))));
        all.extend([Cue::Move, Cue::Confirm, Cue::Back, Cue::Change, Cue::Denied, Cue::Notice].map(|c| (format!("{c:?}"), cue(c))));
        for (name, s) in all {
            let peak = s.iter().fold(0.0f32, |a, v| a.max(v.abs()));
            let mean = s.iter().sum::<f32>() / s.len() as f32;
            assert!(s.iter().all(|v| v.is_finite()), "{name}");
            assert!((0.05..=2.0).contains(&peak), "{name} peaks at {peak}");
            assert!(mean.abs() < 0.02, "{name} is off its center: {mean}");
        }
    }
}
