//! The life of the village: arrivals, consumption, works, territory, growth, colonies and siege.

use crate::balance as bal;
use crate::commands::focus;
use crate::creatures::{MARK_SOLDIER, state};
use crate::data::*;
use crate::events::{Event, Origin};
use crate::grid::Grid;
use crate::js;
use crate::systems::bonds;
use crate::systems::culture::change_flag;
use crate::systems::genetics::{can_cross, factor};
use crate::systems::knowledge::best_material;
use crate::systems::paths::can_step;
use crate::systems::politics::seat_chiefs;
use crate::systems::professions::{BUILDER, is_material_of};
use crate::systems::seasons::{SUMMER, WINTER, by_season, season_of, snowed};
use crate::systems::urbanism::{
    building_anchor, find_lot, knock_down, link_to_streets, open_plaza, pave, raise, sow_around, village_reach,
};
use crate::systems::walls;
use crate::world::{GRUDGE_MAX, GRUDGE_PER_TERRITORY, Village, World, largest, territory_limit};

/// Every how many ticks a village is managed.
pub const MANAGEMENT_INTERVAL: i64 = 10;

/// People arriving home: they deliver what they gathered and eat from the stock.
///
/// Every tick, since a worker standing at the door of the granary looks odd.
pub fn residents(w: &mut World) {
    let World { creatures: c, villages, .. } = w;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || SP_CIVILIZED[c.species[i] as usize] == 0 || c.state[i] != state::RETURNING {
            continue;
        }
        let home = usize::try_from(c.village[i]).ok().and_then(|v| villages.get_mut(v)).filter(|v| v.active);
        let Some(v) = home else {
            c.state[i] = state::WANDERING;
            c.village[i] = -1;
            continue;
        };
        let dx = v.x as f64 + 0.5 - c.x[i] as f64;
        let dy = v.y as f64 + 0.5 - c.y[i] as f64;
        // The granary serves whoever reached the village, not whoever stepped on the exact tile of the plaza.
        // With two tiles of tolerance the hungry worker walked past its own warehouse and starved.
        if dx * dx + dy * dy > bal::GRANARY_REACH * bal::GRANARY_REACH {
            continue;
        }

        if c.load[i] > 0.0 {
            let m = c.load_material[i] as usize;
            // Two things multiply the effort: the production building and the ground around, measured when the
            // village was founded. It is what makes the choice of the place matter.
            let mut yielded = c.load[i] as f64;
            if m == material::WOOD {
                let mill = building::SAWMILL;
                yielded *= (1.0 + bonus_of(v, mill, BUILDINGS[mill].wood_bonus)) * v.wood_bonus;
            } else if m != material::FOOD {
                let mine = building::MINE;
                yielded *= (1.0 + bonus_of(v, mine, BUILDINGS[mine].ore_bonus)) * v.stone_bonus;
            }
            // the material of its own profession comes in greater amount, and each load teaches
            if is_material_of(c.profession(i), m) {
                yielded *= 1.0 + c.skill[i] as f64 * bal::SKILL_BONUS;
                c.skill[i] = 1f64.min(c.skill[i] as f64 + bal::SKILL_PER_LOAD) as f32;
            }
            // what does not fit in the granary is lost: it is what gives a reason to build another
            v.stock[m] = v.cap_of(m).min(v.stock[m] + yielded);
            // Work delivered is money in the pocket: the source of the fortune that decides who governs.
            let wage = yielded * bal::WAGE_PER_LOAD * factor(c.traits[i], Field::Gold);
            c.wealth[i] = (c.wealth[i] as f64 + wage) as f32;
            c.load[i] = 0.0;
            v.morale = 100f64.min(v.morale + 0.4);
        }
        if c.hunger[i] > 20.0 && v.stock[material::FOOD] > 2.0 {
            let eaten = v.stock[material::FOOD].min(c.hunger[i] as f64);
            v.stock[material::FOOD] -= eaten;
            c.hunger[i] = (c.hunger[i] as f64 - eaten) as f32;
        }
        c.state[i] = state::WANDERING;
        c.dest_x[i] = -1;
    }
}

pub fn villages(w: &mut World) {
    // the colonies founded along the way are managed in the same pass
    let mut id = 0;
    while id < w.villages.len() {
        if w.villages[id].active {
            manage(w, id);
        }
        id += 1;
    }
    if w.tick % bal::HOMELESS_INTERVAL == 0 {
        shelter_homeless(w);
    }
    update_realms(w);
}

