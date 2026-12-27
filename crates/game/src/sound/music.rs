//! The songs, written as notes and played by the instruments of `synth`.
//!
//! A tune is a line of steps of the scale, 1 to 7: `'` is the octave above and `,` the one below, `#` half a
//! step up, and each `-` holds the note for one more beat of the bar. `.` is a rest. A chord is the step it is
//! built on, one for each bar, and `M` makes it major where the scale would not.

use super::effects::Stereo;
use super::synth::{Band, Breath, RATE, Tape};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Voice {
    Kalimba,
    Marimba,
    MusicBox,
    Harp,
    Guitar,
    Flute,
    Cello,
    Horn,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Skin {
    Taiko,
    Frame,
    Shaker,
    Block,
    Triangle,
}

/// When a song fits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Menu,
    Spring,
    Summer,
    Autumn,
    Winter,
    Night,
    War,
}

struct Tune {
    chords: &'static str,
    notes: &'static str,
}

pub struct Song {
    pub name: &'static str,
    pub mood: Mood,
    /// Beats in a minute, and how many of them in a bar.
    beats: f32,
    bar: usize,
    /// The first step of the scale, as a key of the piano.
    root: i32,
    scale: [i32; 7],
    a: Tune,
    b: Tune,
    lead: Voice,
    second: Voice,
    /// Notes of the chord, one for each beat, going up as the numbers do.
    broken: (Voice, &'static str),
    /// `r` the root, `5` the fifth, `o` the octave.
    bass: &'static str,
    pad: f32,
    drums: &'static [(Skin, &'static str)],
    wet: f32,
}

const MAJOR: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MINOR: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const PHRYGIAN: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];

