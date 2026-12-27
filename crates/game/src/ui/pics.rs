//! Every drawing the interface uses, in one texture: icons, the things of the world made small, portraits, toys.

use std::collections::HashMap;

use egui::{Color32, ColorImage, Context, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use game_ui_kit::Pen;
use sim::data::{BIOMES, BUILDINGS, EQUIPMENT, MATERIAL_IDS, RESOURCES, SPECIES_COUNT};

use super::look::{D, snap};
use crate::art::pen::{C, Fill, Pen as Brush, TILE_PX, hex};
use crate::facts::Portrait;
use crate::art::{beings, buildings, icons, molds, nature};

#[derive(Clone)]
pub struct Pics {
    texture: Option<TextureHandle>,
    image: ColorImage,
    /// Name to the ink of the drawing, in pixels of the image.
    spots: HashMap<String, Rect>,
    /// Who is on the panel, with a sheet of its own and the ink in it.
    sitter: Option<(Portrait, TextureHandle, Rect)>,
}

const SIDE: usize = 1024;

struct Shelf {
    image: ColorImage,
    spots: HashMap<String, Rect>,
    at: (usize, usize),
    tall: usize,
}

impl Shelf {
    fn put(&mut self, name: String, pen: &Brush) {
        self.put_map(name, &pen.map);
    }

    fn put_map(&mut self, name: String, map: &tiny_skia::Pixmap) {
        let (w, h) = (map.width() as usize, map.height() as usize);
        if self.at.0 + w + 1 > SIDE {
            self.at = (0, self.at.1 + self.tall + 1);
            self.tall = 0;
        }
        let (x, y) = self.at;
        assert!(y + h < SIDE, "the drawings of the interface do not fit");
        let mut ink = Rect::NOTHING;
        for (i, c) in map.pixels().iter().enumerate() {
            let (px, py) = (x + i % w, y + i / w);
            self.image[(px, py)] = Color32::from_rgba_premultiplied(c.red(), c.green(), c.blue(), c.alpha());
            if c.alpha() > 0 {
                ink = ink.union(Rect::from_min_size(pos2(px as f32, py as f32), Vec2::splat(1.0)));
            }
        }
        self.spots.insert(name, ink);
        self.at.0 += w + 1;
        self.tall = self.tall.max(h);
    }
}

impl Shelf {
    /// The same shape all white, to be tinted, and a rim around it for the focus.
    fn mask(&mut self, id: &str, pen: &Brush) {
        const RIM: i32 = 3;
        let (w, h) = (pen.map.width() as i32, pen.map.height() as i32);
        let solid = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && pen.map.pixels()[(y * w + x) as usize].alpha() > 0;
        let near = |x: i32, y: i32, r: i32| (-r..=r).any(|dy| (-r..=r).any(|dx| dx * dx + dy * dy <= r * r + 1 && solid(x + dx, y + dy)));
        let shape = |grow: i32, color: &dyn Fn(i32, i32) -> Option<[u8; 3]>| {
            let mut map = tiny_skia::Pixmap::new((w + grow * 2) as u32, (h + grow * 2) as u32).expect("a picture with a size");
            let row = map.width() as i32;
            for (i, px) in map.pixels_mut().iter_mut().enumerate() {
                let (x, y) = (i as i32 % row - grow, i as i32 / row - grow);
                if let Some([r, g, b]) = color(x, y) {
                    *px = tiny_skia::ColorU8::from_rgba(r, g, b, 255).premultiply();
                }
            }
            map
        };
        let mask = shape(0, &|x, y| solid(x, y).then_some([255; 3]));
        let rim = shape(RIM, &|x, y| if near(x, y, 2) { Some([0xff, 0xcb, 0x2e]) } else { near(x, y, RIM).then_some([0x24, 0x14, 0x33]) });
        self.put_map(format!("mask_{id}"), &mask);
        self.put_map(format!("rim_{id}"), &rim);
    }
}

/// A patch of ground with what grows on it.
fn biome(kind: usize) -> Brush {
    let ground = |c: u32| hex(c);
    let (base, thing): (C, Option<Brush>) = match BIOMES[kind].id {
        "oceano_profundo" => (ground(0x14508a), None),
        "oceano" => (ground(0x1f86bd), None),
        "raso" => (ground(0x3fbfd0), None),
        "rio" => (ground(0x4ac4dc), None),
        "lago" => (ground(0x2f9cc8), None),
        "praia" => (ground(0xf3dc9e), None),
        "deserto" => (ground(0xeec074), Some(nature::resource_at(7, 1, 9.0))),
        "savana" => (ground(0xdcb54c), Some(nature::resource_at(4, 0, 6.0))),
        "planicie" => (ground(0x86c23e), None),
        "floresta" => (ground(0x4f9a35), Some(nature::resource_at(0, 1, 7.5))),
        "selva" => (ground(0x2e7d3a), Some(nature::resource_at(1, 1, 6.0))),
        "pantano" => (ground(0x5f6a34), Some(nature::resource_at(3, 0, 6.0))),
        "taiga" => (ground(0x5c8a5a), Some(nature::resource_at(2, 1, 6.5))),
        "tundra" => (ground(0xa7ab8c), None),
        "neve" => (ground(0xf0f6fa), None),
        "montanha" => (ground(0x9a8f96), Some(nature::resource_at(8, 1, 13.0))),
        "pico" => (ground(0xd9dbe4), None),
        "lava" => (ground(0xf0641e), None),
        "cinzas" => (ground(0x4a4048), None),
        "campo_fertil" => (ground(0x9a6a3c), None),
        "mangue" => (ground(0x3f8f7a), Some(nature::resource_at(3, 1, 5.5))),
        "oasis" => (ground(0xf0cf80), Some(nature::resource_at(6, 0, 6.5))),
        "terra_rachada" => (ground(0xc08a5a), None),
        "gelo" => (ground(0xbfe6f2), None),
        _ => (ground(0x6a5a5e), None),
    };
    let mut pen = Brush::with_scale(20.0, 20.0, 1.0, 1.0);
    let p = &mut pen;
    p.round(-9.0, 1.0, 9.0, 19.0, 3.0, Fill::Lit(base.light(0.16), base.dark(0.16)));
    match BIOMES[kind].id {
        "oceano_profundo" | "oceano" | "raso" | "lago" => {
            for (x, y) in [(-5.0, 14.0), (2.0, 10.0), (-4.0, 6.0)] {
                p.line(&[(x, y), (x + 2.0, y + 1.4), (x + 5.0, y)], 1.2, base.light(0.55));
            }
        }
        "rio" => {
            p.round(-9.0, 1.0, 9.0, 19.0, 3.0, Fill::Lit(hex(0x9ad04c), hex(0x5f9a34)));
            p.curve(&[(-3.0, 19.0), (-6.0, 12.0), (5.0, 9.0), (1.0, 1.0)], 6.0, hex(0x2f9cc8));
            p.curve(&[(-3.0, 19.0), (-6.0, 12.0), (5.0, 9.0), (1.0, 1.0)], 3.4, hex(0x63d3e6));
        }
        "praia" => {
            p.poly(&[(-8.0, 2.0), (8.0, 2.0), (8.0, 6.0), (0.0, 8.0), (-8.0, 6.0)], hex(0x3fbfd0));
            p.line(&[(-8.0, 6.4), (0.0, 8.4), (8.0, 6.4)], 1.4, C(1.0, 1.0, 1.0, 1.0));
        }
        "planicie" | "tundra" => {
            for (x, y) in [(-5.0, 12.0), (1.0, 14.0), (5.0, 8.0), (-3.0, 5.0)] {
                p.line(&[(x, y), (x, y + 3.0)], 1.4, base.light(0.4));
                p.line(&[(x + 2.0, y), (x + 2.0, y + 2.0)], 1.4, base.dark(0.3));
            }
        }
        "neve" => {
            p.blob(&[(-8.0, 3.0), (-2.0, 8.0), (8.0, 5.0), (8.0, 2.0)], hex(0xc4d9ec));
            p.blob(&[(-1.0, 12.0), (4.0, 15.0), (8.0, 13.0), (6.0, 11.0)], hex(0xd3e3f1));
        }
        "pico" => {
            p.poly(&[(-8.0, 2.0), (0.0, 18.0), (8.0, 2.0)], hex(0x857c8a));
            p.poly(&[(-3.6, 11.0), (0.0, 18.0), (3.6, 11.0), (1.0, 12.6), (-1.0, 10.6)], C(1.0, 1.0, 1.0, 1.0));
        }
        "lava" => {
            p.curve(&[(-7.0, 15.0), (-2.0, 9.0), (3.0, 12.0), (7.0, 5.0)], 3.0, hex(0xffd23e));
            p.ellipse(-4.0, 5.0, 2.2, 1.8, hex(0xffa52e));
        }
        "cinzas" => {
            for (x, y) in [(-5.0, 13.0), (3.0, 15.0), (0.0, 8.0), (5.0, 6.0), (-6.0, 5.0)] {
                p.rect(x, y, x + 2.0, y + 2.0, hex(0x7a6c72));
            }
            p.rect(-1.0, 12.0, 1.0, 14.0, hex(0xf0641e));
        }
        "campo_fertil" => {
            for k in 0..4 {
                let x = -6.0 + k as f32 * 4.0;
                p.line(&[(x, 3.0), (x, 14.0)], 1.4, hex(0xb5862e));
                p.ellipse(x, 14.0, 1.6, 3.0, hex(0xf2c94a));
            }
        }
        "terra_rachada" => {
            p.line(&[(-8.0, 12.0), (-2.0, 10.0), (1.0, 14.0), (8.0, 12.0)], 1.2, base.dark(0.42));
            p.line(&[(-2.0, 10.0), (0.0, 5.0), (-4.0, 2.0)], 1.2, base.dark(0.42));
            p.line(&[(0.0, 5.0), (7.0, 5.0)], 1.2, base.dark(0.42));
        }
        "gelo" => {
            p.line(&[(-6.0, 7.0), (2.0, 15.0)], 1.6, C(1.0, 1.0, 1.0, 1.0));
            p.line(&[(-1.0, 5.0), (5.0, 11.0)], 1.4, C(1.0, 1.0, 1.0, 1.0));
        }
        "vulcao" => {
            p.poly(&[(-8.0, 2.0), (-2.6, 14.0), (2.6, 14.0), (8.0, 2.0)], Fill::Lit(hex(0x8a7078), hex(0x4a3a42)));
            p.poly(&[(-2.6, 14.0), (2.6, 14.0), (1.0, 6.0), (0.0, 9.0), (-1.4, 5.0)], hex(0xf0641e));
            p.blob(&[(-2.0, 14.0), (-4.0, 18.0), (2.0, 18.6), (2.6, 15.0)], hex(0xffc62e));
        }
        "oasis" => p.ellipse(2.0, 5.0, 6.0, 2.6, hex(0x3fbfd0)),
        _ => {}
    }
    if let Some(t) = thing {
        // standing on the patch, cut by nothing
        let (w, h) = (t.map.width() as i32, t.map.height() as i32);
        let paint = tiny_skia::PixmapPaint::default();
        let (x, y) = (pen.map.width() as i32 / 2 - w / 2, pen.map.height() as i32 - 5 - h);
        pen.map.draw_pixmap(x, y.max(-4), t.map.as_ref(), &paint, tiny_skia::Transform::identity(), None);
    }
    pen.outline();
    pen
}

fn wood() -> Brush {
    let mut pen = Brush::with_scale(20.0, 20.0, 1.0, 1.0);
    let c = hex(0xa66a3a);
    for (x, y) in [(-1.0, 1.0), (-3.0, 7.0), (1.0, 7.0)] {
        let (x, y) = (x * 1.6, y);
        pen.round(x - 6.0, y, x + 6.0, y + 6.0, 2.4, Fill::Down(c.light(0.25), c.dark(0.25)));
        pen.ellipse(x + 5.0, y + 3.0, 2.6, 3.0, hex(0xeec48a));
        pen.ellipse(x + 5.0, y + 3.0, 1.0, 1.2, c);
    }
    pen.outline();
    pen
}

impl Default for Pics {
    fn default() -> Self {
        Self::new()
    }
}

impl Pics {
    /// Drawn once in the life of the program.
    pub fn new() -> Self {
        static DRAWN: std::sync::LazyLock<Pics> = std::sync::LazyLock::new(Pics::draw);
        DRAWN.clone()
    }

    fn draw() -> Self {
        let mut s = Shelf { image: ColorImage::filled([SIDE, SIDE], Color32::TRANSPARENT), spots: HashMap::new(), at: (0, 0), tall: 0 };
        for id in icons::ALL {
            if let Some(pen) = icons::icon(id) {
                s.put((*id).to_owned(), &pen);
            }
        }
        for p in sim::powers::POWERS.iter() {
            let id = power_pic(&p.id);
            if !s.spots.contains_key(id)
                && let Some(pen) = icons::icon(id)
            {
                s.put(id.to_owned(), &pen);
            }
        }
        for (k, r) in RESOURCES.iter().enumerate() {
            s.put(format!("plantar_{}", r.id), &icons::resource(k));
        }
        for (k, b) in BIOMES.iter().enumerate() {
            s.put(format!("bioma_{}", b.id), &biome(k));
        }
        for (k, b) in BUILDINGS.iter().enumerate() {
            s.put(format!("erguer_{}", b.id), &icons::building(k, 0));
        }
        for (k, e) in EQUIPMENT.iter().enumerate() {
            s.put(format!("equip_{}", e.id), &beings::equipment(k));
        }
        for k in 0..SPECIES_COUNT {
            s.put(format!("being_{k}"), &icons::being(k, 20.0));
        }
        for m in MATERIAL_IDS {
            let pen = match m {
                "comida" => icons::icon("saciar"),
                "madeira" => Some(wood()),
                _ => RESOURCES.iter().position(|r| MATERIAL_IDS[r.yields] == m && r.id != "arbusto").map(icons::resource),
            };
            if let Some(pen) = pen {
                s.put(format!("material_{m}"), &pen);
            }
        }
        for m in molds::MOLDS {
            if let Some(pen) = molds::mold(m.0) {
                s.put(format!("toy_{}", m.0), &pen);
                s.mask(m.0, &pen);
            }
        }
        Self { texture: None, image: s.image, spots: s.spots, sitter: None }
    }

    /// Sends the drawings to the card, once.
    pub fn load(&mut self, ctx: &Context) {
        if self.texture.is_none() {
            self.texture = Some(ctx.load_texture("drawings", self.image.clone(), TextureOptions::NEAREST));
        }
    }

    pub fn has(&self, name: &str) -> bool {
        self.spots.contains_key(name)
    }

    /// Size in units.
    pub fn size(&self, name: &str) -> Vec2 {
        self.spots.get(name).map_or(Vec2::ZERO, |r| r.size() * D)
    }

    pub fn image(&self) -> &ColorImage {
        &self.image
    }

    /// The drawing with the middle of its foot at `foot`.
    pub fn stand(&self, pen: &mut Pen, name: &str, foot: Pos2, tint: Color32) -> Rect {
        let size = self.size(name);
        self.put(pen, name, pos2(foot.x - size.x / 2.0, foot.y - size.y), tint)
    }

    /// The drawing with its middle at `mid`.
    pub fn mid(&self, pen: &mut Pen, name: &str, mid: Pos2) -> Rect {
        let size = self.size(name);
        self.put(pen, name, mid - size / 2.0, Color32::WHITE)
    }

    pub fn put(&self, pen: &mut Pen, name: &str, min: Pos2, tint: Color32) -> Rect {
        let (Some(t), Some(spot)) = (&self.texture, self.spots.get(name)) else { return Rect::from_min_size(min, Vec2::ZERO) };
        let r = Rect::from_min_size(pos2(snap(min.x), snap(min.y)), spot.size() * D);
        let k = SIDE as f32;
        pen.sprite(r, t.id(), Rect::from_min_max(pos2(spot.left() / k, spot.top() / k), pos2(spot.right() / k, spot.bottom() / k)), tint);
        r
    }

    /// Only the top of a drawing taller than `most`, standing at `foot`.
    pub fn bust(&self, pen: &mut Pen, name: &str, foot: Pos2, most: Vec2) {
        let (Some(t), Some(spot)) = (&self.texture, self.spots.get(name)) else { return };
        cut(pen, t, *spot, Vec2::splat(SIDE as f32), 1.0, foot, most);
    }

    /// Draws the one of the panel, when it is another one.
    pub fn pose(&mut self, ctx: &Context, what: Portrait) {
        if self.sitter.as_ref().is_some_and(|s| s.0 == what) {
            return;
        }
        let pen = match what {
            Portrait::Being { species, face, dress, own } if beings::is_person(species) => {
                let mut p = beings::someone(species, face, 0, dress);
                if let Some(own) = own {
                    let cloth = beings::clothes(species, face, 0, dress);
                    for (under, over) in p.map.pixels_mut().iter_mut().zip(cloth.map.pixels()) {
                        if over.alpha() > 0 {
                            let dye = |v: u8, k: usize| (u16::from(v) * u16::from(own[k]) / 255) as u8;
                            *under = tiny_skia::ColorU8::from_rgba(dye(over.red(), 0), dye(over.green(), 1), dye(over.blue(), 2), 255).premultiply();
                        }
                    }
                }
                p
            }
            Portrait::Being { species, .. } => icons::being(species, 42.0),
            Portrait::Building { kind, material, species } => {
                let (w, h) = buildings::SIZE[kind];
                buildings::building_at(kind, material, species, 0, (42.0 / w.max(h)).min(TILE_PX))
            }
            Portrait::Resource(k) => nature::resource_at(k, 1, TILE_PX),
            Portrait::Biome(_) => return,
        };
        let (w, h) = (pen.map.width() as usize, pen.map.height() as usize);
        let mut image = ColorImage::filled([w, h], Color32::TRANSPARENT);
        let mut ink = Rect::NOTHING;
        for (i, c) in pen.map.pixels().iter().enumerate() {
            image[(i % w, i / w)] = Color32::from_rgba_premultiplied(c.red(), c.green(), c.blue(), c.alpha());
            if c.alpha() > 0 {
                ink = ink.union(Rect::from_min_size(pos2((i % w) as f32, (i / w) as f32), Vec2::splat(1.0)));
            }
        }
        self.sitter = Some((what, ctx.load_texture("portrait", image, TextureOptions::NEAREST), ink));
    }

    /// The one of the panel, standing at `foot`: twice the size when that fits in `most`.
    pub fn portrait(&self, pen: &mut Pen, foot: Pos2, most: Vec2) {
        let Some((_, t, ink)) = &self.sitter else { return };
        let grow = if ink.width() * 2.0 * D <= most.x && ink.height() * 2.0 * D <= most.y { 2.0 } else { 1.0 };
        cut(pen, t, *ink, t.resolution_vec2(), grow, foot, most);
    }
}

/// A piece of a sheet of drawings, cut to `most`: the sides evenly, and the feet before the head.
fn cut(pen: &mut Pen, t: &TextureHandle, spot: Rect, sheet: Vec2, grow: f32, foot: Pos2, most: Vec2) {
    let size = vec2(spot.width().min(most.x / D / grow), spot.height().min(most.y / D / grow));
    let from = Rect::from_min_size(pos2(spot.left() + ((spot.width() - size.x) / 2.0).floor(), spot.top()), size);
    let shown = size * D * grow;
    let r = Rect::from_min_size(pos2(snap(foot.x - shown.x / 2.0), snap(foot.y - shown.y)), shown);
    pen.sprite(r, t.id(), Rect::from_min_max((from.min.to_vec2() / sheet).to_pos2(), (from.max.to_vec2() / sheet).to_pos2()), Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_power_has_its_own_drawing() {
        let pics = Pics::new();
        let missing: Vec<_> = sim::powers::POWERS.iter().map(|p| p.id.as_str()).filter(|id| !pics.has(power_pic(id))).collect();
        assert!(missing.is_empty(), "no drawing for {missing:?}");
    }
}

/// Name of the drawing of a power.
pub fn power_pic(id: &str) -> &str {
    match id {
        "criar" => "being_0",
        "cardume" => "being_14",
        "revoada" => "being_16",
        "matilha" => "being_9",
        "rebanho" => "being_5",
        "nevasca" => "neve",
        "floresta" => "bioma_floresta",
        _ => id,
    }
}