/// Whoever lost the village looks for another: first one of the same flag, then any near that is not an enemy.
/// Without it the survivors of a fallen village wandered around its ruins until they starved.
fn shelter_homeless(w: &mut World) {
    for i in 0..w.creatures.limit() {
        let c = &w.creatures;
        if c.alive[i] == 0 || SP_CIVILIZED[c.species[i] as usize] == 0 || c.village[i] >= 0 {
            continue;
        }
        let (x, y, realm, species) = (c.x[i] as f64, c.y[i] as f64, c.realm[i] as i32, c.species[i] as usize);
        let takes = |v: &Village| (v.population as f64) < bal::LEVEL_CAP[v.level as usize];
        let new = w.nearest_village(x, y, bal::HOMELESS_RANGE, |v| v.realm == realm && takes(v)).or_else(|| {
            w.nearest_village(x, y, bal::HOMELESS_RANGE, |v| {
                takes(v)
                    && !w.at_war(realm, v.realm)
                    && (v.species == species || can_cross(v.species, species))
            })
        });
        let Some(new) = new else { continue };
        let v = &mut w.villages[new];
        v.population += 1;
        let (vx, vy, realm) = (v.x, v.y, v.realm);
        let c = &mut w.creatures;
        c.village[i] = new as i16;
        c.realm[i] = realm as i16;
        c.target[i] = -1;
        c.dest_x[i] = vx as i16;
        c.dest_y[i] = vy as i16;
        c.state[i] = state::RETURNING;
    }
}

fn manage(w: &mut World, id: usize) {
    let step = MANAGEMENT_INTERVAL as f64;
    let v = &mut w.villages[id];

    // the builders hurry the next work, down to half of the wait
    if v.works_wait > 0.0 {
        v.works_wait -= step * 2f64.min(1.0 + v.professions[BUILDER as usize] as f64 * bal::HASTE_PER_BUILDER);
    }

    // 1. consumption
    v.stock[material::FOOD] -= v.population as f64 * bal::VILLAGE_CONSUMPTION * step;
    if v.stock[material::FOOD] < 0.0 {
        v.stock[material::FOOD] = 0.0;
        v.morale -= 0.8;
        let c = &mut w.creatures;
        for i in 0..c.limit() {
            if c.alive[i] != 0 && c.village[i] as i32 == id as i32 {
                c.hunger[i] = (c.hunger[i] as f64 + bal::FAMINE_HUNGER * step) as f32;
            }
        }
    } else {
        let faith = v.buildings[building::TEMPLE].min(BD_MAX[building::TEMPLE]) as f64
            * BUILDINGS[building::TEMPLE].morale.unwrap_or(0.0);
        v.morale = 100f64.min(v.morale + 0.15 + faith * 0.1);
    }

    // 2. the farms: the only thing a village makes on its own, everything else is brought by workers
    let harvest =
        count_farms(&w.grid, &w.villages[id]) as f64 * bal::FARM_INCOME * farm_yield(w, &w.villages[id]) * step;
    let v = &mut w.villages[id];
    v.stock[material::FOOD] = v.stock_cap.min(v.stock[material::FOOD] + harvest);

    // 3. territory
    expand(w, id);

    // 4. works
    if w.villages[id].works_wait <= 0.0 && build_something(w, id) {
        let v = &mut w.villages[id];
        v.works_wait = if v.focus == focus::WORKS { bal::WORKS_WAIT * 0.5 } else { bal::WORKS_WAIT };
        w.recompute_capacity(id);
    }

    // 5. Growth and level. Most people are born in the houses, and a trickle comes from outside. With only
    // the houses everything stalled: no house, no children, and nobody to raise a house.
    let v = &w.villages[id];
    // The arrivals fade as the village raises houses: with a fixed chance every change that made the world
    // richer inflated both ways and the house lost its lead.
    let arrivals = (bal::IMMIGRATION * SP_NATALITY[v.species] as f64)
        / (1.0 + v.houses as f64 * bal::IMMIGRATION_FADES_PER_HOUSE);
    if v.stock[material::FOOD] > bal::FOOD_PER_BIRTH
        && v.population < v.capacity
        // the ceiling of the world holds for everyone, or the civilized filled the pool on their own
        && (w.creatures.count() as f64) < w.creatures.capacity as f64 * 0.92
        && w.rng.chance(arrivals)
    {
        welcome(w, id);
    }

    let v = &mut w.villages[id];
    let next = v.level as usize + 1;
    if next < bal::LEVEL_UP_FOOD.len()
        && v.population as f64 >= bal::LEVEL_UP_POPULATION[next]
        && v.stock[material::FOOD] >= bal::LEVEL_UP_FOOD[next]
    {
        v.level = next as i32;
        v.radius = bal::LEVEL_RADIUS[next.min(bal::LEVEL_RADIUS.len() - 1)];
        v.morale = 100f64.min(v.morale + 10.0);
        w.emit(Event::VillageGrew { village: id, level: next as i32 });
        bonds::open_road(w, id);
    }

    // 6. Colonies. A full village is the main trigger: with no room where it is, the way is to found another.
    let v = &w.villages[id];
    let no_room = v.territory as f64 >= v.territory_limit as f64 * 0.82;
    if v.population as f64 >= bal::COLONIZE_POPULATION
        && v.stock[material::FOOD] > 120.0
        && v.stock[material::WOOD] > 40.0
        && w.rng.chance(if no_room { bal::COLONIZE_CHANCE_FULL } else { bal::COLONIZE_CHANCE })
    {
        colonize_from(w, id);
    }

    // 7. abandoned
    let v = &w.villages[id];
    if v.population <= 0 && w.tick - v.founded_at > 400 {
        w.destroy_village(id, true);
        return;
    }

    // 8. what ties it to the others
    bonds::run(w, id);
}

