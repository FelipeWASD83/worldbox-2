//! What each creature decides to do. The movement itself is another system.
//!
//! Three short state machines: animal, monster and intelligent. Per tick only a slice of the creatures
//! decides, which is what holds the cost.

use crate::balance as bal;
use crate::creatures::{Creatures, MARK_SOLDIER, MARK_TAMED, state};
use crate::data::*;
use crate::grid::{Grid, MOUNTAIN_LEVEL, SEA_LEVEL};
use crate::js::int;
use crate::systems::gathering::{look_for, what_is_missing};
use crate::systems::genetics::{factor, max_life};
use crate::systems::housing::{at_door, enter, find_house};
use crate::systems::professions::what_to_fetch;
use crate::systems::seasons::by_season;
use crate::world::{Village, World};

pub fn run(w: &mut World) {
    if w.tick % 120 == 0 {
        // a full world thinks fewer times per second, so the cost does not climb with the population
        let wanted = w.creatures.count().div_ceil(2600);
        w.ai_slices = wanted.min(bal::AI_SLICES_MAX).max(bal::AI_SLICES);
    }
    let slices = w.ai_slices;
    let limit = w.creatures.limit();
    let mut i = w.tick as usize % slices;
    while i < limit {
        let c = &mut w.creatures;
        if c.alive[i] != 0 && c.shelter[i] < 0 {
            if c.target[i] >= 0 && c.alive[c.target[i] as usize] == 0 {
                c.target[i] = -1;
            }
            match SPECIES[c.species[i] as usize].brain {
                Brain::Animal => animal(w, i),
                Brain::Monster => monster(w, i),
                Brain::Intelligent => intelligent(w, i),
            }
        }
        i += slices;
    }
}

// ------------------------------------------------------------------------------ who counts as what

/// `table[a, b]` of the species pair tables.
#[inline(always)]
fn pair(table: &[u8], a: u8, b: u8) -> bool {
    table[a as usize * SPECIES_COUNT + b as usize] == 1
}

/// The fire and the noise of a village keep a beast off whoever is by the plaza, unless it is starving. A dozen
/// founders used to end in the belly of two bears before the first house stood.
fn guarded(w: &World, beast: usize, person: usize) -> bool {
    let c = &w.creatures;
    if SP_MONSTER[c.species[beast] as usize] == 1 || SP_CIVILIZED[c.species[beast] as usize] == 1 || c.village[person] < 0 {
        return false;
    }
    let v = &w.villages[c.village[person] as usize];
    let (dx, dy) = (c.x[person] as f64 - v.x as f64, c.y[person] as f64 - v.y as f64);
    SP_CIVILIZED[c.species[person] as usize] == 1
        && dx * dx + dy * dy <= bal::FIRE_KEEPS_OFF * bal::FIRE_KEEPS_OFF
        && c.hunger[beast] as f64 <= bal::FIRE_FEARED_BELOW
}

fn nearest_prey(w: &World, i: usize, sight: f64) -> Option<usize> {
    let c = &w.creatures;
    let mine = c.species[i];
    w.spatial.nearest(c, i, sight, |id| {
        c.alive[id] != 0
            // a tamed herd belongs to the realm: nobody of that realm hunts it
            && !(c.marks[id] & MARK_TAMED != 0 && c.realm[id] == c.realm[i])
            && pair(&SP_HUNTS, mine, c.species[id])
            && !guarded(w, i, id)
    })
}

fn nearest_mate(w: &World, i: usize, sight: f64) -> Option<usize> {
    let c = &w.creatures;
    w.spatial.nearest(c, i, sight, |id| {
        c.alive[id] != 0 && c.species[id] == c.species[i] && c.child_wait[id] <= 0.0 && is_adult(c, id)
    })
}

