//! Solids in pixel art. Buildings are set up as real shapes in pixels (x to the right, y up, z away from us) and seen
//! straight from the front and from above: walls stay flat, and what goes back only climbs the picture, never sideways.
//! A ray for each pixel finds the face; the angle to the sun and the texture pick one tone of a short ramp.

use super::pen::{C, Pen, Ramp, grain};

pub type V = [f32; 3];

/// How much a pixel of depth climbs on the picture: the tilt of the camera.
pub const RISE: f32 = 0.7;
const VIEW: V = [0.0, -RISE, 1.0];
/// Where the sun is: up, to the left and in front.
const SUN: V = [-0.467, 0.722, -0.51];

fn add(a: V, b: V, k: f32) -> V {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn sub(a: V, b: V) -> V {
    add(a, b, -1.0)
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// What covers a face. The numbers are pixels of the face: across from the left, and up.
#[derive(Clone, Copy, PartialEq)]
pub enum Cloth {
    Flat,
    /// Bundles of straw.
    Thatch,
    /// Logs lying on each other.
    Logs,
    /// Boards standing up.
    Boards,
    Bricks,
    /// Plaster between beams.
    Beams,
    Plaster,
    /// Rows of tiles.
    Tiles,
    /// Large cut stones.
    Blocks,
    Rock,
    Stripes(C),
}

#[derive(Clone, Copy)]
pub struct Skin {
    pub ramp: Ramp,
    pub cloth: Cloth,
    /// Added to the tone of every pixel.
    pub lift: f32,
}

pub fn skin(ramp: Ramp, cloth: Cloth) -> Skin {
    Skin { ramp, cloth, lift: 0.0 }
}

impl Skin {
    pub fn lift(self, k: f32) -> Self {
        Self { lift: self.lift + k, ..self }
    }
}

/// A small drawing stuck to a face, by its lower left corner.
#[derive(Clone)]
pub struct Decal {
    pub at: (i32, i32),
    pub rows: &'static [&'static str],
}

pub fn decal(x: i32, y: i32, rows: &'static [&'static str]) -> Decal {
    Decal { at: (x, y), rows }
}

enum Shape {
    /// Corners on the plane, where it starts, and its two directions.
    Face { points: Vec<(f32, f32)>, o: V, u: V, v: V, n: V },
    /// Round, standing: middle, radius below and above, bottom and top.
    Round { x: f32, z: f32, r0: f32, r1: f32, y0: f32, y1: f32 },
    /// A log lying towards us: middle, radius, front and back.
    Log { x: f32, y: f32, r: f32, z0: f32, z1: f32 },
    Ball { c: V, r: V },
}

struct Part {
    shape: Shape,
    skin: Skin,
    decals: Vec<Decal>,
}

struct Hit {
    t: f32,
    n: V,
    u: f32,
    v: f32,
}

#[derive(Default)]
pub struct Solid {
    parts: Vec<Part>,
}

impl Solid {
    fn part(&mut self, shape: Shape, skin: Skin, decals: &[Decal]) {
        self.parts.push(Part { shape, skin, decals: decals.to_vec() });
    }

    /// A flat face by its corners. Across goes from the first to the second, and `up` says where up is on it.
    pub fn face(&mut self, corners: &[V], up: V, skin: Skin, decals: &[Decal]) {
        // one pixel of the face is one pixel of the picture on the axis it moves the most
        let step = |a: V| {
            let (sx, sy) = (a[0], a[1] + a[2] * RISE);
            let l = sx.abs().max(sy.abs()).max(1e-3);
            [a[0] / l, a[1] / l, a[2] / l]
        };
        let (u, v) = (step(sub(corners[1], corners[0])), step(up));
        let mut n = unit(cross(u, v));
        if dot(n, VIEW) > 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let o = corners[0];
        let points = corners.iter().map(|&p| on_plane(sub(p, o), u, v)).collect();
        self.part(Shape::Face { points, o, u, v, n }, skin, decals);
    }