/// Someone from outside joins the village.
fn welcome(w: &mut World, id: usize) {
    // Not always of the people of the house: it is by this door that two peoples come to share a village, and
    // without it no mixed child would ever be born.
    let people = arriving_people(w, id);
    let (vx, vy, realm, species) = {
        let v = &w.villages[id];
        (v.x as f64, v.y as f64, v.realm, v.species)
    };
    let x = vx + w.rng.range(-1.5, 1.5);
    let y = vy + w.rng.range(-1.5, 1.5);
    let Some(new) = w.spawn(people, x, y, TICKS_PER_YEAR as f64 * 2.0, Origin::Immigration) else { return };
    w.creatures.village[new] = id as i16;
    w.creatures.realm[new] = realm as i16;
    // Whoever arrives brings a surname: without a family one does not count for the succession.
    let host = family_of_the_house(w, id);
    let family = if host >= 0 && w.rng.chance(0.6) { host } else { w.new_family() as i16 };
    w.creatures.family[new] = family;
    // and a clan: part dissolves into that of whoever rules, the rest forms its own
    let ruler = w.villages[id].ruler;
    if w.rng.chance(bal::NEW_CLAN_CHANCE) || ruler < 0 {
        w.creatures.clan[new] = w.create_clan(species) as i16;
    } else if w.creatures.alive[ruler as usize] == 1 {
        w.creatures.clan[new] = w.creatures.clan[ruler as usize];
    }
    let v = &mut w.villages[id];
    v.population += 1;
    v.stock[material::FOOD] -= bal::FOOD_PER_BIRTH;
}

/// Marks the tiles around as territory of the village and of the realm, up to the limit of the level.
fn expand(w: &mut World, id: usize) {
    let v = &mut w.villages[id];
    v.territory_limit = territory_limit(v.level);
    if v.territory >= v.territory_limit {
        return;
    }
    if v.fringe.is_empty() {
        rebuild_fringe(&w.grid, v);
    }
    if v.fringe.is_empty() {
        return; // surrounded on every side
    }
    let realm = v.realm;
    let room = v.territory_limit - v.territory;
    let cap = bal::TILES_PER_EXPANSION.min(room as f64) as i32;
    let mut fringe = std::mem::take(&mut v.fringe);
    let mut gains = 0;
    let mut tries = 0;
    // Tiles taken from each realm, charged once at the end: tile by tile the grudge filled at the first step.
    let mut taken: Vec<(i32, i32)> = Vec::new();

    // The queue gathers many useless tiles (water, rock, a stronger neighbor), hence the ceiling of tries.
    while gains < cap && tries < cap * 6 && !fringe.is_empty() {
        tries += 1;
        // from a drawn position: always from the same end the village grew in a straight strip
        let i = fringe.swap_remove(w.rng.int(fringe.len()));
        if !can_take(w, id, i) {
            continue;
        }
        let owner = w.grid.village[i];
        if owner >= 0
            && let Some(other) = w.active_village_mut(owner as i32)
        {
            other.territory = (other.territory - 1).max(0);
            let theirs = other.realm;
            if theirs != realm {
                match taken.iter_mut().find(|t| t.0 == theirs) {
                    Some(t) => t.1 += 1,
                    None => taken.push((theirs, 1)),
                }
            }
        }
        let g = &mut w.grid;
        let (x, y) = g.xy(i);
        g.village[i] = id as i16;
        g.territory[i] = realm as i16;
        g.mark_dirty(x, y);
        gains += 1;
        push_neighbors(g, id, x, y, &mut fringe);
    }
    w.villages[id].fringe = fringe;
    w.villages[id].territory += gains;
    // taking the ground of a neighbor is an offense of state
    for (theirs, count) in taken {
        w.add_grudge(theirs, realm, count as f64 * GRUDGE_PER_TERRITORY);
    }
}