pub const SONGS: [Song; 8] = [
    Song {
        name: "Caixa de areia",
        mood: Mood::Menu,
        beats: 176.0,
        bar: 8,
        root: 62,
        scale: MAJOR,
        a: Tune {
            chords: "1 5 6 4 1 5 4 1",
            notes: "5- 3 5 6- 5- | 2'- 1' 7 5--- | 6- 1' 6 5- 3- | 4--- 6- 4- | 5- 3 5 1'- 5- | 7- 6 5 2- 5- | 6- 5 4 3- 4- | 1-------",
        },
        b: Tune {
            chords: "6 4 1 5 6 4 5 1",
            notes: "1'- 7 6 3- 6- | 6- 5 4 1- 4- | 3- 4 5 1'- 5- | 2'--- 7- 5- | 3'- 2' 1' 6- 1'- | 1'- 6 4 6- 1'- | 7- 1' 2' 7- 5- | 1'-------",
        },
        lead: Voice::Flute,
        second: Voice::Kalimba,
        broken: (Voice::Harp, "0 2 3 4 5 4 3 2"),
        bass: "r . . . 5 . . .",
        pad: 0.5,
        drums: &[(Skin::Shaker, "x . x . x . x ."), (Skin::Frame, "x . . . . . x .")],
        wet: 0.5,
    },
    Song {
        name: "Orvalho",
        mood: Mood::Spring,
        beats: 208.0,
        bar: 6,
        root: 67,
        scale: MAJOR,
        a: Tune { chords: "1 4 1 5 6 4 5 1", notes: "3 5 1' 5 3 5 | 4 6 1' 6 4 6 | 5--- 3- | 2- 5- 7- | 1'- 6- 3- | 4- 6 5 4- | 7- 2'- 5- | 1'-----" },
        b: Tune { chords: "4 5 3 6 4 5 1 1", notes: "6- 1'- 4'- | 5'- 2'- 7- | 3'- 7- 5- | 1'- 3'- 6- | 6- 1'- 6- | 5- 7- 2'- | 1'--- 5- | 3-----" },
        lead: Voice::Kalimba,
        second: Voice::Flute,
        broken: (Voice::Harp, "0 . 2 . 3 ."),
        bass: "r . . . . .",
        pad: 0.35,
        drums: &[(Skin::Triangle, "x . . . . ."), (Skin::Shaker, ". . x . x .")],
        wet: 0.55,
    },
    Song {
        name: "Meio-dia",
        mood: Mood::Summer,
        beats: 224.0,
        bar: 8,
        root: 57,
        scale: MAJOR,
        a: Tune {
            chords: "1 4 1 5 1 4 5 1",
            notes: "1' 3' 5' 6' 5'- 3'- | 6 1' 6 4 1'- 4'- | 5' 3' 1' 3' 5'- 1'- | 2' 7 5 7 2'--- | 1' . 1' 6 5- 3'- | 4' 6 1' 6 4'--- | 5 5 7 2' 4' 2' 7- | 1'---- . . .",
        },
        b: Tune {
            chords: "6 3 4 1 6 3 2 5",
            notes: "3'- 1' 6 1'- 6- | 7- 5 3' 5'--- | 6 5 4 6 1'- 6- | 5--- 3'--- | 6 1' 3' 1' 6- 1'- | 5 7 3' 7 5--- | 4'- 6- 2'--- | 7- 2'- 5---",
        },
        lead: Voice::Marimba,
        second: Voice::Flute,
        broken: (Voice::Guitar, "0 . 2 3 . 2 3 ."),
        bass: "r . . r . . 5 .",
        pad: 0.2,
        drums: &[(Skin::Shaker, "x x x x x x x x"), (Skin::Frame, "x . . x . . x ."), (Skin::Block, ". . x . . . x .")],
        wet: 0.35,
    },
    Song {
        name: "Folhas",
        mood: Mood::Autumn,
        beats: 176.0,
        bar: 6,
        root: 64,
        scale: MINOR,
        a: Tune { chords: "1 6 3 7 1 4 5M 1", notes: "1- 3- 5- | 6--- 5- | 3- 5- 7- | 2'--- 7- | 1'- 7- 5- | 4- 6- 1'- | 7#- 5- 2- | 1-----" },
        b: Tune { chords: "4 7 3 6 4 1 5M 1", notes: "6- 1'- 6- | 7- 2'- 7- | 5- 7- 3'- | 1'--- 6- | 4- 1'- 6- | 5- 3- 1- | 2- 5- 7#- | 1'-----" },
        lead: Voice::Guitar,
        second: Voice::Cello,
        broken: (Voice::Guitar, "0 . 3 4 3 2"),
        bass: "r . . . . .",
        pad: 0.4,
        drums: &[(Skin::Frame, "x . . . . ."), (Skin::Shaker, ". . x . x .")],
        wet: 0.5,
    },
    Song {
        name: "Neve",
        mood: Mood::Winter,
        beats: 144.0,
        bar: 8,
        root: 68,
        scale: MAJOR,
        a: Tune {
            chords: "1 3 4 1 6 3 4 5",
            notes: "5 3' 1' 5 3'- 1'- | 7 5 3 7 5'- 3'- | 6 4 1' 6 4'- 1'- | 5--- 3'--- | 1'- 6- 3--- | 7- 5- 3--- | 4- 6- 1'- 4'- | 2'-------",
        },
        b: Tune {
            chords: "4 5 3 6 4 5 1 1",
            notes: "6- 4'- 1'- 6- | 7- 5'- 2'- 7- | 5- 3'- 7- 5- | 1'------- | 4'- 3'- 1'- 6- | 2'- 1'- 7- 5- | 1'- 5- 3- 5- | 1'-------",
        },
        lead: Voice::MusicBox,
        second: Voice::Flute,
        broken: (Voice::Harp, "0 . 2 . 4 . 2 ."),
        bass: "r . . . . . . .",
        pad: 0.7,
        drums: &[(Skin::Triangle, "x . . . . . . .")],
        wet: 0.8,
    },
    Song {
        name: "Vagalumes",
        mood: Mood::Night,
        beats: 126.0,
        bar: 8,
        root: 62,
        scale: MAJOR,
        a: Tune {
            chords: "1 4 1 4 6 2 4 5",
            notes: ". . 5- 3'--- | 1'--- 6--- | 5------- | . . 4- 6- 1'- | 3'--- 1'--- | 2'- 1'- 6- 4- | 6------- | 5-------",
        },
        b: Tune {
            chords: "6 3 4 1 2 6 4 5",
            notes: "1'- 3'- 6--- | 7--- 5--- | 4- 6- 1'--- | 5--- 3--- | 6- 4- 2--- | 3- 6- 1'--- | 6--- 4--- | 2'--- 7---",
        },
        lead: Voice::Flute,
        second: Voice::Cello,
        broken: (Voice::Kalimba, "0 . 3 . 4 5 . 4"),
        bass: "r . . . . . . .",
        pad: 0.8,
        drums: &[],
        wet: 0.9,
    },
    Song {
        name: "Cerco",
        mood: Mood::War,
        beats: 264.0,
        bar: 8,
        root: 50,
        scale: MINOR,
        a: Tune {
            chords: "1 4 6 7 1 6 4 5M",
            notes: "1--- 5--- | 4- 3- 2- 3- | 6--- 1'--- | 7--- 4--- | 1'--- 5--- | 6- 5- 4- 3- | 4--- 6--- | 5--- 7#---",
        },
        b: Tune {
            chords: "6 7 1 1 6 7 5M 5M",
            notes: "6- 1'- 3'--- | 2'- 7- 4--- | 1'------- | 5- 1'- 3'- 1'- | 1'- 6- 3--- | 2'- 7- 2--- | 5--- 7#--- | 2'--- 7#---",
        },
        lead: Voice::Horn,
        second: Voice::Cello,
        broken: (Voice::Cello, "0 0 3 0 0 2 0 3"),
        bass: "r . . r . . r .",
        pad: 0.35,
        drums: &[(Skin::Taiko, "x . . x . . x ."), (Skin::Frame, ". . x . x x . x"), (Skin::Block, "x . x . x . x .")],
        wet: 0.45,
    },
    Song {
        name: "Marcha",
        mood: Mood::War,
        beats: 288.0,
        bar: 6,
        root: 52,
        scale: PHRYGIAN,
        a: Tune { chords: "1 2 1 7 1 2 7 1", notes: "1-- 5-- | 6- 5 4- 2 | 5-- 3-- | 7-- 4-- | 1'-- 5-- | 6- 4 2- 4 | 7,- 2 4- 7 | 1'-----" },
        b: Tune { chords: "6 7 1 1 2 2 7 1", notes: "3'- 1' 6- 1' | 2'- 7 4- 7 | 1'-- 5-- | 3- 5 1'-- | 4- 6 2'-- | 2'- 6 4-- | 2'- 7 4- 2 | 1-----" },
        lead: Voice::Cello,
        second: Voice::Horn,
        broken: (Voice::Cello, "0 . 0 2 . 0"),
        bass: "r . . r . 5",
        pad: 0.3,
        drums: &[(Skin::Taiko, "x . . x . x"), (Skin::Frame, ". x x . x .")],
        wet: 0.45,
    },
];