    /// Front and top of a block. `a` is the lower left front corner.
    pub fn block(&mut self, a: V, size: V, wall: Skin, top: Skin, front: &[Decal]) {
        let ([x, y, z], [w, h, d]) = (a, size);
        self.face(&[a, [x + w, y, z], [x + w, y + h, z], [x, y + h, z]], [0.0, 1.0, 0.0], wall, front);
        self.face(&[[x, y + h, z], [x + w, y + h, z], [x + w, y + h, z + d], [x, y + h, z + d]], [0.0, 0.0, 1.0], top, &[]);
    }

    /// A sheet with some thickness under it: roofs and awnings. The corners go around, seen from outside.
    pub fn sheet(&mut self, corners: [V; 4], up: V, thick: f32, skin: Skin, edge: Skin) {
        self.face(&corners, up, skin, &[]);
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let down = [0.0, -thick, 0.0];
            self.face(&[add(a, down, 1.0), add(b, down, 1.0), b, a], [0.0, 1.0, 0.0], edge, &[]);
        }
    }

    pub fn round(&mut self, x: f32, z: f32, r: (f32, f32), y: (f32, f32), skin: Skin, decals: &[Decal]) {
        self.part(Shape::Round { x, z, r0: r.0, r1: r.1, y0: y.0, y1: y.1 }, skin, decals);
    }

    pub fn log(&mut self, x: f32, y: f32, r: f32, z: (f32, f32), skin: Skin) {
        self.part(Shape::Log { x, y, r, z0: z.0, z1: z.1 }, skin, &[]);
    }

    pub fn ball(&mut self, c: V, r: V, skin: Skin) {
        self.part(Shape::Ball { c, r }, skin, &[]);
    }

    /// How far to the left and to the right it goes, in pixels of the picture.
    pub fn width(&self) -> (f32, f32) {
        let mut out = (f32::MAX, f32::MIN);
        let mut see = |x: f32| out = (out.0.min(x), out.1.max(x));
        for p in &self.parts {
            match &p.shape {
                Shape::Face { points, o, u, v, .. } => points.iter().for_each(|&(a, b)| {
                    see(add(add(*o, *u, a), *v, b)[0]);
                }),
                Shape::Round { x, r0, r1, .. } => {
                    see(x - r0.max(*r1));
                    see(x + r0.max(*r1));
                }
                Shape::Log { x, r, .. } => {
                    see(x - r);
                    see(x + r);
                }
                Shape::Ball { c, r } => {
                    see(c[0] - r[0]);
                    see(c[0] + r[0]);
                }
            }
        }
        out
    }

    /// The nearest thing on a line, beyond `from`.
    fn nearest(&self, o: V, d: V, from: f32) -> Option<(usize, Hit)> {
        let mut best: Option<(usize, Hit)> = None;
        for (k, p) in self.parts.iter().enumerate() {
            if let Some(h) = hit(&p.shape, o, d, from)
                && best.as_ref().is_none_or(|b| h.t < b.1.t - 1e-3)
            {
                best = Some((k, h));
            }
        }
        best
    }

    /// Draws everything with the ground of the front at the foot of the picture. `dx` moves it sideways, in pixels.
    pub fn draw(&self, p: &mut Pen, dx: f32, letter: &dyn Fn(u8) -> Option<C>) {
        let (w, h) = (p.map.width() as i32, p.map.height() as i32);
        let (cx, foot) = p.pixel(0.0, 0.0);
        let mut seen: Vec<Option<(usize, f32)>> = vec![None; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let o = [(x - cx) as f32 + 0.5 - dx, (foot - 1 - y) as f32 + 0.5, 0.0];
                let Some((k, a)) = self.nearest(o, VIEW, f32::MIN) else { continue };
                seen[(y * w + x) as usize] = Some((k, a.t));
                let part = &self.parts[k];
                let (iu, iv) = (a.u.floor() as i32, a.v.floor() as i32);
                let stuck = part.decals.iter().find_map(|d| {
                    let (i, j) = (iu - d.at.0, d.at.1 + d.rows.len() as i32 - 1 - iv);
                    let row = usize::try_from(j).ok().and_then(|j| d.rows.get(j))?;
                    let k = *row.as_bytes().get(usize::try_from(i).ok()?)?;
                    letter(k)
                });
                let lit = dot(a.n, SUN).max(0.0);
                let shade = lit > 0.0 && {
                    let at = add(add(o, VIEW, a.t), a.n, 0.35);
                    self.nearest(at, SUN, 0.2).is_some()
                };
                if let Some(c) = stuck {
                    p.dot(x, y, if shade { c.dark(0.18) } else { c });
                    continue;
                }
                let size = match &part.shape {
                    Shape::Face { points, .. } => points.iter().fold((0.0f32, 0.0f32), |s, q| (s.0.max(q.0), s.1.max(q.1))),
                    _ => (999.0, 999.0),
                };
                let tone = 0.41 + 0.36 * lit - if shade { 0.17 } else { 0.0 } + part.skin.lift;
                p.dot(x, y, tint(&part.skin, tone, iu, iv, (size.0.round() as i32, size.1.round() as i32), k as u32));
            }
        }
        // where something stands in front of another, the one behind gets a dark line
        for y in 0..h {
            for x in 0..w {
                let Some((_, t)) = seen[(y * w + x) as usize] else { continue };
                let near = |i: i32, j: i32| i >= 0 && j >= 0 && i < w && j < h && seen[(j * w + i) as usize].is_some_and(|s| s.1 < t - 2.6);
                if near(x - 1, y) || near(x + 1, y) || near(x, y + 1) {
                    let c = p.map.pixels()[(y * w + x) as usize];
                    let c = C(c.red() as f32 / 255.0, c.green() as f32 / 255.0, c.blue() as f32 / 255.0, 1.0);
                    p.dot(x, y, c.dark(0.42));
                }
            }
        }
    }
}

