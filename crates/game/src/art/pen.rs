//! A pixel art brush. Shapes are given in tiles, with the origin at the foot of the thing: x to the right, y up;
//! what comes out are whole pixels, 16 to a tile, never softened. The light comes from the upper left.

use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder, Pixmap, Point, RadialGradient, Rect, Shader,
    SpreadMode, Stroke, Transform,
};

/// Pixels per tile of the pictures in the atlas.
pub const TILE_PX: f32 = 16.0;
/// Pixels of a drawing in a tile of the map: more than `TILE_PX`, so everything stands a little smaller than it was drawn,
/// with room around it, and ground and things still share one grid.
pub const WORLD_PX: f32 = 20.0;
/// Empty border in pixels around every picture, for the outline.
pub const PAD: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct C(pub f32, pub f32, pub f32, pub f32);

pub const fn hex(v: u32) -> C {
    C(((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0)
}

impl C {
    pub fn mix(self, o: C, t: f32) -> C {
        let m = |a: f32, b: f32| a + (b - a) * t;
        C(m(self.0, o.0), m(self.1, o.1), m(self.2, o.2), m(self.3, o.3))
    }
    /// Towards a warm white.
    pub fn light(self, t: f32) -> C {
        self.mix(C(1.0, 0.97, 0.84, self.3), t)
    }
    /// Towards a cool dark.
    pub fn dark(self, t: f32) -> C {
        self.mix(C(0.09, 0.07, 0.16, self.3), t)
    }
    pub fn a(self, a: f32) -> C {
        C(self.0, self.1, self.2, a)
    }
    fn sk(self) -> Color {
        let c = |v: f32| v.clamp(0.0, 1.0);
        Color::from_rgba(c(self.0), c(self.1), c(self.2), c(self.3)).expect("colour in range")
    }
}

/// How a shape is filled. Gradients run over the box of the shape.
#[derive(Clone, Copy)]
pub enum Fill {
    Flat(C),
    /// Top to bottom.
    Down(C, C),
    /// Upper left to lower right.
    Lit(C, C),
    /// Left to right.
    Side(C, C),
    /// From a point a little above and left of the middle.
    Ball(C, C),
}

/// Tones in a gradient: pixel art shades in steps, never smoothly.
const TONES: usize = 5;

fn steps(a: C, z: C) -> Vec<GradientStop> {
    (0..TONES)
        .flat_map(|k| {
            let c = a.mix(z, k as f32 / (TONES - 1) as f32).sk();
            let edge = |k: usize| k as f32 / TONES as f32;
            [GradientStop::new(edge(k) + if k > 0 { 0.0005 } else { 0.0 }, c), GradientStop::new(edge(k + 1), c)]
        })
        .collect()
}

impl From<C> for Fill {
    fn from(c: C) -> Self {
        Fill::Flat(c)
    }
}

/// Tones of one material, from the darkest to the lightest. The dark ones lean to blue and the light ones to yellow.
#[derive(Clone, Copy)]
pub struct Ramp(pub [C; 6]);

impl Ramp {
    pub const fn new(v: [u32; 6]) -> Self {
        Ramp([hex(v[0]), hex(v[1]), hex(v[2]), hex(v[3]), hex(v[4]), hex(v[5])])
    }
    /// A ramp around one colour, for what takes the colour of a people.
    pub fn of(c: C) -> Self {
        Ramp([c.dark(0.66), c.dark(0.44), c.dark(0.2), c, c.light(0.24), c.light(0.5)])
    }
    pub fn mix(self, o: Ramp, t: f32) -> Self {
        Ramp(std::array::from_fn(|k| self.0[k].mix(o.0[k], t)))
    }
    /// 0 is the darkest and 1 the lightest.
    pub fn at(&self, v: f32) -> C {
        self.0[((v * 6.0).floor() as i32).clamp(0, 5) as usize]
    }
    pub fn step(&self, i: i32) -> C {
        self.0[i.clamp(0, 5) as usize]
    }
}

/// A number from 0 to 1 that is always the same for a pixel.
pub fn grain(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ salt.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 65535.0
}

pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995 | 1)
    }
    /// 0 to 1.
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

pub struct Pen {
    pub map: Pixmap,
    /// Tiles: how wide and tall the picture is, without the border.
    pub size: (f32, f32),
    px: f32,
    foot: (f32, f32),
}

impl Pen {
    pub fn new(w: f32, h: f32) -> Self {
        Self::with_scale(w, h, TILE_PX, PAD)
    }