/// Steps above the first note of the scale and beats of each note, bar by bar. None is a rest.
fn read(song: &Song, notes: &str) -> Vec<Vec<(Option<i32>, usize)>> {
    let one = |t: &str| {
        let mut c = t.chars();
        let first = c.next().unwrap_or('.');
        let mut key = first.to_digit(10).map(|d| song.scale[d as usize - 1]);
        let mut long = 1;
        for m in c {
            match m {
                '-' => long += 1,
                '\'' => key = key.map(|k| k + 12),
                ',' => key = key.map(|k| k - 12),
                '#' => key = key.map(|k| k + 1),
                _ => {}
            }
        }
        (key, long)
    };
    notes.split('|').map(|bar| bar.split_whitespace().map(one).collect()).collect()
}

/// Six notes of a chord, going up.
fn chord(song: &Song, text: &str) -> [i32; 6] {
    let step = text.trim_end_matches('M').parse::<usize>().unwrap_or(1) - 1;
    std::array::from_fn(|k| {
        let at = step + [0, 2, 4][k % 3] + 7 * (k / 3);
        let major = i32::from(text.ends_with('M') && k % 3 == 1);
        song.scale[at % 7] + 12 * (at / 7) as i32 + major
    })
}

fn hertz(key: i32) -> f32 {
    440.0 * 2f32.powf((key - 69) as f32 / 12.0)
}

