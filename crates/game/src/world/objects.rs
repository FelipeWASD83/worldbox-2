//! Turns what stands on the map into rectangles for the card, from the back to the front.

use std::collections::HashMap;

use super::atlas::{Atlas, Pic};
use super::camera::Camera;
use super::{Instance, Options};
use crate::art::pen::{Rng, TILE_PX, WORLD_PX};
use crate::art::beings::{self, dress, frame};
use crate::art::nature::Dress;
use crate::art::{buildings, nature, small};
use crate::view::{Being, View, mark};
use sim::powers::Tip;
use sim::data::{BUILDINGS, SP_DOMAIN, SP_MONSTER, building as b, resource, species as sp};

const SPRITE: u32 = 0;
pub(super) const CLOUD: u32 = 1;
pub(super) const RAIN: u32 = 2;
pub(super) const SNOWFALL: u32 = 3;
pub(super) const GLOW: u32 = 4;
const SMOKE: u32 = 5;
const DOT: u32 = 6;
const RING: u32 = 7;
const SPIN: u32 = 8;
const BOLT: u32 = 9;

/// Below this many pixels per tile, trees are only a texture of the ground.
const TREES_FROM: f32 = 2.0;
/// Below this, living things are dots.
const BODIES_FROM: f32 = 5.0;

/// Something that happens for a moment over the map.
#[derive(Clone, Copy)]
pub struct Effect {
    pub kind: EffectKind,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    /// 0 when it starts, 1 when it ends.
    pub at: f32,
    pub seed: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EffectKind {
    Bolt,
    Blast,
    /// A few lights going up, for the powers that go on while the button is down.
    Spark,
    Bless,
    Curse,
    Water,
    /// Earth in the air: a quake, something put up or pulled down.
    Dust,
    /// The atomic bomb: a flash, a shock and a mushroom of smoke.
    Mushroom,
    /// What a black hole gives back when it closes.
    Release,
}

/// The mark of the tool on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brush {
    pub at: [f32; 2],
    pub radius: f32,
    /// It destroys.
    pub harm: bool,
    pub tip: Tip,
}

/// What the interface adds over the world.
#[derive(Default, Clone)]
pub struct Overlay {
    pub brush: Option<Brush>,
    pub being: Option<u32>,
    /// Middle and radius of the chosen village, and its colour.
    pub village: Option<([f32; 2], f32, [u8; 3])>,
    pub tile: Option<[f32; 2]>,
    pub realm: Option<usize>,
    pub effects: Vec<Effect>,
    pub shake: [f32; 2],
    /// No flash that fills the screen.
    pub calm: bool,
}

#[derive(Default)]
pub struct Builder {
    rows: Vec<Vec<Instance>>,
    /// Time of the bodies: stops when the world stops and never runs more than the eye can follow.
    pace: f32,
    last: (f32, f64),
    kept_low: Vec<bool>,
    /// Where the smoke of each building comes out, once known.
    smoke: HashMap<(u8, u8, u8), Option<(f32, f32)>>,
}

/// How big a tile of a drawing is on the map.
const SMALL: f32 = TILE_PX / WORLD_PX;

const FULL: [u8; 4] = [255; 4];

impl Builder {
    pub fn world_changed(&mut self, _all: bool) {}

