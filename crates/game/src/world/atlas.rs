//! One big texture with every picture. A picture is drawn the first time it is needed.

use std::collections::HashMap;

use crate::art::nature::Dress;
use crate::art::pen::{Pen, TILE_PX, WORLD_PX};
use crate::art::{beings, buildings, icons, nature, small};
use sim::data::building;

pub const SIDE: u32 = 4096;
const LEVELS: u32 = 5;
/// Pictures start at multiples of this, so the small versions of the texture never mix neighbours.
const CELL: u32 = 16;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pic {
    /// Kind, variant and what the season made of it.
    Resource(u8, u8, Dress),
    /// The same, but young: what grows in front of a building must not hide it.
    Young(u8, u8, Dress),
    Building { kind: u8, material: u8, people: u8, variant: u8 },
    Sails,
    /// An animal and which picture of it.
    Being(u8, u8),
    /// A person: people, face, picture and what the trade puts on.
    Person { people: u8, face: u8, frame: u8, dress: u8 },
    /// Only the clothes of that person, in greys.
    Clothes { people: u8, face: u8, frame: u8, dress: u8 },
    /// Weapon and which end of the swing it is at.
    Weapon(u8, u8),
    Tool(u8, u8),
    /// Shield or armour.
    Worn(u8),
    Boat(u8, u8),
    Flame(u8),
    /// What floats over a head: fight, fright, sickness, soldier.
    Badge(u8),
    /// Rings around what is in the water, two pictures.
    Ripple(u8),
}

/// Where a picture is and how big it is on the map, in tiles, border included.
#[derive(Clone, Copy)]
pub struct Spot {
    pub uv: [f32; 4],
    pub size: [f32; 2],
    /// The border under the foot, in tiles.
    pub pad: f32,
}

pub struct Atlas {
    pub texture: wgpu::Texture,
    spots: HashMap<Pic, Spot>,
    x: u32,
    y: u32,
    row: u32,
    to_linear: [f32; 256],
}

impl Atlas {
    pub fn new(device: &wgpu::Device) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atlas"),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 },
            mip_level_count: LEVELS,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let to_linear = std::array::from_fn(|i| {
            let v = i as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        });
        Self { texture, spots: HashMap::new(), x: 0, y: 0, row: 0, to_linear }
    }

    pub fn get(&mut self, queue: &wgpu::Queue, pic: Pic) -> Spot {
        if let Some(s) = self.spots.get(&pic) {
            return *s;
        }
        let (pen, px) = draw(pic);
        let spot = self.add(queue, &pen, px);
        self.spots.insert(pic, spot);
        spot
    }

    fn add(&mut self, queue: &wgpu::Queue, pen: &Pen, px: f32) -> Spot {
        let (w, h) = (pen.map.width(), pen.map.height());
        let (cw, ch) = (w.next_multiple_of(CELL) + CELL, h.next_multiple_of(CELL) + CELL);
        if self.x + cw > SIDE {
            self.x = 0;
            self.y += self.row;
            self.row = 0;
        }
        if self.y + ch > SIDE {
            // Full: everything is drawn again as it is asked for. It takes a world with every people and material.
            self.spots.clear();
            (self.x, self.y, self.row) = (0, 0, 0);
        }
        let (x, y) = (self.x, self.y);
        self.x += cw;
        self.row = self.row.max(ch);

        // The half cell around keeps the smaller versions clean.
        let off = CELL / 2;
        let mut level: Vec<[f32; 4]> = vec![[0.0; 4]; (cw * ch) as usize];
        for (i, p) in pen.map.pixels().iter().enumerate() {
            let (px_, py) = (i as u32 % w + off, i as u32 / w + off);
            let c = p.demultiply();
            let a = c.alpha() as f32 / 255.0;
            let l = |v: u8| self.to_linear[v as usize] * a;
            level[(py * cw + px_) as usize] = [l(c.red()), l(c.green()), l(c.blue()), a];
        }
        let (mut lw, mut lh) = (cw, ch);
        for m in 0..LEVELS {
            let bytes: Vec<u8> = level.iter().flat_map(|c| [encode(c[0]), encode(c[1]), encode(c[2]), (c[3] * 255.0 + 0.5) as u8]).collect();
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.texture, mip_level: m, origin: wgpu::Origin3d { x: x >> m, y: y >> m, z: 0 }, aspect: wgpu::TextureAspect::All },
                &bytes,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: None },
                wgpu::Extent3d { width: lw, height: lh, depth_or_array_layers: 1 },
            );
            if m + 1 == LEVELS {
                break;
            }
            let (nw, nh) = (lw / 2, lh / 2);
            level = (0..nw * nh)
                .map(|i| {
                    let (x, y) = (i % nw * 2, i / nw * 2);
                    let at = |x: u32, y: u32| level[(y * lw + x) as usize];
                    let (a, b, c, d) = (at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1));
                    std::array::from_fn(|k| (a[k] + b[k] + c[k] + d[k]) / 4.0)
                })
                .collect();
            (lw, lh) = (nw, nh);
        }
        let s = SIDE as f32;
        let (x0, y0) = ((x + off) as f32, (y + off) as f32);
        Spot { uv: [x0 / s, y0 / s, (x0 + w as f32) / s, (y0 + h as f32) / s], size: [w as f32 / px, h as f32 / px], pad: pen.pad() * pen.scale() / px }
    }
}

fn encode(v: f32) -> u8 {
    let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (s.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

fn draw(pic: Pic) -> (Pen, f32) {
    if let Pic::Young(k, v, d) = pic {
        return (nature::dressed(k as usize, v as usize, d, 10.0).seated(), WORLD_PX);
    }
    let pen = match pic {
        Pic::Resource(k, v, d) => nature::dressed(k as usize, v as usize, d, TILE_PX),
        Pic::Young(..) => unreachable!("drawn above"),
        Pic::Building { kind, material, people, variant } => {
            let mut p = buildings::building(kind as usize, material as usize, people as usize, variant as usize);
            buildings::lamps(&mut p, false);
            p
        }
        Pic::Sails => buildings::sails(),
        Pic::Being(s, f) => small::animal(s as usize, f as usize),
        Pic::Person { people, face, frame, dress } => small::someone(people as usize, face as usize, frame as usize, dress as usize),
        Pic::Clothes { people, face, frame, dress } => small::clothes(people as usize, face as usize, frame as usize, dress as usize),
        Pic::Weapon(k, at) => small::weapon(k as usize, at as usize),
        Pic::Tool(k, at) => small::tool(k as usize, at as usize),
        Pic::Worn(k) => small::worn(k as usize),
        Pic::Boat(k, f) => beings::boat(k as usize, f as usize),
        Pic::Flame(f) => {
            let mut p = Pen::new(1.1, 1.5);
            buildings::burn(&mut p, 0.0, 0.0, 1.2, f as usize);
            buildings::lamps(&mut p, true);
            p
        }
        Pic::Badge(k) => icons::badge(k as usize),
        Pic::Ripple(f) => icons::ripple(f as usize),
    };
    let stands = match pic {
        Pic::Building { kind, .. } => kind as usize != building::FARM,
        Pic::Resource(..) | Pic::Being(..) | Pic::Person { .. } => true,
        _ => false,
    };
    (if stands { pen.seated() } else { pen }, WORLD_PX)
}
