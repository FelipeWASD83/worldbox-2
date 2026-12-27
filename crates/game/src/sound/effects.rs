//! What happens in the world and in the buttons, each with its own recipe.

use std::f32::consts::TAU;

use game_ui_kit::Cue;

use super::synth::{Band, Breath, Cry, Filter, Hiss, RATE, Tape};

pub type Stereo = [Vec<f32>; 2];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Noise {
    Thunder,
    Boom,
    /// The bomb that opens the sky.
    Nuke,
    Eruption,
    Rumble,
    /// Something heavy coming down from the sky.
    Fall,
    /// The great bomb coming down, slower.
    Drop,
    /// The black hole letting go of everything.
    Release,
    Crackle,
    Hit,
    Bell,
    Crumble,
    Fanfare,
    Splash,
    Gust,
    Earth,
    /// Leaves, seeds and grass.
    Leaves,
    /// Hammers on wood and stone.
    Build,
    /// Somebody appears.
    Pop,
    Bless,
    Curse,
    Freeze,
    Tap,
    Horn,
    Drum,
    Peace,
    Alliance,
    Discovery,
}

pub const NOISES: [Noise; 28] = [
    Noise::Thunder, Noise::Boom, Noise::Nuke, Noise::Eruption, Noise::Rumble, Noise::Fall, Noise::Drop, Noise::Release, Noise::Crackle, Noise::Hit,
    Noise::Bell, Noise::Crumble, Noise::Fanfare, Noise::Splash, Noise::Gust, Noise::Earth, Noise::Leaves, Noise::Build, Noise::Pop,
    Noise::Bless, Noise::Curse, Noise::Freeze, Noise::Tap, Noise::Horn, Noise::Drum, Noise::Peace, Noise::Alliance, Noise::Discovery,
];

/// Milliseconds between two of the same kind: what keeps a great fire from becoming a hiss.
pub fn rest(n: Noise) -> u64 {
    match n {
        Noise::Crackle => 260,
        Noise::Hit => 120,
        Noise::Tap | Noise::Pop => 90,
        Noise::Earth | Noise::Leaves | Noise::Build | Noise::Freeze => 170,
        Noise::Splash => 220,
        Noise::Bless | Noise::Curse => 350,
        Noise::Discovery => 900,
        Noise::Bell | Noise::Eruption => 600,
        _ => 70,
    }
}

/// A bell of bronze: every partial dies in its own time.
const BRONZE: &[(f32, f32, f32)] = &[(0.5, 0.35, 3.4), (1.0, 0.6, 2.6), (1.19, 0.32, 1.9), (1.5, 0.22, 1.5), (2.0, 0.34, 1.4), (2.74, 0.18, 0.8), (4.1, 0.09, 0.4)];
const GLASS: &[(f32, f32, f32)] = &[(1.0, 0.6, 1.1), (2.0, 0.12, 0.5), (3.93, 0.16, 0.3), (9.2, 0.03, 0.08)];
const WOOD: &[(f32, f32, f32)] = &[(1.0, 0.8, 0.09), (2.57, 0.4, 0.05), (4.9, 0.2, 0.03)];
const IRON: &[(f32, f32, f32)] = &[(1.0, 0.4, 0.42), (1.47, 0.35, 0.33), (2.09, 0.3, 0.25), (2.93, 0.22, 0.16), (4.7, 0.1, 0.09)];

/// Many little hits thrown over a stretch of time, more of them at the start.
fn rain_of(mut t: Tape, count: usize, from: f32, long: f32, mut one: impl FnMut(Tape, f32, f32) -> Tape) -> Tape {
    for _ in 0..count {
        let at = from + t.hiss.chance().powf(1.6) * long;
        let left = 1.0 - (at - from) / long;
        t = one(t, at, 0.25 + left * 0.75);
    }
    t
}

