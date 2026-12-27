//! The voices of whoever lives in the world: one throat, and for each species its own way of using it.

use sim::data::species as sp;

use super::effects::Stereo;
use super::synth::{Band, Breath, Cry, Hiss, Tape};

/// How many ways each species has of calling.
pub const WAYS: u32 = 3;

/// None for those that say nothing.
pub fn voice(species: usize, way: u32) -> Option<Stereo> {
    let mut l = Hiss((species as u32 + 3) * 7919 + way * 104_729 + 1);
    (0..5).for_each(|_| _ = l.next());
    // another animal of the same species is a little bigger or smaller
    let own = l.between(0.92, 1.1);
    let c = Cry::default();
    let b = Breath::default();
    let tape = |s| Tape::new(s, species as u32 * 31 + way);
    let t = match species {
        sp::RABBIT => tape(0.3).cry(Cry { long: 0.09, loud: 0.5, pitch: [1500.0, 2100.0, 1700.0].map(|f| f * own), mouth: [1900.0, 3000.0, 4200.0], air: 0.3, ..c }),
        sp::SHEEP => tape(1.0).cry(Cry { long: 0.75, pitch: [330.0, 350.0, 300.0].map(|f| f * own), mouth: [780.0, 1500.0, 2700.0], shiver: (0.09, 8.5), air: 0.12, rough: 0.12, rise: 0.05, ..c }),
        sp::DEER => tape(1.0).cry(Cry { long: 0.7, loud: 0.8, pitch: [420.0, 620.0, 380.0].map(|f| f * own), mouth: [700.0, 1400.0, 2500.0], air: 0.3, rough: 0.2, rise: 0.08, ..c }),
        sp::BOAR => (0..3).fold(tape(0.9), |t, k| t.cry(Cry { at: k as f32 * 0.22, long: 0.17, pitch: [92.0, 120.0, 84.0].map(|f| f * own), mouth: [430.0, 1050.0, 2200.0], air: 0.35, rough: 0.7, ..c })),
        sp::PENGUIN => (0..3).fold(tape(1.1), |t, k| t.cry(Cry { at: k as f32 * 0.28, long: 0.22, pitch: [300.0, 420.0, 340.0].map(|f| f * own), mouth: [900.0, 1700.0, 3000.0], shiver: (0.12, 30.0), rough: 0.35, ..c })),
        sp::WOLF => {
            let f = 330.0 * own;
            tape(3.2).cry(Cry { long: 2.3, pitch: [f * 0.62, f * 1.2, f * 0.85], mouth: [520.0, 980.0, 2300.0], shiver: (0.012, 5.0), air: 0.08, rise: 0.25, ..c }).room(0.8, 0.5)
        }
        sp::FOX => (0..2).fold(tape(0.8), |t, k| t.cry(Cry { at: k as f32 * 0.3, long: 0.16, pitch: [620.0, 900.0, 540.0].map(|f| f * own), mouth: [1100.0, 2000.0, 3200.0], air: 0.3, rough: 0.5, ..c })),
        sp::BEAR => tape(1.6).cry(Cry { long: 1.25, pitch: [78.0, 112.0, 66.0].map(|f| f * own), mouth: [420.0, 900.0, 2100.0], air: 0.35, rough: 0.9, rise: 0.12, ..c }).room(0.4, 0.3),
        sp::POLAR_BEAR => tape(1.6).cry(Cry { long: 1.1, pitch: [92.0, 128.0, 74.0].map(|f| f * own), mouth: [480.0, 1000.0, 2300.0], air: 0.4, rough: 0.8, rise: 0.1, ..c }).room(0.4, 0.3),
        sp::TIGER => tape(1.6).cry(Cry { long: 1.1, pitch: [150.0, 118.0, 72.0].map(|f| f * own), mouth: [620.0, 1250.0, 2500.0], air: 0.4, rough: 0.9, rise: 0.06, ..c }).room(0.4, 0.3),
        sp::LION => {
            let one = |at, long, f: f32| Cry { at, long, pitch: [f * 0.9, f * 1.5, f * 0.7], mouth: [500.0, 950.0, 2200.0], air: 0.3, rough: 1.0, rise: 0.12, ..c };
            tape(2.7).cry(one(0.0, 1.2, 96.0 * own)).cry(Cry { loud: 0.7, ..one(1.35, 0.4, 82.0 * own) }).cry(Cry { loud: 0.5, ..one(1.9, 0.35, 78.0 * own) }).room(0.5, 0.35)
        }
        sp::SNAKE => tape(0.9).noise(Breath { long: 0.75, loud: 0.8, rise: 0.12, band: Band::High, from: 4200.0, to: 5600.0, q: 0.8, ..b }),
        sp::BIRD => {
            let base = l.between(2300.0, 3500.0);
            let (count, up) = (2 + (l.chance() * 3.0) as usize, l.between(1.15, 1.5));
            let mut t = tape(1.3);
            let mut at = 0.0;
            for k in 0..count {
                let f = base * if k % 2 == 0 { 1.0 } else { l.between(0.8, 1.25) };
                t = t.slide(at, 0.075, 0.8, f, f * up, 0.0);
                at += l.between(0.10, 0.18);
            }
            t.room(0.5, 0.3)
        }
        sp::HEN => (0..4).fold(tape(1.1), |t, k| {
            let last = k == 3;
            t.cry(Cry { at: k as f32 * 0.19, long: if last { 0.3 } else { 0.07 }, loud: if last { 1.0 } else { 0.7 }, pitch: [520.0, if last { 900.0 } else { 600.0 }, 480.0].map(|f| f * own), mouth: [1100.0, 1900.0, 3300.0], air: 0.15, rough: 0.3, rise: 0.01, ..c })
        }),
        sp::COW => tape(1.9).cry(Cry { long: 1.5, pitch: [130.0, 172.0, 118.0].map(|f| f * own), mouth: [380.0, 800.0, 2300.0], air: 0.1, rough: 0.12, rise: 0.18, ..c }).room(0.4, 0.25),
        sp::HORSE => tape(1.6).cry(Cry { long: 1.2, pitch: [1050.0, 820.0, 330.0].map(|f| f * own), mouth: [950.0, 1800.0, 3000.0], shiver: (0.13, 11.0), air: 0.2, rough: 0.3, rise: 0.05, ..c }).room(0.4, 0.25),
        sp::ELEPHANT => {
            let mut t = tape(1.9);
            t.horn(0.0, 330.0 * own, 0.5, 0.9, 0.0);
            t.cry(Cry { long: 1.2, pitch: [300.0, 460.0, 340.0].map(|f| f * own), mouth: [900.0, 1700.0, 2900.0], shiver: (0.06, 24.0), air: 0.15, rough: 0.6, rise: 0.05, ..c }).room(0.6, 0.35)
        }
        sp::CAMEL => tape(1.4).cry(Cry { long: 1.1, pitch: [150.0, 190.0, 110.0].map(|f| f * own), mouth: [560.0, 1150.0, 2400.0], shiver: (0.1, 17.0), air: 0.2, rough: 0.6, rise: 0.1, ..c }),
        sp::MONKEY => (0..4).fold(tape(1.2), |t, k| {
            let up = 1.0 + k as f32 * 0.14;
            t.cry(Cry { at: k as f32 * 0.2, long: 0.15, pitch: [420.0, 760.0, 520.0].map(|f| f * own * up), mouth: [700.0, 1300.0, 2900.0], air: 0.15, rough: 0.15, ..c })
        }),
        sp::CROCODILE => tape(1.5).cry(Cry { long: 1.2, pitch: [52.0, 60.0, 46.0].map(|f| f * own), mouth: [300.0, 720.0, 1700.0], shiver: (0.1, 21.0), air: 0.35, rough: 0.8, rise: 0.15, ..c }),
        sp::WHALE => {
            let f = 170.0 * own;
            tape(4.4).cry(Cry { long: 2.4, pitch: [f, f * 2.3, f * 1.4], mouth: [380.0, 760.0, 1500.0], shiver: (0.015, 4.0), air: 0.03, rise: 0.5, ..c }).slide(1.6, 1.8, 0.35, f * 3.2, f * 2.1, 0.0).room(1.0, 0.8)
        }
        sp::CRAB => (0..5).fold(tape(0.5), |t, k| t.partials(k as f32 * 0.06 + l.chance() * 0.02, 1500.0 * own, 0.5, 0.0, &[(1.0, 0.6, 0.03), (2.4, 0.3, 0.02)])),
        sp::DRAGON => tape(3.2)
            .cry(Cry { long: 2.3, pitch: [70.0, 150.0, 48.0], mouth: [520.0, 1150.0, 2600.0], shiver: (0.05, 19.0), air: 0.35, rough: 1.0, rise: 0.15, ..c })
            .cry(Cry { long: 2.1, loud: 0.5, pitch: [240.0, 420.0, 130.0], mouth: [900.0, 1700.0, 3000.0], air: 0.3, rough: 0.8, rise: 0.2, ..c })
            .noise(Breath { at: 0.3, long: 2.2, loud: 0.5, rise: 0.4, from: 1200.0, to: 260.0, ..b })
            .room(0.8, 0.5),
        sp::GIANT_SPIDER => (0..7).fold(tape(0.9), |t, k| t.noise(Breath { at: k as f32 * 0.075, long: 0.05, loud: 0.8, rise: 0.002, band: Band::Middle, from: 2600.0, to: 1500.0, q: 3.0, ..b })),
        sp::ZOMBIE => tape(1.7).cry(Cry { long: 1.3, pitch: [105.0, 92.0, 70.0].map(|f| f * own), mouth: [500.0, 850.0, 2200.0], air: 0.45, rough: 0.7, rise: 0.3, ..c }),
        _ if sim::data::SP_CIVILIZED[species] != 0 => return Some(talk(species, way)),
        _ => return None,
    };
    Some(t.end(0.85))
}