    #[allow(clippy::too_many_arguments)]
    pub fn build(&mut self, out: &mut Vec<Instance>, atlas: &mut Atlas, queue: &wgpu::Queue, w: &View, cam: &Camera, options: &Options, overlay: &Overlay, blend: f32, time: f32) {
        let [ax0, ay0, ax1, ay1] = cam.area();
        let x0 = (ax0 - 4.0).max(0.0) as usize;
        let y0 = (ay0 - 2.0).max(0.0) as usize;
        let x1 = ((ax1 + 4.0).max(0.0) as usize).min(w.width);
        let y1 = ((ay1 + 7.0).max(0.0) as usize).min(w.height);
        let seen = |x: f32, y: f32, r: f32| x + r > ax0 && x - r < ax1 && y + r > ay0 && y - r < ay1;
        // Two rows for each tile: whoever is lower on the map is drawn later.
        let count = (y1.saturating_sub(y0) + 4) * 2;
        self.rows.resize_with(count.max(self.rows.len()), Vec::new);
        self.rows.iter_mut().for_each(Vec::clear);
        let row = |y: f32| (((y - y0 as f32) * 2.0).max(0.0) as usize).min(count - 1);
        let mut late: Vec<Instance> = Vec::new();
        let mut under: Vec<Instance> = Vec::new();
        let now = w.tick as f64 + blend as f64;
        let (dt, ticks) = (time - self.last.0, (now - self.last.1) as f32);
        self.pace += (ticks * 0.34).clamp(0.0, dt.clamp(0.0, 0.1) * 11.0);
        self.last = (time, now);
        let pace = self.pace;
        let trees = cam.scale >= TREES_FROM;
        let s = cam.scale;

        let season = w.season();
        // tiles where a tall tree would stand in front of a building
        let wide = x1.saturating_sub(x0);
        self.kept_low.clear();
        self.kept_low.resize(wide * y1.saturating_sub(y0), false);
        if trees {
            for y in y0..y1 {
                for x in x0..x1 {
                    let t = w.things[y * w.width + x];
                    if t.building == 0 || matches!(t.building as usize - 1, b::FARM | b::CAMPFIRE | b::RUIN) {
                        continue;
                    }
                    let [bw, bh] = BUILDINGS[t.building as usize - 1].footprint.map(|v| v as usize);
                    for ty in y + bh - 1..(y + bh + 2).min(y1) {
                        self.kept_low[(ty - y0) * wide + x.saturating_sub(x0 + 1)..(ty - y0) * wide + (x + bw + 1 - x0).min(wide)].fill(true);
                    }
                }
            }
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * w.width + x;
                let t = w.things[i];
                let fire = w.extra[i][0];
                if t.building == 0 && (t.resource == 0 || !trees) && fire == 0 {
                    continue;
                }
                let hue = w.extra[i][3];
                let snow = snow_on(w, i, hue);
                if t.building > 0 {
                    // a wall knows by its neighbours which way it runs
                    let wall = |x: usize, y: usize| w.things.get(y * w.width + x).is_some_and(|t| matches!(t.building as usize, k if k == b::WALL + 1 || k == b::TOWER + 1));
                    let along = t.building as usize == b::WALL + 1 && x > 0 && y > 0 && (wall(x, y - 1) || wall(x, y + 1)) && !wall(x - 1, y) && !wall(x + 1, y);
                    self.building(atlas, queue, &mut late, &mut under, &row, [x as f32, y as f32], t.building as usize - 1, t.finish, hue, snow, along, time, s, options.sun[3]);
                } else if t.resource > 0 && trees {
                    let kind = t.resource as usize - 1;
                    let variant = (hue as usize / 7) % nature::VARIANTS;
                    let worn = dress_of(&season, kind, hue);
                    let young = kind != resource::BERRY_BUSH && nature::SIZE[kind].1 > 1.8 && self.kept_low[(y - y0) * wide + x - x0];
                    let spot = atlas.get(queue, if young { Pic::Young(kind as u8, variant as u8, worn) } else { Pic::Resource(kind as u8, variant as u8, worn) });
                    // out of the corner of the grid, always to the same side
                    let jx = ((hue as f32 * 0.618).fract() - 0.5) * 0.7;
                    let jy = ((hue as f32 * 0.377).fract() - 0.5) * 0.6;
                    let foot = y as f32 + 0.8 + jy;
                    let sway = if kind <= resource::BERRY_BUSH || kind == resource::PALM { 0.012 } else { 0.0 };
                    self.rows[row(foot)].push(stand(spot, x as f32 + 0.5 + jx, foot, 1.0, false, [255, 255, 255, 255 - snow], [sway, x as f32 * 0.31 + y as f32 * 0.17]));
                }
                if t.building == 0 && t.resource as usize == resource::TREE + 1 && s > 14.0 && hue % 4 == 0 {
                    // petals in spring and leaves in autumn, one at a time from some of the trees
                    let c = if season[2] > 0.35 { Some([[232, 170, 44], [222, 104, 34], [196, 58, 40]][(hue / 3) as usize % 3]) } else if season[0] > 0.35 && (hue as usize / 7) % nature::VARIANTS == 3 { Some([255, 186, 208]) } else { None };
                    if let Some([r, g, bl]) = c {
                        let fall = (time * 0.17 + hue as f32 * 0.137).fract();
                        let drift = fall * 1.6 * w.wind[0].signum() + (fall * 14.0 + hue as f32).sin() * 0.22;
                        if fall < 0.86 {
                            late.push(speck(x as f32 + 0.5 + drift, y as f32 - 0.9 + fall * 2.1, 2.0, [r, g, bl]));
                        }
                    }
                }
                if fire > 0 && s > 1.5 {
                    let f = fire as f32 / 255.0;
                    for k in 0..if s > 9.0 { 2 } else { 1 } {
                        let ph = hue as f32 * 0.7 + k as f32 * 2.1;
                        let spot = atlas.get(queue, Pic::Flame(((time * 11.0 + ph) as usize % buildings::FLAMES) as u8));
                        let size = if f > 0.4 { 1.0 } else { 0.75 };
                        let (fx, fy) = (x as f32 + 0.5 + (ph * 1.7).sin() * 0.3, y as f32 + 0.75 + (ph * 2.3).cos() * 0.22);
                        let mut q = stand(spot, fx, fy, size, k == 1, FULL, [0.0, 0.0]);
                        q.colour = FULL;
                        self.rows[row(fy)].push(q);
                    }
                    if hue % 3 == 0 {
                        late.push(flat(GLOW, x as f32 + 0.5, y as f32 + 0.2, 5.0, 5.0, [255, 110, 30, 70]));
                        for k in 0..4 {
                            let rise = (time * 0.22 + hue as f32 * 0.13 + k as f32 * 0.25).fract();
                            let c = if rise < 0.12 { [196, 104, 58] } else { [104 + (rise * 40.0) as u8, 97 + (rise * 40.0) as u8, 102 + (rise * 40.0) as u8] };
                            late.push(puff(x as f32 + 0.5 + rise * 1.8 + (rise * 8.0 + k as f32).sin() * 0.15, y as f32 - rise * 3.6, 0.8 + rise * 1.7, c, 0.5 * (1.0 - rise), hue as f32 + k as f32 * 1.7));
                        }
                    }
                }
            }
        }