/// What the sounds of the world are made of. `seed` gives the same kind of sound with another grain.
pub fn noise(n: Noise, seed: u32) -> Stereo {
    use Band::{High, Middle};
    let tape = |s| Tape::new(s, seed + 7);
    let mut luck = Hiss(seed * 977 + 5);
    (0..4).for_each(|_| _ = luck.next());
    let b = Breath::default();
    match n {
        Noise::Thunder => {
            // the crack, the tearing after it, and the roll that goes away in waves
            let t = tape(4.2)
                .noise(Breath { long: 0.09, loud: 1.5, rise: 0.001, band: High, from: 2600.0, to: 1600.0, wide: 0.9, ..b })
                .noise(Breath { at: 0.02, long: 0.5, loud: 1.3, from: 5200.0, to: 260.0, ..b })
                .noise(Breath { at: 0.03, long: 3.4, loud: 1.9, rise: 0.05, from: 420.0, to: 60.0, q: 0.7, ..b });
            (0..5).fold(t, |t, k| t.noise(Breath { at: 0.35 + k as f32 * luck.between(0.38, 0.52), long: 0.9, loud: 1.2 - k as f32 * 0.16, rise: 0.12, from: 240.0, to: 70.0, q: 1.1, wide: 0.9, ..b })).room(0.8, 0.5).press(0.6)
        }
        Noise::Boom => {
            let t = tape(3.0)
                .drum(0.0, 46.0, 1.6, 1.1, 0.0)
                .noise(Breath { long: 0.06, loud: 1.2, rise: 0.001, band: High, from: 1800.0, to: 900.0, ..b })
                .noise(Breath { long: 1.7, loud: 2.0, from: 1500.0, to: 55.0, ..b });
            rain_of(t, 26, 0.25, 1.6, |t, at, l| {
                let f = luck.between(500.0, 2400.0);
                t.noise(Breath { at, long: 0.05, loud: 0.5 * l, band: Middle, from: f, to: f * 0.5, q: 2.5, wide: 1.0, ..b })
            })
            .room(0.7, 0.4).press(0.3)
        }
        Noise::Nuke => tape(8.5)
            .noise(Breath { long: 0.12, loud: 1.4, rise: 0.001, band: High, from: 3000.0, to: 1500.0, ..b })
            .drum(0.05, 34.0, 2.0, 3.2, 0.0)
            .noise(Breath { at: 0.05, long: 3.0, loud: 2.2, from: 2600.0, to: 60.0, ..b })
            .noise(Breath { at: 0.5, long: 7.4, loud: 2.4, rise: 0.9, from: 130.0, to: 42.0, q: 1.0, wide: 0.9, ..b })
            .noise(Breath { at: 1.0, long: 5.0, loud: 0.5, rise: 1.6, band: Middle, from: 900.0, to: 240.0, q: 0.7, wide: 1.0, ..b })
            .room(1.0, 0.5).press(0.6),
        Noise::Eruption => {
            let t = tape(3.8).drum(0.0, 52.0, 1.3, 0.9, 0.0).noise(Breath { long: 3.0, loud: 2.0, rise: 0.03, from: 700.0, to: 70.0, ..b }).noise(Breath { at: 0.05, long: 2.0, loud: 0.5, rise: 0.1, band: Middle, from: 2200.0, to: 700.0, q: 0.8, wide: 1.0, ..b });
            rain_of(t, 9, 0.2, 2.2, |t, at, l| {
                let f = luck.between(40.0, 75.0);
                t.drum(at, f, 0.8 * l, 0.5, 0.0)
            })
            .room(0.7, 0.4).press(0.3)
        }
        Noise::Rumble => {
            let t = tape(3.4).noise(Breath { long: 3.2, loud: 2.6, rise: 0.25, from: 150.0, to: 45.0, q: 1.3, wide: 0.9, ..b });
            rain_of(t, 16, 0.1, 2.4, |t, at, l| {
                let f = luck.between(200.0, 700.0);
                t.noise(Breath { at, long: 0.12, loud: 0.8 * l, from: f, to: f * 0.4, q: 1.8, wide: 1.0, ..b })
            })
            .room(0.6, 0.3).press(0.5)
        }
        // as long as what falls takes to arrive
        Noise::Fall => tape(1.6)
            .slide(0.0, 1.3, 0.3, 900.0 + luck.chance() * 200.0, 170.0, 0.0)
            .noise(Breath { long: 1.4, loud: 1.0, rise: 1.1, band: Middle, from: 2400.0, to: 320.0, q: 1.4, ..b })
            .noise(Breath { long: 1.35, loud: 0.9, rise: 1.1, from: 300.0, to: 110.0, ..b })
            .room(0.5, 0.3),
        Noise::Drop => tape(2.7)
            .slide(0.0, 2.3, 0.5, 1500.0 + luck.chance() * 200.0, 260.0, 0.0)
            .slide(0.0, 2.3, 0.22, 1530.0, 252.0, 0.4)
            .noise(Breath { long: 2.4, loud: 0.8, rise: 1.7, band: Middle, from: 1800.0, to: 420.0, q: 1.6, ..b })
            .room(0.6, 0.35),
        Noise::Release => tape(4.0)
            .slide(0.0, 0.7, 0.8, 60.0, 900.0, 0.0)
            .drum(0.6, 38.0, 1.8, 1.8, 0.0)
            .noise(Breath { at: 0.0, long: 0.66, loud: 0.7, rise: 0.6, band: Middle, from: 300.0, to: 3800.0, q: 1.2, ..b })
            .noise(Breath { at: 0.62, long: 2.6, loud: 1.8, from: 3000.0, to: 60.0, ..b })
            .partials(0.62, 196.0, 0.5, -0.5, GLASS)
            .partials(0.66, 293.0, 0.4, 0.5, GLASS)
            .room(0.95, 0.6),
        Noise::Crackle => {
            let t = tape(0.7).noise(Breath { long: 0.6, loud: 0.12, rise: 0.1, band: Middle, from: 700.0, to: 500.0, ..b });
            rain_of(t, 14, 0.0, 0.55, |t, at, l| {
                let f = luck.between(1200.0, 4200.0);
                t.noise(Breath { at, long: 0.012 + l * 0.02, loud: luck.between(0.3, 1.1), rise: 0.0006, band: Middle, from: f, to: f * 0.7, q: 2.4, wide: 0.9, ..b })
            })
        }
        Noise::Hit => {
            let f = luck.between(520.0, 980.0);
            tape(0.8).noise(Breath { long: 0.06, loud: 0.9, rise: 0.001, band: Middle, from: 1600.0, to: 500.0, q: 1.0, ..b }).drum(0.0, 120.0, 0.4, 0.09, 0.0).partials(0.0, f, 0.5, -0.15, IRON).partials(0.012, f * 1.31, 0.35, 0.15, IRON).room(0.2, 0.2)
        }
        Noise::Bell => tape(4.4).partials(0.0, 392.0, 0.9, -0.1, BRONZE).partials(0.62, 523.3, 0.6, 0.15, BRONZE).noise(Breath { long: 0.03, loud: 0.3, band: High, from: 3000.0, to: 2000.0, ..b }).room(0.7, 0.4),
        Noise::Crumble => {
            let t = tape(2.8).noise(Breath { long: 2.2, loud: 1.0, rise: 0.05, from: 900.0, to: 80.0, ..b });
            rain_of(t, 34, 0.0, 1.9, |t, at, l| {
                let f = luck.between(160.0, 900.0);
                let side = luck.next();
                t.partials(at, f, 0.5 * l, side, WOOD).noise(Breath { at, long: 0.07, loud: 0.7 * l, from: f * 3.0, to: f, q: 1.4, wide: 1.0, ..b })
            })
            .room(0.4, 0.3)
        }
        Noise::Fanfare => {
            let mut t = tape(2.2);
            for (k, f) in [392.0, 523.3, 659.3].into_iter().enumerate() {
                t.horn(k as f32 * 0.13, f, 0.5, if k == 2 { 0.55 } else { 0.11 }, -0.2);
                t.horn(k as f32 * 0.13, f * 0.75, 0.3, if k == 2 { 0.55 } else { 0.11 }, 0.3);
            }
            t.room(0.5, 0.35)
        }
        Noise::Splash => {
            let t = tape(1.3).noise(Breath { long: 0.9, loud: 1.0, rise: 0.012, band: Middle, from: 1700.0, to: 380.0, q: 0.7, wide: 0.9, ..b }).drum(0.0, 110.0, 0.5, 0.12, 0.0);
            rain_of(t, 12, 0.1, 0.9, |t, at, l| {
                let f = luck.between(700.0, 1900.0);
                let side = luck.next();
                t.slide(at, 0.05, 0.35 * l, f, f * 1.7, side)
            })
            .room(0.3, 0.25)
        }
        Noise::Gust => tape(2.4)
            .noise(Breath { long: 2.2, loud: 1.0, rise: 0.7, band: Middle, from: 260.0, to: 900.0, q: 1.7, wide: 0.9, ..b })
            .noise(Breath { at: 0.2, long: 1.9, loud: 0.5, rise: 0.8, band: Middle, from: 700.0, to: 1500.0, q: 3.0, wide: 1.0, ..b })
            .room(0.5, 0.3),
        Noise::Earth => {
            let t = tape(0.5).noise(Breath { long: 0.3, loud: 1.4, rise: 0.012, from: 620.0, to: 130.0, ..b }).drum(0.0, 74.0, 0.5, 0.14, 0.0);
            rain_of(t, 10, 0.02, 0.3, |t, at, l| {
                let f = luck.between(500.0, 1500.0);
                t.noise(Breath { at, long: 0.03, loud: 0.5 * l, band: Middle, from: f, to: f * 0.6, q: 1.8, wide: 1.0, ..b })
            })
        }
        Noise::Leaves => rain_of(tape(0.6), 24, 0.0, 0.42, |t, at, l| {
            let f = luck.between(2200.0, 5200.0);
            t.noise(Breath { at, long: 0.05, loud: 0.5 * l, rise: 0.012, band: Middle, from: f, to: f * 0.8, q: 0.9, wide: 1.0, ..b })
        }),
        Noise::Build => (0..3)
            .fold(tape(0.95), |t, k| {
                let at = k as f32 * 0.17 + luck.chance() * 0.02;
                let f = 300.0 + luck.chance() * 60.0;
                t.partials(at, f, 0.9, -0.2 + 0.2 * k as f32, WOOD).noise(Breath { at, long: 0.03, loud: 0.5, rise: 0.001, band: Middle, from: 2000.0, to: 900.0, q: 1.0, ..b })
            })
            .room(0.2, 0.25),
        Noise::Pop => tape(0.45).slide(0.0, 0.09, 0.9, 300.0 + luck.chance() * 60.0, 880.0, 0.0).partials(0.07, 1046.0, 0.3, 0.1, GLASS).room(0.2, 0.2),
        Noise::Bless => [523.3, 659.3, 784.0, 1046.5, 1318.5].iter().enumerate().fold(tape(2.4), |t, (k, f)| t.partials(k as f32 * 0.055, *f, 0.45, -0.6 + 0.3 * k as f32, GLASS)).noise(Breath { long: 1.0, loud: 0.05, rise: 0.3, band: High, from: 6000.0, to: 8000.0, wide: 1.0, ..b }).room(0.8, 0.5),
        Noise::Curse => {
            let mut t = tape(3.0).noise(Breath { long: 1.6, loud: 0.35, rise: 0.8, band: Middle, from: 420.0, to: 180.0, q: 2.4, wide: 1.0, ..b });
            for (f, l) in [(98.0, 0.6), (103.8, 0.5), (146.8, 0.4), (207.7, 0.25)] {
                t.bow(0.0, f, l, 1.3, 0.35, 0.25);
            }
            t.cry(Cry { at: 0.1, long: 1.3, loud: 0.25, pitch: [150.0, 120.0, 82.0], mouth: [420.0, 900.0, 2300.0], air: 0.7, rise: 0.4, ..Cry::default() }).room(0.8, 0.5)
        }
        Noise::Freeze => rain_of(tape(1.6).noise(Breath { long: 0.5, loud: 0.3, rise: 0.05, band: High, from: 4200.0, to: 5200.0, wide: 1.0, ..b }), 16, 0.0, 0.6, |t, at, l| {
            let f = luck.between(1700.0, 4200.0);
            let side = luck.next();
            t.partials(at, f, 0.35 * l, side, GLASS)
        })
        .room(0.6, 0.4),
        Noise::Tap => tape(0.16).partials(0.0, 640.0, 0.9, 0.0, WOOD).partials(0.0, 1280.0, 0.25, 0.0, &[(1.0, 0.5, 0.05)]),
        Noise::Horn => {
            // called from one hill and answered from the other
            let mut t = tape(4.6);
            for (at, long, f, l, side) in [(0.0, 0.85, 98.0, 0.9, -0.5), (0.0, 0.85, 147.0, 0.6, -0.4), (0.95, 1.4, 131.0, 0.9, -0.5), (0.95, 1.4, 196.0, 0.6, -0.4), (2.0, 1.2, 98.0, 0.35, 0.7), (2.0, 1.2, 196.0, 0.3, 0.7)] {
                t.horn(at, f, l, long, side);
            }
            t.room(0.9, 0.5)
        }
        Noise::Drum => [0.0, 0.2, 0.4, 0.7, 0.8, 0.9].into_iter().enumerate().fold(tape(2.2), |t, (k, at)| t.drum(at, if k % 3 == 0 { 62.0 } else { 88.0 }, if k % 3 == 0 { 1.0 } else { 0.7 }, 0.45, if k % 2 == 0 { -0.3 } else { 0.3 })).room(0.5, 0.35),
        Noise::Peace => plucked(tape(3.4), &[196.0, 293.7, 392.0, 493.9, 587.3], 0.09),
        Noise::Alliance => plucked(tape(3.6), &[220.0, 329.6, 440.0, 554.4, 659.3, 880.0], 0.08),
        Noise::Discovery => tape(2.0).partials(0.0, 1046.5, 0.5, -0.2, GLASS).partials(0.09, 1568.0, 0.45, 0.2, GLASS).room(0.6, 0.4),
    }
    .end(0.9)
}

