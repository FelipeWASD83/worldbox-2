//! Saving and loading worlds.
//!
//! The file is the JSON the game has always written, with its Portuguese keys, so old worlds still open. It
//! carries the text ids of every registry: indices are translated by them on loading, so adding or reordering
//! content does not turn every wolf into a shark.

use crate::data::*;
use crate::balance;
use crate::generation;
use crate::grid::Grid;
use crate::ordered::{OrdMap, OrdSet};
use crate::rng::Rng;
use crate::systems::disasters::{self, Disaster};
use crate::world::{Boat, Clan, Course, MAP_SIZES, MapSize, Realm, Village, World};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde_json::{Map, Value, json};

pub const SAVE_VERSION: i64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// Not a world of this game, or damaged.
    Unrecognized,
    /// Saved by a newer version.
    Newer(i64),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            LoadError::Unrecognized => write!(f, "not a world file, or damaged"),
            LoadError::Newer(v) => write!(f, "world saved by a newer version of the game (v{v})"),
        }
    }
}

impl std::error::Error for LoadError {}

// ----------------------------------------------------------------------- arrays

/// A typed array as raw little endian bytes.
trait Cell: Copy {
    const SIZE: usize;
    fn put(self, out: &mut Vec<u8>);
    fn take(bytes: &[u8]) -> Self;
}

macro_rules! cells {
    ($($ty:ty),*) => {$(
        impl Cell for $ty {
            const SIZE: usize = size_of::<$ty>();
            fn put(self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }
            fn take(bytes: &[u8]) -> Self {
                Self::from_le_bytes(bytes.try_into().unwrap())
            }
        }
    )*};
}
cells!(u8, i16, i32, u32, f32);

fn pack_array<T: Cell>(a: &[T]) -> Value {
    let mut bytes = Vec::with_capacity(a.len() * T::SIZE);
    for v in a {
        v.put(&mut bytes);
    }
    Value::String(B64.encode(bytes))
}

/// Fills an array that already has its size. A field the old save did not have stays as it is.
fn fill<T: Cell>(target: &mut [T], from: &Value) -> Result<(), LoadError> {
    let Some(text) = from.as_str().filter(|t| !t.is_empty()) else {
        return Ok(());
    };
    let bytes = B64.decode(text).map_err(|_| LoadError::Unrecognized)?;
    for (t, b) in target.iter_mut().zip(bytes.chunks_exact(T::SIZE)) {
        *t = T::take(b);
    }
    Ok(())
}

macro_rules! creature_fields {
    ($c:expr, $f:ident!) => {
        $f!("vivo", $c.alive);
        $f!("especie", $c.species);
        $f!("x", $c.x);
        $f!("y", $c.y);
        $f!("vida", $c.life);
        $f!("fome", $c.hunger);
        $f!("energia", $c.energy);
        $f!("idade", $c.age);
        $f!("longevidade", $c.longevity);
        $f!("estado", $c.state);
        $f!("alvo", $c.target);
        $f!("destinoX", $c.dest_x);
        $f!("destinoY", $c.dest_y);
        $f!("aldeia", $c.village);
        $f!("reino", $c.realm);
        $f!("esperaFilho", $c.child_wait);
        $f!("dir", $c.dir);
        $f!("carga", $c.load);
        $f!("cargaMaterial", $c.load_material);
        $f!("marcas", $c.marks);
        $f!("xp", $c.xp);
        $f!("pericia", $c.skill);
        $f!("cdAtaque", $c.strike_wait);
        $f!("abrigo", $c.shelter);
        $f!("tempoAbrigo", $c.shelter_time);
        $f!("arma", $c.weapon);
        $f!("escudo", $c.shield);
        $f!("armadura", $c.armor);
        $f!("riqueza", $c.wealth);
        $f!("familia", $c.family);
        $f!("cla", $c.clan);
        $f!("fidelidade", $c.loyalty);
        $f!("noticia", $c.news);
        $f!("tracos", $c.traits);
        $f!("geracao", $c.generation);
    };
}

