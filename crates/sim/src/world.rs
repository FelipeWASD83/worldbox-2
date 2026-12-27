//! The whole state of the game: terrain, creatures, villages, realms, random numbers and event list.
//! Systems receive the world and change it; there is no state anywhere else, so any number of worlds can
//! run at once, each in its own thread.

use crate::balance as bal;
use crate::creatures::{Creatures, state};
use crate::data::{self, *};
use crate::events::{Cause, EVENT_KINDS, Event, EventKind, Motive, Origin};
use crate::grid::Grid;
use crate::js;
use crate::ordered::{OrdMap, OrdSet, TileSet};
use crate::rng::Rng;
use crate::spatial::SpatialIndex;
use crate::systems::{self, disasters::Disaster, genetics, housing::Homes, paths::Routes, urbanism};

/// Logic ticks per second at speed 1.
pub const TICKS_PER_SECOND: f64 = 20.0;
/// Speeds the interface offers.
pub const SPEEDS: [f64; 7] = [0.0, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];
/// Where 1 is in the list.
pub const USUAL_SPEED: usize = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MapSize {
    pub id: &'static str,
    pub width: usize,
    pub height: usize,
    /// Most creatures alive at once. The simulation costs per creature, not per tile, so this is the brake
    /// that keeps a big world from choking.
    pub capacity: usize,
}

const fn size(id: &'static str, width: usize, height: usize, capacity: usize) -> MapSize {
    MapSize { id, width, height, capacity }
}

pub const MAP_SIZES: [MapSize; 8] = [
    size("pequeno", 256, 144, 9000),
    size("medio", 384, 216, 16000),
    size("grande", 512, 288, 26000),
    size("enorme", 768, 432, 40000),
    size("imenso", 1024, 576, 55000),
    size("continental", 1400, 800, 70000),
    // The two below are a deliberate exaggeration, for whoever wants to watch a planet fill itself up.
    size("colossal", 2048, 1152, 95000),
    size("planeta", 2800, 1600, 130000),
];

/// The local core of a civilization.
#[derive(Clone, Debug)]
pub struct Village {
    pub id: usize,
    pub active: bool,
    pub realm: i32,
    pub species: usize,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub population: i32,
    /// By material index.
    pub stock: Stock,
    /// 1 camp, 2 hamlet, 3 village, 4 town, 5 metropolis.
    pub level: i32,
    pub houses: i32,
    pub capacity: i32,
    /// Ceiling of each material in stock. Grows with granaries and level.
    pub stock_cap: f64,
    /// Ceiling of gold: the same as the others, unless there is a bank.
    pub gold_cap: f64,
    /// How many adults hold each profession, by `Profession`.
    pub professions: [i32; 8],
    /// Anchor tiles of the buildings with beds. Looking for a house by drawing points on the map did not
    /// work: three out of four hits fell on a tile that is not the anchor.
    pub house_tiles: Vec<usize>,
    /// Anchor tiles of the windmills: the fields gather around them.
    pub mill_tiles: Vec<usize>,
    /// The citizen who rules, the richest one, or -1. Check with `World::same_person`.
    pub ruler: i32,
    pub ruler_gen: u32,
    /// Share of the citizens' wealth collected each time, 0 to 1.
    pub tax: f64,
    /// Tiles at the border waiting to be taken. The territory grows through here and not by filling a
    /// circle, so geography gives the shape. It is a work queue: when empty it is rebuilt from the map.
    pub fringe: Vec<usize>,
    pub territory: i32,
    pub territory_limit: i32,
    /// How many buildings of each kind, by registry index.
    pub buildings: [i32; BUILDING_COUNT],
    pub radius: i32,
    pub founded_at: i64,
    pub morale: f64,
    /// Ticks until the next work.
    pub works_wait: f64,
    /// Where the player told it to pull, index in `commands::FOCUSES`; 0 is automatic.
    pub focus: usize,
    /// How much the surroundings yield, measured once at the founding.
    pub wood_bonus: f64,
    pub stone_bonus: f64,
}

/// The village where the crown goes when the capital is lost, or -1.
pub fn largest(villages: &[Village], of: &[usize]) -> i32 {
    of.iter().max_by_key(|v| villages[**v].population).map_or(-1, |v| *v as i32)
}

/// Most tiles a village of that level may hold.
pub fn territory_limit(level: i32) -> i32 {
    let r = bal::LEVEL_RADIUS[(level as usize).min(bal::LEVEL_RADIUS.len() - 1)] as f64;
    js::round(std::f64::consts::PI * r * r * 0.92) as i32
}