        // living things
        for c in &w.beings {
            let (x, y) = (c.from[0] + (c.x - c.from[0]) * blend, c.from[1] + (c.y - c.from[1]) * blend);
            if !seen(x, y, 3.0) {
                continue;
            }
            let species = c.species as usize;
            if s < BODIES_FROM && species != sp::DRAGON {
                // From afar an animal is only dust over the map.
                if !beings::is_person(species) && SP_MONSTER[species] == 0 {
                    continue;
                }
                let [_, r, g, bl] = beings::COLOUR[species].to_be_bytes();
                // on the little world of the menu the marks shrink with it
                let d = (if beings::is_person(species) { 4.6 } else { 3.6 } + s * 0.5).min(s * 1.5) / s;
                self.rows[row(y + 0.5)].push(flat(DOT, x, y, d, d, [r, g, bl, 255]));
                continue;
            }
            self.being(atlas, queue, &mut late, &row, w, c, x, y, pace, s, time);
        }
        for v in &w.boats {
            if !seen(v.x, v.y, 4.0) {
                continue;
            }
            let spot = atlas.get(queue, Pic::Boat(v.kind, ((time * 1.3 + v.x * 0.2) as usize & 1) as u8));
            let bob = (time * 1.1 + v.x).sin() * 0.05;
            self.rows[row(v.y + 0.6)].push(stand(spot, v.x + 0.5, v.y + 0.7 + bob, 1.0, !v.right, FULL, [0.0, 0.0]));
        }

        // what is chosen, on the ground
        if let Some((at, radius, c)) = overlay.village {
            under.push(ring(at[0], at[1], radius, [c[0], c[1], c[2], 255], (radius * 1.6).max(12.0)));
        }
        if let Some([x, y]) = overlay.tile {
            under.push(ring(x + 0.5, y + 0.5, 0.85, [255, 203, 46, 255], 0.0));
        }
        let picked = overlay.being.and_then(|id| w.beings.iter().find(|c| c.slot == id));
        if let Some(c) = picked {
            let (x, y) = (c.from[0] + (c.x - c.from[0]) * blend, c.from[1] + (c.y - c.from[1]) * blend);
            let r = (small::size(c.species as usize).0 * 0.75).max(13.0 / s);
            under.push(ring(x, y + 0.42, r, [255, 203, 46, 255], 0.0));
        }

        out.append(&mut under);
        for r in &self.rows[..count] {
            out.extend_from_slice(r);
        }
        for m in &w.bombs {
            if !seen(m.x, m.y - m.z, 5.0) {
                continue;
            }
            for k in (1..7).rev() {
                let back = k as f32 * 0.55;
                let c = [[255, 226, 120], [255, 176, 60], [244, 110, 36], [170, 66, 44], [112, 90, 90], [92, 82, 86]][k as usize - 1];
                late.push(puff(m.x + back * 0.35, m.y - m.z - back, 1.5 - k as f32 * 0.12, c, 0.5, k as f32 + (time * 9.0).floor()));
            }
            late.push(puff(m.x, m.y - m.z, 1.5, [255, 214, 120], 0.55, (time * 9.0).floor()));
            late.push(puff(m.x, m.y - m.z, 1.05, [120, 72, 58], 0.55, 2.0));
            late.push(flat(GLOW, m.x, m.y - m.z, 6.0, 6.0, [255, 110, 30, 255]));
        }
        let sky = 1.0 - ((s - 9.0) / 16.0).clamp(0.0, 0.86);
        let mut low: Vec<Instance> = Vec::new();
        for q in &w.disasters {
            // it is drawn between the two last steps of the world, like whoever walks
            let mut q = *q;
            q.age += blend - 1.0;
            q.x += q.vx * (blend - 1.0);
            q.y += q.vy * (blend - 1.0);
            if seen(q.x, q.y, super::disasters::reach(&q)) {
                super::disasters::draw(&mut low, &mut late, &q, time, s, sky);
            }
        }
        out.append(&mut low);
        for v in &w.volcanoes {
            if !seen(v[0], v[1], 12.0) {
                continue;
            }
            late.push(flat(GLOW, v[0] + 0.5, v[1] - 1.8, 7.0, 6.0, [255, 96, 24, 150]));
            for k in 0..5 {
                let rise = (time * 0.09 + k as f32 / 5.0).fract();
                late.push(puff(v[0] + 0.5 + rise * 4.0 * w.wind[0].signum(), v[1] - 2.0 - rise * 7.0, 2.0 + rise * 6.0, [74, 66, 70], 0.55 * (1.0 - rise) * (rise * 6.0).min(1.0), k as f32 * 3.7));
            }
        }
        out.append(&mut late);