/// The layers of the grid that go to the file.
macro_rules! grid_fields {
    ($g:expr, $f:ident!) => {
        $f!("alt", $g.alt);
        $f!("bioma", $g.biome);
        $f!("umidade", $g.humidity);
        $f!("temp", $g.temp);
        $f!("vegetacao", $g.vegetation);
        $f!("fogo", $g.fire);
        $f!("territorio", $g.territory);
        $f!("construcao", $g.building);
        $f!("aldeiaDona", $g.village);
        $f!("estrada", $g.road);
        $f!("recurso", $g.resource);
        $f!("recursoQtd", $g.resource_amount);
        $f!("acabamento", $g.finish);
        $f!("matiz", $g.hue);
    };
}

// ------------------------------------------------------------------------ write

/// A number the way JavaScript writes it: whole ones without a decimal point.
fn num(v: f64) -> Value {
    if v == v.trunc() && v.abs() < 9e15 { Value::from(v as i64) } else { json!(v) }
}

fn ids<T>(items: &[T], id: impl Fn(&T) -> &'static str) -> Value {
    items.iter().map(|i| Value::from(id(i))).collect()
}

fn pack_village(v: &Village) -> Value {
    let stock: Map<String, Value> = MATERIAL_IDS.iter().zip(v.stock).map(|(k, n)| (k.to_string(), num(n))).collect();
    let buildings: Map<String, Value> =
        v.buildings.iter().enumerate().map(|(k, n)| (k.to_string(), json!(n))).collect();
    json!({
        "id": v.id, "ativa": v.active, "reino": v.realm, "especie": v.species, "nome": v.name,
        "x": v.x, "y": v.y, "populacao": v.population, "estoque": stock, "nivel": v.level,
        "casas": v.houses, "capacidade": v.capacity, "capacidadeEstoque": num(v.stock_cap),
        "tetoOuro": num(v.gold_cap), "oficios": v.professions, "casasIdx": v.house_tiles,
        "moinhosIdx": v.mill_tiles, "governante": v.ruler, "governanteGer": v.ruler_gen,
        "imposto": num(v.tax), "franja": v.fringe, "tilesTerritorio": v.territory,
        "limiteTerritorio": v.territory_limit, "predios": buildings, "raio": v.radius,
        "fundadaEm": v.founded_at, "moral": num(v.morale), "esperaObra": num(v.works_wait),
        "foco": v.focus, "bonusMadeira": num(v.wood_bonus), "bonusPedra": num(v.stone_bonus),
    })
}

fn pack_realm(r: &Realm) -> Value {
    let pairs = |m: &OrdMap<f64>| -> Value { m.iter().map(|(k, v)| json!([k, num(v)])).collect() };
    let since: Value = r.since.iter().map(|(k, v)| json!([k, v])).collect();
    json!({
        "id": r.id, "ativo": r.active, "nome": r.name, "cor": r.color, "especie": r.species,
        "capital": r.capital, "aldeias": r.villages, "conhecidos": r.known.as_slice(),
        "rancor": pairs(&r.grudges), "marcoDaGuerra": since, "relacoes": pairs(&r.relations),
        "guerras": r.wars.as_slice(), "aliancas": r.allies.as_slice(), "era": r.era,
        "conhecimento": num(r.knowledge), "tecnologias": r.techs.as_slice(), "fundadoEm": r.founded_at,
        "populacao": r.population, "territorio": r.territory, "rei": r.king, "reiGer": r.king_gen,
        "casaReal": r.royal_house, "tesouro": num(r.treasury),
    })
}

fn pack_clan(c: &Clan) -> Value {
    json!({
        "id": c.id, "nome": c.name, "especie": c.species, "marcialidade": num(c.martial),
        "ganancia": num(c.greed), "submissao": num(c.submission), "fechamento": num(c.closedness),
        "fundadoEm": c.founded_at,
    })
}