/// The social group inside a people, with values of its own. Realm and species explain why two peoples
/// fight; the clan explains why one people splits in two.
#[derive(Clone, Debug)]
pub struct Clan {
    pub id: usize,
    pub name: String,
    pub species: usize,
    /// 0 to 1. Pulls who becomes a soldier.
    pub martial: f64,
    /// 0 to 1. The higher, the more taxes hurt.
    pub greed: f64,
    /// 0 to 1. Low is a rebel clan.
    pub submission: f64,
    /// 0 to 1. How odd it finds outsiders.
    pub closedness: f64,
    pub founded_at: i64,
}

#[derive(Clone, Debug)]
pub struct Realm {
    pub id: usize,
    pub active: bool,
    pub name: String,
    /// 0xRRGGBB.
    pub color: u32,
    pub species: usize,
    /// Village index, or -1.
    pub capital: i32,
    pub villages: Vec<usize>,
    /// Realms it knows about. No diplomacy happens outside this set.
    pub known: OrdSet,
    /// What it holds against each other realm. Apart from `relations` on purpose: a relation swings, a
    /// grudge piles up and only fades slowly.
    pub grudges: OrdMap<f64>,
    /// Tick when the present situation (war or peace) with each realm began.
    pub since: OrdMap<i64>,
    /// -100 (hatred) to 100 (alliance).
    pub relations: OrdMap<f64>,
    pub wars: OrdSet,
    pub allies: OrdSet,
    /// 0 tribal, 1 villages, 2 kingdom, 3 empire: the era of the most advanced technology it masters.
    pub era: u8,
    pub knowledge: f64,
    /// Indices of `data::TECHS`.
    pub techs: OrdSet,
    pub founded_at: i64,
    pub population: i32,
    pub territory: i32,
    /// The king, or -1. Check with `World::same_person`.
    pub king: i32,
    pub king_gen: u32,
    /// Family that holds the throne, or -1.
    pub royal_house: i32,
    pub treasury: f64,
}

pub const GRUDGE_PER_DEATH: f64 = 0.7;
pub const GRUDGE_PER_TERRITORY: f64 = 0.25;
pub const GRUDGE_PER_BETRAYAL: f64 = 18.0;
/// Ceiling, so a long war does not lock two peoples in eternal hatred.
pub const GRUDGE_MAX: f64 = 100.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub population: i32,
    pub by_species: [i32; SPECIES_COUNT],
    pub villages: i32,
    pub realms: i32,
    pub wars: i32,
    pub water_tiles: i32,
    pub land_tiles: i32,
    pub fires: i32,
}

impl Default for Stats {
    fn default() -> Self {
        // an array this long has no default of its own
        Stats { population: 0, by_species: [0; SPECIES_COUNT], villages: 0, realms: 0, wars: 0, water_tiles: 0, land_tiles: 0, fires: 0 }
    }
}

/// A bomb of lava in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bomb {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Height above the ground, in tiles.
    pub z: f64,
    pub vz: f64,
}

/// A cloud crossing the map. Position and radius in tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cloud {
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub vx: f64,
    pub vy: f64,
    /// 0 only shade, 1 rain, 2 snow.
    pub kind: u8,
    /// 0 to 1: it comes and goes little by little.
    pub strength: f64,
    pub age: f64,
    pub life: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Course {
    Docked,
    Fishing,
    Returning,
    Colonizing,
    Patrolling,
}

/// A boat is not a creature: it does not eat, age or breed, and there are a few dozen in the whole world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boat {
    /// 0 fishing boat, 1 warship.
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    pub dest_x: f64,
    pub dest_y: f64,
    pub village: usize,
    /// Anchor tile of the port it came from.
    pub port: i32,
    pub course: Course,
    pub load: f64,
    pub crew: i32,
    /// 1 points right, otherwise left.
    pub dir: i32,
    pub wait: f64,
    /// Legs of patrol left before going home. Without it the warships never came back, and as settlers only
    /// board at the port, no colony overseas was ever founded.
    pub legs: i32,
}

/// Families of resource, as in `World::ground_full` and `balance::GROUND_CAP`.
pub const FAMILY_WOOD: usize = 0;
pub const FAMILY_FOOD: usize = 1;
pub const FAMILY_STONE: usize = 2;