        if options.clouds {
            // from near, the clouds open up so they never hide what is below
            let open = sky;
            for c in w.clouds.iter().filter(|c| seen(c.x, c.y, c.radius * 1.6 + 6.0)) {
                let a = (c.strength * 255.0) as u8;
                if c.kind == 1 {
                    out.push(flat(RAIN, c.x, c.y + c.radius * 0.3, c.radius * 2.1, c.radius * 1.9, [196, 222, 244, (a as f32 * 0.55) as u8]));
                } else if c.kind == 2 {
                    out.push(flat(SNOWFALL, c.x, c.y + c.radius * 0.3, c.radius * 2.1, c.radius * 1.9, [255, 255, 255, a]));
                }
            }
            for c in w.clouds.iter().filter(|c| seen(c.x, c.y, c.radius * 1.6 + 6.0)) {
                let tone = [[255, 255, 255], [150, 164, 188], [226, 234, 246]][c.kind.min(2) as usize];
                let mut q = flat(CLOUD, c.x, c.y - c.radius * 0.2, c.radius * 3.0, c.radius * 2.1, [tone[0], tone[1], tone[2], (c.strength * open * 235.0) as u8]);
                q.param = [c.seed, c.seed * 0.37];
                out.push(q);
            }
        }
        for e in &overlay.effects {
            effect(out, e, s, overlay.calm);
        }
        if let Some(b) = overlay.brush {
            let r = b.radius.max(5.0 / s);
            let dashes = match b.tip {
                Tip::Round => 0.0,
                Tip::Square => -1.0,
                Tip::Loose => (r * s / 9.0).clamp(8.0, 60.0),
            };
            out.push(ring(b.at[0], b.at[1], r, if b.harm { [255, 74, 60, 255] } else { [255, 255, 255, 255] }, dashes));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn building(&mut self, atlas: &mut Atlas, queue: &wgpu::Queue, late: &mut Vec<Instance>, under: &mut Vec<Instance>, row: &dyn Fn(f32) -> usize, [x, y]: [f32; 2], kind: usize, finish: u8, hue: u8, snow: u8, along: bool, time: f32, s: f32, night: f32) {
        let [w, h] = BUILDINGS[kind].footprint;
        let material = if matches!(kind, b::CAMPFIRE | b::FARM | b::MINE | b::WELL | b::VOLCANO | b::RUIN) { 1 } else { (finish & 7).min(3) };
        let people = finish >> 3;
        let variant = match kind {
            b::HOUSE | b::FARM | b::GRANARY => (hue / 5) % 4,
            b::MINE => hue % 4,
            b::WALL => along as u8,
            _ => hue % 2,
        };
        let people = if matches!(kind, b::CAMPFIRE | b::FARM | b::MINE | b::VOLCANO | b::RUIN) { 0 } else { people };
        let spot = atlas.get(queue, Pic::Building { kind: kind as u8, material, people, variant });
        let foot = y + h as f32 - 0.02;
        let cx = x + w as f32 / 2.0;
        let mut q = stand(spot, cx, foot, 1.0, false, [255, 255, 255, 255 - snow], [0.0, 1.0 + hue as f32]);
        if night > 0.3 && s > 5.0 && matches!(kind, b::HOUSE | b::TAVERN | b::FORGE | b::CASTLE | b::TEMPLE | b::MARKET) {
            // the light of the windows on the ground in front of the door
            late.push(flat(GLOW, cx, foot - 0.2, w as f32 + 2.4, 3.0, [255, 150, 60, (night * 105.0) as u8]));
        }
        if kind == b::FARM {
            // lies on the ground: people walk over it
            q.kind = SPIN;
            q.pos = [cx, y + 1.0 + q.size[1] * 0.5 - SMALL];
            under.push(q);
            return;
        }
        if s < 4.0 {
            // from far, buildings are a little bigger than they are
            let k = 1.0 + (4.0 - s) * 0.22;
            q.size = q.size.map(|v| v * k);
        }
        let at = row(foot - 0.25);
        self.rows[at].push(q);
        match kind {
            b::WINDMILL => {
                let sails = atlas.get(queue, Pic::Sails);
                let mut r = stand(sails, cx, foot, 1.0, false, FULL, [time * 0.55 + hue as f32, 0.0]);
                r.kind = SPIN;
                r.pos = [cx, foot - 2.6 * SMALL];
                self.rows[at].push(r);
            }
            b::CAMPFIRE => {
                let fire = atlas.get(queue, Pic::Flame(((time * 10.0 + hue as f32) as usize % buildings::FLAMES) as u8));
                self.rows[at].push(stand(fire, cx, foot - 0.3, 1.0, false, FULL, [0.0, 0.0]));
                if s > 9.0 {
                    for k in 0..4 {
                        let rise = (time * 0.45 + k as f32 * 0.25 + hue as f32 * 0.07).fract();
                        let side = (rise * 7.0 + k as f32 * 2.1).sin() * 0.22;
                        late.push(speck(cx + side + rise * 0.2, foot - 0.7 - rise * 1.7, if rise < 0.5 { 2.0 } else { 1.0 }, if rise < 0.4 { [255, 226, 120] } else { [246, 120, 40] }));
                    }
                }
                late.push(flat(GLOW, cx, foot - 0.6, 6.0, 5.2, [255, 140, 50, (60.0 + 16.0 * (time * 7.0 + hue as f32).sin()) as u8]));
            }
            b::HOUSE | b::TAVERN | b::FORGE if s > 5.0 && (kind != b::HOUSE || hue.is_multiple_of(3)) => {
                let Some((dx, dy)) = *self.smoke.entry((kind as u8, people, variant)).or_insert_with(|| buildings::smoke(kind, people as usize, variant as usize)) else { return };
                let dark = if kind == b::FORGE { [120, 112, 116] } else { [214, 208, 206] };
                for k in 0..7 {
                    let rise = (time * 0.13 + k as f32 / 7.0 + hue as f32 * 0.1).fract();
                    let drift = (rise * 9.0 + hue as f32).sin() * 0.08 * rise;
                    late.push(puff(cx + dx * SMALL + rise * rise * 1.3 + drift, foot - dy * SMALL - rise * 1.9, 0.34 + rise * 0.75, dark, 0.52 * (1.0 - rise * rise) * (rise * 6.0).min(1.0), hue as f32 + k as f32));
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn being(&mut self, atlas: &mut Atlas, queue: &wgpu::Queue, late: &mut Vec<Instance>, row: &dyn Fn(f32) -> usize, w: &View, c: &Being, x: f32, y: f32, pace: f32, s: f32, time: f32) {
        let species = c.species as usize;
        let person = beings::is_person(species);
        let on = |bit: u8| c.marks & bit != 0;
        let own = c.slot as f32 * 0.618;
        let beat = pace + own * 7.0;
        let flies = SP_DOMAIN[species] == 2;
        let swims = SP_DOMAIN[species] == 1;
        let swings = on(mark::FIGHTING) || (person && on(mark::WORKING));
        let f = if flies || swims {
            let slow = if species == sp::BIRD { 0.9 } else { 0.42 };
            frame::WALK + (beat * slow) as usize % 4
        } else if on(mark::WALKING) {
            frame::WALK + beat as usize % 4
        } else if swings {
            // back for longer than forward
            if (beat * 0.24).fract() < 0.6 { frame::WIND } else { frame::STRIKE }
        } else if !person && (pace * 0.012 + own).fract() < 0.4 {
            frame::REST
        } else if (beat * 0.13).fract() < 0.5 {
            frame::STAND
        } else {
            frame::BREATHE
        };
        // small on the screen: a little bigger than real, so they can be seen
        let k = 1.0 + ((12.0 - s) / 12.0).clamp(0.0, 1.0) * 0.6;
        let lift = if species == sp::BIRD { 1.4 } else if species == sp::DRAGON { 0.6 + (beat * 0.42 * std::f32::consts::FRAC_PI_2).sin() * 0.09 } else { 0.0 };
        let foot = y + 0.55;
        let at = row(foot);
        let sick = if on(mark::SICK) { [176, 226, 130, 255] } else { FULL };
        let dir = if c.right { 1.0 } else { -1.0 };
        let start = self.rows[at].len();
        let (px, still) = (k / WORLD_PX, [0.0, 0.0]);
        if !person {
            let spot = atlas.get(queue, Pic::Being(c.species, f as u8));
            self.rows[at].push(stand(spot, x, foot - lift, k, !c.right, sick, still));
        } else {
            let (people, face, frame_) = (c.species, beings::face_of(c.slot) as u8, f as u8);
            let on_duty = on(mark::SOLDIER) || species == sp::ZOMBIE;
            let put_on = beings::dress_of(species, on(mark::LEADER), on(mark::SOLDIER), c.trade) as u8;
            let spot = atlas.get(queue, Pic::Person { people, face, frame: frame_, dress: put_on });
            self.rows[at].push(stand(spot, x, foot, k, !c.right, sick, still));
            if s > 5.5 {
                // everyone wears the colour of their realm
                if let Some(&own) = usize::try_from(c.realm).ok().and_then(|r| w.realms.get(r)) {
                    let spot = atlas.get(queue, Pic::Clothes { people, face, frame: frame_, dress: put_on });
                    let [r, g, b] = light(own);
                    self.rows[at].push(stand(spot, x, foot, k, !c.right, [r, g, b, 255], still));
                }
                let mut hang = |atlas: &mut Atlas, pic: Pic, (hx, up): (i32, i32)| {
                    let spot = atlas.get(queue, pic);
                    self.rows[at].push(stand(spot, x + dir * hx as f32 * px, foot - up as f32 * px, k, !c.right, FULL, still));
                };
                let end = match f { frame::WIND => 1, frame::STRIKE => 2, _ => 0 };
                if c.armour > 0 && !on(mark::LEADER) {
                    let (cx, top) = small::chest(species, f);
                    hang(atlas, Pic::Worn(c.armour - 1), (cx, top - small::HUNG));
                }
                if c.shield > 0 && (on_duty || on(mark::FIGHTING)) {
                    let (hx, up) = small::off_hand(species, f);
                    hang(atlas, Pic::Worn(c.shield - 1), (hx, up - 3));
                }
                let (hx, up) = small::hand(species, f);
                if c.weapon > 0 && (on_duty || on(mark::FIGHTING)) {
                    hang(atlas, Pic::Weapon(c.weapon - 1, end), (hx, up - small::HELD));
                } else if on(mark::WORKING) && (dress::FARMER..=dress::SMITH).contains(&(c.trade as usize)) {
                    hang(atlas, Pic::Tool(c.trade, end), (hx, up - small::HELD));
                }
            }
        }
        // what lives on land shows only its upper part in the water
        // the coast is drawn round, so it only counts with water on every side
        let wet = |dx: f32, dy: f32| w.base[((y + dy).max(0.0) as usize).min(w.height - 1) * w.width + ((x + dx).max(0.0) as usize).min(w.width - 1)][1] < 5;
        if !flies && !swims && wet(-0.5, 0.0) && wet(0.5, 0.0) && wet(0.0, -0.4) && wet(0.0, 0.6) {
            let sink = (small::size(species).1 * 0.27).min(0.5) * k;
            for q in &mut self.rows[at][start..] {
                let (tall, low) = (q.size[1], (q.pos[1] + sink - foot).clamp(0.0, q.size[1]));
                q.uv[3] -= (q.uv[3] - q.uv[1]) * low / tall;
                q.size[1] -= low;
                q.pos[1] += sink - low;
            }
            let ring = atlas.get(queue, Pic::Ripple(((time * 1.6 + own) as usize & 1) as u8));
            self.rows[at].push(stand(ring, x, foot + 0.10, (small::size(species).0 * 0.9).max(0.5) * k, false, [255, 255, 255, 255], still));
        }
        if s > 9.0 {
            let top = foot - lift - small::size(species).1 * k - 0.2;
            let sign = [mark::FIGHTING, mark::FLEEING, mark::SICK, mark::SOLDIER].iter().position(|m| on(*m));
            if let Some(k) = sign {
                let bob = if k < 2 { ((time * 3.0 + own).fract() < 0.5) as i32 as f32 / WORLD_PX } else { 0.0 };
                late.push(stand(atlas.get(queue, Pic::Badge(k as u8)), x, top + 0.2 - bob, 1.0, false, FULL, still));
            }
        }
    }
}

/// How much snow covers what stands on this tile, 0 to 255.
fn snow_on(w: &View, i: usize, hue: u8) -> u8 {
    let d = w.snow_line - w.base[i][3] as f32 + (hue as f32 / 255.0 - 0.5) * 5.0;
    ((d + 1.0) / 5.0 * 255.0).clamp(0.0, 235.0) as u8
}

/// Each tree turns on its own day: blossom on some in spring, gold to red in autumn, bare in winter.
fn dress_of([spring, _, autumn, winter]: &[f32; 4], kind: usize, hue: u8) -> Dress {
    let own = (hue as f32 * 0.731).fract();
    match kind {
        resource::TREE if winter * 1.2 > 0.2 + own => Dress::Bare,
        resource::TREE | resource::BERRY_BUSH | resource::SWAMP_TREE if (autumn + winter) * 1.2 > 0.15 + own => match (hue / 3) % 3 {
            _ if kind == resource::SWAMP_TREE => Dress::Green,
            // the white trunks always turn gold
            _ if kind == resource::TREE && (hue as usize / 7) % nature::VARIANTS >= 6 => Dress::Gold,
            0 => Dress::Gold,
            1 => Dress::Orange,
            _ => Dress::Red,
        },
        resource::TREE if (hue as usize / 7) % nature::VARIANTS == 3 && *spring > 0.2 + own * 0.6 => Dress::Blossom,
        _ => Dress::Green,
    }
}

/// The card takes colours as amounts of light.
fn light(c: [u8; 3]) -> [u8; 3] {
    c.map(|c| ((f32::from(c) / 255.0).powf(2.2) * 255.0) as u8)
}

fn stand(spot: super::atlas::Spot, x: f32, foot: f32, k: f32, flip: bool, colour: [u8; 4], param: [f32; 2]) -> Instance {
    let [u0, v0, u1, v1] = spot.uv;
    let uv = if flip { [u1, v0, u0, v1] } else { [u0, v0, u1, v1] };
    Instance { pos: [x, foot + spot.pad * k], size: spot.size.map(|v| v * k), uv, colour, kind: SPRITE, param }
}

pub(super) fn flat(kind: u32, x: f32, y: f32, w: f32, h: f32, colour: [u8; 4]) -> Instance {
    Instance { pos: [x, y], size: [w, h], uv: [0.0; 4], colour, kind, param: [0.0; 2] }
}

/// A few whole pixels of one colour, with no line around.
pub(super) fn speck(x: f32, y: f32, px: f32, c: [u8; 3]) -> Instance {
    let [r, g, b] = light(c);
    let mut q = flat(DOT, x, y, px / WORLD_PX, px / WORLD_PX, [r, g, b, 255]);
    q.param = [1.0, 0.0];
    q
}

/// A star of a few pixels that closes as `left` goes to zero.
pub(super) fn twinkle(out: &mut Vec<Instance>, x: f32, y: f32, left: f32, c: [u8; 3]) {
    let one = 1.0 / WORLD_PX;
    let (x, y) = ((x * WORLD_PX).floor() * one, (y * WORLD_PX).floor() * one);
    let arm = (left * 4.0).round() as i32;
    for k in 1..=arm {
        let d = k as f32 * one;
        out.extend([[d, 0.0], [-d, 0.0], [0.0, d], [0.0, -d]].map(|[dx, dy]| speck(x + dx, y + dy, 1.0, if k == arm { c.map(|v| (v as f32 * 0.75) as u8) } else { c })));
    }
    out.push(speck(x, y, 1.0, [255, 255, 255]));
}

pub(super) fn puff(x: f32, y: f32, size: f32, c: [u8; 3], a: f32, seed: f32) -> Instance {
    // the card takes these numbers as amounts of light, and these colours were chosen by eye
    let [r, g, b] = light(c);
    let mut q = flat(SMOKE, x, y, size, size, [r, g, b, (a * 255.0) as u8]);
    q.param = [seed * 0.137, seed * 0.271];
    q
}

pub(super) fn ring(x: f32, y: f32, radius: f32, colour: [u8; 4], dashes: f32) -> Instance {
    let mut q = flat(RING, x, y, radius * 2.0, radius * 2.0, colour);
    q.param = [radius, dashes.round()];
    q
}

/// A stretch of lightning with half its thickness in tiles.
pub(super) fn bolt(out: &mut Vec<Instance>, from: [f32; 2], to: [f32; 2], half: f32) {
    let mid = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
    let room = |k: usize| (from[k] - to[k]).abs() + half * 2.0 + 1.0;
    let mut q = flat(BOLT, mid[0], mid[1], room(0), room(1), [120, 176, 255, 255]);
    q.uv = [from[0], from[1], to[0], to[1]];
    q.param = [half, 0.0];
    out.push(q);
}

fn effect(out: &mut Vec<Instance>, e: &Effect, s: f32, calm: bool) {
    let left = (1.0 - e.at).clamp(0.0, 1.0);
    let r = e.radius.max(2.0);
    let mut glow = |size: f32, c: [u8; 3], a: f32| out.push(flat(GLOW, e.x, e.y, size, size, [c[0], c[1], c[2], (a * 255.0) as u8]));
    match e.kind {
        EffectKind::Bolt => {
            glow(18.0, [190, 214, 255], left);
            glow(7.0, [255, 255, 255], left);
            // it blinks once before it goes
            if (0.32..0.45).contains(&e.at) || e.at > 0.8 {
                return;
            }
            let mut rng = Rng::new((e.x * 91.0 + e.y * 17.0) as u32 | 1);
            let (mut x, mut y) = (e.x, e.y);
            for k in 0..11 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let (nx, ny) = (x + side * rng.range(0.5, 2.0), y - rng.range(1.4, 2.8));
                bolt(out, [x, y], [nx, ny], 0.16);
                if k % 3 == 1 {
                    // a branch that dies on the way down
                    let (mx, my) = (nx + side * rng.range(1.0, 1.8), ny + rng.range(1.2, 2.0));
                    bolt(out, [nx, ny], [mx, my], 0.06);
                    bolt(out, [mx, my], [mx - side * rng.range(0.1, 0.8), my + rng.range(0.8, 1.6)], 0.03);
                }
                (x, y) = (nx, ny);
            }
            for k in 0..9 {
                let a = std::f32::consts::PI * (1.05 + 0.1 * k as f32);
                let d = 0.6 + e.at * rng.range(3.0, 6.0);
                out.push(speck(e.x + a.cos() * d, e.y + a.sin() * d * 0.8 + e.at * e.at * 5.0, if k % 2 == 0 { 3.0 } else { 2.0 }, [255, 236, 150]));
            }
        }
        EffectKind::Blast => {
            glow(r * 5.2, [255, 150, 50], left * left * 0.8);
            glow(r * 3.0, [255, 240, 190], (left * 1.6 - 0.6).max(0.0));
            if e.at < 0.3 {
                // the shock runs over the ground
                out.push(ring(e.x, e.y, r * (0.8 + e.at * 6.0), [255, 246, 214, ((1.0 - e.at / 0.3) * 255.0) as u8], 0.0));
            }
            let mut rng = Rng::new((e.x * 53.0 + e.y * 31.0) as u32 | 1);
            let open = 1.0 - (1.0 - e.at) * (1.0 - e.at) * (1.0 - e.at);
            // the ball opens in heaps, white hot in the middle and grey when it cools
            let mut heaps: Vec<_> = (0..30)
                .map(|k| {
                    let a = k as f32 * 2.399;
                    let d = r * 1.15 * open * ((k as f32 + 0.5) / 30.0).sqrt();
                    let rise = e.at * e.at * r * rng.range(0.6, 1.8);
                    let size = r * rng.range(0.55, 0.92) * (0.55 + open * 0.55);
                    let heat = (1.0 - e.at * 1.6 - 0.32 * d / r + rng.range(-0.14, 0.14)).clamp(0.0, 1.0);
                    (e.x + a.cos() * d, e.y + a.sin() * d * 0.72 - rise, size, heat, rng.range(0.55, 1.0))
                })
                .collect();
            heaps.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (k, (x, y, size, heat, end)) in heaps.into_iter().enumerate() {
                let c = match heat {
                    h if h > 0.72 => [255, 244, 190],
                    h if h > 0.50 => [255, 196, 70],
                    h if h > 0.30 => [240, 112, 40],
                    h if h > 0.14 => [176, 66, 44],
                    h if h > 0.02 => [120, 84, 84],
                    _ => [132, 122, 126],
                };
                let thin = ((end - e.at) / (end * 0.45)).clamp(0.0, 1.0);
                if thin > 0.0 {
                    out.push(puff(x, y, size, c, thin * 0.6, k as f32 * 2.3));
                    // still burning inside
                    if (0.1..0.72).contains(&heat) {
                        let c = if heat > 0.5 { [255, 244, 190] } else if heat > 0.3 { [255, 190, 70] } else { [240, 112, 40] };
                        out.push(puff(x + size * 0.06, y + size * 0.08, size * 0.6, c, (heat * 1.3).min(0.6), k as f32 * 3.1));
                    }
                }
            }
            // what was thrown up
            for k in 0..14 {
                let a = k as f32 * 2.399;
                let d = r * (0.4 + e.at * rng.range(1.2, 2.6));
                let up = r * 2.6 * e.at * (1.0 - e.at) * rng.range(0.7, 1.3);
                let q = rng.range(2.0, 6.0).floor();
                if e.at < 0.85 {
                    out.push(speck(e.x + a.cos() * d, e.y + a.sin() * d * 0.7 - up, q, if k % 3 == 0 { [255, 170, 60] } else { [92, 72, 62] }));
                }
            }
        }
        EffectKind::Spark => {
            let mut rng = Rng::new((e.x * 91.0 + e.y * 17.0) as u32 ^ e.seed | 1);
            for _ in 0..5 {
                let (a, d) = (rng.range(0.0, std::f32::consts::TAU), r * rng.range(0.0, 1.0).sqrt());
                twinkle(out, e.x + a.cos() * d, e.y + a.sin() * d * 0.8 - e.at * rng.range(1.5, 3.0), left, [255, 224, 120]);
            }
        }
        EffectKind::Dust => {
            let mut rng = Rng::new((e.x * 91.0 + e.y * 17.0) as u32 ^ e.seed | 1);
            let many = (r * 5.0).clamp(9.0, 60.0) as usize;
            for k in 0..many {
                let a = k as f32 * 2.399;
                let d = r * ((k as f32 + 0.5) / many as f32).sqrt() * (0.7 + 0.5 * e.at);
                let late = rng.range(0.0, 0.3);
                let at = (e.at - late) / (1.0 - late);
                if at > 0.0 {
                    let c = [[196, 170, 130], [172, 146, 110], [214, 192, 154]][k % 3];
                    let (x, y, size) = (e.x + a.cos() * d, e.y + a.sin() * d * 0.7 - at * rng.range(0.5, 1.5), rng.range(1.1, 1.9) * (0.6 + at * 0.7));
                    for (dx, dy, part) in [(-0.45, 0.1, 0.8), (0.5, 0.15, 0.7), (0.0, -0.2, 1.0)] {
                        out.push(puff(x + dx * size, y + dy * size, size * part, c, 0.42 * (1.0 - at), k as f32 * 2.7 + dx));
                    }
                    out.push(speck(e.x + a.cos() * d * 1.1, e.y + a.sin() * d * 0.75 - 6.0 * at * (1.0 - at), 2.0, [96, 74, 56]));
                }
            }
        }
        EffectKind::Mushroom => mushroom(out, e, r, left, calm),
        EffectKind::Release => {
            glow(r * 9.0, [170, 130, 255], (left * 3.0 - 1.8).clamp(0.0, 1.0));
            glow(r * 5.0, [255, 250, 255], (left * 4.0 - 2.8).clamp(0.0, 1.0));
            let open = 1.0 - left * left * left;
            for k in 0..3 {
                out.push(ring(e.x, e.y, (r * 2.4 * open - k as f32 * 0.9).max(0.2), [214 - k * 40, 180 - k * 40, 255, (left * 255.0) as u8], 0.0));
            }
            let mut rng = Rng::new((e.x * 53.0 + e.y * 31.0) as u32 | 1);
            for k in 0..70 {
                let a = k as f32 * 2.399;
                let d = r * open * rng.range(0.6, 2.2);
                twinkle(out, e.x + a.cos() * d, e.y + a.sin() * d * 0.7, left, [[200, 170, 255], [255, 220, 160], [255, 255, 255]][k % 3]);
            }
        }
        EffectKind::Bless | EffectKind::Curse | EffectKind::Water => {
            let c = match e.kind {
                EffectKind::Bless => [255, 224, 120],
                EffectKind::Water => [150, 220, 255],
                _ => [190, 80, 220],
            };
            glow(r * 2.8, c, left * 0.55);
            let grow = r * (0.35 + 0.75 * e.at);
            out.push(ring(e.x, e.y, grow.max(6.0 / s), [c[0], c[1], c[2], (left * 230.0) as u8], 0.0));
            for k in 0..12 {
                let a = k as f32 * 2.399;
                let d = r * ((k as f32 + 0.5) / 12.0).sqrt();
                let up = if e.kind == EffectKind::Curse { e.at * 2.0 } else { -e.at * 3.5 };
                twinkle(out, e.x + a.cos() * d, e.y + a.sin() * d * 0.8 + up, (left * 1.3 - (k % 4) as f32 * 0.1).clamp(0.0, 1.0), c);
            }
        }
    }
}

fn mushroom(out: &mut Vec<Instance>, e: &Effect, r: f32, left: f32, calm: bool) {
    let glow = |size: f32, c: [u8; 3], a: f32| flat(GLOW, e.x, e.y, size, size, [c[0], c[1], c[2], (a.clamp(0.0, 1.0) * 255.0) as u8]);
    if !calm {
        out.push(glow(r * 14.0, [255, 246, 220], 1.4 - e.at * 9.0));
    }
    out.push(glow(r * 6.0, [255, 176, 80], left * 1.3 - 0.4));
    if e.at < 0.3 {
        for k in 0..3 {
            out.push(ring(e.x, e.y, (r * e.at * 7.0 - k as f32 * 0.8).max(0.3), [255, 250, 226, ((1.0 - e.at / 0.3) * 255.0) as u8], 0.0));
        }
    }
    let rise = 1.0 - (1.0 - (e.at * 1.5).min(1.0)).powi(3);
    let tall = r * 1.55 * rise;
    let cool = |heat: f32| match heat {
        h if h > 0.8 => [255, 246, 200],
        h if h > 0.6 => [255, 200, 84],
        h if h > 0.42 => [244, 122, 44],
        h if h > 0.26 => [178, 74, 50],
        h if h > 0.12 => [124, 92, 92],
        _ => [152, 142, 146],
    };
    let thin = (left * 2.6).min(1.0) * 0.62;
    let mut bits = vec![];
    let mut rng = Rng::new((e.x * 53.0 + e.y * 31.0) as u32 | 1);
    // the skirt that runs over the ground
    for k in 0..56 {
        let a = k as f32 * 2.399;
        let d = r * (0.25 + 0.95 * rise) * rng.range(0.75, 1.05);
        let y = e.y + a.sin() * d * 0.5;
        bits.push((y, puff(e.x + a.cos() * d, y, r * rng.range(0.16, 0.30) * (0.6 + rise * 0.6), cool(0.62 - e.at * 1.1 + rng.range(-0.1, 0.1)), thin, k as f32 * 2.3)));
    }
    // the stem
    for k in 0..26 {
        let up = k as f32 / 26.0;
        let wide = r * (0.24 - 0.12 * (up * std::f32::consts::PI).sin());
        let a = k as f32 * 2.399 + e.at * 7.0;
        bits.push((e.y + 0.1 + up * 0.01, puff(e.x + a.cos() * wide * 0.5, e.y - up * tall, r * 0.26 + wide * 0.5, cool(1.05 - e.at * 1.5 - up * 0.1 + rng.range(-0.1, 0.1)), thin, k as f32 * 1.7)));
    }
    // the cap, rolling over itself
    for k in 0..64 {
        let a = k as f32 * 2.399;
        let far = ((k as f32 + 0.5) / 64.0).sqrt();
        let roll = (e.at * 9.0 + k as f32).sin() * 0.06;
        let d = r * 0.78 * rise * far;
        let y = e.y - tall + a.sin() * d * 0.42 - r * 0.18 * (1.0 - far) + roll * r;
        bits.push((e.y + 1.0 + a.sin(), puff(e.x + a.cos() * d, y, r * rng.range(0.24, 0.38) * (0.5 + rise * 0.6), cool(1.15 - e.at * 1.35 - far * 0.35 + rng.range(-0.12, 0.12)), thin, k as f32 * 3.1)));
    }
    bits.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.extend(bits.into_iter().map(|b| b.1));
}

const _: () = assert!(buildings::SIZE.len() == 22 && nature::SIZE.len() == 15);