/// What a civilized one takes as a threat: monsters, realms at war and any beast that has it on the menu.
/// Without the last a tiger walked into the village and ate people one by one while they worked.
fn nearest_enemy(w: &World, i: usize, sight: f64) -> Option<usize> {
    let c = &w.creatures;
    let (mine, my_realm) = (c.species[i], c.realm[i]);
    w.spatial.nearest(c, i, sight, |id| {
        let species = c.species[id];
        if c.alive[id] == 0 {
            return false;
        }
        if SP_MONSTER[species as usize] == 1 || pair(&SP_HUNTS, species, mine) {
            return true;
        }
        let realm = c.realm[id];
        realm >= 0 && my_realm >= 0 && realm != my_realm && w.at_war(my_realm as i32, realm as i32)
    })
}

/// Is that enemy worth stopping life for? A beast is, when it is at arm's length or prowling the village. A
/// whole village used to run after one tiger across the map until everybody starved: the hunt had no end.
fn worth_the_trouble(w: &World, i: usize, enemy: usize, home: Option<usize>) -> bool {
    let c = &w.creatures;
    if SP_CIVILIZED[c.species[enemy] as usize] == 1 || SP_MONSTER[c.species[enemy] as usize] == 1 {
        return true;
    }
    let (ex, ey) = (c.x[enemy] as f64, c.y[enemy] as f64);
    let near = |x: f64, y: f64, d: f64| (ex - x) * (ex - x) + (ey - y) * (ey - y) <= d * d;
    let closeness = if c.target[enemy] == i as i32 { bal::BEAST_TOO_CLOSE } else { bal::BEAST_TOO_CLOSE * 0.4 };
    if near(c.x[i] as f64, c.y[i] as f64, closeness) {
        return true;
    }
    c.hunger[i] as f64 <= bal::HUNGER_DROPS_ALL
        && home.map(|v| &w.villages[v]).is_some_and(|v| near(v.x as f64, v.y as f64, bal::VILLAGE_WATCH))
}

/// What is worth attacking: only what it eats, plus people for a monster. When any aggressive beast saw
/// people as a target, boars wiped out villages without even eating them.
fn nearest_victim(w: &World, i: usize, sight: f64) -> Option<usize> {
    let c = &w.creatures;
    let mine = c.species[i];
    w.spatial.nearest(c, i, sight, |id| {
        let species = c.species[id];
        c.alive[id] != 0
            && species != mine
            && (pair(&SP_HUNTS, mine, species)
                || SP_MONSTER[mine as usize] == 1 && SP_CIVILIZED[species as usize] == 1)
            && !guarded(w, i, id)
    })
}

fn is_adult(c: &Creatures, i: usize) -> bool {
    let f = c.age[i] as f64 / c.longevity[i] as f64;
    (bal::ADULT_FRACTION..=bal::ELDER_FRACTION).contains(&f)
}

fn can_breed(c: &Creatures, i: usize) -> bool {
    c.child_wait[i] <= 0.0 && (c.hunger[i] as f64) < bal::BREEDING_MAX_HUNGER && is_adult(c, i)
}

// ------------------------------------------------------------------------------ going places

fn go_to(c: &mut Creatures, i: usize, x: i32, y: i32) {
    c.dest_x[i] = x as i16;
    c.dest_y[i] = y as i16;
}

fn set_out(c: &mut Creatures, i: usize, state: u8, target: Option<usize>) {
    c.state[i] = state;
    c.target[i] = target.map_or(-1, |t| t as i32);
}

fn arrived(c: &Creatures, i: usize) -> bool {
    if c.dest_x[i] < 0 {
        return true;
    }
    let dx = c.dest_x[i] as f64 + 0.5 - c.x[i] as f64;
    let dy = c.dest_y[i] as f64 + 0.5 - c.y[i] as f64;
    dx * dx + dy * dy < 1.2
}