fn push_neighbors(g: &Grid, id: usize, x: i32, y: i32, fringe: &mut Vec<usize>) {
    for &j in g.neighbors4(x, y).as_slice() {
        if g.village[j as usize] as i32 != id as i32 && (fringe.len() as f64) < bal::FRINGE_MAX {
            fringe.push(j as usize);
        }
    }
}

fn can_take(w: &World, id: usize, i: usize) -> bool {
    let g = &w.grid;
    if i >= g.total || g.is_water(i) {
        return false;
    }
    let owner = g.village[i] as i32;
    if owner == id as i32 {
        return false;
    }
    // The ground of another village only changes hands for the stronger, or two neighbors would trade the same
    // strip forever and the border would tremble.
    let Some(other) = w.active_village(owner) else { return true };
    let v = &w.villages[id];
    other.level < v.level || other.level == v.level && other.population < v.population
}

/// Rebuilds the queue of the border from what the village holds. Dear, so only when the queue empties.
fn rebuild_fringe(g: &Grid, v: &mut Village) {
    v.fringe.clear();
    if v.territory == 0 {
        v.fringe.push(g.idx(v.x, v.y));
        return;
    }
    // the reach follows the size of what it holds, not the radius of construction
    let reach = (v.territory as f64).sqrt().ceil() as i32 + 6;
    for y in (v.y - reach).max(0)..=(v.y + reach).min(g.height as i32 - 1) {
        for x in (v.x - reach).max(0)..=(v.x + reach).min(g.width as i32 - 1) {
            if g.village[g.idx(x, y)] as i32 == v.id as i32 {
                push_neighbors(g, v.id, x, y, &mut v.fringe);
            }
        }
    }
}

/// A family that already lives in the village, drawn among the residents, for whoever arrives to marry into.
fn family_of_the_house(w: &mut World, id: usize) -> i16 {
    let World { creatures: c, rng, .. } = w;
    let mut seen = 0;
    let mut chosen = -1;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.village[i] as i32 != id as i32 || c.family[i] < 0 {
            continue;
        }
        seen += 1;
        if rng.int(seen) == 0 {
            chosen = c.family[i];
        }
    }
    chosen
}