#[derive(Clone)]
pub struct World {
    pub grid: Grid,
    pub creatures: Creatures,
    pub spatial: SpatialIndex,
    /// Routes from the path search. Not in the save.
    pub routes: Routes,
    /// What happened since the caller last drained it (`take_events`).
    pub events: Vec<Event>,
    /// How many of each `EventKind` since the world was created or loaded.
    pub event_counts: [u64; EVENT_KINDS],
    pub systems: Vec<systems::Entry>,

    pub rng: Rng,
    pub seed: String,
    pub tick: i64,
    pub size: MapSize,
    /// Species near extinction receive newcomers from outside the map.
    pub migration: bool,
    /// Off, the summer lights no fire by itself. For tests that measure one fire.
    pub summer_lightning: bool,
    /// How much wildlife the player asked for.
    pub fauna_density: f64,

    pub villages: Vec<Village>,
    /// The id is never reused: it is written in places that cannot check whether it is still the same realm.
    pub realms: Vec<Realm>,
    pub clans: Vec<Clan>,
    /// Tiles on fire now.
    pub flames: TileSet,
    /// Which families of resource already cover all the ground they may: [wood, food, stone].
    pub ground_full: [bool; 3],
    /// Center tile of each crater.
    pub volcanoes: Vec<usize>,
    pub bombs: Vec<Bomb>,
    /// Those that last: a tornado, a wave, a meteor still falling.
    pub disasters: Vec<Disaster>,
    pub next_family: i32,
    pub clouds: Vec<Cloud>,
    pub boats: Vec<Boat>,
    /// `Grid::temp` below this is under snow now; -1 until the seasons first run. Follows from the tick.
    pub snow_line: f64,
    /// Goes up at each step of the snow line.
    pub snow_version: u32,
    /// Price factor of each material over `data::MATERIAL_VALUE`.
    pub prices: [f32; MATERIAL_COUNT],
    /// Tiles per tick. Every new cloud follows it.
    pub wind_x: f64,
    pub wind_y: f64,
    /// Most individuals of each species. The peoples are limited by their villages instead.
    pub species_cap: [i32; SPECIES_COUNT],
    pub stats: Stats,
    /// In how many slices the AI is spread now. It follows the population.
    pub ai_slices: usize,

    /// Reused by systems that must gather first and change after.
    pub(crate) scratch: Vec<u32>,
    pub(crate) near: Vec<u32>,
    pub(crate) deaths: Vec<(u32, Cause)>,
    pub(crate) homes: Homes,
}

impl World {
    /// An empty world: no terrain yet. See `generation::new_world`.
    pub fn new(size: MapSize, seed: &str) -> Self {
        World {
            grid: Grid::new(size.width, size.height),
            creatures: Creatures::new(size.capacity),
            spatial: SpatialIndex::new(size.width, size.height, size.capacity),
            routes: Routes::new(size.capacity),
            events: Vec::new(),
            event_counts: [0; EVENT_KINDS],
            systems: systems::pipeline(),
            rng: Rng::from_text(seed),
            seed: seed.to_owned(),
            tick: 0,
            size,
            migration: true,
            summer_lightning: true,
            fauna_density: 1.0,
            villages: Vec::new(),
            realms: Vec::new(),
            clans: Vec::new(),
            flames: TileSet::new(size.width * size.height),
            ground_full: [false; 3],
            volcanoes: Vec::new(),
            bombs: Vec::new(),
            disasters: Vec::new(),
            next_family: 0,
            clouds: Vec::new(),
            boats: Vec::new(),
            snow_line: -1.0,
            snow_version: 0,
            prices: [1.0; MATERIAL_COUNT],
            wind_x: 0.014,
            wind_y: 0.006,
            species_cap: [1 << 28; SPECIES_COUNT],
            stats: Stats::default(),
            ai_slices: bal::AI_SLICES,
            scratch: Vec::new(),
            near: Vec::new(),
            deaths: Vec::new(),
            homes: Homes::new(size.width * size.height),
        }
    }

    /// One tick of simulation.
    pub fn advance(&mut self) {
        self.tick += 1;
        for k in 0..self.systems.len() {
            systems::run_entry(self, k);
        }
    }

    /// Year of the world, from the tick.
    pub fn year(&self) -> i64 {
        self.tick.div_euclid(TICKS_PER_YEAR)
    }

    pub fn emit(&mut self, event: Event) {
        self.event_counts[event.kind() as usize] += 1;
        self.events.push(event);
    }