    pub fn with_scale(w: f32, h: f32, px: f32, pad: f32) -> Self {
        let (iw, ih) = ((w * px + pad * 2.0).ceil(), (h * px + pad * 2.0).ceil());
        let map = Pixmap::new(iw as u32, ih as u32).expect("picture with a size");
        Self { map, size: (w, h), px, foot: (iw / 2.0, ih - pad) }
    }

    /// Pixels per tile.
    pub fn scale(&self) -> f32 {
        self.px
    }

    /// The empty border under the foot, in tiles.
    pub fn pad(&self) -> f32 {
        (self.map.height() as f32 - self.foot.1) / self.px
    }

    /// Moves the origin sideways, in tiles.
    pub fn slide(&mut self, dx: f32) {
        self.foot.0 += dx * self.px;
    }

    fn at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (self.foot.0 + x * self.px, self.foot.1 - y * self.px)
    }

    fn paint(fill: Fill, b: Rect) -> Paint<'static> {
        let linear = |a: Point, z: Point, c0: C, c1: C| {
            LinearGradient::new(a, z, steps(c0, c1), SpreadMode::Pad, Transform::identity())
                .unwrap_or(Shader::SolidColor(c0.sk()))
        };
        let p = Point::from_xy;
        let shader = match fill {
            Fill::Flat(c) => Shader::SolidColor(c.sk()),
            Fill::Down(a, z) => linear(p(b.left(), b.top()), p(b.left(), b.bottom()), a, z),
            Fill::Side(a, z) => linear(p(b.left(), b.top()), p(b.right(), b.top()), a, z),
            Fill::Lit(a, z) => linear(p(b.left(), b.top()), p(b.right(), b.bottom()), a, z),
            Fill::Ball(a, z) => {
                let r = b.width().max(b.height()) * 0.72;
                let c = p(b.left() + b.width() * 0.34, b.top() + b.height() * 0.3);
                RadialGradient::new(c, 0.0, c, r, steps(a, z), SpreadMode::Pad, Transform::identity())
                    .unwrap_or(Shader::SolidColor(a.sk()))
            }
        };
        Paint { shader, anti_alias: false, ..Default::default() }
    }

    fn put(&mut self, path: Option<Path>, fill: Fill) {
        let Some(path) = path else { return };
        let paint = Self::paint(fill, path.bounds());
        self.map.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
    }

    pub fn poly(&mut self, points: &[(f32, f32)], fill: impl Into<Fill>) {
        let mut b = PathBuilder::new();
        for (i, &q) in points.iter().enumerate() {
            let (x, y) = self.at(q);
            if i == 0 { b.move_to(x, y) } else { b.line_to(x, y) }
        }
        b.close();
        self.put(b.finish(), fill.into());
    }

    /// Closed smooth shape through the points.
    pub fn blob(&mut self, points: &[(f32, f32)], fill: impl Into<Fill>) {
        let n = points.len();
        let p: Vec<_> = points.iter().map(|&q| self.at(q)).collect();
        let mid = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let mut b = PathBuilder::new();
        let s = mid(p[n - 1], p[0]);
        b.move_to(s.0, s.1);
        for i in 0..n {
            let e = mid(p[i], p[(i + 1) % n]);
            b.quad_to(p[i].0, p[i].1, e.0, e.1);
        }
        b.close();
        self.put(b.finish(), fill.into());
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, fill: impl Into<Fill>) {
        let (x, y) = self.at((cx - rx, cy + ry));
        let r = Rect::from_xywh(x, y, rx * 2.0 * self.px, ry * 2.0 * self.px);
        self.put(r.and_then(PathBuilder::from_oval), fill.into());
    }

    /// From the lower left corner to the upper right one.
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, fill: impl Into<Fill>) {
        self.poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], fill);
    }

    pub fn round(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, fill: impl Into<Fill>) {
        let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
        let mut b = PathBuilder::new();
        let mut to = |k: u8, q: (f32, f32), c: (f32, f32)| {
            let (q, c) = (self.at(q), self.at(c));
            match k {
                0 => b.move_to(q.0, q.1),
                1 => b.line_to(q.0, q.1),
                _ => b.quad_to(c.0, c.1, q.0, q.1),
            }
        };
        let z = (0.0, 0.0);
        to(0, (x0 + r, y0), z);
        to(1, (x1 - r, y0), z);
        to(2, (x1, y0 + r), (x1, y0));
        to(1, (x1, y1 - r), z);
        to(2, (x1 - r, y1), (x1, y1));
        to(1, (x0 + r, y1), z);
        to(2, (x0, y1 - r), (x0, y1));
        to(1, (x0, y0 + r), z);
        to(2, (x0 + r, y0), (x0, y0));
        b.close();
        self.put(b.finish(), fill.into());
    }

    pub fn line(&mut self, points: &[(f32, f32)], width: f32, c: C) {
        self.stroke(points, width, c, false);
    }

    /// The same as `line`, bending smoothly at the points in the middle.
    pub fn curve(&mut self, points: &[(f32, f32)], width: f32, c: C) {
        self.stroke(points, width, c, true);
    }

    fn stroke(&mut self, points: &[(f32, f32)], width: f32, c: C, smooth: bool) {
        let p: Vec<_> = points.iter().map(|&q| self.at(q)).collect();
        let mut b = PathBuilder::new();
        b.move_to(p[0].0, p[0].1);
        if smooth && p.len() > 2 {
            for i in 1..p.len() - 1 {
                let e = if i == p.len() - 2 { p[i + 1] } else { ((p[i].0 + p[i + 1].0) / 2.0, (p[i].1 + p[i + 1].1) / 2.0) };
                b.quad_to(p[i].0, p[i].1, e.0, e.1);
            }
        } else {
            p[1..].iter().for_each(|q| b.line_to(q.0, q.1));
        }
        let Some(path) = b.finish() else { return };
        // thinner than a pixel is a whole pixel, only fainter
        let thick = width * self.px;
        let c = c.a(c.3 * (thick * 1.6).min(1.0));
        let paint = Paint { shader: Shader::SolidColor(c.sk()), anti_alias: false, ..Default::default() };
        let stroke = Stroke { width: thick.max(1.01), line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
        self.map.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }

    /// Reads a drawing written in letters: one letter for each pixel, from the top, `.` for nothing. The foot is in the
    /// middle of the last row.
    pub fn from_rows(rows: &[impl AsRef<str>], colour: impl Fn(u8) -> Option<C>) -> Self {
        let w = rows.iter().map(|r| r.as_ref().len()).max().unwrap_or(1);
        let mut p = Self::new(w as f32 / TILE_PX, rows.len() as f32 / TILE_PX);
        p.stamp(0, 0, rows, colour);
        p
    }

    /// Letters over what is already drawn, with their upper left corner at a pixel counted without the border.
    pub fn stamp(&mut self, x: i32, y: i32, rows: &[impl AsRef<str>], colour: impl Fn(u8) -> Option<C>) {
        for (j, r) in rows.iter().enumerate() {
            for (i, k) in r.as_ref().bytes().enumerate() {
                if let Some(c) = colour(k) {
                    self.dot(x + i as i32 + PAD as i32, y + j as i32 + PAD as i32, c);
                }
            }
        }
    }

    /// The same picture with fewer pixels per tile: each new pixel takes the colour that most of its old ones have.
    pub fn shrunk(&self, px: f32) -> Self {
        let mut out = Self::with_scale(self.size.0, self.size.1, px, PAD);
        let k = self.px / px;
        // an eye is the one thing that may never go
        let eye = hex(0x1d1626).sk().premultiply().to_color_u8();
        let (w, h) = (out.map.width() as i32, out.map.height() as i32);
        let (sw, sh) = (self.map.width() as i32, self.map.height() as i32);
        for y in 0..h {
            for x in 0..w {
                let from = |v: i32| ((v as f32 - PAD) * k + PAD).round() as i32;
                let mut seen: Vec<(tiny_skia::PremultipliedColorU8, usize)> = Vec::new();
                for j in from(y)..from(y + 1).max(from(y) + 1) {
                    for i in from(x)..from(x + 1).max(from(x) + 1) {
                        if i >= 0 && j >= 0 && i < sw && j < sh {
                            let c = self.map.pixels()[(j * sw + i) as usize];
                            match seen.iter_mut().find(|s| s.0 == c) {
                                Some(s) => s.1 += 1,
                                None => seen.push((c, 1)),
                            }
                        }
                    }
                }
                // rare dark pixels are eyes: they win a tie
                if let Some(s) = seen.iter().max_by_key(|s| (s.0 == eye, s.1, 765 - s.0.red() as i32 - s.0.green() as i32 - s.0.blue() as i32)) {
                    out.map.pixels_mut()[(y * w + x) as usize] = s.0;
                }
            }
        }
        out
    }

    /// The pixel of the picture under a point given in tiles.
    pub fn pixel(&self, x: f32, y: f32) -> (i32, i32) {
        let (px, py) = self.at((x, y));
        (px.round() as i32, py.round() as i32)
    }

    /// One pixel, straight. A colour with no opacity clears it.
    pub fn dot(&mut self, x: i32, y: i32, c: C) {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        if x < 0 || y < 0 || x >= w || y >= h {
            return;
        }
        self.map.pixels_mut()[(y * w + x) as usize] = if c.3 == 0.0 { c } else { c.a(1.0) }.sk().premultiply().to_color_u8();
    }

    pub fn is_empty(&self, x: i32, y: i32) -> bool {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        x < 0 || y < 0 || x >= w || y >= h || self.map.pixels()[(y * w + x) as usize].alpha() < 128
    }

    /// A block of whole pixels given by its corners in tiles, coloured one by one: `f(column, row from the top, columns, rows)`.
    pub fn block(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, f: impl Fn(i32, i32, i32, i32) -> Option<C>) {
        let ((ax, by), (bx, ay)) = (self.pixel(x0, y0), self.pixel(x1, y1));
        for y in ay..by {
            for x in ax..bx {
                if let Some(c) = f(x - ax, y - ay, bx - ax, by - ay) {
                    self.dot(x, y, c);
                }
            }
        }
    }

    /// Draws only where there is already something, as light or shade falling over it.
    pub fn over(&mut self, draw: impl FnOnce(&mut Pen)) {
        let mut top = Pen { map: Pixmap::new(self.map.width(), self.map.height()).expect("same size"), size: self.size, px: self.px, foot: self.foot };
        draw(&mut top);
        for (d, s) in self.map.data_mut().chunks_exact_mut(4).zip(top.map.data().chunks_exact(4)) {
            let (cover, a) = (d[3] as f32 / 255.0, s[3] as f32 / 255.0);
            for k in 0..3 {
                d[k] = (d[k] as f32 * (1.0 - a) + s[k] as f32 * cover).round().min(d[3] as f32) as u8;
            }
        }
    }

    /// The line under the foot becomes shade on the ground: with ink all around, a thing looked like a sticker laid over
    /// the map. Only the lowest rows change, so the belly of an animal keeps its line.
    pub fn seated(mut self) -> Self {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        let old = self.map.pixels().to_vec();
        let solid = |x: i32, y: i32| x >= 0 && x < w && y >= 0 && y < h && old[(y * w + x) as usize].alpha() > 200;
        let shade = C(0.05, 0.04, 0.10, 0.50).sk().premultiply().to_color_u8();
        for y in h - 3..h {
            for x in 0..w {
                // ink with nothing below it, and what is right beside it on the last row
                let foot = solid(x, y) && !solid(x, y + 1) && (y == h - 1 || !(1..3).any(|d| solid(x, y + d)));
                if foot && solid(x, y - 1) {
                    self.map.pixels_mut()[(y * w + x) as usize] = shade;
                }
            }
        }
        self
    }

    /// One dark pixel around the silhouette, in the colour of the picture itself.
    pub fn outline(&mut self) {
        let (w, h) = (self.map.width() as i32, self.map.height() as i32);
        // nothing is half there
        for p in self.map.data_mut().chunks_exact_mut(4) {
            let a = p[3] as f32;
            if a < 110.0 {
                p.fill(0);
            } else {
                (0..3).for_each(|k| p[k] = (p[k] as f32 * 255.0 / a).round().min(255.0) as u8);
                p[3] = 255;
            }
        }
        let old = self.map.data().to_vec();
        let out = self.map.data_mut();
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                if old[i + 3] == 255 {
                    continue;
                }
                let near = [(0, 1), (1, 0), (-1, 0), (0, -1)].into_iter().find_map(|(dx, dy)| {
                    let (x, y) = (x + dx, y + dy);
                    let j = ((y * w + x) * 4) as usize;
                    (x >= 0 && y >= 0 && x < w && y < h && old[j + 3] == 255).then_some(j)
                });
                if let Some(j) = near {
                    let ink = |k: usize, cool: f32| (old[j + k] as f32 * 0.32 + cool) as u8;
                    out[i..i + 4].copy_from_slice(&[ink(0, 8.0), ink(1, 5.0), ink(2, 16.0), 255]);
                }
            }
        }
    }
}