fn pack_boat(b: &Boat) -> Value {
    json!({
        "tipo": b.kind, "x": num(b.x), "y": num(b.y), "destinoX": num(b.dest_x), "destinoY": num(b.dest_y),
        "aldeia": b.village, "porto": b.port, "rumo": b.course as u8, "carga": num(b.load),
        "tripulantes": b.crew, "dir": b.dir, "espera": num(b.wait), "pernas": b.legs,
    })
}

fn pack_disaster(d: &Disaster) -> Value {
    json!({
        "tipo": disasters::KINDS[d.kind as usize], "x": num(d.x), "y": num(d.y), "vx": num(d.vx), "vy": num(d.vy), "raio": num(d.radius),
        "idade": num(d.age), "vida": num(d.life), "semente": num(d.seed), "mortos": d.dead, "derrubados": d.wrecked,
    })
}

/// The world as text, ready for a file.
pub fn pack(w: &World) -> String {
    let mut layers = Map::new();
    macro_rules! layer {
        ($key:expr, $array:expr) => {
            layers.insert($key.into(), pack_array(&$array))
        };
    }
    grid_fields!(w.grid, layer!);
    let mut fields = Map::new();
    macro_rules! field {
        ($key:expr, $array:expr) => {
            fields.insert($key.into(), pack_array(&$array))
        };
    }
    creature_fields!(w.creatures, field!);
    json!({
        "versao": SAVE_VERSION,
        // the streets were drawn from the plaza out, and not one line for each building
        "ruas": 1,
        "semente": w.seed,
        "tick": w.tick,
        "proximaFamilia": w.next_family,
        "migracao": w.migration,
        "densidadeFauna": num(w.fauna_density),
        "tamanho": w.size.id,
        "largura": w.grid.width,
        "altura": w.grid.height,
        "capacidade": w.creatures.capacity,
        "rng": w.rng.state(),
        "vulcoes": w.volcanoes,
        "desastres": w.disasters.iter().map(pack_disaster).collect::<Value>(),
        "vento": [num(w.wind_x), num(w.wind_y)],
        "precos": w.prices.map(|p| num(p as f64)),
        "barcos": w.boats.iter().map(pack_boat).collect::<Value>(),
        "registros": {
            "especies": ids(&SPECIES, |s| s.id),
            "biomas": ids(&BIOMES, |s| s.id),
            "edificios": ids(&BUILDINGS, |s| s.id),
            "recursos": ids(&RESOURCES, |s| s.id),
            "equipamentos": ids(&EQUIPMENT, |s| s.id),
        },
        "grid": layers,
        "criaturas": { "limite": w.creatures.limit(), "campos": fields },
        "aldeias": w.villages.iter().map(pack_village).collect::<Value>(),
        "clas": w.clans.iter().map(pack_clan).collect::<Value>(),
        "reinos": w.realms.iter().map(pack_realm).collect::<Value>(),
    })
    .to_string()
}

// ------------------------------------------------------------------------- read

fn real(v: &Value, key: &str, default: f64) -> f64 {
    v[key].as_f64().unwrap_or(default)
}

fn whole(v: &Value, key: &str, default: i64) -> i64 {
    v[key].as_f64().map_or(default, |n| n as i64)
}

fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_owned()
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn integers(v: &Value) -> impl Iterator<Item = i64> + '_ {
    list(v).iter().filter_map(|n| n.as_f64()).map(|n| n as i64)
}

fn pairs(v: &Value) -> impl Iterator<Item = (i32, f64)> + '_ {
    list(v).iter().filter_map(|p| Some((p[0].as_f64()? as i32, p[1].as_f64()?)))
}