/// Where a point of the space falls on the picture, in tiles from the foot.
pub fn spot(p: V, dx: f32) -> (f32, f32) {
    ((p[0] + dx) / 16.0, (p[1] + p[2] * RISE) / 16.0)
}

fn on_plane(p: V, u: V, v: V) -> (f32, f32) {
    let (uu, uv, vv) = (dot(u, u), dot(u, v), dot(v, v));
    let (pu, pv) = (dot(p, u), dot(p, v));
    let det = (uu * vv - uv * uv).max(1e-6);
    ((pu * vv - pv * uv) / det, (pv * uu - pu * uv) / det)
}

fn hit(s: &Shape, o: V, d: V, from: f32) -> Option<Hit> {
    match s {
        Shape::Face { points, o: at, u, v, n } => {
            let slope = dot(*n, d);
            if slope.abs() < 1e-5 {
                return None;
            }
            let t = dot(sub(*at, o), *n) / slope;
            if t < from {
                return None;
            }
            let (a, b) = on_plane(sub(add(o, d, t), *at), *u, *v);
            // inside if it is on the same side of every edge; a hair of room closes the seams
            let mut side = 0.0f32;
            for k in 0..points.len() {
                let (p, q) = (points[k], points[(k + 1) % points.len()]);
                let len = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt().max(1e-6);
                let c = ((q.0 - p.0) * (b - p.1) - (q.1 - p.1) * (a - p.0)) / len;
                if c.abs() < 0.02 {
                    continue;
                }
                if side != 0.0 && c.signum() != side {
                    return None;
                }
                side = c.signum();
            }
            Some(Hit { t, n: *n, u: a + 0.001, v: b + 0.001 })
        }
        Shape::Round { x, z, r0, r1, y0, y1 } => {
            let k = (r1 - r0) / (y1 - y0);
            let p = [o[0] - x, o[1] - y0, o[2] - z];
            let r = r0 + k * p[1];
            let a = d[0] * d[0] + d[2] * d[2] - k * k * d[1] * d[1];
            let b = p[0] * d[0] + p[2] * d[2] - k * r * d[1];
            let c = p[0] * p[0] + p[2] * p[2] - r * r;
            let mut best: Option<Hit> = None;
            let det = b * b - a * c;
            if det >= 0.0 && a.abs() > 1e-6 {
                for t in [(-b - det.sqrt()) / a, (-b + det.sqrt()) / a] {
                    let q = add(p, d, t);
                    if t < from || q[1] < 0.0 || q[1] > y1 - y0 || r0 + k * q[1] < 0.0 {
                        continue;
                    }
                    let n = unit([q[0], -k * (r0 + k * q[1]), q[2]]);
                    if best.as_ref().is_none_or(|b| t < b.t) {
                        best = Some(Hit { t, n, u: (q[0]).atan2(-q[2]) * r0.max(*r1), v: q[1] });
                    }
                }
            }
            // the lid
            if d[1].abs() > 1e-6 {
                let t = (y1 - y0 - p[1]) / d[1];
                let q = add(p, d, t);
                if t >= from && q[0] * q[0] + q[2] * q[2] <= r1 * r1 && best.as_ref().is_none_or(|b| t < b.t) {
                    best = Some(Hit { t, n: [0.0, 1.0, 0.0], u: q[0] + 500.0, v: q[2] * RISE });
                }
            }
            best
        }
        Shape::Log { x, y, r, z0, z1 } => {
            let p = [o[0] - x, o[1] - y, o[2]];
            let mut best: Option<Hit> = None;
            if d[2].abs() > 1e-6 {
                let t = (z0 - p[2]) / d[2];
                let q = add(p, d, t);
                if t >= from && q[0] * q[0] + q[1] * q[1] <= r * r {
                    // the rings of the cut
                    best = Some(Hit { t, n: [0.0, 0.0, -1.0], u: 900.0 + (q[0] * q[0] + q[1] * q[1]).sqrt(), v: 0.0 });
                }
            }
            let (a, b, c) = (d[0] * d[0] + d[1] * d[1], p[0] * d[0] + p[1] * d[1], p[0] * p[0] + p[1] * p[1] - r * r);
            let det = b * b - a * c;
            if det >= 0.0 {
                for t in [(-b - det.sqrt()) / a, (-b + det.sqrt()) / a] {
                    let q = add(p, d, t);
                    if t >= from && q[2] >= *z0 && q[2] <= *z1 && best.as_ref().is_none_or(|b| t < b.t) {
                        best = Some(Hit { t, n: unit([q[0], q[1], 0.0]), u: q[2] * RISE, v: q[0].atan2(q[1]) * r });
                    }
                }
            }
            best
        }
        Shape::Ball { c, r } => {
            let p: V = std::array::from_fn(|k| (o[k] - c[k]) / r[k]);
            let e: V = std::array::from_fn(|k| d[k] / r[k]);
            let (a, b, q) = (dot(e, e), dot(p, e), dot(p, p) - 1.0);
            let det = b * b - a * q;
            if det < 0.0 {
                return None;
            }
            let t = [(-b - det.sqrt()) / a, (-b + det.sqrt()) / a].into_iter().find(|t| *t >= from)?;
            let at = add(p, e, t);
            Some(Hit { t, n: unit(std::array::from_fn(|k| at[k] / r[k])), u: at[0] * r[0], v: at[1] * r[1] })
        }
    }
}