    pub fn count_of(&self, kind: EventKind) -> u64 {
        self.event_counts[kind as usize]
    }

    /// Everything that happened since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    // ---------------------------------------------------------------- creatures

    /// Puts a creature in the world, or `None` when it is full. With `age` in ticks it can be born adult.
    pub fn spawn(&mut self, species: usize, x: f64, y: f64, age: f64, origin: Origin) -> Option<usize> {
        let i = self.creatures.create()?;
        // a reused slot does not inherit the route of whoever died in it
        self.routes.forget(i);
        let def = &SPECIES[species];
        // Traits come before life, longevity and wait, because the three are multiplied by them. A child
        // of a couple receives the inheritance right after, over this draw.
        let traits = genetics::child_traits(&self.creatures, &mut self.rng, species, None, None);
        let c = &mut self.creatures;
        c.species[i] = species as u8;
        c.x[i] = x as f32;
        c.y[i] = y as f32;
        c.traits[i] = traits;
        c.life[i] = genetics::max_life(c, i) as f32;
        c.hunger[i] = self.rng.range(0.0, 30.0) as f32;
        c.energy[i] = 100.0;
        c.age[i] = age as f32;
        c.longevity[i] = (self.rng.range(def.longevity[0], def.longevity[1])
            * genetics::factor(traits, Field::Longevity)) as f32;
        c.child_wait[i] = (SP_CHILD_WAIT[species] as f64
            * self.rng.range(0.5, 1.2)
            * genetics::factor(traits, Field::ChildWait)) as f32;
        c.state[i] = state::WANDERING;
        c.dir[i] = self.rng.int(2) as u8;
        self.emit(Event::Born { id: i, species, x, y, origin });
        Some(i)
    }

    pub fn kill(&mut self, i: usize, cause: Cause, by: Option<usize>) {
        let c = &self.creatures;
        if c.alive[i] == 0 {
            return;
        }
        let species = c.species[i] as usize;
        let (x, y) = (c.x[i] as f64, c.y[i] as f64);
        let killer = by.filter(|k| c.alive[*k] != 0);
        let by_species = killer.map_or(-1, |k| c.species[k] as i32);
        let (mine, village) = (c.realm[i], c.village[i]);
        let theirs = killer.map_or(-1, |k| c.realm[k]);
        if let Some(v) = self.active_village_mut(village as i32) {
            v.population = (v.population - 1).max(0);
            v.morale -= 1.5;
        }
        // Killing people of another realm leaves a mark, and it weighs on the next casus belli. Only with a
        // killer under a flag: a beast eating a villager is not an act of state.
        if cause == Cause::Combat && mine >= 0 && theirs >= 0 && mine != theirs {
            self.add_grudge(mine as i32, theirs as i32, GRUDGE_PER_DEATH);
        }
        self.creatures.shelter[i] = -1;
        self.creatures.remove(i);
        self.emit(Event::Died { id: i, species, x, y, cause, by_species });
    }

    /// Does the index still point at the same person as when it was kept? Slots of the dead are reused.
    pub fn same_person(&self, i: i32, generation: u32) -> bool {
        i >= 0
            && (i as usize) < self.creatures.capacity
            && self.creatures.alive[i as usize] == 1
            && self.creatures.generation[i as usize] == generation
    }

    /// Name of a creature. Nothing is stored: it follows from the seed and the index.
    pub fn creature_name(&self, i: usize) -> String {
        data::names::creature(&self.seed, i, self.creatures.species[i] as usize)
    }

    // ----------------------------------------------------------------- villages

    pub fn active_village(&self, id: i32) -> Option<&Village> {
        if id < 0 {
            return None;
        }
        self.villages.get(id as usize).filter(|v| v.active)
    }

    pub fn active_village_mut(&mut self, id: i32) -> Option<&mut Village> {
        if id < 0 {
            return None;
        }
        self.villages.get_mut(id as usize).filter(|v| v.active)
    }

    pub fn active_realm(&self, id: i32) -> Option<&Realm> {
        if id < 0 {
            return None;
        }
        self.realms.get(id as usize).filter(|r| r.active)
    }