/// Chooses what the village needs and raises it, if there is material and room.
fn build_something(w: &mut World, id: usize) -> bool {
    use building::*;
    let v = &w.villages[id];
    let realm = usize::try_from(v.realm).ok().and_then(|r| w.realms.get(r));
    let at_war = realm.is_some_and(|r| r.active && !r.wars.is_empty());
    let has = |kind: usize| v.buildings[kind];
    let fits = |kind: usize| v.buildings[kind] < BD_MAX[kind];
    let food = v.stock[material::FOOD];
    let people = v.population as f64;
    let level = v.level;

    // Farms want a mill in their middle. Until there is one the village plants a handful of loose fields; from
    // then on every new field is born around a mill.
    let no_mill = v.mill_tiles.is_empty();
    let fields = if no_mill { bal::FARMS_WITHOUT_MILL } else { v.mill_tiles.len() as f64 * bal::FARMS_PER_MILL };
    let too_many_fields = has(FARM) as f64 >= fields;
    // the best material the technology of the realm reaches
    let material = best_material(realm);
    let shelter_known = w.realm_knows_tech(v.realm, tech::SHELTER as i32);

    // drawn even when nobody is at war, exactly as the queue always did
    let defends = at_war && level >= 2 && w.rng.chance(0.55);
    let defense = if w.rng.chance(0.75) { WALL } else { TOWER };
    let v = &w.villages[id];
    // a rich town closes itself in walls in time of peace too
    let walled = level >= 3
        && v.stock[material::STONE] > if at_war { 30.0 } else { 80.0 }
        && walls::missing(&w.grid, v, defense).is_some();

    // The wishes of the village, from the most urgent to the most dispensable. A list and not a ladder: the
    // ladder pushed the buildings of a city so far that they were never raised.
    let queue = [
        // survival
        (too_many_fields && level >= 2, WINDMILL),
        (food < people * 8.0 && !too_many_fields, FARM),
        // The campfire is the home of whoever has not discovered the shelter: without any home a tribal people
        // has no children and the world stalls at the start.
        (!shelter_known && (has(CAMPFIRE) * BD_BEDS[CAMPFIRE] as i32) < v.population + 2, CAMPFIRE),
        // a house is where the children are born: built as soon as a bed is missing
        ((v.houses * BD_BEDS[HOUSE] as i32) < v.population + 4, HOUSE),
        (v.population >= v.capacity - 2, HOUSE),
        // Early, and not with the landmarks: the dearest work a small village tries, in the middle of the queue
        // it lost the wood to a house every time.
        (level >= 2 && has(PORT) == 0, PORT),
        // The first market, and only it, goes up in the queue: without a market no caravan leaves. Lower down it
        // came at the end of the history of the world, and the coin was discovered for nothing.
        (level >= 3 && has(MARKET) == 0, MARKET),
        (food > v.stock_cap * 0.75 && has(GRANARY) < 4, GRANARY),
        // war at the door changes everything
        (at_war && level >= 2 && has(FORGE) == 0, FORGE),
        (defends && walled, defense),
        // the will of the player
        (v.focus == focus::ARMY && level >= 2 && has(BARRACKS) == 0, BARRACKS),
        (v.focus == focus::FOOD && level >= 2 && no_mill, WINDMILL),
        (v.focus == focus::FOOD && food < v.stock_cap * 0.8 && !too_many_fields, FARM),
        // comfort and production
        (level >= 2 && fits(WELL), WELL),
        (level >= 2 && fits(WINDMILL), WINDMILL),
        (level >= 2 && fits(TAVERN), TAVERN),
        (level >= 2 && fits(SAWMILL), SAWMILL),
        (level >= 2 && fits(MINE), MINE),
        (level >= 2 && fits(FORGE), FORGE),
        // the landmarks of the city
        (level >= 2 && has(TOWN_HALL) == 0, TOWN_HALL),
        (level >= 3 && fits(MARKET), MARKET),
        (level >= 3 && fits(BARRACKS), BARRACKS),
        (level >= 3 && has(LIBRARY) == 0, LIBRARY),
        (level >= 3 && has(CASTLE) == 0 && !at_war, CASTLE),
        (level >= 3 && fits(TEMPLE), TEMPLE),
        (level >= 4 && has(BANK) == 0, BANK),
        (walled, defense),
        // nothing urgent: more houses, more farms
        (v.population > v.houses * 3, HOUSE),
        (!too_many_fields, FARM),
        (true, HOUSE),
    ];

    // A weighted draw, not a cascade: stopping at the first payable wish, the fifth line was reached once in
    // four hundred and the twentieth never. And paying is part of being a candidate: choosing a dear work with
    // no material made the village spend the whole cycle without building anything.
    let mut candidates = [(0usize, 0f64); 32];
    let mut n = 0;
    let mut sum = 0.0;
    let mut weight = 1.0;
    for (wanted, kind) in queue {
        if !wanted
            || BUILDINGS[kind].min_level > level
            || !w.realm_knows_tech(v.realm, BD_TECH[kind] as i32)
            || material < BD_MIN_MATERIAL[kind]
            || v.stock[material::WOOD] < cost_in_wood(kind, material)
            || v.stock[material::STONE] < cost_in_stone(kind, material)
        {
            continue;
        }
        candidates[n] = (kind, weight);
        n += 1;
        sum += weight;
        weight *= bal::QUEUE_DECAY;
    }
    let candidates = &candidates[..n];
    let Some(&(mut choice, _)) = candidates.last() else { return false };
    let mut draw = w.rng.f() * sum;
    for &(kind, weight) in candidates {
        draw -= weight;
        if draw <= 0.0 {
            choice = kind;
            break;
        }
    }

    let Some(tile) = find_lot(w, id, choice) else { return false };
    // the best the realm masters, never below what the building itself asks
    let material = material.max(BD_MIN_MATERIAL[choice]);
    raise(w, id, tile, choice, material);
    if choice == WALL {
        walls::extend(w, id, material);
    }
    // every work is born linked to the streets: it is what turns scattered roofs into a town
    let center = (w.villages[id].x, w.villages[id].y);
    open_plaza(&mut w.grid, center);
    link_to_streets(&mut w.grid, center, tile, choice);
    if let Some(radius) = BUILDINGS[choice].sows_around.filter(|r| *r != 0) {
        sow_around(w, id, tile, radius);
    }
    let v = &mut w.villages[id];
    v.stock[material::WOOD] -= cost_in_wood(choice, material);
    v.stock[material::STONE] -= cost_in_stone(choice, material);
    true
}

/// Better material costs more stone and less wood: a wall of masonry spends stonework where a plank one would
/// spend beams.
pub fn cost_in_wood(kind: usize, material: u8) -> f64 {
    BUILDINGS[kind].wood_cost * BUILD_MATERIALS[material as usize].wood_cost
}

pub fn cost_in_stone(kind: usize, material: u8) -> f64 {
    BUILDINGS[kind].stone_cost * BUILD_MATERIALS[material as usize].stone_cost
}