/// Any point near that the domain accepts.
fn wander(w: &mut World, i: usize, radius: f64) {
    let World { creatures: c, grid: g, rng, .. } = w;
    let domain = SP_DOMAIN[c.species[i] as usize];
    let (cx, cy) = (c.x[i] as f64, c.y[i] as f64);
    // whoever is already on the rock accepts walking on it, or it would stay there forever
    let on_hill = g.is_mountain_near(int(cx), int(cy));
    let kind = &SPECIES[c.species[i] as usize];
    let home = (kind.category == Category::Animal).then_some(kind.biomes);
    // A hunt or a scare takes it to a land that is not its own: from there it walks back, looking far.
    if let Some(land) = home.filter(|h| !h.contains(&(g.biome[g.idx(g.clamp_x(int(cx)), g.clamp_y(int(cy)))] as usize))) {
        for t in 1..=bal::WAY_HOME_LOOKS {
            let far = radius * (1.0 + t as f64 * 0.4);
            let x = g.clamp_x(int(cx + rng.range(-far, far)));
            let y = g.clamp_y(int(cy + rng.range(-far, far)));
            if land.contains(&(g.biome[g.idx(x, y)] as usize)) && tile_suits(g, domain, x, y, on_hill) {
                go_to(c, i, x, y);
                c.state[i] = state::WANDERING;
                return;
            }
        }
    }
    for t in 0..6 {
        let x = g.clamp_x(int(cx + rng.range(-radius, radius)));
        let y = g.clamp_y(int(cy + rng.range(-radius, radius)));
        // Whoever flies crosses the sea but does not live there: without this preference the birds spread
        // over the ocean, with no pasture and no mate, and the species vanished in every game.
        if domain == 2 && g.is_water(g.idx(x, y)) && t < 4 {
            continue;
        }
        // an animal keeps to the kind of land it lives in: penguins used to stroll across the desert
        if t < 5 && home.is_some_and(|h| !h.contains(&(g.biome[g.idx(x, y)] as usize))) {
            continue;
        }
        if tile_suits(g, domain, x, y, on_hill) {
            go_to(c, i, x, y);
            c.state[i] = state::WANDERING;
            return;
        }
    }
    c.state[i] = state::IDLE;
    c.dest_x[i] = -1;
}

/// Is the tile good as a destination? Here it is choice; in `paths::can_step` it is possibility. No animal
/// chooses to stroll on a mountain, but whoever is there must be able to come down.
pub fn tile_suits(g: &Grid, domain: u8, x: i32, y: i32, accepts_hill: bool) -> bool {
    if !g.inside(x, y) {
        return false;
    }
    let i = g.idx(x, y);
    match domain {
        2 => true,
        1 => BIOME_WATER[g.biome[i] as usize] == 1,
        _ => (SEA_LEVEL..MOUNTAIN_LEVEL + 40).contains(&g.alt[i]) && (accepts_hill || !g.is_mountain(i)),
    }
}

/// Plant food nearby: a loaded bush or, without one, a tile of pasture. Draws points: the animal does not
/// need the best place on the map.
fn find_plants(w: &mut World, i: usize, radius: f64) -> bool {
    let World { creatures: c, grid: g, rng, .. } = w;
    let (cx, cy) = (c.x[i] as f64, c.y[i] as f64);
    let mut best = None;
    let kind = &SPECIES[c.species[i] as usize];
    let land = (kind.category == Category::Animal).then_some(kind.biomes);
    let mut best_score = 40; // below this it is not worth the trip
    for _ in 0..12 {
        let x = g.clamp_x(int(cx + rng.range(-radius, radius)));
        let y = g.clamp_y(int(cy + rng.range(-radius, radius)));
        let t = g.idx(x, y);
        if BIOME_WATER[g.biome[t] as usize] == 1 || g.fire[t] > 0 {
            continue;
        }
        let mut score = g.vegetation[t] as i32;
        let r = g.resource[t] as usize;
        if r != 0 && RES_FOOD[r - 1] == 1 && g.resource_amount[t] > 3 {
            score += 120 + g.resource_amount[t] as i32;
        }
        // the grass of its own land tastes better
        if land.is_some_and(|l| l.contains(&(g.biome[t] as usize))) {
            score += bal::HOME_GRASS;
        }
        if score > best_score {
            best_score = score;
            best = Some((x, y));
        }
    }
    let Some((x, y)) = best else { return false };
    go_to(c, i, x, y);
    set_out(c, i, state::SEEKING_FOOD, None);
    true
}

