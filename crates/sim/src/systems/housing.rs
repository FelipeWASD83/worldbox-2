//! Inside the houses.
//!
//! An intelligent being does not have children in the open: it looks for a house of its village with room,
//! goes in, and it is there, with another adult, that the child is born. While inside it leaves the map. It
//! is what gives a purpose to the most common building of the game.

use crate::balance as bal;
use crate::creatures::state;
use crate::data::*;
use crate::events::{Event, Origin};
use crate::js;
use crate::systems::genetics::{can_cross, child_species, child_traits, factor, max_life};
use crate::world::{Village, World};

/// Who is inside each house now. Recounted every tick.
#[derive(Clone)]
pub struct Homes {
    occupants: Vec<u16>,
    touched: Vec<u32>,
    /// (house, creature)
    inside: Vec<(u32, u32)>,
    /// (first creature, start, end) in `inside`
    groups: Vec<(u32, u32, u32)>,
}

impl Homes {
    pub fn new(tiles: usize) -> Self {
        Homes { occupants: vec![0; tiles], touched: Vec::new(), inside: Vec::new(), groups: Vec::new() }
    }

    fn clear(&mut self) {
        for t in self.touched.drain(..) {
            self.occupants[t as usize] = 0;
        }
    }

    fn add(&mut self, house: usize) {
        self.occupants[house] += 1;
        self.touched.push(house as u32);
    }

    /// How many are inside, by anchor tile.
    pub fn count(&self, house: usize) -> i32 {
        self.occupants[house] as i32
    }