/// The tone of one pixel of a face, by what covers it.
fn tint(s: &Skin, tone: f32, u: i32, v: i32, (w, h): (i32, i32), salt: u32) -> C {
    let g = |a: i32, b: i32| grain(a, b, salt) - 0.5;
    let step = 1.0 / 6.0;
    let rest = |a: i32, n: i32| a.rem_euclid(n);
    let part = |a: i32, n: i32| a.div_euclid(n);
    let extra = match s.cloth {
        Cloth::Flat => 0.0,
        Cloth::Thatch => {
            // layers of bundles, each ending in uneven tips
            let fall = (grain(u, 7, salt) * 2.0) as i32;
            let row = rest(v + fall, 7);
            (g(u, part(v + fall, 7)) * 2.4 + if row == 0 { -2.2 } else if row == 1 { -0.8 } else if row == 6 { 0.8 } else { -0.2 }) * step
        }
        Cloth::Logs => {
            let row = rest(v, 4);
            let knot = grain(part(u, 5), part(v, 4), salt) > 0.86 && row == 2;
            ([-1.5, -0.2, 0.3, 0.9][row as usize] + if knot { -1.2 } else { 0.0 } + g(part(u, 9), part(v, 4)) * 0.6) * step
        }
        Cloth::Boards => (if rest(u, 4) == 0 { -1.3 } else { g(part(u, 4), 3) * 1.1 } + if grain(u, part(v, 6), salt) > 0.94 { -0.7 } else { 0.0 }) * step,
        Cloth::Bricks => {
            let row = part(v, 4);
            let across = u + row * 3;
            let own = g(part(across, 6), row);
            (if rest(v, 4) == 0 || rest(across, 6) == 0 { -1.15 } else { own * 2.0 + if rest(v, 4) == 3 { 0.4 } else { 0.0 } }) * step
        }
        Cloth::Blocks => {
            let row = part(v, 6);
            let across = u + row * 5;
            (if rest(v, 6) == 0 || rest(across, 10) == 0 { -1.1 } else { g(part(across, 10), row) * 1.1 + if rest(v, 6) == 5 { 0.6 } else { 0.0 } }) * step
        }
        Cloth::Plaster => (g(part(u, 3), part(v, 2)) * 0.5 + if v < 2 { -0.9 } else { 0.0 }) * step,
        Cloth::Beams => {
            let brace = v > 2 && v < h.min(40) - 2 && (u - 2 == part(v, 1) * 5 / 7 || w - 3 - u == part(v, 1) * 5 / 7);
            if u < 2 || u >= w - 2 || (v < 1) || rest(v, 14) == 13 || (brace && v < 13) {
                let wood = Ramp::new([0x2e1c1f, 0x452b27, 0x5f3b2e, 0x7c5039, 0x99694a, 0xb98a62]);
                return wood.at((tone + if u == 0 || rest(v, 14) == 13 { 0.1 } else { -0.05 }).clamp(0.0, 0.999));
            }
            (0.5 + g(part(u, 3), part(v, 2)) * 0.5) * step
        }
        Cloth::Tiles => {
            let row = part(v, 4);
            let across = u + rest(row, 2) * 2;
            let own = g(part(across, 4), row);
            (match rest(v, 4) { 0 => -1.1, 3 => 0.6, _ => 0.0 } + if rest(across, 4) == 0 { -0.7 } else { 0.0 } + own * 1.3) * step
        }
        Cloth::Rock => {
            // slabs that change tone where they break
            let (a, b) = (part(u + part(v, 3), 7), part(v + part(u, 5), 5));
            let edge = rest(v + part(u, 5), 5) == 4;
            (g(a, b) * 2.6 + if edge { 0.6 } else { 0.0 } + if grain(u, v, salt) > 0.95 { -1.0 } else { 0.0 }) * step
        }
        Cloth::Stripes(c) => {
            let ramp = if part(u, 5) % 2 == 0 { s.ramp } else { Ramp::of(c) };
            return ramp.at((tone + if v < 3 { -0.14 } else { 0.0 }).clamp(0.0, 0.999));
        }
    };
    // rings on the end of a log
    let extra = if (900.0..999.0).contains(&(u as f32)) { [0.25, 0.05, 0.25, 0.05, -0.2, -0.2][(u - 900).clamp(0, 5) as usize] } else { extra };
    s.ramp.at((tone + extra).clamp(0.0, 0.999))
}