/// Is what it was already doing still worth it? Without this each pass drew a new destination and the animal
/// starved swinging between two pastures. Persisting is what makes it look like it knows what it wants.
fn goal_stands(w: &World, i: usize) -> bool {
    let c = &w.creatures;
    let lives = |t: i32| c.alive[t as usize] == 1;
    match c.state[i] {
        state::SEEKING_FOOD | state::WORKING => {
            if arrived(c, i) || cut_off(w, i) {
                return false;
            }
            let g = &w.grid;
            let t = g.idx(g.clamp_x(c.dest_x[i] as i32), g.clamp_y(c.dest_y[i] as i32));
            if g.fire[t] > 0 {
                return false;
            }
            // someone else may have cut the tree, emptied the vein or eaten the fruit
            g.resource[t] != 0 && g.resource_amount[t] > 3 || g.vegetation[t] >= 30
        }
        state::HUNTING | state::ATTACKING => c.target[i] >= 0 && lives(c.target[i]),
        // after a mate (animal) or on the way home (people)
        state::MATING if c.target[i] >= 0 => lives(c.target[i]),
        state::MATING => !arrived(c, i) && !cut_off(w, i),
        state::RETURNING => c.village[i] >= 0 && !arrived(c, i) && !cut_off(w, i),
        _ => false,
    }
}

/// Did the search for a way there just fail in the large window too? Whoever is cut off gives up on the place for
/// a while and lives on what is around, instead of pushing against the shore.
fn cut_off(w: &World, i: usize) -> bool {
    w.routes.wait[i] as i64 > w.tick + 20
}

/// Sends the worker after a material. Notes in `load_material` what was asked while the load is empty: it is
/// what the gathering of fruit checks before filling the basket.
fn go_work(w: &mut World, i: usize, m: usize, reach: f64, sight: f64, level: i32) -> bool {
    if w.creatures.load[i] == 0.0 {
        w.creatures.load_material[i] = m as u8;
    }
    if m != material::FOOD {
        return look_for(w, i, m, reach, level);
    }
    // farming and fruit first; hunting is plan B
    if find_plants(w, i, reach) {
        w.creatures.state[i] = state::WORKING;
        return true;
    }
    if look_for(w, i, m, reach, level) {
        return true;
    }
    let prey = nearest_prey(w, i, sight);
    if prey.is_some() {
        set_out(&mut w.creatures, i, state::HUNTING, prey);
    }
    prey.is_some()
}

// ------------------------------------------------------------------------------ brains