/// The bonus of a kind of building, up to the useful maximum: a hundred sawmills are not a hundred times more
/// wood.
pub fn bonus_of(v: &Village, kind: usize, each: Option<f64>) -> f64 {
    let count = v.buildings[kind].min(BD_MAX[kind]);
    if count <= 0 { 0.0 } else { each.unwrap_or(0.0) * count as f64 }
}

pub fn has_market(v: &Village) -> bool {
    v.buildings[building::MARKET] > 0
}

/// The people of whoever arrives next. Nearly always that of the village; now and then of a realm it knows, is
/// not at war with and tolerates enough to marry. Mixing becomes a consequence of history.
fn arriving_people(w: &mut World, id: usize) -> usize {
    let (species, realm) = (w.villages[id].species, w.villages[id].realm);
    if !w.rng.chance(bal::FOREIGN_IMMIGRANT) {
        return species;
    }
    let candidates: Vec<usize> = w
        .realms
        .iter()
        .filter(|r| {
            r.active
                && r.species != species
                && w.knows(realm, r.id as i32)
                && !w.at_war(realm, r.id as i32)
                && can_cross(species, r.species)
        })
        .map(|r| r.species)
        .collect();
    if candidates.is_empty() { species } else { candidates[w.rng.int(candidates.len())] }
}

/// How much the farms yield now, over the normal. The season rules, the snow takes a piece more, and each well
/// gives some back: with at least one the drought of the summer does not bite.
pub fn farm_yield(w: &World, v: &Village) -> f64 {
    let season = season_of(w.tick);
    let wells = v.buildings[building::WELL].min(BD_MAX[building::WELL]);
    let mut f = by_season(w.tick, &bal::SEASON_FARMING);
    if season == SUMMER && wells > 0 {
        f = f.max(1.0);
    }
    if season == WINTER && snowed(w, w.grid.idx(v.x, v.y)) {
        f *= bal::FARMING_IN_SNOW;
    }
    f * (1.0 + wells as f64 * bal::WELL_IRRIGATION)
}

fn count_farms(g: &Grid, v: &Village) -> i32 {
    let r = village_reach(v);
    let (x0, x1) = ((v.x - r).max(0), (v.x + r).min(g.width as i32 - 1));
    let mut n = 0;
    for y in (v.y - r).max(0)..=(v.y + r).min(g.height as i32 - 1) {
        if x0 > x1 {
            break;
        }
        let row = g.idx(x0, y)..g.idx(x1, y) + 1;
        n += g.building[row.clone()]
            .iter()
            .zip(&g.village[row])
            .filter(|(b, owner)| **b as usize == building::FARM + 1 && **owner as i32 == v.id as i32)
            .count() as i32;
    }
    n
}

/// The ground one can reach on foot from a place, within the distance a colony may be founded at.
struct Reach {
    x0: i32,
    y0: i32,
    side: i32,
    seen: Vec<bool>,
}

impl Reach {
    fn from(g: &Grid, x: i32, y: i32) -> Self {
        let radius = (bal::VILLAGE_DISTANCE * 2.4) as i32 + 12;
        let side = radius * 2 + 1;
        let mut r = Reach { x0: x - radius, y0: y - radius, side, seen: vec![false; (side * side) as usize] };
        let mut open = vec![(x, y)];
        while let Some((x, y)) = open.pop() {
            for &j in g.neighbors4(x, y).as_slice() {
                let j = j as usize;
                let (nx, ny) = g.xy(j);
                let Some(k) = r.at(nx, ny) else { continue };
                if !r.seen[k] && can_step(g, 0, j) {
                    r.seen[k] = true;
                    open.push((nx, ny));
                }
            }
        }
        r
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.side && y < self.side).then(|| (y * self.side + x) as usize)
    }

    fn has(&self, x: i32, y: i32) -> bool {
        self.at(x, y).is_some_and(|k| self.seen[k])
    }
}