    /// (house, people) with anyone counted, for the parity tool. Not in order.
    pub fn list(&self) -> Vec<(u32, u16)> {
        let mut v: Vec<_> = self.touched.iter().map(|t| (*t, self.occupants[*t as usize])).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

pub fn run(w: &mut World) {
    let World { homes, creatures: c, .. } = w;
    homes.clear();
    for i in 0..c.limit() {
        if c.alive[i] != 0 && c.shelter[i] >= 0 {
            homes.add(c.shelter[i] as usize);
        }
    }

    let mut inside = std::mem::take(&mut w.homes.inside);
    inside.clear();
    for i in 0..w.creatures.limit() {
        let c = &mut w.creatures;
        if c.alive[i] == 0 || c.shelter[i] < 0 {
            continue;
        }
        let house = c.shelter[i] as usize;
        // the house may have fallen with the person inside
        if w.grid.building[house] == 0 {
            leave(w, i);
            continue;
        }
        c.shelter_time[i] -= 1.0;
        if c.shelter_time[i] <= 0.0 {
            leave(w, i);
            continue;
        }
        inside.push((house as u32, i as u32));
    }

    // One group per house, in the order of whoever is found first.
    inside.sort_unstable();
    let mut groups = std::mem::take(&mut w.homes.groups);
    groups.clear();
    let mut start = 0;
    for run in inside.chunk_by(|a, b| a.0 == b.0) {
        if run.len() >= 2 {
            groups.push((run[0].1, start, start + run.len() as u32));
        }
        start += run.len() as u32;
    }
    groups.sort_unstable();
    let mut people = std::mem::take(&mut w.scratch);
    for &(_, from, to) in &groups {
        let run = &inside[from as usize..to as usize];
        people.clear();
        people.extend(run.iter().map(|p| p.1));
        resolve_couple(w, run[0].0 as usize, &mut people);
    }
    w.scratch = people;
    w.homes.inside = inside;
    w.homes.groups = groups;
}

/// Two adults in the same house: someone is born. They do not have to be of the same people, only of two
/// that tolerate each other. Whoever is beautiful is considered first: the only place where a trait changes
/// who does something and not how much.
fn resolve_couple(w: &mut World, house: usize, inside: &mut [u32]) {
    {
        let c = &w.creatures;
        let beauty = |i: u32| factor(c.traits[i as usize], Field::Beauty);
        inside.sort_by(|x, y| beauty(*y).total_cmp(&beauty(*x)));
    }
    for a in 0..inside.len() {
        let i = inside[a] as usize;
        if w.creatures.child_wait[i] > 0.0 {
            continue;
        }
        for &mate in &inside[a + 1..] {
            let j = mate as usize;
            let c = &w.creatures;
            let (father, mother) = (c.species[i] as usize, c.species[j] as usize);
            if !can_cross(father, mother) || c.child_wait[j] > 0.0 {
                continue;
            }
            let village = c.village[i];
            let Some(v) = w.active_village(village as i32) else { return };
            if v.population >= v.capacity || c.count() as f64 >= c.capacity as f64 * 0.95 {
                return;
            }

            let [min, max] = SPECIES[father].litter;
            for _ in 0..w.rng.int_range(min, max) {
                // redone per child: from a hybrid and a pure one each child may take a different side
                let species = child_species(&mut w.rng, father, mother);
                let (hx, hy) = w.grid.xy(house);
                let x = hx as f64 + w.rng.range(0.0, 1.5);
                let y = hy as f64 + w.rng.range(0.0, 1.5);
                let Some(child) = w.spawn(species, x, y, 0.0, Origin::House) else { break };
                let c = &mut w.creatures;
                c.village[child] = village;
                c.realm[child] = c.realm[i];
                // The lineage passes here, and it is what makes the succession exist. With one parent without
                // a family the child takes the other's; with none, it founds one.
                let family = if c.family[i] >= 0 { c.family[i] } else { c.family[j] };
                if family >= 0 {
                    c.family[child] = family;
                } else {
                    let new = w.new_family() as i16;
                    let c = &mut w.creatures;
                    c.family[child] = new;
                    c.family[i] = new;
                    c.family[j] = new;
                }
                let c = &mut w.creatures;
                c.clan[child] = if c.clan[i] >= 0 { c.clan[i] } else { c.clan[j] };
                c.loyalty[child] = ((c.loyalty[i] as f64 + c.loyalty[j] as f64) / 2.0) as f32;
                // `spawn` drew traits without parents; the real inheritance goes over them
                let traits = child_traits(c, &mut w.rng, species, Some(i), Some(j));
                c.traits[child] = traits;
                let rare = traits & MASK_RARE;
                if rare != 0 {
                    w.emit(Event::Prodigy { id: child, species, trait_id: rare.ilog2() as usize });
                }
                let c = &mut w.creatures;
                c.life[child] = max_life(c, child) as f32;
                c.longevity[child] = (c.longevity[child] as f64 * factor(traits, Field::Longevity)) as f32;
                c.child_wait[child] = (c.child_wait[child] as f64 * factor(traits, Field::ChildWait)) as f32;
                // only when the child itself is of a mixed people: a line going back to one side is not news
                if SP_HYBRID[species] == 1 {
                    w.emit(Event::HybridBorn { id: child, species, father, mother });
                }
                w.villages[village as usize].population += 1;
            }

            // the wait is each one's own: the fertile come back sooner
            let c = &mut w.creatures;
            for (p, species) in [(i, father), (j, mother)] {
                c.child_wait[p] = (SP_CHILD_WAIT[species] as f64 * factor(c.traits[p], Field::ChildWait)) as f32;
            }
            leave(w, i);
            leave(w, j);
            return;
        }
    }
}

/// Puts the person back on the street, at the door.
pub fn leave(w: &mut World, i: usize) {
    let World { creatures: c, grid: g, homes, .. } = w;
    let house = c.shelter[i];
    c.shelter[i] = -1;
    c.shelter_time[i] = 0.0;
    if house >= 0 {
        let house = house as usize;
        // gives the place back at once, or the house refuses someone who already fits
        homes.occupants[house] = homes.occupants[house].saturating_sub(1);
        let depth = match g.building[house] {
            0 => 1,
            b => BD_FOOTPRINT[(b as usize - 1) * 2 + 1],
        };
        let (x, y) = g.xy(house);
        c.x[i] = (x as f64 + 0.5) as f32;
        c.y[i] = (g.height as f64 - 0.01).min(y as f64 + depth as f64 + 0.2) as f32;
    }
    c.state[i] = state::WANDERING;
    c.dest_x[i] = -1;
}

/// Goes into the house, if there is still room.
pub fn enter(w: &mut World, i: usize, house: usize) -> bool {
    if room_in(w, house) <= 0 {
        return false;
    }
    let c = &mut w.creatures;
    c.shelter[i] = house as i32;
    c.shelter_time[i] = bal::TIME_INDOORS as f32;
    c.state[i] = state::SLEEPING;
    c.dest_x[i] = -1;
    c.target[i] = -1;
    w.homes.add(house);
    true
}

pub fn room_in(w: &World, house: usize) -> i32 {
    let b = w.grid.building[house] as usize;
    if b == 0 || BD_BEDS[b - 1] == 0 {
        return 0;
    }
    // how many sleep inside also depends on the material: a straw hut is smaller
    let beds = js::round(BD_BEDS[b - 1] as f64 * material_factor(w.grid.finish[house])).max(1.0);
    beds as i32 - w.homes.count(house)
}

/// The nearest house with room. Reads the list the village keeps instead of drawing points: a house is 2×2
/// and only the anchor answers for it, so three out of four hits were lost.
pub fn find_house(w: &World, v: &Village, reach: f64, x: f64, y: f64) -> Option<usize> {
    let limit = reach * reach;
    let mut best = None;
    let mut best_d = f64::INFINITY;
    for &i in &v.house_tiles {
        if w.grid.village[i] as i32 != v.id as i32 || room_in(w, i) <= 0 {
            continue;
        }
        let (hx, hy) = w.grid.xy(i);
        let (dx, dy) = (hx as f64 - x, hy as f64 - y);
        let d = dx * dx + dy * dy;
        if d > limit || d >= best_d {
            continue;
        }
        best = Some(i);
        best_d = d;
    }
    best
}

pub fn at_door(w: &World, i: usize, house: usize) -> bool {
    let b = w.grid.building[house] as usize;
    if b == 0 {
        return false;
    }
    let (width, depth) = (BD_FOOTPRINT[(b - 1) * 2] as f64, BD_FOOTPRINT[(b - 1) * 2 + 1] as f64);
    let (hx, hy) = w.grid.xy(house);
    let dx = w.creatures.x[i] as f64 - (hx as f64 + width / 2.0);
    let dy = w.creatures.y[i] as f64 - (hy as f64 + depth / 2.0);
    dx * dx + dy * dy < (width + depth) * 0.8
}