/// Flees, eats, looks for a mate, wanders. In this order.
fn animal(w: &mut World, i: usize) {
    let species = w.creatures.species[i];
    let s = species as usize;
    let sight = SP_SIGHT[s] as f64;

    let c = &w.creatures;
    let threat =
        w.spatial.nearest(c, i, sight, |id| c.alive[id] != 0 && pair(&SP_FEARS, species, c.species[id]));
    if threat.is_some() {
        set_out(&mut w.creatures, i, state::FLEEING, threat);
        return;
    }

    // the fearless does not step back: lives less and takes more with it
    if c.traits[i] & MASK_FEARLESS == 0
        && (c.life[i] as f64) < max_life(c, i) * bal::FLEE_BELOW
        && (SP_AGGRESSION[s] as f64) < 0.7
    {
        let danger =
            w.spatial.nearest(c, i, sight, |id| c.alive[id] != 0 && pair(&SP_HUNTS, c.species[id], species));
        if danger.is_some() {
            set_out(&mut w.creatures, i, state::FLEEING, danger);
            return;
        }
    }

    if goal_stands(w, i) {
        return;
    }

    // A carnivore goes hunting before it is in trouble: with the threshold of the herbivore it died on the
    // way. Hungry, it tracks farther than it sees.
    let herbivore = SP_HERBIVORE[s] == 1;
    if w.creatures.hunger[i] as f64 > bal::HUNGER_BOTHERS * if herbivore { 1.0 } else { 0.62 } {
        let prey = nearest_prey(w, i, if herbivore { sight } else { sight * 2.0 });
        if prey.is_some() {
            set_out(&mut w.creatures, i, state::HUNTING, prey);
            return;
        }
        if herbivore && find_plants(w, i, sight.max(6.0)) {
            return;
        }
    }

    // The season says when it is time for cubs. A draw and not a ban, so a quarter of the year is not
    // without births.
    // Away from its land there are few, so each species fills the place it belongs to.
    let (x, y) = (w.grid.clamp_x(int(w.creatures.x[i] as f64)), w.grid.clamp_y(int(w.creatures.y[i] as f64)));
    let away = !SPECIES[s].biomes.contains(&(w.grid.biome[w.grid.idx(x, y)] as usize));
    let season = by_season(w.tick, &bal::SEASON_MATING) * if away { bal::MATING_AWAY } else { 1.0 };
    if can_breed(&w.creatures, i) && w.rng.chance(season) {
        // two brakes: the whole world (how many fit in the map) and the neighborhood, which spreads them
        let cap = SP_CROWDING[s] as f64;
        let c = &w.creatures;
        let full = w.stats.by_species[s] >= w.species_cap[s]
            || w.spatial.crowding(c, c.x[i] as f64, c.y[i] as f64, bal::CROWDING_RADIUS, species, cap) as f64 > cap;
        if !full {
            let mate = nearest_mate(w, i, sight);
            if mate.is_some() {
                set_out(&mut w.creatures, i, state::MATING, mate);
                return;
            }
        }
    }

    let aggression = SP_AGGRESSION[s] as f64;
    if aggression > 0.4 && w.rng.chance(aggression * 0.08) {
        let victim = nearest_victim(w, i, sight * 0.7);
        if victim.is_some() {
            set_out(&mut w.creatures, i, state::ATTACKING, victim);
            return;
        }
    }

    if w.creatures.state[i] != state::WANDERING || arrived(&w.creatures, i) {
        w.creatures.target[i] = -1;
        wander(w, i, 9.0);
    }
}

/// No fear, no grazing: only looks for what to kill.
fn monster(w: &mut World, i: usize) {
    let sight = SP_SIGHT[w.creatures.species[i] as usize] as f64;
    if goal_stands(w, i) {
        return;
    }
    let victim = nearest_victim(w, i, sight);
    if victim.is_some() {
        let c = &mut w.creatures;
        let hungry = c.hunger[i] as f64 > bal::HUNGER_BOTHERS;
        set_out(c, i, if hungry { state::HUNTING } else { state::ATTACKING }, victim);
        return;
    }
    if can_breed(&w.creatures, i) {
        let mate = nearest_mate(w, i, sight);
        if mate.is_some() {
            set_out(&mut w.creatures, i, state::MATING, mate);
            return;
        }
    }
    if w.creatures.state[i] != state::WANDERING || arrived(&w.creatures, i) {
        w.creatures.target[i] = -1;
        wander(w, i, 16.0);
    }
}

fn plunder(w: &mut World, i: usize) {
    let (x, y, realm) = (w.creatures.x[i] as f64, w.creatures.y[i] as f64, w.creatures.realm[i] as i32);
    let enemy = |v: &Village| v.stock[material::FOOD] > 3.0 && w.at_war(realm, v.realm);
    if let Some(v) = w.nearest_village(x, y, bal::GRANARY_REACH, enemy) {
        let food = &mut w.villages[v].stock[material::FOOD];
        let eaten = food.min(w.creatures.hunger[i] as f64);
        *food -= eaten;
        w.creatures.hunger[i] = (w.creatures.hunger[i] as f64 - eaten) as f32;
    }
}