/// A harp run over the strings of a chord.
fn plucked(mut t: Tape, notes: &[f32], gap: f32) -> Tape {
    for (k, f) in notes.iter().enumerate() {
        t.pluck(k as f32 * gap, *f, 0.5, 2.4, 0.5, -0.5 + k as f32 / notes.len() as f32);
    }
    t.room(0.7, 0.4)
}

/// The buttons: molds of plastic knocking on a tray, each action with its own gesture.
pub fn cue(c: Cue) -> Stereo {
    const MOLD: &[(f32, f32, f32)] = &[(1.0, 0.7, 0.10), (2.3, 0.25, 0.05), (3.9, 0.14, 0.03)];
    let click = |at: f32, f: f32| Breath { at, long: 0.018, loud: 0.45, rise: 0.0008, band: Band::Middle, from: f, to: f * 0.6, q: 1.0, wide: 0.2 };
    let t = |s| Tape::new(s, 31);
    match c {
        Cue::Move => t(0.12).partials(0.0, 540.0, 0.5, 0.0, MOLD),
        Cue::Confirm => t(0.3).noise(click(0.0, 2100.0)).partials(0.0, 392.0, 0.7, 0.0, MOLD).partials(0.06, 587.3, 0.7, 0.0, MOLD),
        Cue::Back => t(0.3).noise(click(0.0, 1500.0)).partials(0.0, 494.0, 0.7, 0.0, MOLD).partials(0.06, 330.0, 0.7, 0.0, MOLD),
        Cue::Change => t(0.14).noise(click(0.0, 2600.0)).partials(0.0, 698.0, 0.5, 0.0, MOLD),
        Cue::Denied => t(0.34).partials(0.0, 165.0, 0.8, 0.0, MOLD).partials(0.1, 147.0, 0.8, 0.0, MOLD).noise(click(0.0, 700.0)).noise(click(0.1, 600.0)),
        Cue::Notice => t(1.2).partials(0.0, 659.3, 0.5, -0.1, GLASS).partials(0.1, 987.8, 0.45, 0.1, GLASS).room(0.4, 0.3),
    }
    .end(match c {
        Cue::Move | Cue::Change => 0.45,
        _ => 0.7,
    })
}