/// People talk in a language of their own: a few syllables, no word of any tongue.
fn talk(species: usize, way: u32) -> Stereo {
    let mut l = Hiss(species as u32 * 613 + way * 4021 + 9);
    (0..5).for_each(|_| _ = l.next());
    let (note, size, rough) = match species {
        sp::ELF => (230.0, 1.12, 0.0),
        sp::DWARF => (98.0, 0.88, 0.3),
        sp::ORC => (82.0, 0.8, 0.6),
        _ => (l.between(120.0, 215.0), 1.0, 0.05),
    };
    // a, e, i, o, u
    const VOWELS: [[f32; 3]; 5] = [[760.0, 1250.0, 2550.0], [480.0, 1850.0, 2500.0], [300.0, 2250.0, 2900.0], [470.0, 860.0, 2450.0], [330.0, 720.0, 2300.0]];
    let count = 3 + (l.chance() * 3.0) as usize;
    let mut t = Tape::new(1.4, way + 5);
    let mut at = 0.0;
    for k in 0..count {
        let long = l.between(0.10, 0.17);
        let fall = 1.0 - 0.18 * k as f32 / count as f32;
        let f = note * fall * l.between(0.9, 1.18);
        let mouth = VOWELS[(l.chance() * 4.99) as usize].map(|m| m * size);
        t = t.cry(Cry { at, long, pitch: [f * 0.96, f * 1.05, f * 0.93], mouth, air: 0.12, rough, rise: 0.025, ..Cry::default() });
        at += long + l.between(0.01, 0.05);
    }
    t.end(0.8)
}