/// War, food of the village, family, work, rounds. It belongs to a place, gathers for it and fights for its
/// flag.
fn intelligent(w: &mut World, i: usize) {
    let species = w.creatures.species[i];
    let s = species as usize;
    let sight = SP_SIGHT[s] as f64;
    let home = usize::try_from(w.creatures.village[i]).ok().filter(|v| w.active_village(*v as i32).is_some());

    // 1. immediate threat
    let enemy = nearest_enemy(w, i, sight).filter(|e| worth_the_trouble(w, i, *e, home));
    if let Some(e) = enemy {
        let c = &w.creatures;
        let soldier = c.marks[i] & MARK_SOLDIER != 0;
        let whole = c.life[i] as f64 > max_life(c, i) * 0.5;
        // people face the stronger when they have company: alone against a tiger a villager dies, four manage
        let mine = SP_DAMAGE[s] as f64 * SP_MARTIAL[s] as f64 * factor(c.traits[i], Field::Damage);
        let outmatched = SP_DAMAGE[c.species[e] as usize] as f64 > mine * 1.6;
        let backed =
            !outmatched || w.spatial.crowding(c, c.x[i] as f64, c.y[i] as f64, 7.0, species, 3.0) >= 3;
        let fights = soldier || whole && backed;
        set_out(&mut w.creatures, i, if fights { state::ATTACKING } else { state::FLEEING }, enemy);
        return;
    }

    // a soldier in the enemy village eats from its granary
    if w.creatures.marks[i] & MARK_SOLDIER != 0 && w.creatures.hunger[i] as f64 > bal::HUNGER_BOTHERS {
        plunder(w, i);
    }

    // the road home is long: eats on the way
    let hunger = w.creatures.hunger[i] as f64;
    if hunger > bal::HUNGER_ON_THE_ROAD && w.creatures.state[i] == state::RETURNING && SP_HERBIVORE[s] == 1 {
        let far = home.is_none_or(|v| {
            let (dx, dy) = (w.villages[v].x as f64 - w.creatures.x[i] as f64, w.villages[v].y as f64 - w.creatures.y[i] as f64);
            dx * dx + dy * dy > bal::LONG_WAY_HOME * bal::LONG_WAY_HOME
        });
        if far && find_plants(w, i, sight) {
            return;
        }
    }

    // Real hunger drops whatever they were doing while there is food at home. Without it the worker finished a
    // trip of a thousand ticks first, and more people died of hunger with a full granary than of everything else.
    if w.creatures.hunger[i] as f64 > bal::HUNGER_DROPS_ALL
        && !matches!(w.creatures.state[i], state::RETURNING | state::SEEKING_FOOD | state::HUNTING)
        && !cut_off(w, i)
        && let Some(v) = home.map(|v| &w.villages[v])
        && v.stock[material::FOOD] > 3.0
    {
        go_to(&mut w.creatures, i, v.x, v.y);
        set_out(&mut w.creatures, i, state::RETURNING, None);
        return;
    }

    if goal_stands(w, i) {
        return;
    }

    // 2. a soldier with no enemy in sight marches to the nearest enemy village
    let realm = w.creatures.realm[i] as i32;
    if w.creatures.marks[i] & MARK_SOLDIER != 0 && w.active_realm(realm).is_some_and(|r| !r.wars.is_empty()) {
        // The nearest to home and not to the soldier: the whole village marches to the same place, and arrives as
        // an army instead of one by one.
        let (x, y) = match home {
            Some(v) => (w.villages[v].x as f64, w.villages[v].y as f64),
            None => (w.creatures.x[i] as f64, w.creatures.y[i] as f64),
        };
        let target = w.nearest_village(x, y, 1e9, |v| v.realm != realm && w.at_war(realm, v.realm));
        if let Some(v) = target {
            let (vx, vy) = (w.villages[v].x, w.villages[v].y);
            let x = vx + w.rng.int_range(-2, 2);
            let y = vy + w.rng.int_range(-2, 2);
            go_to(&mut w.creatures, i, x, y);
            set_out(&mut w.creatures, i, state::ATTACKING, None);
            return;
        }
    }

    // 3. hunger: first the granary of the village
    let hunger = w.creatures.hunger[i] as f64;
    if hunger > bal::HUNGER_BOTHERS {
        if let Some(v) = home.map(|v| &w.villages[v])
            && v.stock[material::FOOD] > 3.0
            && !cut_off(w, i)
        {
            go_to(&mut w.creatures, i, v.x, v.y);
            set_out(&mut w.creatures, i, state::RETURNING, None);
            return;
        }
        if SP_HERBIVORE[s] == 1 && find_plants(w, i, sight) {
            return;
        }
        if hunger > bal::HUNGER_TO_HUNT {
            let prey = nearest_prey(w, i, sight);
            if prey.is_some() {
                set_out(&mut w.creatures, i, state::HUNTING, prey);
                return;
            }
        }
    }

    // 4. Family. It has to compete with work, or it never happens: the village always needs something.
    if let Some(v) = home
        && can_breed(&w.creatures, i)
        && w.villages[v].population < w.villages[v].capacity
        && w.rng.chance(bal::FAMILY_WILL)
    {
        let (x, y) = (w.creatures.x[i] as f64, w.creatures.y[i] as f64);
        let v = &w.villages[v];
        if let Some(house) = find_house(w, v, v.radius as f64 + 4.0, x, y) {
            if !at_door(w, i, house) {
                let (hx, hy) = w.grid.xy(house);
                go_to(&mut w.creatures, i, hx, hy);
                set_out(&mut w.creatures, i, state::MATING, None);
                return;
            }
            if enter(w, i, house) {
                return;
            }
        }
    }

    // 5. work for the village
    if let Some(v) = home.map(|v| &w.villages[v]) {
        if w.creatures.load[i] as f64 >= bal::WORK_LOAD {
            go_to(&mut w.creatures, i, v.x, v.y);
            set_out(&mut w.creatures, i, state::RETURNING, None);
            return;
        }
        if w.creatures.state[i] != state::WORKING {
            let reach = v.radius as f64 + bal::WORK_RANGE;
            let level = v.level;
            let asked = what_to_fetch(v, w.creatures.profession(i));
            // The material of the profession may not be near (the miner without a vein): instead of walking
            // rounds, helps with what the village needs the most.
            let needed = what_is_missing(v);
            if let Some(m) = asked {
                if go_work(w, i, m, reach, sight, level) {
                    return;
                }
                if let Some(other) = needed
                    && other != m
                    && go_work(w, i, other, reach, sight, level)
                {
                    return;
                }
            }
        } else if !arrived(&w.creatures, i) {
            return;
        }
    }

    // 6. rounds near home
    if w.creatures.state[i] != state::WANDERING || arrived(&w.creatures, i) {
        w.creatures.target[i] = -1;
        if let Some(v) = home {
            let World { villages, grid: g, rng, creatures: c, .. } = w;
            let (vx, vy, r) = (villages[v].x, villages[v].y, villages[v].radius);
            for _ in 0..6 {
                let x = g.clamp_x(vx + rng.int_range(-r, r));
                let y = g.clamp_y(vy + rng.int_range(-r, r));
                if tile_suits(g, 0, x, y, false) {
                    go_to(c, i, x, y);
                    c.state[i] = state::WANDERING;
                    return;
                }
            }
        }
        wander(w, i, 9.0);
    }
}
