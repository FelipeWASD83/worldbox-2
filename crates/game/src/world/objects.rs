//! Turns what stands on the map into rectangles for the card, from the back to the front.

use super::atlas::{Atlas, Pic};
use super::camera::Camera;
use super::{Instance, Options};
use crate::art::pen::Rng;
use crate::art::{beings, buildings, nature};
use crate::view::{Being, View, mark};
use sim::data::{BUILDINGS, building as b, resource, species as sp};

const SPRITE: u32 = 0;
const CLOUD: u32 = 1;
const RAIN: u32 = 2;
const SNOWFALL: u32 = 3;
const GLOW: u32 = 4;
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
}

/// What the interface adds over the world.
#[derive(Default, Clone)]
pub struct Overlay {
    /// Middle and radius of the brush, and whether it destroys.
    pub brush: Option<([f32; 2], f32, bool)>,
    pub being: Option<u32>,
    /// Middle and radius of the chosen village, and its colour.
    pub village: Option<([f32; 2], f32, [u8; 3])>,
    pub tile: Option<[f32; 2]>,
    pub realm: Option<usize>,
    pub effects: Vec<Effect>,
    pub shake: [f32; 2],
}

#[derive(Default)]
pub struct Builder {
    rows: Vec<Vec<Instance>>,
}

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
        let trees = cam.scale >= TREES_FROM;
        let s = cam.scale;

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
                    self.building(atlas, queue, &mut late, &mut under, &row, [x as f32, y as f32], t.building as usize - 1, t.finish, hue, snow, time, s);
                } else if t.resource > 0 && trees {
                    let kind = t.resource as usize - 1;
                    let variant = (hue as usize / 7) % nature::VARIANTS;
                    let spot = atlas.get(queue, Pic::Resource(kind as u8, variant as u8));
                    // out of the corner of the grid, always to the same side
                    let jx = ((hue as f32 * 0.618).fract() - 0.5) * 0.7;
                    let jy = ((hue as f32 * 0.377).fract() - 0.5) * 0.6;
                    let foot = y as f32 + 0.8 + jy;
                    let sway = if kind <= resource::BERRY_BUSH || kind == resource::PALM { 0.012 } else { 0.0 };
                    let warm = tree_tint(w, kind, hue);
                    self.rows[row(foot)].push(stand(spot, x as f32 + 0.5 + jx, foot, 1.0, false, [warm[0], warm[1], warm[2], 255 - snow], [sway, x as f32 * 0.31 + y as f32 * 0.17]));
                }
                if fire > 0 && s > 1.5 {
                    let spot = atlas.get(queue, Pic::Flame);
                    let f = fire as f32 / 255.0;
                    for k in 0..if s > 9.0 { 2 } else { 1 } {
                        let ph = hue as f32 * 0.7 + k as f32 * 2.1;
                        let size = if f > 0.4 { 1.0 } else { 0.75 };
                        let (fx, fy) = (x as f32 + 0.5 + (ph * 1.7).sin() * 0.3, y as f32 + 0.75 + (ph * 2.3).cos() * 0.22);
                        let mut q = stand(spot, fx, fy, size, k == 1, FULL, [0.05, ph]);
                        q.colour = FULL;
                        self.rows[row(fy)].push(q);
                    }
                    if hue % 3 == 0 {
                        late.push(flat(GLOW, x as f32 + 0.5, y as f32 + 0.2, 5.0, 5.0, [255, 110, 30, 70]));
                        let rise = (time * 0.35 + hue as f32 * 0.13).fract();
                        late.push(puff(x as f32 + 0.5 + rise * 2.2, y as f32 - rise * 4.5, 1.6 + rise * 3.0, [62, 56, 60], 0.45 * (1.0 - rise), hue as f32));
                    }
                }
            }
        }

        // living things
        let step = ((w.tick as f32 + blend) / 3.0) as usize;
        for c in &w.beings {
            let (x, y) = (c.from[0] + (c.x - c.from[0]) * blend, c.from[1] + (c.y - c.from[1]) * blend);
            if !seen(x, y, 3.0) {
                continue;
            }
            let species = c.species as usize;
            if s < BODIES_FROM && species != sp::DRAGON {
                // From afar an animal is only dust over the map.
                if (4..20).contains(&species) {
                    continue;
                }
                let [_, r, g, bl] = beings::COLOUR[species].to_be_bytes();
                let d = (if species < 4 || species > 19 { 4.6 } else { 3.6 } + s * 0.5) / s;
                self.rows[row(y + 0.5)].push(flat(DOT, x, y, d, d, [r, g, bl, 255]));
                continue;
            }
            self.being(atlas, queue, &mut late, &row, c, x, y, step, s, time);
        }
        for v in &w.boats {
            if !seen(v.x, v.y, 4.0) {
                continue;
            }
            let spot = atlas.get(queue, Pic::Boat(v.kind));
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
            let r = (beings::SIZE[c.species as usize].0 * 0.7).max(13.0 / s);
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
            late.push(flat(DOT, m.x, m.y - m.z, 1.0, 1.0, [255, 120, 30, 255]));
            late.push(flat(GLOW, m.x, m.y - m.z, 6.0, 6.0, [255, 110, 30, 255]));
        }
        for v in &w.volcanoes {
            if !seen(v[0], v[1], 12.0) {
                continue;
            }
            late.push(flat(GLOW, v[0] + 0.5, v[1] - 2.0, 7.0, 6.0, [255, 96, 24, 150]));
            for k in 0..5 {
                let rise = (time * 0.09 + k as f32 / 5.0).fract();
                late.push(puff(v[0] + 0.5 + rise * 4.0 * w.wind[0].signum(), v[1] - 2.6 - rise * 7.0, 2.0 + rise * 6.0, [74, 66, 70], 0.55 * (1.0 - rise) * (rise * 6.0).min(1.0), k as f32 * 3.7));
            }
        }
        out.append(&mut late);

        if options.clouds {
            // from near, the clouds open up so they never hide what is below
            let open = 1.0 - ((s - 9.0) / 16.0).clamp(0.0, 0.86);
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
            effect(out, e, s);
        }
        if let Some((at, radius, harm)) = overlay.brush {
            out.push(ring(at[0], at[1], radius.max(5.0 / s), if harm { [255, 74, 60, 255] } else { [255, 255, 255, 255] }, 0.0));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn building(&mut self, atlas: &mut Atlas, queue: &wgpu::Queue, late: &mut Vec<Instance>, under: &mut Vec<Instance>, row: &dyn Fn(f32) -> usize, [x, y]: [f32; 2], kind: usize, finish: u8, hue: u8, snow: u8, time: f32, s: f32) {
        let [w, h] = BUILDINGS[kind].footprint;
        let material = if matches!(kind, b::CAMPFIRE | b::FARM | b::MINE | b::WELL | b::VOLCANO | b::RUIN) { 1 } else { (finish & 7).min(3) };
        let people = finish >> 3;
        let variant = match kind {
            b::HOUSE | b::CAMPFIRE => hue % 2,
            _ => (hue / 3) % 2,
        };
        let people = if matches!(kind, b::CAMPFIRE | b::FARM | b::MINE | b::VOLCANO | b::RUIN) { 0 } else { people };
        let spot = atlas.get(queue, Pic::Building { kind: kind as u8, material, people, variant });
        let foot = y + h as f32 - 0.02;
        let cx = x + w as f32 / 2.0;
        let mut q = stand(spot, cx, foot, 1.0, false, [255, 255, 255, 255 - snow], [0.0, 0.0]);
        if kind == b::FARM {
            // lies on the ground: people walk over it
            q.kind = SPIN;
            q.pos = [cx, y + 1.0];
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
                r.pos = [cx, foot - 2.75];
                self.rows[at].push(r);
            }
            b::CAMPFIRE => late.push(flat(GLOW, cx, foot - 0.6, 5.0, 4.4, [255, 140, 50, (60.0 + 16.0 * (time * 7.0 + hue as f32).sin()) as u8])),
            b::HOUSE | b::TAVERN | b::FORGE if s > 6.0 && (kind == b::FORGE || hue.is_multiple_of(4)) => {
                let (dx, dy) = match kind {
                    b::FORGE => (0.78, 3.0),
                    b::TAVERN => (-0.7, 2.8),
                    _ => (if variant == 1 { 0.6 } else { -0.6 }, 2.5),
                };
                for k in 0..3 {
                    let rise = (time * 0.16 + k as f32 / 3.0 + hue as f32 * 0.1).fract();
                    late.push(puff(cx + dx + rise * 0.9, foot - dy - rise * 2.0, 0.5 + rise * 1.3, [214, 208, 206], 0.4 * (1.0 - rise) * (rise * 5.0).min(1.0), hue as f32 + k as f32));
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn being(&mut self, atlas: &mut Atlas, queue: &wgpu::Queue, late: &mut Vec<Instance>, row: &dyn Fn(f32) -> usize, c: &Being, x: f32, y: f32, step: usize, s: f32, time: f32) {
        let species = c.species as usize;
        let walking = c.marks & mark::WALKING != 0;
        let flies = matches!(species, sp::BIRD | sp::DRAGON);
        let frame = if walking || flies { [0, 1, 0, 2][(step + c.slot as usize) & 3] } else { 0 };
        let spot = atlas.get(queue, Pic::Being(c.species, frame));
        // small on the screen: a little bigger than real, so they can be seen
        let k = 1.0 + ((12.0 - s) / 12.0).clamp(0.0, 1.0) * 0.6;
        let lift = if species == sp::BIRD { 1.4 } else if species == sp::DRAGON { 0.6 } else { 0.0 };
        let foot = y + 0.55;
        let at = row(foot);
        let mut q = stand(spot, x, foot - lift, k, !c.right, FULL, [0.0, 0.0]);
        if c.marks & mark::SICK != 0 {
            q.colour = [176, 226, 130, 255];
        }
        self.rows[at].push(q);
        let person = species < 4 || species >= sp::ZOMBIE;
        if person && s > 5.5 {
            for e in [c.armour, c.shield, c.weapon] {
                if e == 0 {
                    continue;
                }
                let spot = atlas.get(queue, Pic::Equipment(e - 1));
                let r = stand(spot, x, foot, k, !c.right, FULL, [0.0, 0.0]);
                self.rows[at].push(r);
            }
        }
        if s > 9.0 {
            let top = foot - lift - beings::SIZE[species].1 * k - 0.25;
            let badge = if c.marks & mark::FIGHTING != 0 { Some([235, 64, 52]) } else if c.marks & mark::FLEEING != 0 { Some([255, 246, 214]) } else if c.marks & mark::SICK != 0 { Some([120, 200, 70]) } else if c.marks & mark::SOLDIER != 0 { Some([255, 203, 46]) } else { None };
            if let Some([r, g, bl]) = badge {
                let bob = if c.marks & (mark::FIGHTING | mark::FLEEING) != 0 { (time * 8.0 + c.slot as f32).sin() * 0.06 } else { 0.0 };
                late.push(flat(DOT, x, top + bob, 0.3, 0.3, [r, g, bl, 255]));
            }
        }
    }
}

/// How much snow covers what stands on this tile, 0 to 255.
fn snow_on(w: &View, i: usize, hue: u8) -> u8 {
    let d = w.snow_line - w.base[i][3] as f32 + (hue as f32 / 255.0 - 0.5) * 5.0;
    ((d + 1.0) / 5.0 * 255.0).clamp(0.0, 235.0) as u8
}

/// Autumn on the trees that lose their leaves: from gold to red, each tree its own.
fn tree_tint(w: &View, kind: usize, hue: u8) -> [u8; 3] {
    let [_, _, autumn, winter] = w.season();
    let turn = match kind {
        resource::TREE => (autumn + winter * 0.55).min(1.0),
        resource::SWAMP_TREE | resource::BERRY_BUSH => autumn * 0.6,
        _ => 0.0,
    };
    if turn <= 0.0 {
        return [255; 3];
    }
    // the green is held back and the red let through; the pictures are never brighter than they are
    let own = (hue as f32 * 0.731).fract();
    let to = [255.0, 118.0 + 74.0 * own, 58.0];
    std::array::from_fn(|k| (255.0 + (to[k] - 255.0) * turn * 0.85) as u8)
}

fn stand(spot: super::atlas::Spot, x: f32, foot: f32, k: f32, flip: bool, colour: [u8; 4], param: [f32; 2]) -> Instance {
    let [u0, v0, u1, v1] = spot.uv;
    let uv = if flip { [u1, v0, u0, v1] } else { [u0, v0, u1, v1] };
    Instance { pos: [x, foot + spot.pad * k], size: spot.size.map(|v| v * k), uv, colour, kind: SPRITE, param }
}

fn flat(kind: u32, x: f32, y: f32, w: f32, h: f32, colour: [u8; 4]) -> Instance {
    Instance { pos: [x, y], size: [w, h], uv: [0.0; 4], colour, kind, param: [0.0; 2] }
}

fn puff(x: f32, y: f32, size: f32, c: [u8; 3], a: f32, seed: f32) -> Instance {
    // the card takes these numbers as amounts of light, and these colours were chosen by eye
    let [r, g, b] = c.map(|c| ((f32::from(c) / 255.0).powf(2.2) * 255.0) as u8);
    let mut q = flat(SMOKE, x, y, size, size, [r, g, b, (a * 255.0) as u8]);
    q.param = [seed * 0.137, seed * 0.271];
    q
}

fn ring(x: f32, y: f32, radius: f32, colour: [u8; 4], dashes: f32) -> Instance {
    let mut q = flat(RING, x, y, radius * 2.0, radius * 2.0, colour);
    q.param = [radius, dashes.round()];
    q
}

/// A stretch of lightning with half its thickness in tiles.
fn bolt(out: &mut Vec<Instance>, from: [f32; 2], to: [f32; 2], half: f32) {
    let mid = [(from[0] + to[0]) * 0.5, (from[1] + to[1]) * 0.5];
    let room = |k: usize| (from[k] - to[k]).abs() + half * 2.0 + 1.0;
    let mut q = flat(BOLT, mid[0], mid[1], room(0), room(1), [120, 176, 255, 255]);
    q.uv = [from[0], from[1], to[0], to[1]];
    q.param = [half, 0.0];
    out.push(q);
}

fn effect(out: &mut Vec<Instance>, e: &Effect, s: f32) {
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
                bolt(out, [x, y], [nx, ny], 0.13);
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
                out.push(flat(DOT, e.x + a.cos() * d, e.y + a.sin() * d * 0.8 + e.at * e.at * 5.0, 0.26, 0.26, [255, 236, 150, 255]));
            }
        }
        EffectKind::Blast => {
            glow(r * 7.0, [255, 150, 50], left * left);
            glow(r * 3.0, [255, 240, 190], (left * 1.6 - 0.6).max(0.0));
            let mut rng = Rng::new((e.x * 53.0 + e.y * 31.0) as u32 | 1);
            let open = 1.0 - (1.0 - e.at) * (1.0 - e.at) * (1.0 - e.at);
            // the ball opens in heaps, white hot in the middle and grey when it cools
            let mut heaps: Vec<_> = (0..22)
                .map(|k| {
                    let a = k as f32 * 2.399;
                    let d = r * 1.15 * open * ((k as f32 + 0.5) / 22.0).sqrt();
                    let rise = e.at * e.at * r * rng.range(0.6, 1.8);
                    let size = r * rng.range(0.62, 0.95) * (0.55 + open * 0.55);
                    let heat = (1.0 - e.at * 2.1 - 0.35 * d / r + rng.range(-0.12, 0.12)).clamp(0.0, 1.0);
                    (e.x + a.cos() * d, e.y + a.sin() * d * 0.72 - rise, size, heat, rng.range(0.55, 1.0))
                })
                .collect();
            heaps.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (k, (x, y, size, heat, end)) in heaps.into_iter().enumerate() {
                let c = match heat {
                    h if h > 0.72 => [255, 244, 190],
                    h if h > 0.50 => [255, 196, 70],
                    h if h > 0.30 => [240, 112, 40],
                    h if h > 0.14 => [150, 62, 44],
                    _ => [112, 98, 100],
                };
                let thin = ((end - e.at) / (end * 0.45)).clamp(0.0, 1.0);
                if thin > 0.0 {
                    out.push(puff(x, y, size, c, thin * 0.6, k as f32 * 2.3));
                }
            }
            // what was thrown up
            for k in 0..14 {
                let a = k as f32 * 2.399;
                let d = r * (0.4 + e.at * rng.range(1.2, 2.6));
                let up = r * 2.6 * e.at * (1.0 - e.at) * rng.range(0.7, 1.3);
                let q = rng.range(0.24, 0.5);
                if e.at < 0.85 {
                    out.push(flat(DOT, e.x + a.cos() * d, e.y + a.sin() * d * 0.7 - up, q, q, if k % 3 == 0 { [255, 170, 60, 255] } else { [92, 72, 62, 255] }));
                }
            }
        }
        EffectKind::Spark => {
            let mut rng = Rng::new((e.x * 91.0 + e.y * 17.0) as u32 ^ e.seed | 1);
            for _ in 0..5 {
                let (a, d) = (rng.range(0.0, std::f32::consts::TAU), r * rng.range(0.0, 1.0).sqrt());
                let q = 0.30 * left + 0.05;
                out.push(flat(DOT, e.x + a.cos() * d, e.y + a.sin() * d * 0.8 - e.at * rng.range(1.5, 3.0), q, q, [255, 224, 120, 255]));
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
                let q = 0.34 * left + 0.05;
                out.push(flat(DOT, e.x + a.cos() * d, e.y + a.sin() * d * 0.8 + up, q, q, [c[0], c[1], c[2], 255]));
            }
        }
    }
}

const _: () = assert!(buildings::SIZE.len() == 22 && nature::SIZE.len() == 15);