fn play(t: &mut Tape, v: Voice, at: f32, key: i32, loud: f32, long: f32, side: f32) {
    let f = hertz(key);
    match v {
        Voice::Kalimba => t.ring(at, f, loud * 0.62, side, 0.002, &[(1.0, 1.0, 1.7), (2.0, 0.10, 0.8), (5.42, 0.14, 0.16), (8.9, 0.04, 0.06)]),
        Voice::Marimba => t.ring(at, f, loud * 0.70, side, 0.002, &[(1.0, 1.0, 0.75), (3.93, 0.20, 0.18), (9.6, 0.05, 0.05)]),
        Voice::MusicBox => t.ring(at, f, loud * 0.42, side, 0.001, &[(1.0, 1.0, 2.4), (3.0, 0.16, 0.9), (4.07, 0.22, 0.6), (7.1, 0.07, 0.2)]),
        Voice::Harp => t.pluck(at, f, loud * 0.52, 2.6, 0.45, side),
        Voice::Guitar => t.pluck(at, f, loud * 0.55, 2.2, 0.75, side),
        Voice::Flute => t.flute(at, f, loud * 0.27, (long - 0.05).max(0.08), side),
        Voice::Cello => t.bow(at, f, loud * 0.55, (long - 0.04).max(0.08), if long < 0.4 { 0.02 } else { 0.10 }, 0.7),
        Voice::Horn => t.horn(at, f, loud * 0.50, (long - 0.06).max(0.08), side),
    }
}

fn hit(t: &mut Tape, s: Skin, at: f32, loud: f32) {
    let b = Breath::default();
    let noise = |t: &mut Tape, b: Breath| {
        let own = std::mem::replace(t, Tape { ears: [vec![], vec![]], hiss: super::synth::Hiss(1) });
        *t = own.noise(b);
    };
    match s {
        Skin::Taiko => t.beat(at, 58.0, loud * 1.1, 0.7, -0.1),
        Skin::Frame => t.beat(at, 104.0, loud * 0.45, 0.28, 0.25),
        Skin::Shaker => noise(t, Breath { at, long: 0.07, loud: loud * 0.14, rise: 0.02, band: Band::High, from: 5200.0, to: 6200.0, wide: 0.7, ..b }),
        Skin::Block => t.ring(at, 860.0, loud * 0.20, 0.4, 0.001, &[(1.0, 1.0, 0.09), (2.6, 0.4, 0.05)]),
        Skin::Triangle => t.ring(at, 2960.0, loud * 0.10, -0.4, 0.001, &[(1.0, 1.0, 1.4), (1.71, 0.6, 1.0), (2.42, 0.4, 0.6)]),
    }
}

/// What plays in each stretch of a song.
#[derive(Clone, Copy)]
struct Layers {
    bars: usize,
    second_tune: bool,
    lead: f32,
    second: f32,
    broken: f32,
    bass: f32,
    pad: f32,
    drums: f32,
}

/// It comes in little by little, turns to another tune in the middle, comes back whole and says goodbye.
const SHAPE: [Layers; 5] = [
    Layers { bars: 4, second_tune: false, lead: 0.0, second: 0.0, broken: 1.2, bass: 0.0, pad: 0.9, drums: 0.0 },
    Layers { bars: 8, second_tune: false, lead: 1.0, second: 0.0, broken: 0.75, bass: 0.6, pad: 0.7, drums: 0.0 },
    Layers { bars: 8, second_tune: true, lead: 0.0, second: 1.0, broken: 0.7, bass: 0.8, pad: 1.0, drums: 0.7 },
    Layers { bars: 8, second_tune: false, lead: 1.0, second: 0.45, broken: 0.8, bass: 1.0, pad: 1.0, drums: 1.0 },
    Layers { bars: 8, second_tune: true, lead: 0.9, second: 0.5, broken: 0.8, bass: 1.0, pad: 1.0, drums: 0.8 },
];