fn read_village(v: &Value, id: usize) -> Village {
    let mut stock = [0.0; MATERIAL_COUNT];
    for (k, name) in MATERIAL_IDS.iter().enumerate() {
        stock[k] = real(&v["estoque"], name, 0.0);
    }
    let mut professions = [0; 8];
    for (p, n) in professions.iter_mut().zip(integers(&v["oficios"])) {
        *p = n as i32;
    }
    let tiles = |key: &str| integers(&v[key]).filter(|n| *n >= 0).map(|n| n as usize).collect();
    let stock_cap = real(v, "capacidadeEstoque", 260.0);
    Village {
        id,
        active: v["ativa"].as_bool().unwrap_or(false),
        realm: whole(v, "reino", -1) as i32,
        species: kept_species(whole(v, "especie", 0)),
        name: text(v, "nome"),
        x: whole(v, "x", 0) as i32,
        y: whole(v, "y", 0) as i32,
        population: whole(v, "populacao", 0) as i32,
        stock,
        level: whole(v, "nivel", 1) as i32,
        houses: whole(v, "casas", 0) as i32,
        capacity: whole(v, "capacidade", 6) as i32,
        stock_cap,
        gold_cap: real(v, "tetoOuro", stock_cap),
        professions,
        house_tiles: tiles("casasIdx"),
        mill_tiles: tiles("moinhosIdx"),
        ruler: whole(v, "governante", -1) as i32,
        ruler_gen: whole(v, "governanteGer", 0) as u32,
        tax: real(v, "imposto", 0.05),
        fringe: tiles("franja"),
        territory: whole(v, "tilesTerritorio", 0) as i32,
        territory_limit: whole(v, "limiteTerritorio", 0) as i32,
        // recounted from the map, which is the truth of it anyway
        buildings: [0; BUILDING_COUNT],
        radius: whole(v, "raio", 10) as i32,
        founded_at: whole(v, "fundadaEm", 0),
        morale: real(v, "moral", 60.0),
        works_wait: real(v, "esperaObra", 0.0),
        focus: whole(v, "foco", 0).max(0) as usize,
        wood_bonus: real(v, "bonusMadeira", 0.5),
        stone_bonus: real(v, "bonusPedra", 0.3),
    }
}

fn read_realm(r: &Value, id: usize) -> Realm {
    let set = |key: &str| -> OrdSet { integers(&r[key]).map(|n| n as i32).collect() };
    // Saved before the diplomatic fog: whoever had a relation, a war or an alliance already knew the other.
    let known = if r["conhecidos"].is_array() {
        set("conhecidos")
    } else {
        pairs(&r["relacoes"])
            .map(|p| p.0)
            .chain(set("guerras").iter())
            .chain(set("aliancas").iter())
            .collect()
    };
    // Saved before the technologies: that realm knew how to do everything.
    let techs = if r["tecnologias"].is_array() { set("tecnologias") } else { (0..TECH_COUNT as i32).collect() };
    Realm {
        id,
        active: r["ativo"].as_bool().unwrap_or(false),
        name: text(r, "nome"),
        color: whole(r, "cor", 0xffffff) as u32,
        species: kept_species(whole(r, "especie", 0)),
        capital: whole(r, "capital", -1) as i32,
        villages: integers(&r["aldeias"]).filter(|n| *n >= 0).map(|n| n as usize).collect(),
        known,
        grudges: OrdMap::from_pairs(pairs(&r["rancor"])),
        since: OrdMap::from_pairs(pairs(&r["marcoDaGuerra"]).map(|(k, t)| (k, t as i64))),
        relations: OrdMap::from_pairs(pairs(&r["relacoes"])),
        wars: set("guerras"),
        allies: set("aliancas"),
        era: whole(r, "era", 0) as u8,
        knowledge: real(r, "conhecimento", 0.0),
        techs,
        founded_at: whole(r, "fundadoEm", 0),
        population: whole(r, "populacao", 0) as i32,
        territory: whole(r, "territorio", 0) as i32,
        king: whole(r, "rei", -1) as i32,
        king_gen: whole(r, "reiGer", 0) as u32,
        royal_house: whole(r, "casaReal", -1) as i32,
        treasury: real(r, "tesouro", 0.0),
    }
}