    pub fn create_village(&mut self, realm: i32, species: usize, x: i32, y: i32, name: String) -> usize {
        let reused = self.villages.iter().position(|v| !v.active);
        let id = reused.unwrap_or(self.villages.len());
        let mut stock = [0.0; MATERIAL_COUNT];
        stock[material::FOOD] = 40.0;
        stock[material::WOOD] = 30.0;
        stock[material::STONE] = 10.0;
        let mut v = Village {
            id,
            active: true,
            realm,
            species,
            name,
            x,
            y,
            population: 0,
            stock,
            level: 1,
            houses: 0,
            capacity: 6,
            stock_cap: 260.0,
            gold_cap: 260.0,
            professions: [0; 8],
            house_tiles: Vec::new(),
            mill_tiles: Vec::new(),
            ruler: -1,
            ruler_gen: 0,
            tax: 0.05,
            fringe: Vec::new(),
            territory: 0,
            territory_limit: 0,
            buildings: [0; BUILDING_COUNT],
            radius: bal::LEVEL_RADIUS[1],
            founded_at: self.tick,
            morale: 60.0,
            works_wait: 0.0,
            focus: 0,
            wood_bonus: 0.5,
            stone_bonus: 0.3,
        };
        measure_surroundings(&self.grid, &mut v);
        match reused {
            Some(id) => self.villages[id] = v,
            None => self.villages.push(v),
        }
        if realm >= 0
            && let Some(r) = self.realms.get_mut(realm as usize)
        {
            r.villages.push(id);
        }
        self.emit(Event::VillageFounded { village: id, realm, x, y });
        id
    }

    pub fn destroy_village(&mut self, id: usize, leave_ruins: bool) {
        match self.villages.get_mut(id) {
            Some(v) if v.active => v.active = false,
            _ => return,
        }
        // Clears buildings and territory over the whole map. A square around the plaza and a flood from the
        // center were both wrong: the territory of a village is not always contiguous, and as the id is
        // reused, whatever was left behind was inherited by the next village, across the map.
        let g = &mut self.grid;
        for i in 0..g.total {
            if g.village[i] as i32 != id as i32 {
                continue;
            }
            g.village[i] = -1;
            g.territory[i] = -1;
            g.road[i] = 0;
            // a feature of the terrain stays: without this the volcano inside the territory was erased
            if g.building[i] != 0 && BD_NATURAL[g.building[i] as usize - 1] != 1 {
                let kind = g.building[i] as usize - 1;
                g.vacate(i, BD_FOOTPRINT[kind * 2] as i32, BD_FOOTPRINT[kind * 2 + 1] as i32);
                g.building[i] = if leave_ruins { building::RUIN as u8 + 1 } else { 0 };
                if g.building[i] != 0 {
                    g.occupy(i, 1, 1);
                }
            }
            g.mark_dirty_at(i);
        }

        // the citizens become homeless wanderers
        let c = &mut self.creatures;
        for i in 0..c.limit() {
            if c.alive[i] != 0 && c.village[i] as i32 == id as i32 {
                c.village[i] = -1;
                c.state[i] = state::WANDERING;
            }
        }
        let v = &mut self.villages[id];
        v.territory = 0;
        let (realm, x, y) = (v.realm, v.x, v.y);
        if realm >= 0
            && let Some(r) = self.realms.get_mut(realm as usize)
        {
            r.villages.retain(|k| *k != id);
            if r.capital == id as i32 {
                r.capital = largest(&self.villages, &r.villages);
            }
            if r.villages.is_empty() {
                self.extinguish_realm(realm as usize);
            }
        }
        self.emit(Event::VillageDestroyed { village: id, realm, x, y });
    }

    /// How many people the village holds, from what stands in it. Also recounts its buildings.
    pub fn recompute_capacity(&mut self, id: usize) {
        let g = &self.grid;
        let v = &mut self.villages[id];
        let mut cap = 4.0;
        let reach = urbanism::village_reach(v);
        let (x0, x1) = ((v.x - reach).max(0), (v.x + reach).min(g.width as i32 - 1));
        let (y0, y1) = ((v.y - reach).max(0), (v.y + reach).min(g.height as i32 - 1));
        v.buildings.fill(0);
        v.house_tiles.clear();
        v.mill_tiles.clear();
        for y in y0..=y1 {
            for x in x0..=x1 {
                let i = g.idx(x, y);
                if g.building[i] == 0 || g.village[i] as i32 != id as i32 {
                    continue;
                }
                let e = g.building[i] as usize - 1;
                // shelter is worth what the material is worth
                cap += BD_SHELTERS[e] as f64 * material_factor(g.finish[i]);
                v.buildings[e] += 1;
                if BD_BEDS[e] > 0 {
                    v.house_tiles.push(i);
                }
                if e == building::WINDMILL {
                    v.mill_tiles.push(i);
                }
            }
        }
        // the ceiling per level keeps the champion village from growing forever
        let ceiling = bal::LEVEL_CAP[(v.level as usize).min(bal::LEVEL_CAP.len() - 1)];
        v.capacity = js::round(cap).min(ceiling) as i32;
        v.houses = v.buildings[building::HOUSE];
        v.stock_cap = 260.0 + v.buildings[building::GRANARY] as f64 * 420.0 + v.level as f64 * 160.0;
        // The bank keeps gold out of the granary: without it a rich village stops saving at the grain cap.
        v.gold_cap = if v.buildings[building::BANK] > 0 { v.stock_cap * bal::BANK_VAULT } else { v.stock_cap };
    }

