//! What the drawing and the interface see of the world: plain copies, never the simulation itself. The
//! simulation runs in another thread and hands one of these over after each step.

use sim::data::{biome, resource};

/// Bits of `Being::marks`.
pub mod mark {
    pub const SICK: u8 = 1;
    pub const SOLDIER: u8 = 2;
    pub const FLEEING: u8 = 4;
    pub const FIGHTING: u8 = 8;
    pub const ASLEEP: u8 = 16;
    pub const WALKING: u8 = 32;
    pub const LEADER: u8 = 64;
    pub const WORKING: u8 = 128;
}

#[derive(Clone, Copy, Default)]
pub struct Being {
    /// Its place in the pool of the simulation, and how many times that place was used.
    pub slot: u32,
    pub generation: u32,
    pub x: f32,
    pub y: f32,
    /// Where it was one step before, to move without jumps.
    pub from: [f32; 2],
    pub species: u8,
    /// 1 when it looks to the right.
    pub right: bool,
    pub marks: u8,
    /// Equipment index plus one, or 0.
    pub weapon: u8,
    pub shield: u8,
    pub armour: u8,
    /// Realm it belongs to, or -1: gives the colour of the clothes.
    pub realm: i16,
    /// Trade, 0 for none.
    pub trade: u8,
}

/// What stands on a tile: only the tile at the anchor has something.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Thing {
    /// Building index plus one, or 0.
    pub building: u8,
    pub finish: u8,
    /// Resource index plus one, or 0.
    pub resource: u8,
    pub amount: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Cloud {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    /// 0 only shade, 1 rain, 2 snow.
    pub kind: u8,
    pub strength: f32,
    pub seed: f32,
}

#[derive(Clone, Copy, Default)]
pub struct Boat {
    pub x: f32,
    pub y: f32,
    pub kind: u8,
    pub right: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Bomb {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A disaster that lasts, as `sim::systems::disasters` keeps it.
#[derive(Clone, Copy, Default)]
pub struct Disaster {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub radius: f32,
    pub age: f32,
    pub life: f32,
    pub seed: f32,
}

pub const CHUNK: usize = 16;

#[derive(Default)]
pub struct View {
    pub width: usize,
    pub height: usize,
    /// Changes when another world takes the place of this one.
    pub world: u64,
    pub tick: u64,
    /// 0 to 1 over the year: spring, summer, autumn, winter.
    pub year: f32,
    pub snow_line: f32,
    /// Height, biome, vegetation, temperature.
    pub base: Vec<[u8; 4]>,
    /// Fire, road, trees, hue.
    pub extra: Vec<[u8; 4]>,
    pub things: Vec<Thing>,
    pub territory: Vec<i16>,
    /// Chunks changed since the drawing last looked. The drawing clears them.
    pub dirty: Vec<bool>,
    pub beings: Vec<Being>,
    pub clouds: Vec<Cloud>,
    pub boats: Vec<Boat>,
    pub bombs: Vec<Bomb>,
    pub disasters: Vec<Disaster>,
    pub volcanoes: Vec<[f32; 2]>,
    /// Colour of every realm, by its number.
    pub realms: Vec<[u8; 3]>,
    pub wind: [f32; 2],
}

impl View {
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn chunks(&self) -> (usize, usize) {
        (self.width.div_ceil(CHUNK), self.height.div_ceil(CHUNK))
    }

    pub fn is_water(&self, i: usize) -> bool {
        matches!(self.base[i][1] as usize, biome::DEEP_OCEAN | biome::OCEAN | biome::SHALLOWS | biome::RIVER | biome::LAKE)
    }

    pub fn is_tree(resource_plus_one: u8) -> bool {
        (1..=resource::DEAD_TREE as u8).contains(&resource_plus_one) || resource_plus_one == resource::PALM as u8 + 1
    }

    /// How much of the world has what the season gives, one number for each season, adding to one.
    pub fn season(&self) -> [f32; 4] {
        let mut w = [0.0; 4];
        let at = self.year * 4.0;
        for (k, v) in w.iter_mut().enumerate() {
            let d = (at - k as f32 - 0.5).rem_euclid(4.0);
            let d = d.min(4.0 - d);
            // flat in the middle and changing over the third of the year around each turn
            *v = (1.0 - ((d - 0.34) / 0.32).clamp(0.0, 1.0)).powi(1);
        }
        let s: f32 = w.iter().sum::<f32>().max(0.001);
        w.map(|v| v / s)
    }
}