/// The places and what lasts, one after the other in the list of the loops.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Wind,
    Sea,
    Rain,
    Fire,
    /// Crickets.
    Night,
    /// Hammers and voices far away.
    Town,
    Tornado,
    Quake,
    /// The hum of the black hole.
    Void,
    Ray,
    Hail,
    Locusts,
}

pub const PLACES: [Place; 12] = [Place::Wind, Place::Sea, Place::Rain, Place::Fire, Place::Night, Place::Town, Place::Tornado, Place::Quake, Place::Void, Place::Ray, Place::Hail, Place::Locusts];

/// A loop whose end meets its beginning.
pub fn place(p: Place) -> Stereo {
    use Band::{High, Low, Middle};
    let long = match p {
        Place::Wind | Place::Sea | Place::Night | Place::Town => 14.0,
        _ => 7.0,
    };
    let rate = RATE as f32;
    let (n, cross) = ((long * rate) as usize, RATE as usize);
    let total = long + 1.0;
    let mut t = Tape::new(total, p as u32 * 7919 + 11);
    // whole turns in the length of the loop
    let wave = |k: usize, turns: f32, shift: f32| (TAU * (k as f32 / n as f32 * turns + shift)).sin();
    let mut layer = |band: Band, q: f32, loud: f32, f: &dyn Fn(usize, usize) -> (f32, f32)| {
        for e in 0..2 {
            let mut filter = Filter::default();
            for k in 0..n + cross {
                let (freq, level) = f(k, e);
                let x = t.hiss.next();
                t.ears[e][k.min(n + cross - 1)] += filter.step(x, freq, q, band) * loud * level;
            }
        }
    };
    match p {
        Place::Wind => {
            layer(Middle, 1.1, 0.7, &|k, e| (360.0 * (1.0 + 0.4 * wave(k, 2.0, e as f32 * 0.13) + 0.15 * wave(k, 5.0, 0.3)), 0.6 + 0.4 * wave(k, 3.0, e as f32 * 0.2)));
            layer(Middle, 3.5, 0.25, &|k, e| (900.0 * (1.0 + 0.3 * wave(k, 3.0, 0.4 + e as f32 * 0.1)), 0.5 + 0.5 * wave(k, 4.0, e as f32 * 0.3)));
        }
        Place::Sea => {
            // waves that come and go, each ear with its own beach
            let swell = move |k: usize, e: usize| (0.5 + 0.5 * wave(k, 2.0, e as f32 * 0.22)).powf(2.2);
            layer(Low, 0.7, 0.9, &|k, e| (340.0 + 900.0 * swell(k, e), 0.35 + 0.65 * swell(k, e)));
            layer(High, 0.5, 0.10, &|k, e| (3200.0, swell(k + n / 14, e)));
        }
        Place::Rain => {
            layer(High, 0.5, 0.32, &|k, e| (2400.0, 0.85 + 0.15 * wave(k, 3.0, e as f32 * 0.4)));
            layer(Middle, 0.6, 0.35, &|k, _| (700.0 + 80.0 * wave(k, 2.0, 0.0), 1.0));
        }
        Place::Fire => {
            layer(Low, 0.8, 0.8, &|k, e| (260.0 * (1.0 + 0.3 * wave(k, 5.0, e as f32 * 0.2)), 0.7 + 0.3 * wave(k, 7.0, 0.1)));
            layer(Middle, 0.8, 0.10, &|k, e| (1500.0, 0.6 + 0.4 * wave(k, 4.0, e as f32 * 0.5)));
        }
        Place::Night | Place::Void => {}
        Place::Town => layer(Middle, 0.9, 0.16, &|k, e| (420.0 * (1.0 + 0.25 * wave(k, 6.0, e as f32 * 0.35)), 0.6 + 0.4 * wave(k, 5.0, e as f32 * 0.2))),
        Place::Tornado => {
            // it goes around: louder in one ear and then in the other
            layer(Middle, 1.5, 1.2, &|k, e| (330.0 * (1.0 + 0.35 * wave(k, 10.0, e as f32 * 0.5)), 0.6 + 0.4 * wave(k, 10.0, e as f32 * 0.5)));
            layer(Low, 0.9, 1.4, &|k, _| (120.0 + 30.0 * wave(k, 5.0, 0.0), 1.0));
        }
        Place::Quake => {
            layer(Low, 1.4, 2.0, &|k, e| (95.0 + 25.0 * wave(k, 6.0, e as f32 * 0.3), 0.7 + 0.3 * wave(k, 13.0, e as f32 * 0.2)));
            layer(Low, 1.0, 0.6, &|k, e| (420.0, (0.5 + 0.5 * wave(k, 17.0, e as f32 * 0.4)).powi(3)));
        }
        Place::Ray => {
            layer(Middle, 5.0, 0.7, &|k, _| (1900.0 + 200.0 * wave(k, 21.0, 0.0), 0.8 + 0.2 * wave(k, 35.0, 0.0)));
            layer(Low, 0.9, 1.0, &|_, _| (180.0, 1.0));
        }
        Place::Hail => layer(High, 0.6, 0.12, &|_, _| (2600.0, 1.0)),
        Place::Locusts => layer(Middle, 5.0, 0.9, &|k, e| (2300.0 + 260.0 * wave(k, 4.0, e as f32 * 0.3), 0.55 + 0.45 * wave(k, 7.0 * 24.0, e as f32 * 0.3))),
    }
    for ear in &mut t.ears {
        for k in 0..cross {
            let s = k as f32 / cross as f32;
            ear[k] = ear[k] * s.sqrt() + ear[n + k] * (1.0 - s).sqrt();
        }
        ear.truncate(n);
    }
    // grains over the bed, on a row of their own: what passes of the end goes on at the beginning
    let g = Tape::new(long + 1.5, p as u32 * 5077 + 3);
    let mut luck = Hiss(p as u32 * 911 + 77);
    let mut grains = |mut t: Tape, count: usize, one: &mut dyn FnMut(Tape, f32, &mut Hiss) -> Tape| {
        for _ in 0..count {
            let at = luck.between(0.0, long);
            t = one(t, at, &mut luck);
        }
        t
    };
    let g = match p {
        Place::Rain => grains(g, 260, &mut |t, at, l| {
            let f = l.between(1400.0, 4600.0);
            t.noise(Breath { at, long: 0.02, loud: l.between(0.1, 0.5), rise: 0.001, band: Middle, from: f, to: f, q: 3.0, wide: 1.0 })
        }),
        Place::Hail => grains(g, 230, &mut |t, at, l| {
            let (f, loud, side) = (l.between(700.0, 2600.0), l.between(0.15, 0.6), l.next());
            t.partials(at, f, loud, side, WOOD)
        }),
        Place::Fire => grains(g, 90, &mut |t, at, l| {
            let f = l.between(900.0, 4200.0);
            t.noise(Breath { at, long: l.between(0.008, 0.04), loud: l.between(0.2, 1.0), rise: 0.0006, band: Middle, from: f, to: f * 0.7, q: 2.2, wide: 1.0 })
        }),
        Place::Town => grains(g, 16, &mut |t, at, l| {
            let (f, side) = (l.between(380.0, 760.0), l.next() * 0.8);
            (0..3).fold(t, |t, k| t.partials(at + k as f32 * 0.16, f, 0.10, side, if f > 600.0 { IRON } else { WOOD }))
        })
        .room(0.6, 0.5),
        Place::Night => {
            // three crickets, each with its own beat, and a frog now and then
            let mut g = g;
            // so many calls in the loop, each cricket with its own
            for (calls, f, side, loud) in [(22, 4300.0, -0.7, 0.30), (17, 3900.0, 0.6, 0.24), (11, 4700.0, 0.1, 0.14)] {
                for call in 0..calls {
                    let at = (call as f32 + 0.3) * long / calls as f32;
                    for k in 0..4 {
                        g = g.slide(at + k as f32 * 0.034, 0.024, loud, f, f * 1.02, side);
                    }
                }
            }
            grains(g, 5, &mut |t, at, l| {
                let note = l.between(120.0, 170.0);
                t.cry(Cry { at, long: 0.22, loud: 0.35, pitch: [note, note * 1.2, note], mouth: [520.0, 1100.0, 2100.0], shiver: (0.3, 34.0), air: 0.1, rise: 0.02, ..Cry::default() })
            })
        }
        Place::Void => {
            let mut g = g;
            for (f, turns, side) in [(41.0, 3.0, 0.0), (61.7, 5.0, -0.6), (82.6, 4.0, 0.6), (123.0, 7.0, 0.2)] {
                let ears = super::synth::sides(side);
                // whole waves in the loop, or it would click
                let f = (f * long as f32).round() / long;
                for k in 0..n {
                    let v = (TAU * (f * k as f32 / rate).fract()).sin() * (0.6 + 0.4 * wave(k, turns, 0.0)) * 0.4;
                    g.ears[0][k] += v * ears[0];
                    g.ears[1][k] += v * ears[1];
                }
            }
            g
        }
        _ => g,
    };
    for (ear, own) in t.ears.iter_mut().zip(&g.ears) {
        for (k, v) in own.iter().enumerate() {
            ear[k % n] += v;
        }
    }
    let top = t.ears.iter().flatten().fold(1e-6f32, |a, v| a.max(v.abs()));
    t.ears.map(|ear| ear.into_iter().map(|v| (v / top * 1.4).tanh() / 1.4f32.tanh() * 0.8).collect())
}