    /// Nearest active village to (x, y) within the radius.
    pub fn nearest_village(&self, x: f64, y: f64, max: f64, filter: impl Fn(&Village) -> bool) -> Option<usize> {
        let mut best = None;
        let mut best_d = max * max;
        for v in &self.villages {
            if !v.active || !filter(v) {
                continue;
            }
            let (dx, dy) = (v.x as f64 - x, v.y as f64 - y);
            let d = dx * dx + dy * dy;
            if d < best_d {
                best_d = d;
                best = Some(v.id);
            }
        }
        best
    }

    // ------------------------------------------------------------------- realms

    pub fn create_realm(&mut self, species: usize, name: String, color: u32) -> usize {
        let id = self.realms.len();
        self.realms.push(Realm {
            id,
            active: true,
            name,
            color,
            species,
            capital: -1,
            villages: Vec::new(),
            known: OrdSet::new(),
            grudges: OrdMap::new(),
            since: OrdMap::new(),
            relations: OrdMap::new(),
            wars: OrdSet::new(),
            allies: OrdSet::new(),
            era: 0,
            knowledge: 0.0,
            // every people is born knowing the same handful: fire and chipped stone
            techs: STARTING_TECHS.iter().map(|t| *t as i32).collect(),
            founded_at: self.tick,
            population: 0,
            territory: 0,
            king: -1,
            king_gen: 0,
            royal_house: -1,
            treasury: 0.0,
        });
        self.emit(Event::RealmFounded { realm: id });
        id
    }

    pub fn extinguish_realm(&mut self, id: usize) {
        match self.realms.get_mut(id) {
            Some(r) if r.active => r.active = false,
            _ => return,
        }
        let key = id as i32;
        for r in self.realms.iter_mut().filter(|r| r.active) {
            r.relations.remove(key);
            r.wars.remove(key);
            r.allies.remove(key);
            r.known.remove(key);
            r.grudges.remove(key);
            r.since.remove(key);
        }
        self.emit(Event::RealmFell { realm: id });
    }

    fn realm(&self, id: i32) -> Option<&Realm> {
        if id < 0 { None } else { self.realms.get(id as usize) }
    }

    fn both_active(&self, a: i32, b: i32) -> bool {
        self.active_realm(a).is_some() && self.active_realm(b).is_some()
    }

    /// Changes both realms at once: `f(realm, other)`.
    fn on_both(&mut self, a: i32, b: i32, f: impl Fn(&mut Realm, i32)) {
        f(&mut self.realms[a as usize], b);
        f(&mut self.realms[b as usize], a);
    }

    pub fn relation(&self, a: i32, b: i32) -> f64 {
        self.realm(a).and_then(|r| r.relations.get(b)).unwrap_or(0.0)
    }

    pub fn change_relation(&mut self, a: i32, b: i32, delta: f64) {
        // Nobody has an opinion on a stranger. Without this guard relations soured between realms that never
        // met, and on the day they met they were ready for war.
        if !self.both_active(a, b) || !self.realms[a as usize].known.has(b) {
            return;
        }
        let new = js::clamp(self.relation(a, b) + delta, -100.0, 100.0);
        self.on_both(a, b, |r, other| r.relations.set(other, new));
    }

    /// Has the realm discovered that technology? Negative means nothing is required.
    pub fn realm_knows_tech(&self, realm: i32, tech: i32) -> bool {
        tech < 0 || self.realm(realm).is_some_and(|r| r.techs.has(tech))
    }

    pub fn knows(&self, a: i32, b: i32) -> bool {
        a == b || self.realm(a).is_some_and(|r| r.known.has(b))
    }