/// Sends a group to found a new village some distance away. The player may order it too.
pub fn colonize_from(w: &mut World, mother: usize) {
    let (mx, my, realm, species) = {
        let v = &w.villages[mother];
        (v.x as f64, v.y as f64, v.realm, v.species)
    };
    let def = &SPECIES[species];
    let preferred = def.people.as_ref().map_or(def.biomes, |p| p.prefers_biomes);

    let mut best = None;
    let mut best_score = 0.5;
    // only where one can walk to: settlers sent across the water starved at the beach
    let mut on_foot: Option<Reach> = None;
    for _ in 0..260 {
        let angle = w.rng.f() * std::f64::consts::PI * 2.0;
        let d = w.rng.range(bal::VILLAGE_DISTANCE, bal::VILLAGE_DISTANCE * 2.4);
        let x = js::round(mx + js::cos(angle) * d) as i32;
        let y = js::round(my + js::sin(angle) * d) as i32;
        let g = &w.grid;
        if x < 2 || y < 2 || x >= g.width as i32 - 2 || y >= g.height as i32 - 2 {
            continue;
        }
        let i = g.idx(x, y);
        let habitable = BIOME_HABITABLE[g.biome[i] as usize] as f64;
        if !g.is_land(i) || g.is_mountain(i) || habitable <= 0.1 {
            continue;
        }
        if w.nearest_village(x as f64, y as f64, bal::VILLAGE_DISTANCE, |_| true).is_some() {
            continue;
        }
        // Nobody's ground, and not only far from villages: a colony inside the territory of another is born
        // with nothing to hold and never raises its first house.
        if g.village[i] != -1 {
            continue;
        }
        let mut score = habitable;
        if preferred.contains(&(g.biome[i] as usize)) {
            score += 1.2;
        }
        score += w.rng.f() * 0.4;
        if score > best_score && on_foot.get_or_insert_with(|| Reach::from(g, mx as i32, my as i32)).has(x, y) {
            best_score = score;
            best = Some((x, y));
        }
    }
    let Some((x, y)) = best else { return };

    let name = names::village(&mut w.rng, species);
    let new = w.create_village(realm, species, x, y, name);
    pave(&mut w.grid, x, y);
    w.villages[new].stock[material::FOOD] = 30.0;
    w.villages[new].stock[material::WOOD] = 20.0;
    w.villages[mother].stock[material::FOOD] -= 60.0;
    w.villages[mother].stock[material::WOOD] -= 30.0;

    let quota = 2f64.max((w.villages[mother].population as f64 * 0.25).floor()) as i32;
    // Whoever leaves is often who no longer felt at home: part of the colonies is born with its own clan, the
    // seed of a province that one day secedes.
    let clan = if w.rng.chance(bal::NEW_CLAN_CHANCE) { w.create_clan(species) as i16 } else { -1 };
    let World { creatures: c, villages, .. } = w;
    let mut sent = 0;
    for i in 0..c.limit() {
        if sent >= quota {
            break;
        }
        if c.alive[i] == 0 || c.village[i] as i32 != mother as i32 {
            continue;
        }
        c.village[i] = new as i16;
        if clan >= 0 {
            c.clan[i] = clan;
        }
        c.dest_x[i] = x as i16;
        c.dest_y[i] = y as i16;
        c.state[i] = state::RETURNING;
        villages[mother].population -= 1;
        villages[new].population += 1;
        sent += 1;
    }
    seat_chiefs(w, new);
}

/// Recounts the population of the realms and hands out the soldiers.
fn update_realms(w: &mut World) {
    for id in 0..w.realms.len() {
        let r = &mut w.realms[id];
        if !r.active {
            continue;
        }
        r.population = 0;
        r.territory = 0;
        for &v in &r.villages {
            if let Some(v) = w.villages.get(v).filter(|v| v.active) {
                r.population += v.population;
                r.territory += v.territory;
            }
        }
        if r.villages.is_empty() {
            w.extinguish_realm(id);
        }
    }

    // soldiers only exist while there is war
    let fighting: Vec<bool> = w.realms.iter().map(|r| r.active && !r.wars.is_empty()).collect();
    let World { creatures: c, villages, clans, .. } = w;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || SP_CIVILIZED[c.species[i] as usize] == 0 {
            continue;
        }
        let realm = c.realm[i];
        if realm >= 0 && fighting.get(realm as usize) == Some(&true) {
            // a stable slice: always the same indexes become soldiers
            let v = usize::try_from(c.village[i]).ok().and_then(|v| villages.get(v));
            let mut slice = if v.is_some_and(|v| v.focus == focus::ARMY) {
                bal::SOLDIER_FRACTION_TOTAL_WAR
            } else {
                bal::SOLDIER_FRACTION
            };
            // a warrior clan sends nearly everyone to the front, one of farmers nearly nobody
            if let Some(clan) = usize::try_from(c.clan[i]).ok().and_then(|k| clans.get(k)) {
                slice *= 1.0 + (clan.martial - 0.5) * bal::CLAN_WEIGHT_ON_ARMY;
            }
            if (i % 100) as f64 / 100.0 < slice {
                c.marks[i] |= MARK_SOLDIER;
            }
        } else {
            c.marks[i] &= !MARK_SOLDIER;
        }
    }
}