/// None for a kind this version does not know.
fn read_disaster(d: &Value) -> Option<Disaster> {
    let kind = disasters::KINDS.iter().position(|k| d["tipo"] == *k)? as u8;
    Some(Disaster {
        kind,
        x: real(d, "x", 0.0),
        y: real(d, "y", 0.0),
        vx: real(d, "vx", 0.0),
        vy: real(d, "vy", 0.0),
        radius: real(d, "raio", 4.0).clamp(1.0, 60.0),
        age: real(d, "idade", 0.0),
        life: real(d, "vida", 0.0),
        seed: real(d, "semente", 0.0),
        dead: whole(d, "mortos", 0) as i32,
        wrecked: whole(d, "derrubados", 0) as i32,
    })
}

fn read_boat(b: &Value) -> Boat {
    Boat {
        kind: whole(b, "tipo", 0) as u8,
        x: real(b, "x", 0.0),
        y: real(b, "y", 0.0),
        dest_x: real(b, "destinoX", -1.0),
        dest_y: real(b, "destinoY", -1.0),
        village: whole(b, "aldeia", 0).max(0) as usize,
        port: whole(b, "porto", -1) as i32,
        course: match whole(b, "rumo", 0) {
            1 => Course::Fishing,
            2 => Course::Returning,
            3 => Course::Colonizing,
            4 => Course::Patrolling,
            _ => Course::Docked,
        },
        load: real(b, "carga", 0.0),
        crew: whole(b, "tripulantes", 0) as i32,
        dir: whole(b, "dir", 1) as i32,
        wait: real(b, "espera", 0.0),
        legs: whole(b, "pernas", 0) as i32,
    }
}

/// Old index to new index, or `None` when nothing changed. -1 marks what no longer exists.
fn translation(saved: &Value, count: usize, find: impl Fn(&str) -> Option<usize>) -> Option<Vec<i32>> {
    let map: Vec<i32> = saved.as_array()?.iter().map(|id| id.as_str().and_then(&find).map_or(-1, |i| i as i32)).collect();
    let same = map.len() == count && map.iter().enumerate().all(|(i, m)| *m == i as i32);
    (!same).then_some(map)
}

/// Never out of the registry.
fn kept_species(s: i64) -> usize {
    if (0..SPECIES_COUNT as i64).contains(&s) { s as usize } else { 0 }
}

/// For arrays that store index plus one: gone becomes 0.
fn translate_plus_one(a: &mut [u8], map: &[i32]) {
    for v in a.iter_mut().filter(|v| **v != 0) {
        *v = map.get(*v as usize - 1).map_or(0, |m| (m + 1) as u8);
    }
}