    /// The two realms learn about each other. Always mutual: whoever is seen also sees.
    pub fn introduce(&mut self, a: i32, b: i32, who: i32) {
        if a == b || !self.both_active(a, b) || self.realms[a as usize].known.has(b) {
            return;
        }
        self.on_both(a, b, |r, other| {
            r.known.add(other);
            r.relations.set(other, 0.0);
        });
        self.emit(Event::RealmsMet { a: a as usize, b: b as usize, who });
    }

    /// For how many ticks the war (or the peace) with that realm has lasted.
    pub fn situation_time(&self, a: i32, b: i32) -> f64 {
        match self.realm(a).and_then(|r| r.since.get(b)) {
            Some(t) => (self.tick - t) as f64,
            None => f64::INFINITY,
        }
    }

    /// How much `a` holds against `b`.
    pub fn grudge(&self, a: i32, b: i32) -> f64 {
        self.realm(a).and_then(|r| r.grudges.get(b)).unwrap_or(0.0)
    }

    pub fn add_grudge(&mut self, a: i32, b: i32, amount: f64) {
        if a == b || amount <= 0.0 || a < 0 {
            return;
        }
        if let Some(r) = self.realms.get_mut(a as usize)
            && r.active
            && r.known.has(b)
        {
            let new = GRUDGE_MAX.min(r.grudges.get(b).unwrap_or(0.0) + amount);
            r.grudges.set(b, new);
        }
    }

    pub fn at_war(&self, a: i32, b: i32) -> bool {
        self.realm(a).is_some_and(|r| r.wars.has(b))
    }

    pub fn allied(&self, a: i32, b: i32) -> bool {
        self.realm(a).is_some_and(|r| r.allies.has(b))
    }

    pub fn sign_alliance(&mut self, a: i32, b: i32) {
        if !self.both_active(a, b) || self.allied(a, b) || self.at_war(a, b) {
            return;
        }
        self.introduce(a, b, -1);
        self.on_both(a, b, |r, other| {
            r.allies.add(other);
            r.relations.set(other, 80.0);
        });
        self.emit(Event::AllianceSigned { a: a as usize, b: b as usize });
    }

    pub fn break_alliance(&mut self, a: i32, b: i32) {
        if !self.allied(a, b) {
            return;
        }
        self.realms[a as usize].allies.remove(b);
        if b >= 0
            && let Some(r) = self.realms.get_mut(b as usize)
        {
            r.allies.remove(a);
        }
        self.emit(Event::AllianceBroken { a: a as usize, b: b as usize });
    }

    pub fn declare_war(&mut self, a: i32, b: i32, motive: Motive) {
        if !self.both_active(a, b) || self.at_war(a, b) {
            return;
        }
        // Nobody declares war on a stranger, but the hand of the player can force it, and then the
        // declaration is the introduction.
        self.introduce(a, b, -1);
        // breaking an alliance to attack is betrayal, and it costs
        if self.allied(a, b) {
            self.break_alliance(a, b);
            self.add_grudge(b, a, GRUDGE_PER_BETRAYAL);
        }
        self.enter_war(a, b, -80.0, motive);
        // The allies of both sides come in: when only the attacker's did, a defensive alliance defended
        // nobody.
        self.drag_allies(a, b);
        self.drag_allies(b, a);
    }

    fn enter_war(&mut self, a: i32, b: i32, relation: f64, motive: Motive) {
        let tick = self.tick;
        self.on_both(a, b, |r, other| {
            r.wars.add(other);
            r.relations.set(other, relation);
            r.since.set(other, tick);
        });
        self.emit(Event::WarDeclared { a: a as usize, b: b as usize, motive });
    }

    fn drag_allies(&mut self, side: i32, enemy: i32) {
        if !self.both_active(side, enemy) {
            return;
        }
        for friend in self.realms[side as usize].allies.as_slice().to_vec() {
            if friend == enemy || self.active_realm(friend).is_none() || self.at_war(friend, enemy) {
                continue;
            }
            self.introduce(friend, enemy, -1);
            self.enter_war(friend, enemy, -60.0, Motive::Alliance { realm: side });
        }
    }

    pub fn make_peace(&mut self, a: i32, b: i32) {
        if !self.both_active(a, b) || !self.at_war(a, b) {
            return;
        }
        let tick = self.tick;
        self.on_both(a, b, |r, other| {
            r.wars.remove(other);
            r.relations.set(other, 10.0);
            r.since.set(other, tick);
        });
        self.emit(Event::PeaceSigned { a: a as usize, b: b as usize });
    }

