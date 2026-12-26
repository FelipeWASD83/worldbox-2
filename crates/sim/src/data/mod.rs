//! The registries: species, biomes, buildings, resources, equipment, technologies and traits.
//!
//! Every entry has a text `id` (stable, goes to the save, in Portuguese since the first version) and a
//! numeric index (compact, goes to the arrays). The order matters; new entries go at the end. Display names
//! are not here: they live in `assets/text/sim.tsv`, keyed by these ids.

pub mod names;
mod tables;

pub use tables::*;

/// How many ticks make one year on the game clock.
pub const TICKS_PER_YEAR: i64 = 400;

pub const SPECIES_COUNT: usize = SPECIES.len();
pub const BIOME_COUNT: usize = BIOMES.len();
pub const BUILDING_COUNT: usize = BUILDINGS.len();
pub const RESOURCE_COUNT: usize = RESOURCES.len();
pub const MATERIAL_COUNT: usize = MATERIAL_IDS.len();
pub const TECH_COUNT: usize = TECHS.len();
pub const TRAIT_COUNT: usize = TRAITS.len();

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Category {
    Animal,
    Civilized,
    Monster,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Brain {
    Animal,
    Intelligent,
    Monster,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Domain {
    Land,
    Water,
    Air,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diet {
    Herbivore,
    Carnivore,
    Omnivore,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Quadruped,
    Biped,
    Fish,
    Bird,
    Large,
    Spider,
    Dragon,
}

pub struct Biome {
    pub id: &'static str,
    pub color: [u8; 3],
    /// How much the color varies from tile to tile.
    pub variation: u8,
    pub water: bool,
    pub fertility: f64,
    pub flammable: f64,
    pub habitable: f64,
}

pub struct Species {
    pub id: &'static str,
    pub category: Category,
    /// The main split of the game: the unintelligent only wants to live and breed; the intelligent founds
    /// villages, mines, trades and wages war.
    pub intelligent: bool,
    pub brain: Brain,
    pub domain: Domain,
    /// Body, detail, shadow: 0xRRGGBB.
    pub colors: [u32; 3],
    /// [width, height] of the drawing in tiles. The ruler of the world is the house, 3×4.
    pub build: [f64; 2],
    pub size: u8,
    pub shape: Option<Shape>,
    /// Tiles per tick.
    pub speed: f64,
    pub max_life: f64,
    pub damage: f64,
    pub sight: f64,
    pub diet: Diet,
    pub prey: &'static [usize],
    pub fears: &'static [usize],
    pub aggression: f64,
    /// Ticks: [min, max].
    pub longevity: [f64; 2],
    pub child_wait: f64,
    pub litter: [i32; 2],
    pub biomes: &'static [usize],
    /// Weight when populating. 0 is never born by itself.
    pub frequency: f64,
    /// The two peoples that made this one, when mixed.
    pub hybrid: Option<(usize, usize)>,
    pub people: Option<People>,
}

pub struct People {
    pub realm_color: u32,
    pub prefers_biomes: &'static [usize],
    pub natality: f64,
    pub martial: f64,
    /// Weight of choosing war over peace.
    pub belligerence: f64,
    /// How much it dislikes outsiders. Not aggression: a people can be closed and peaceful.
    pub xenophobia: f64,
    pub hates: &'static [usize],
}

/// What a building is made of. A people builds with the best it knows, and it decides what it is worth.
pub struct BuildMaterial {
    pub id: &'static str,
    /// Multiplies shelter, beds and resistance. Kept between 0.7 and 1.35: a wider range halved the
    /// civilized population on its own, since the world spends most of its life in straw.
    pub factor: f64,
    pub wood_cost: f64,
    pub stone_cost: f64,
}

pub struct Building {
    pub id: &'static str,
    pub color: [u8; 3],
    pub wood_cost: f64,
    pub stone_cost: f64,
    /// How many more people the village holds.
    pub shelters: u8,
    pub resistance: f64,
    pub min_level: i32,
    pub wood_bonus: Option<f64>,
    pub ore_bonus: Option<f64>,
    pub food_bonus: Option<f64>,
    /// Ceiling of the equipment level the village can make.
    pub forge: Option<i32>,
    pub trade: bool,
    pub morale: Option<f64>,
    pub max: Option<i32>,
    /// Tiles on the ground: [width, depth].
    pub footprint: [u8; 2],
    /// Size of the drawing in tiles; roof and tower go up from the footprint.
    pub sprite: [f64; 2],
    pub sows_around: Option<i32>,
    pub on_mountain: bool,
    /// A feature of the terrain (the volcano): nobody builds it and nothing brings it down.
    pub natural: bool,
    /// Needs sea or lake right next to it (the port).
    pub needs_water: bool,
    pub landmark: bool,
    pub beds: u8,
    pub min_material: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Weapon,
    Shield,
    Armor,
}

pub struct Equipment {
    pub id: &'static str,
    pub slot: Slot,
    pub damage: f64,
    pub defense: f64,
    pub reach: f64,
    /// Multiplies the speed of the wearer.
    pub weight: f64,
    /// (material, amount), in the declared order.
    pub cost: &'static [(usize, f64)],
    pub min_level: i32,
    pub color: u32,
}

pub struct Resource {
    pub id: &'static str,
    pub color: [u8; 3],
    /// Material index.
    pub yields: usize,
    pub per_harvest: f64,
    pub amount: u8,
    /// Units back per tick; 0 never comes back.
    pub regrow: f64,
    pub density: f64,
    pub footprint: [u8; 2],
    pub sprite: [f64; 2],
    pub flammable: bool,
    pub min_level: u8,
}

pub struct Tech {
    pub id: &'static str,
    /// 0 tribal, 1 villages, 2 kingdom, 3 empire.
    pub era: u8,
    pub cost: f64,
    pub requires: &'static [usize],
    pub unlocks_buildings: &'static [usize],
    pub unlocks_equipment: &'static [usize],
    pub build_material: Option<u8>,
}

pub struct Trait {
    pub id: &'static str,
    pub weight: f64,
    pub immortal: bool,
    pub fearless: bool,
}

/// The fields a trait multiplies: position in `TRAIT_FACTOR`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Field {
    Life,
    Damage,
    Speed,
    Longevity,
    Hunger,
    ChildWait,
    Gold,
    Loyalty,
    Knowledge,
    Beauty,
}
pub const FIELDS: usize = 10;

/// Material and people in one byte, for `Grid::finish`: three bits and five bits.
pub fn pack_finish(material: u8, species: usize) -> u8 {
    (material & 7) | ((species as u8 & 31) << 3)
}

#[inline(always)]
pub fn finish_material(v: u8) -> usize {
    (v & 7) as usize
}

pub fn finish_species(v: u8) -> usize {
    (v >> 3) as usize
}

/// Can that resource grow in that biome?
#[inline(always)]
pub fn resource_accepts_biome(resource: usize, biome: usize) -> bool {
    RES_BIOME_DENSITY[resource * BIOME_COUNT + biome] > 0.0
}

/// Factor of the build material on a tile. The original read past the table for unknown bits and got NaN;
/// no code path writes them.
#[inline(always)]
pub fn material_factor(finish: u8) -> f64 {
    MAT_FACTOR.get(finish_material(finish)).map_or(f64::NAN, |v| *v as f64)
}

pub fn species_by_id(id: &str) -> Option<usize> {
    SPECIES.iter().position(|s| s.id == id)
}
pub fn building_by_id(id: &str) -> Option<usize> {
    BUILDINGS.iter().position(|s| s.id == id)
}
pub fn resource_by_id(id: &str) -> Option<usize> {
    RESOURCES.iter().position(|s| s.id == id)
}
pub fn biome_by_id(id: &str) -> Option<usize> {
    BIOMES.iter().position(|s| s.id == id)
}
pub fn equipment_by_id(id: &str) -> Option<usize> {
    EQUIPMENT.iter().position(|s| s.id == id)
}

/// What a village keeps, by material index.
pub type Stock = [f64; MATERIAL_COUNT];