pub fn unpack(file: &str) -> Result<World, LoadError> {
    let d: Value = serde_json::from_str(file).map_err(|_| LoadError::Unrecognized)?;
    let version = d["versao"].as_f64().ok_or(LoadError::Unrecognized)? as i64;
    if version > SAVE_VERSION {
        return Err(LoadError::Newer(version));
    }
    let (width, height) = (whole(&d, "largura", 0), whole(&d, "altura", 0));
    let capacity = whole(&d, "capacidade", 0);
    let sane = |v: i64, max: i64| v > 0 && v <= max;
    if !sane(width, 16384) || !sane(height, 16384) || !sane(capacity, 1_000_000) || !d["grid"].is_object() {
        return Err(LoadError::Unrecognized);
    }
    let id = MAP_SIZES.iter().find(|s| d["tamanho"] == s.id).map_or("personalizado", |s| s.id);
    let size = MapSize { id, width: width as usize, height: height as usize, capacity: capacity as usize };

    let mut w = World::new(size, d["semente"].as_str().unwrap_or_default());
    w.tick = whole(&d, "tick", 0);
    w.migration = d["migracao"].as_bool().unwrap_or(true);
    w.fauna_density = real(&d, "densidadeFauna", 1.0);
    w.volcanoes = integers(&d["vulcoes"]).filter(|v| (0..w.grid.total as i64).contains(v)).map(|v| v as usize).collect();
    w.disasters = list(&d["desastres"]).iter().filter_map(read_disaster).take(balance::MAX_DISASTERS).collect();
    // Clouds are not in the file: they are passing state, and the sky is filled again. The wind is, because it says from where the weather
    // comes. Boats are too: a fleet that vanishes is wood the village lost.
    w.boats = list(&d["barcos"]).iter().map(read_boat).collect();
    if let [x, y, ..] = list(&d["vento"]) {
        w.wind_x = x.as_f64().unwrap_or(0.014);
        w.wind_y = y.as_f64().unwrap_or(0.006);
    }
    for (p, saved) in w.prices.iter_mut().zip(list(&d["precos"])) {
        *p = saved.as_f64().filter(|v| *v != 0.0).unwrap_or(1.0) as f32;
    }
    w.set_fauna_caps(w.fauna_density);
    let state: Vec<i64> = integers(&d["rng"]).collect();
    if let Ok(state) = state.try_into() {
        w.rng = Rng::restore(state);
    }

    let (layers, g) = (&d["grid"], &mut w.grid);
    macro_rules! layer {
        ($key:expr, $array:expr) => {
            fill(&mut $array, &layers[$key])?
        };
    }
    grid_fields!(g, layer!);
    let (fields, c) = (&d["criaturas"]["campos"], &mut w.creatures);
    macro_rules! field {
        ($key:expr, $array:expr) => {
            fill(&mut $array, &fields[$key])?
        };
    }
    creature_fields!(c, field!);
    // Not in the older files: goes on from the highest number still in use.
    let used = c.family.iter().max().map_or(0, |f| *f as i64 + 1);
    w.next_family = whole(&d, "proximaFamilia", used).max(used) as i32;
    c.rebuild_from_arrays(whole(&d["criaturas"], "limite", 0).max(0) as usize);

    // ------------------------------------------------- indices translated by id
    let saved = &d["registros"];
    if let Some(map) = translation(&saved["especies"], SPECIES_COUNT, species_by_id) {
        for i in 0..c.limit() {
            if c.alive[i] == 0 {
                continue;
            }
            match map.get(c.species[i] as usize) {
                Some(new) if *new >= 0 => c.species[i] = *new as u8,
                _ => c.remove(i),
            }
        }
    }
    if let Some(map) = translation(&saved["biomas"], BIOME_COUNT, biome_by_id) {
        for b in g.biome.iter_mut() {
            *b = map.get(*b as usize).map_or(0, |m| (*m).max(0) as u8);
        }
    }
    if let Some(map) = translation(&saved["edificios"], BUILDING_COUNT, building_by_id) {
        translate_plus_one(&mut g.building, &map);
    }
    if let Some(map) = translation(&saved["recursos"], RESOURCE_COUNT, resource_by_id) {
        translate_plus_one(&mut g.resource, &map);
        for i in 0..g.total {
            if g.resource[i] == 0 {
                g.resource_amount[i] = 0;
            }
        }
    }
    if let Some(map) = translation(&saved["equipamentos"], EQUIPMENT.len(), equipment_by_id) {
        for slot in [&mut c.weapon, &mut c.shield, &mut c.armor] {
            translate_plus_one(slot, &map);
        }
    }
    let species_map = translation(&saved["especies"], SPECIES_COUNT, species_by_id);
    let species_now = |s: usize| species_map.as_ref().map_or(s, |m| m.get(s).map_or(0, |n| (*n).max(0) as usize));
    w.villages = list(&d["aldeias"]).iter().enumerate().map(|(i, v)| read_village(v, i)).collect();
    w.clans = list(&d["clas"])
        .iter()
        .enumerate()
        .map(|(id, c)| Clan {
            id,
            name: text(c, "nome"),
            species: kept_species(whole(c, "especie", 0)),
            martial: real(c, "marcialidade", 0.5),
            greed: real(c, "ganancia", 0.5),
            submission: real(c, "submissao", 0.5),
            closedness: real(c, "fechamento", 0.5),
            founded_at: whole(c, "fundadoEm", 0),
        })
        .collect();
    w.realms = list(&d["reinos"]).iter().enumerate().map(|(i, r)| read_realm(r, i)).collect();
    for v in &mut w.villages {
        v.species = species_now(v.species);
    }
    for r in &mut w.realms {
        r.species = species_now(r.species);
    }
    for k in &mut w.clans {
        k.species = species_now(k.species);
    }
    drop_broken_references(&mut w);

    // A world from before the resources would come without a single tree.
    if version < 2 {
        generation::sow_resources_in_old_world(&mut w);
    }

    for i in 0..w.grid.total {
        if w.grid.fire[i] > 0 {
            w.flames.add(i);
        }
    }
    // the taken ground follows from the buildings: one field less in the file and nothing to disagree
    for i in 0..w.grid.total {
        let b = w.grid.building[i] as usize;
        if b != 0 {
            w.grid.occupy(i, BD_FOOTPRINT[(b - 1) * 2] as i32, BD_FOOTPRINT[(b - 1) * 2 + 1] as i32);
        }
    }
    for id in 0..w.villages.len() {
        if w.villages[id].active {
            w.recompute_capacity(id);
            if d["ruas"].is_null() {
                crate::systems::urbanism::replan_streets(&mut w, id);
            }
        }
    }
    w.grid.mark_all_dirty();
    w.spatial.rebuild(&w.creatures);
    w.recompute_stats();
    crate::systems::weather::fill_sky(&mut w);
    Ok(w)
}