/// War comes in at once.
const CHARGE: [Layers; 5] = [
    Layers { bars: 4, second_tune: false, lead: 0.0, second: 0.0, broken: 1.0, bass: 0.6, pad: 0.0, drums: 1.0 },
    Layers { bars: 8, second_tune: false, lead: 1.0, second: 0.0, broken: 0.9, bass: 1.0, pad: 0.6, drums: 0.9 },
    Layers { bars: 8, second_tune: true, lead: 0.4, second: 1.0, broken: 0.9, bass: 1.0, pad: 1.0, drums: 0.6 },
    Layers { bars: 8, second_tune: false, lead: 1.0, second: 0.8, broken: 1.0, bass: 1.0, pad: 1.0, drums: 1.0 },
    Layers { bars: 8, second_tune: true, lead: 1.0, second: 0.7, broken: 1.0, bass: 1.0, pad: 1.0, drums: 1.0 },
];

/// Seconds of a song, with the last chord ringing.
pub fn length(song: &Song) -> f32 {
    let bars: usize = SHAPE.iter().map(|l| l.bars).sum();
    (bars * song.bar) as f32 * 60.0 / song.beats + 6.0
}

/// Plays a whole song. `stop` is asked now and then, for whoever closes the game in the middle of it.
pub fn perform(song: &Song, stop: &dyn Fn() -> bool) -> Option<Stereo> {
    let beat = 60.0 / song.beats;
    let mut t = Tape::new(length(song), song.root as u32 * 131 + song.bar as u32);
    let shape = if song.mood == Mood::War { &CHARGE } else { &SHAPE };
    // the tune sits around the middle of the piano, the second voice under it when it is a low one
    let low = |v: Voice| if matches!(v, Voice::Cello | Voice::Horn) { -12 } else { 0 };
    let up = if song.root < 56 { 12 } else { 0 };
    let mut bar_at = 0;
    for l in shape {
        let tune = if l.second_tune { &song.b } else { &song.a };
        let bars = read(song, tune.notes);
        for (n, text) in tune.chords.split_whitespace().take(l.bars).enumerate() {
            if stop() {
                return None;
            }
            let start = (bar_at + n) as f32 * song.bar as f32 * beat + 0.05;
            let notes = chord(song, text);
            // nobody plays exactly on the beat, nor twice as loud as the other time
            let human = |t: &mut Tape, loud: f32| (t.hiss.next() * 0.006, loud * (1.0 + t.hiss.next() * 0.10));
            let mut beat_of = 0;
            for &(key, long) in &bars[n] {
                if let Some(key) = key {
                    let at = start + beat_of as f32 * beat;
                    let strong = if beat_of == 0 { 1.0 } else { 0.86 };
                    for (v, loud, side) in [(song.lead, l.lead, -0.12), (song.second, l.second * 0.8, 0.22)] {
                        if loud > 0.0 {
                            let (late, loud) = human(&mut t, loud * strong);
                            play(&mut t, v, (at + late).max(0.0), song.root + key + up + low(v), loud, long as f32 * beat, side);
                        }
                    }
                }
                beat_of += long;
            }
            let under = song.root - 12 + up.min(0);
            for (k, step) in song.broken.1.split_whitespace().enumerate().filter_map(|(k, s)| s.parse::<usize>().ok().map(|s| (k, s))) {
                let (late, loud) = human(&mut t, l.broken * 0.75);
                let side = -0.45 + 0.18 * step as f32;
                play(&mut t, song.broken.0, (start + k as f32 * beat + late).max(0.0), under + notes[step] + if song.broken.0 == Voice::Cello { 0 } else { 12 - up }, loud, beat * 0.9, side);
            }
            if l.bass > 0.0 {
                for (k, what) in song.bass.split_whitespace().enumerate().filter(|(_, w)| *w != ".") {
                    let root = (song.root - 24 + up + notes[0] - 28).rem_euclid(12) + 28;
                    let key = match what {
                        "5" => root + 7,
                        "o" => root + 12,
                        _ => root,
                    };
                    let (late, loud) = human(&mut t, l.bass * 0.55);
                    t.pluck((start + k as f32 * beat + late).max(0.0), hertz(key + 12), loud, 1.6, 0.18, 0.0);
                    t.ring(start + k as f32 * beat, hertz(key + 12), loud * 0.5, 0.0, 0.01, &[(1.0, 1.0, 0.9)]);
                }
            }
            if l.pad > 0.0 {
                for k in [0, 1, 2] {
                    let key = (song.root + notes[k] - 53).rem_euclid(12) + 53;
                    t.bow(start, hertz(key), song.pad * l.pad * 0.20, song.bar as f32 * beat, song.bar as f32 * beat * 0.35, 0.2);
                }
            }
            if l.drums > 0.0 {
                for (skin, beats) in song.drums {
                    for (k, _) in beats.split_whitespace().enumerate().filter(|(_, x)| *x == "x") {
                        let (late, loud) = human(&mut t, l.drums * if k == 0 { 1.0 } else { 0.72 });
                        hit(&mut t, *skin, (start + k as f32 * beat + late).max(0.0), loud);
                    }
                }
            }
        }
        bar_at += l.bars;
    }
    // the last chord, one note after the other
    let end = (bar_at * song.bar) as f32 * beat + 0.05;
    for (k, key) in chord(song, "1").into_iter().take(5).enumerate() {
        play(&mut t, if song.mood == Mood::War { Voice::Cello } else { song.broken.0 }, end + k as f32 * if song.mood == Mood::War { 0.0 } else { 0.09 }, song.root - 12 + key, 0.55, 1.6, -0.4 + 0.2 * k as f32);
    }
    if song.mood == Mood::War {
        hit(&mut t, Skin::Taiko, end, 1.2);
    }
    if stop() {
        return None;
    }
    let mut out = t.room(0.55 + song.wet * 0.4, song.wet * 0.55).end(0.9);
    // all of them as loud as each other
    let n = out[0].len() as f32;
    let level = (out.iter().flatten().map(|v| v * v).sum::<f32>() / (n * 2.0)).sqrt();
    let top = out.iter().flatten().fold(0.0f32, |a, v| a.max(v.abs()));
    let gain = (0.12 / level.max(1e-5)).min(0.97 / top.max(1e-5));
    let fade = RATE as usize * 3;
    for ear in &mut out {
        let n = ear.len();
        for (k, v) in ear.iter_mut().enumerate() {
            *v *= gain * ((n - k) as f32 / fade as f32).min(1.0);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bar_is_full_and_every_strong_note_is_in_its_chord() {
        let mut bad = vec![];
        for song in &SONGS {
            for tune in [&song.a, &song.b] {
                let bars = read(song, tune.notes);
                let chords: Vec<&str> = tune.chords.split_whitespace().collect();
                assert_eq!((bars.len(), chords.len()), (8, 8), "{}", song.name);
                for (n, bar) in bars.iter().enumerate() {
                    let beats: usize = bar.iter().map(|b| b.1).sum();
                    assert_eq!(beats, song.bar, "{} bar {}", song.name, n + 1);
                    let own = chord(song, chords[n]).map(|k| k.rem_euclid(12));
                    // what lasts has to belong, or it hurts
                    let mut wrong = bar.iter().filter(|(k, long)| *long >= 3 && k.is_some_and(|k| !own.contains(&k.rem_euclid(12))));
                    if wrong.next().is_some() {
                        bad.push(format!("{} bar {}: {:?} over {}", song.name, n + 1, bar, chords[n]));
                    }
                    if let Some((Some(k), _)) = bar.first() {
                        if !own.contains(&k.rem_euclid(12)) {
                            bad.push(format!("{} bar {} begins out of {}", song.name, n + 1, chords[n]));
                        }
                    }
                }
            }
            for text in std::iter::once(song.broken.1).chain([song.bass]).chain(song.drums.iter().map(|d| d.1)) {
                assert_eq!(text.split_whitespace().count(), song.bar, "{}: {text}", song.name);
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
