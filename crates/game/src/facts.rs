//! What the interface knows about the world: numbers, names and the sheet of what is selected. Made in the
//! thread of the simulation, a few times each second.

use sim::commands::{self, TAXES};
use sim::creatures::{MARK_LEADER, MARK_SICK, MARK_SOLDIER, state};
use sim::data::*;
use sim::systems::{culture, economy, genetics, knowledge, professions, seasons, urbanism};
use sim::world::{Realm, World};

use crate::art::beings;
use crate::word::{Word, fill, key, num, raw};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Pick {
    #[default]
    None,
    Being { slot: usize, generation: u32 },
    Village(usize),
    Tile(usize),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Label {
    pub id: usize,
    pub realm: usize,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub people: i32,
    pub level: i32,
    pub radius: f32,
    pub color: [u8; 3],
    pub species: usize,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Banner {
    pub id: usize,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub people: i32,
    pub villages: usize,
    pub species: usize,
    pub color: [u8; 3],
    pub wars: usize,
}

#[derive(Clone, Default)]
pub struct Facts {
    pub ready: bool,
    pub seed: String,
    pub width: usize,
    pub height: usize,
    pub year: i64,
    pub season: usize,
    /// How much of the year went by, 0 to 1.
    pub of_year: f32,
    pub people: i32,
    pub creatures: i32,
    pub realms: i32,
    pub villages: i32,
    pub wars: i32,
    /// (species, how many), the most numerous first.
    pub alive: Vec<(usize, i32)>,
    /// (material, price in gold, times the usual price).
    pub prices: Vec<(usize, f64, f64)>,
    pub labels: Vec<Label>,
    pub banners: Vec<Banner>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tone {
    Life,
    Food,
    Breath,
    Loyalty,
    Morale,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Bar {
    pub key: &'static str,
    pub full: f32,
    pub tone: Tone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Portrait {
    /// The very one on the map: `face` and `dress` as in `art::beings`, and the colour of the realm.
    Being { species: usize, face: usize, dress: usize, own: Option<[u8; 3]> },
    Building { kind: usize, material: usize, species: usize },
    Resource(usize),
    Biome(usize),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Neighbour {
    pub id: usize,
    pub name: String,
    pub color: [u8; 3],
    pub relation: i32,
    pub grudge: i32,
    pub war: bool,
    pub ally: bool,
}

/// What can be ordered of a village and of its realm.
#[derive(Clone, PartialEq, Debug)]
pub struct Orders {
    pub village: usize,
    pub focus: usize,
    /// Percent, which may be none of `TAXES`.
    pub rate: i32,
    /// Index of `TAXES`.
    pub tax: Option<usize>,
    pub loyalty: f32,
    /// A village of the same realm short of food.
    pub hungry: Option<(usize, String)>,
    pub realm: Option<usize>,
    pub neighbours: Vec<Neighbour>,
    pub strangers: Vec<Neighbour>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Sheet {
    pub pick: Pick,
    pub portrait: Portrait,
    pub title: Word,
    pub under: Vec<Word>,
    pub bars: Vec<Bar>,
    pub rows: Vec<(&'static str, Word)>,
    /// What it is doing.
    pub now: Option<Word>,
    pub realm_rows: Vec<(&'static str, Word)>,
    pub realm_name: Option<(String, [u8; 3])>,
    pub stock: Vec<(usize, f64, f64)>,
    /// How many work at each trade, and how many of each building.
    pub trades: Vec<(usize, i32)>,
    pub built: Vec<(usize, i32)>,
    pub orders: Option<Orders>,
    /// The village where a person lives.
    pub home: Option<usize>,
    pub person: bool,
    pub crowned: bool,
    pub at: [f32; 2],
}

pub fn rgb(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

fn species(i: usize) -> &'static str {
    SPECIES[i].id
}

fn plural(i: usize) -> Word {
    key(format!("species.{}.plural", species(i)))
}

pub fn facts(w: &World) -> Facts {
    let s = &w.stats;
    let people = (0..SPECIES_COUNT).filter(|i| SP_CIVILIZED[*i] != 0).map(|i| s.by_species[i]).sum();
    let mut alive: Vec<_> = s.by_species.iter().copied().enumerate().filter(|(_, n)| *n > 0).collect();
    alive.sort_by_key(|(i, n)| (-n, *i));
    let color = |realm: i32| w.active_realm(realm).map_or([120, 120, 120], |r| rgb(r.color));
    Facts {
        ready: true,
        seed: w.seed.clone(),
        width: w.grid.width,
        height: w.grid.height,
        year: w.year(),
        season: seasons::season_of(w.tick),
        of_year: seasons::phase_of_year(w.tick) as f32,
        people,
        creatures: s.population,
        realms: s.realms,
        villages: s.villages,
        wars: s.wars,
        alive,
        prices: (0..MATERIAL_COUNT).filter(|m| MATERIAL_IDS[*m] != "ouro").map(|m| (m, economy::price_of(w, m), w.prices[m] as f64)).collect(),
        labels: w
            .villages
            .iter()
            .filter(|v| v.active)
            .map(|v| Label {
                id: v.id,
                realm: v.realm.max(0) as usize,
                name: v.name.clone(),
                x: v.x as f32,
                y: v.y as f32,
                people: v.population,
                level: v.level,
                radius: v.radius as f32,
                color: color(v.realm),
                species: v.species,
            })
            .collect(),
        banners: w
            .realms
            .iter()
            .filter(|r| r.active)
            .filter_map(|r| {
                let seat = w.active_village(r.capital).or_else(|| w.villages.iter().find(|v| v.active && v.realm == r.id as i32))?;
                Some(Banner {
                    id: r.id,
                    name: r.name.clone(),
                    x: seat.x as f32,
                    y: seat.y as f32,
                    people: r.population,
                    villages: r.villages.len(),
                    species: r.species,
                    color: rgb(r.color),
                    wars: r.wars.len(),
                })
            })
            .collect(),
    }
}

/// Who or what is under a point: a being, then a building of a village, then the ground.
pub fn pick_at(w: &World, x: f64, y: f64, reach: f64) -> Pick {
    let c = &w.creatures;
    let near = (0..c.limit())
        .filter(|&i| c.is_alive(i) && c.shelter[i] < 0)
        // the body stands above its feet
        .map(|i| (i, (c.x[i] as f64 - x).powi(2) + (c.y[i] as f64 - 0.4 - y).powi(2)))
        .filter(|(_, d)| *d < reach * reach)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((slot, _)) = near {
        return Pick::Being { slot, generation: c.generation[slot] };
    }
    let g = &w.grid;
    if x < 0.0 || y < 0.0 || x >= g.width as f64 || y >= g.height as f64 {
        return Pick::None;
    }
    let i = y as usize * g.width + x as usize;
    // the wall and the roof go up from the tiles they stand on
    for up in 0..3 {
        let below = i + up * g.width;
        if below < g.total
            && let Some(anchor) = urbanism::building_anchor(g, below)
            && let Some(v) = w.active_village(g.village[anchor] as i32)
        {
            return Pick::Village(v.id);
        }
    }
    Pick::Tile(i)
}

fn person(w: &World, who: i32, generation: u32) -> Option<Word> {
    w.same_person(who, generation).then(|| raw(w.creature_name(who as usize)))
}

fn realm_rows(w: &World, r: &Realm) -> Vec<(&'static str, Word)> {
    let names = |ids: Vec<i32>| Word::List(ids.into_iter().filter_map(|id| w.active_realm(id)).map(|r| raw(&r.name)).collect());
    let mut rows = vec![("row.people", num(r.population)), ("row.villages", num(r.villages.len() as f64))];
    if let Some(king) = person(w, r.king, r.king_gen) {
        rows.push(("row.king", king));
    }
    rows.push(("row.treasury", fill("unit.gold", vec![("n", num(r.treasury.round()))])));
    rows.push(("row.era", key(format!("era.{}", r.era))));
    rows.push(("row.known_techs", fill("unit.of", vec![("a", num(r.techs.len() as f64)), ("b", num(TECH_COUNT as f64))])));
    rows.push(("row.builds_with", key(format!("build_material.{}", BUILD_MATERIALS[knowledge::best_material(Some(r)) as usize].id))));
    rows.push(("row.at_war", if r.wars.is_empty() { key("nobody") } else { names(r.wars.iter().collect()) }));
    if !r.allies.is_empty() {
        rows.push(("row.allies", names(r.allies.iter().collect())));
    }
    let others = w.realms.iter().filter(|o| o.active).count().saturating_sub(1);
    let known = r.known.iter().filter(|id| w.active_realm(*id).is_some()).count();
    rows.push(("row.knows", if others == 0 { key("only_realm") } else { fill("unit.realms", vec![("a", num(known as f64)), ("b", num(others as f64))]) }));
    let mut grudges: Vec<_> = r.grudges.iter().filter(|(id, n)| *n >= 1.0 && w.active_realm(*id).is_some()).collect();
    grudges.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !grudges.is_empty() {
        rows.push(("row.grudges", names(grudges.into_iter().take(3).map(|g| g.0).collect())));
    }
    rows
}

fn being(w: &World, i: usize) -> Sheet {
    let c = &w.creatures;
    let sp = c.species[i] as usize;
    let def = &SPECIES[sp];
    let civilized = SP_CIVILIZED[sp] != 0;
    let kind = key(format!("species.{}", def.id));
    let years = c.age[i] as f64 / TICKS_PER_YEAR as f64;
    let village = w.active_village(c.village[i] as i32);
    let realm = w.active_realm(c.realm[i] as i32);
    let king = realm.is_some_and(|r| r.king == i as i32 && w.same_person(r.king, r.king_gen));
    let ruler = village.is_some_and(|v| v.ruler == i as i32 && w.same_person(v.ruler, v.ruler_gen));
    let trade = c.profession(i);
    let job = if king {
        key("job.king")
    } else if ruler {
        key("job.ruler")
    } else if c.marks[i] & MARK_SOLDIER != 0 {
        key("job.soldier")
    } else if civilized && trade != 0 {
        key(format!("profession.{trade}"))
    } else {
        kind.clone()
    };
    let age = fill(if years < 1.0 { "unit.newborn" } else { "unit.years" }, vec![("n", num(years.floor()))]);
    let mut under = vec![Word::List(vec![job, age])];
    match village {
        Some(v) => under.push(raw(&v.name)),
        None if civilized => under.push(key("homeless")),
        None => under.push(key(format!("diet.{:?}", def.diet).to_lowercase())),
    }
    let mut bars = vec![
        Bar { key: "bar.life", full: (c.life[i] as f64 / genetics::max_life(c, i)) as f32, tone: Tone::Life },
        Bar { key: "bar.food", full: c.hunger[i] / 100.0, tone: Tone::Food },
        Bar { key: "bar.breath", full: c.energy[i] / 100.0, tone: Tone::Breath },
    ];
    let mut rows = Vec::new();
    if civilized {
        rows.push(("row.species", kind));
        bars.push(Bar { key: "bar.loyalty", full: c.loyalty[i] / 100.0, tone: Tone::Loyalty });
    }
    if let Some(r) = realm {
        rows.push(("row.realm", raw(&r.name)));
    }
    if let Some(clan) = w.clan(c.clan[i] as i32).filter(|_| civilized) {
        rows.push(("row.clan", raw(&clan.name)));
    }
    if civilized {
        rows.push(("row.wealth", fill("unit.gold", vec![("n", num((c.wealth[i] as f64).round()))])));
        if trade != 0 {
            rows.push(("row.skill", fill("unit.percent", vec![("n", num((c.skill[i] as f64 * 100.0).round()))])));
        }
    }
    let worn: Vec<Word> = [c.weapon[i], c.shield[i], c.armor[i]].iter().filter(|e| **e != 0).map(|e| key(format!("equipment.{}", EQUIPMENT[*e as usize - 1].id))).collect();
    if !worn.is_empty() {
        rows.push(("row.worn", Word::List(worn)));
    }
    if c.load[i] >= 1.0 {
        rows.push(("row.carries", Word::Join(vec![num(c.load[i].round()), key(format!("material.{}", MATERIAL_IDS[c.load_material[i] as usize]))])));
    }
    if c.xp[i] >= 1.0 {
        rows.push(("row.fights", num(c.xp[i].floor())));
    }
    if let Some((a, b)) = def.hybrid {
        rows.push(("row.blood", Word::List(vec![plural(a), plural(b)])));
    }
    let traits: Vec<Word> = (0..TRAIT_COUNT).filter(|t| c.traits[i] & (1 << t) != 0).map(|t| key(format!("trait.{}", TRAITS[t].id))).collect();
    if !traits.is_empty() {
        rows.push(("row.traits", Word::List(traits)));
    }
    if let Some(clan) = w.clan(c.clan[i] as i32).filter(|_| civilized) {
        // They explain why somebody is loyal or about to rise.
        for (k, v) in [("row.martial", clan.martial), ("row.greed", clan.greed), ("row.submission", clan.submission), ("row.closedness", clan.closedness)] {
            rows.push((k, fill("unit.percent", vec![("n", num((v * 100.0).floor()))])));
        }
    }
    let mut now = vec![key(format!("state.{}", c.state[i]))];
    if c.marks[i] & MARK_SICK != 0 {
        now.push(key("sick"));
    }
    if c.state[i] == state::SLEEPING && c.shelter[i] >= 0 {
        now = vec![key("asleep_at_home")];
    }
    Sheet {
        pick: Pick::Being { slot: i, generation: c.generation[i] },
        portrait: Portrait::Being { species: sp, face: beings::face_of(i as u32), dress: beings::dress_of(sp, c.marks[i] & MARK_LEADER != 0, c.marks[i] & MARK_SOLDIER != 0, c.profession(i)), own: realm.map(|r| rgb(r.color)) },
        title: if civilized { raw(w.creature_name(i)) } else { key(format!("species.{}", def.id)) },
        under,
        bars,
        rows,
        now: Some(Word::List(now)),
        realm_rows: Vec::new(),
        realm_name: None,
        stock: Vec::new(),
        orders: None,
        home: village.map(|v| v.id),
        trades: vec![],
        built: vec![],
        person: civilized,
        crowned: king,
        at: [c.x[i], c.y[i]],
    }
}

fn village(w: &World, id: usize) -> Sheet {
    let v = &w.villages[id];
    let realm = w.active_realm(v.realm);
    let loyalty = culture::average_loyalty(w, id) as f32;
    let mut rows = vec![
        ("row.people", fill("unit.of", vec![("a", num(v.population)), ("b", num(v.capacity))])),
        ("row.houses", num(v.houses)),
        ("row.founded", fill("unit.year", vec![("n", raw((v.founded_at / TICKS_PER_YEAR).to_string()))])),
    ];
    if let Some(ruler) = person(w, v.ruler, v.ruler_gen) {
        rows.push(("row.ruler", ruler));
        rows.push(("row.ruler_gold", num((w.creatures.wealth[v.ruler as usize] as f64).round())));
    }
    let trades = (1..professions::PROFESSIONS).filter(|p| v.professions[*p] > 0).map(|p| (p, v.professions[p])).collect();
    let built = (0..BUILDING_COUNT).filter(|b| v.buildings[*b] > 0).map(|b| (b, v.buildings[b])).collect();
    let neighbour = |id: usize| {
        let (r, a, b) = (&w.realms[id], v.realm, id as i32);
        Neighbour { id, name: r.name.clone(), color: rgb(r.color), relation: w.relation(a, b) as i32, grudge: w.grudge(a, b).round() as i32, war: w.at_war(a, b), ally: w.allied(a, b) }
    };
    let hungry = w.villages.iter().find(|x| x.active && x.realm == v.realm && x.id != id && x.stock[material::FOOD] < 40.0);
    Sheet {
        trades,
        built,
        pick: Pick::Village(id),
        portrait: Portrait::Building { kind: if v.level >= 4 { building::TOWN_HALL } else { building::HOUSE }, material: knowledge::best_material(realm) as usize, species: v.species },
        title: raw(&v.name),
        under: vec![fill("village.of", vec![("level", key(format!("level.{}", v.level.clamp(1, 5)))), ("people", plural(v.species))]), realm.map_or(key("no_realm"), |r| raw(&r.name))],
        bars: vec![
            Bar { key: "bar.morale", full: (v.morale / 100.0) as f32, tone: Tone::Morale },
            Bar { key: "bar.loyalty", full: loyalty / 100.0, tone: Tone::Loyalty },
        ],
        rows,
        now: None,
        realm_rows: realm.map(|r| realm_rows(w, r)).unwrap_or_default(),
        realm_name: realm.map(|r| (r.name.clone(), rgb(r.color))),
        stock: (0..MATERIAL_COUNT).map(|m| (m, v.stock[m], if MATERIAL_IDS[m] == "ouro" { v.gold_cap } else { v.stock_cap })).collect(),
        orders: Some(Orders {
            village: id,
            focus: v.focus,
            rate: (v.tax * 100.0).round() as i32,
            tax: TAXES.iter().position(|t| (t.1 - v.tax).abs() < 0.001),
            loyalty,
            hungry: hungry.map(|h| (h.id, h.name.clone())),
            realm: realm.map(|r| r.id),
            neighbours: realm.map(|r| commands::diplomatic_neighbors(w, r.id).take(6).map(neighbour).collect()).unwrap_or_default(),
            strangers: realm.map(|r| commands::strangers(w, r.id).take(6).map(neighbour).collect()).unwrap_or_default(),
        }),
        home: None,
        person: false,
        crowned: false,
        at: [v.x as f32 + 0.5, v.y as f32 + 0.5],
    }
}

fn tile(w: &World, i: usize) -> Sheet {
    let g = &w.grid;
    let share = |v: u8| fill("unit.percent", vec![("n", num((v as f64 / 2.55).round()))]);
    let biome = g.biome[i] as usize;
    let mut rows = vec![
        ("row.height", num(g.alt[i])),
        ("row.temperature", fill("unit.celsius", vec![("n", num((g.temp[i] as f64 / 255.0 * 80.0 - 30.0).round()))])),
        ("row.moisture", share(g.humidity[i])),
        ("row.plants", share(g.vegetation[i])),
    ];
    let mut portrait = Portrait::Biome(biome);
    if g.resource[i] != 0 {
        let r = g.resource[i] as usize - 1;
        portrait = Portrait::Resource(r);
        rows.push(("row.resource", key(format!("resource.{}", RESOURCES[r].id))));
        rows.push(("row.left", fill("unit.of", vec![("a", num(g.resource_amount[i])), ("b", num(RESOURCES[r].amount))])));
        rows.push(("row.yields", key(format!("material.{}", MATERIAL_IDS[RESOURCES[r].yields]))));
    }
    if let Some(a) = urbanism::building_anchor(g, i) {
        let kind = g.building[a] as usize - 1;
        let (material, people) = (finish_material(g.finish[a]), finish_species(g.finish[a]));
        portrait = Portrait::Building { kind, material, species: people };
        rows.push(("row.building", key(format!("building.{}", BUILDINGS[kind].id))));
        if !BUILDINGS[kind].natural {
            rows.push(("row.made_of", key(format!("build_material.{}", BUILD_MATERIALS[material.min(3)].id))));
            if SP_CIVILIZED[people] != 0 {
                rows.push(("row.raised_by", plural(people)));
            }
        }
    }
    if g.road[i] == 1 {
        rows.push(("row.road", key("yes")));
    }
    if let Some(r) = w.active_realm(g.territory[i] as i32) {
        rows.push(("row.land_of", raw(&r.name)));
    }
    Sheet {
        pick: Pick::Tile(i),
        portrait,
        title: key(format!("biome.{}", BIOMES[biome].id)),
        under: vec![key("ground")],
        bars: Vec::new(),
        rows,
        now: (g.fire[i] > 0).then(|| key("burning")),
        realm_rows: Vec::new(),
        realm_name: None,
        stock: Vec::new(),
        orders: None,
        home: None,
        trades: vec![],
        built: vec![],
        person: false,
        crowned: false,
        at: [(i % g.width) as f32 + 0.5, (i / g.width) as f32 + 0.5],
    }
}

/// None when it is gone.
pub fn sheet(w: &World, pick: Pick) -> Option<Sheet> {
    match pick {
        Pick::None => None,
        Pick::Being { slot, generation } => w.same_person(slot as i32, generation).then(|| being(w, slot)),
        Pick::Village(id) => w.active_village(id as i32).map(|v| village(w, v.id)),
        Pick::Tile(i) => (i < w.grid.total).then(|| tile(w, i)),
    }
}