/// Enemy soldiers bring down what they find ahead, and whoever holds the plaza takes the village.
pub fn siege(w: &mut World) {
    for i in 0..w.creatures.limit() {
        let c = &w.creatures;
        if c.alive[i] == 0 || c.marks[i] & MARK_SOLDIER == 0 || c.realm[i] < 0 {
            continue;
        }
        let mine = c.realm[i] as i32;
        let (tx, ty) = c.tile(i);
        let g = &w.grid;
        if !g.inside(tx, ty) {
            continue;
        }
        let Some(target) = building_anchor(g, g.idx(tx, ty)) else { continue };
        let kind = g.building[target] as usize - 1;
        let owner = g.village[target] as i32;
        let Some(v) = w.active_village(owner) else { continue };
        let theirs = v.realm;
        if theirs == mine || !w.at_war(mine, theirs) {
            continue;
        }
        let owner = owner as usize;

        let hardness = BD_RESISTANCE[kind] as f64 * material_factor(g.finish[target]);
        if w.rng.chance(24.0 / (hardness + 24.0)) {
            knock_down(&mut w.grid, target, kind != building::RUIN);
            w.villages[owner].morale -= 3.0;
            w.recompute_capacity(owner);
        }
    }
    occupy(w);
}

/// The strength around the plaza of a village at war.
#[derive(Clone, Default)]
struct Siege {
    defense: f64,
    /// Soldiers of each realm at war with it.
    attack: Vec<(i32, f64)>,
}

/// Whoever holds the plaza of the enemy with more people than it has to defend it wears down its will, and it
/// falls: the village changes flag with whoever lives there. Before this only an empty village could be taken, and
/// no war ever moved a border.
fn occupy(w: &mut World) {
    let besieged: Vec<usize> = w
        .villages
        .iter()
        .filter(|v| v.active && w.active_realm(v.realm).is_some_and(|r| !r.wars.is_empty()))
        .map(|v| v.id)
        .collect();
    let mut sieges = vec![Siege::default(); besieged.len()];
    let c = &w.creatures;
    for i in 0..c.limit() {
        if c.alive[i] == 0 || c.realm[i] < 0 || SP_CIVILIZED[c.species[i] as usize] == 0 {
            continue;
        }
        let soldier = c.marks[i] & MARK_SOLDIER != 0;
        let realm = c.realm[i] as i32;
        for (s, &id) in sieges.iter_mut().zip(&besieged) {
            let v = &w.villages[id];
            let (dx, dy) = (c.x[i] as f64 - v.x as f64, c.y[i] as f64 - v.y as f64);
            if dx * dx + dy * dy > bal::SIEGE_RANGE * bal::SIEGE_RANGE {
                continue;
            }
            if realm == v.realm {
                s.defense += if soldier { 1.0 } else { bal::CIVILIAN_DEFENDS };
            } else if soldier && w.at_war(realm, v.realm) {
                match s.attack.iter_mut().find(|a| a.0 == realm) {
                    Some(a) => a.1 += 1.0,
                    None => s.attack.push((realm, 1.0)),
                }
            }
        }
    }
    for (s, id) in sieges.iter().zip(besieged) {
        let total: f64 = s.attack.iter().map(|a| a.1).sum();
        // the realm with the most soldiers there takes the prize
        let Some(first) = s.attack.iter().copied().reduce(|a, b| if b.1 > a.1 { b } else { a }) else { continue };
        if total < bal::SIEGE_MIN || total < s.defense * bal::SIEGE_ADVANTAGE {
            continue;
        }
        let v = &mut w.villages[id];
        v.morale -= bal::SIEGE_WEARS * (total / s.defense.max(1.0)).min(3.0);
        if v.morale <= 0.0 {
            conquer(w, id, first.0);
        }
    }
}

/// Hands a village over to another realm, with whoever lives there.
pub fn change_owner(w: &mut World, id: usize, to: i32, loyalty: f32) {
    if let Some(old) = usize::try_from(w.villages[id].realm).ok().and_then(|r| w.realms.get_mut(r)) {
        old.villages.retain(|v| *v != id);
        if old.capital == id as i32 {
            old.capital = largest(&w.villages, &old.villages);
        }
    }
    w.realms[to as usize].villages.push(id);
    let v = &mut w.villages[id];
    v.realm = to;
    v.ruler = -1;
    change_flag(w, &[id], to as usize, loyalty);
}

fn conquer(w: &mut World, id: usize, winner: i32) {
    let loser = w.villages[id].realm;
    if w.active_realm(winner).is_none() {
        return;
    }
    change_owner(w, id, winner, bal::CONQUERED_LOYALTY);
    w.villages[id].morale = bal::CONQUERED_MORALE;
    w.add_grudge(loser, winner, GRUDGE_MAX * 0.4);
    w.emit(Event::VillageConquered { village: id, from: loser, to: winner });
    seat_chiefs(w, id);
    if w.active_realm(loser).is_some_and(|r| r.villages.is_empty()) {
        w.extinguish_realm(loser as usize);
    }
}