    // -------------------------------------------------------------------- clans

    pub fn new_family(&mut self) -> i32 {
        self.next_family += 1;
        self.next_family - 1
    }

    /// Founds a clan with drawn values. The range is wide on purpose: the clan is the source of conflict
    /// inside a realm, and if all of them thought alike there would be no rebellion.
    pub fn create_clan(&mut self, species: usize) -> usize {
        let people = SPECIES[species].people.as_ref();
        let belligerence = people.map_or(0.5, |p| p.belligerence);
        let xenophobia = people.map_or(0.3, |p| p.xenophobia);
        let id = self.clans.len();
        let rng = &mut self.rng;
        let unit = |v: f64| js::clamp(v, 0.0, 1.0);
        self.clans.push(Clan {
            id,
            name: data::names::clan(rng, species),
            species,
            martial: unit(belligerence * 0.5 + rng.range(0.0, 0.7)),
            greed: unit(rng.range(0.1, 0.95)),
            submission: unit(rng.range(0.15, 0.95)),
            closedness: unit(xenophobia * 0.5 + rng.range(0.0, 0.65)),
            founded_at: self.tick,
        });
        id
    }

    pub fn clan(&self, id: i32) -> Option<&Clan> {
        if id < 0 { None } else { self.clans.get(id as usize) }
    }

    // ------------------------------------------------------------------ numbers

    /// Full recount of `stats`. Runs once in a while.
    pub fn recompute_stats(&mut self) {
        self.creatures.count_by_species(&mut self.stats.by_species);
        let s = &mut self.stats;
        s.population = self.creatures.count() as i32;
        s.villages = self.villages.iter().filter(|v| v.active).count() as i32;
        s.realms = self.realms.iter().filter(|r| r.active).count() as i32;
        s.wars = self.realms.iter().filter(|r| r.active).map(|r| r.wars.len()).sum::<usize>() as i32 / 2;
        let g = &self.grid;
        s.water_tiles = g.alt.iter().map(|a| (*a < crate::grid::SEA_LEVEL) as i32).sum();
        s.land_tiles = g.total as i32 - s.water_tiles;
        s.fires = g.fire.iter().map(|f| (*f > 0) as i32).sum();
    }

    /// Caps of wildlife, from the size of the map and how much the player asked for.
    pub fn set_fauna_caps(&mut self, density: f64) {
        self.fauna_density = density;
        let mut weight = 0.0;
        for s in WILD_SPECIES {
            weight += SPECIES[s].frequency;
        }
        let total = (self.creatures.capacity as f64 * 0.24).min((self.grid.total as f64 / 720.0) * density * 16.0);
        for s in WILD_SPECIES {
            let share = SPECIES[s].frequency / weight;
            self.species_cap[s] = 12f64.max(js::round(total * share)) as i32;
        }
    }
}

impl Village {
    /// Ceiling of a material in stock: gold has its own.
    pub fn cap_of(&self, m: usize) -> f64 {
        if m == material::GOLD { self.gold_cap } else { self.stock_cap }
    }
}

/// What the surroundings offer of wood and stone. Measured once, at the founding.
fn measure_surroundings(g: &Grid, v: &mut Village) {
    let (mut wood, mut stone, mut samples) = (0.0, 0.0, 0.0);
    const R: i32 = 10;
    for y in (v.y - R..=v.y + R).step_by(2) {
        for x in (v.x - R..=v.x + R).step_by(2) {
            if !g.inside(x, y) {
                continue;
            }
            let i = g.idx(x, y);
            samples += 1.0;
            match g.biome[i] as usize {
                biome::FOREST | biome::JUNGLE | biome::TAIGA => wood += 1.0,
                biome::PLAINS | biome::SAVANNA => wood += 0.25,
                _ => {}
            }
            if g.is_mountain(i) {
                stone += 1.0;
            } else if matches!(g.biome[i] as usize, biome::TUNDRA | biome::BEACH) {
                stone += 0.2;
            }
        }
    }
    if samples == 0.0 {
        return;
    }
    // The range is narrow on purpose: with a heavy penalty half the villages never gathered enough wood for
    // a house.
    v.wood_bonus = 0.7 + 1f64.min(wood / samples) * 0.9;
    v.stone_bonus = 0.65 + 1f64.min(stone / samples) * 1.0;
}