/// A damaged file must not bring the game down: what points outside the tables is dropped.
fn drop_broken_references(w: &mut World) {
    let (villages, realms) = (w.villages.len() as i64, w.realms.len() as i64);
    let bad = |v: i64, count: i64| v >= count || v < -1;
    let Grid { biome, building, resource, territory, village, total, .. } = &mut w.grid;
    let total = *total as i64;
    for i in 0..total as usize {
        if biome[i] as usize >= BIOME_COUNT {
            biome[i] = 0;
        }
        if building[i] as usize > BUILDING_COUNT {
            building[i] = 0;
        }
        if resource[i] as usize > RESOURCE_COUNT {
            resource[i] = 0;
        }
        if bad(territory[i] as i64, realms) {
            territory[i] = -1;
        }
        if bad(village[i] as i64, villages) {
            village[i] = -1;
        }
    }
    let c = &mut w.creatures;
    for i in 0..c.limit() {
        if c.alive[i] != 0 && (c.species[i] as usize >= SPECIES_COUNT || !c.x[i].is_finite() || !c.y[i].is_finite()) {
            c.remove(i);
        }
        if bad(c.target[i] as i64, c.capacity as i64) {
            c.target[i] = -1;
        }
        if bad(c.shelter[i] as i64, total) {
            c.shelter[i] = -1;
        }
        if bad(c.village[i] as i64, villages) {
            c.village[i] = -1;
        }
        if bad(c.realm[i] as i64, realms) {
            c.realm[i] = -1;
        }
        if bad(c.news[i] as i64, realms) {
            c.news[i] = -1;
        }
        for slot in [&mut c.weapon[i], &mut c.shield[i], &mut c.armor[i]] {
            if *slot as usize > EQUIPMENT.len() {
                *slot = 0;
            }
        }
        if c.load_material[i] as usize >= MATERIAL_COUNT {
            c.load_material[i] = 0;
        }
    }
    let (width, height) = (w.grid.width as i32, w.grid.height as i32);
    for v in &mut w.villages {
        v.x = v.x.clamp(0, width - 1);
        v.y = v.y.clamp(0, height - 1);
        v.level = v.level.clamp(1, 5);
        v.fringe.retain(|t| (*t as i64) < total);
        if bad(v.realm as i64, realms) {
            v.realm = -1;
        }
    }
    for r in &mut w.realms {
        r.villages.retain(|v| (*v as i64) < villages);
        if bad(r.capital as i64, villages) {
            r.capital = -1;
        }
        for set in [&mut r.known, &mut r.wars, &mut r.allies] {
            *set = set.iter().filter(|k| (0..realms).contains(&(*k as i64))).collect();
        }
        r.techs = r.techs.iter().filter(|t| (0..TECH_COUNT as i32).contains(t)).collect();
    }
    w.boats.retain(|b| (b.village as i64) < villages);
}
