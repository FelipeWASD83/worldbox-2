//! Tests of what came with version 2: seasons, well and bank, prices, professions, path search. Each one
//! compares the world with the mechanic against the same world without it.

mod common;

use common::*;
use sim::creatures::{MARK_SOLDIER, state};
use sim::data::*;
use sim::events::Origin;
use sim::grid::SEA_LEVEL;
use sim::systems::professions::{self as jobs, set_profession};
use sim::systems::seasons::{AUTUMN, SPRING, SUMMER, WINTER, season_of, snow_line, snowed};
use sim::systems::{civilization, ecology, economy, movement};
use sim::world::Village;
use sim::{EventKind, World, balance as bal, js};

/// A tick in the middle of a season of the second year.
fn middle_of(season: usize) -> i64 {
    TICKS_PER_YEAR + js::round((season as f64 + 0.5) * (TICKS_PER_YEAR as f64 / 4.0)) as i64
}

#[test]
fn seasons() {
    let mut seen = [false; 4];
    (0..TICKS_PER_YEAR).for_each(|t| seen[season_of(t)] = true);
    assert_eq!(seen, [true; 4]);
    assert!(snow_line(middle_of(WINTER)) > snow_line(middle_of(SUMMER)) + 30.0);

    let mut w = civilized("chk-estacoes");
    let mut snow_in = |season: usize| {
        w.tick = middle_of(season) - 1;
        run(&mut w, 6);
        tiles(&w.grid, |i| snowed(&w, i))
    };
    assert_eq!(snow_in(SUMMER), 0);
    let covered = snow_in(WINTER);
    assert!(covered as f64 > w.grid.total as f64 * 0.03, "{covered} tiles under snow");

    let growth = |season: usize| {
        let mut o = reload(&w);
        o.grid.vegetation.fill(0);
        o.tick = middle_of(season) - 30;
        run(&mut o, 60);
        o.grid.vegetation.iter().map(|v| *v as f64).sum::<f64>()
    };
    let (spring, winter) = (growth(SPRING), growth(WINTER));
    assert!(spring > winter * 2.2, "{spring} in spring, {winter} in winter");

    let v = first_active(&w);
    let mut yield_in = |season: usize, wells: i32| {
        w.villages[v].buildings[building::WELL] = wells;
        w.tick = middle_of(season);
        civilization::farm_yield(&w, &w.villages[v])
    };
    assert!(yield_in(AUTUMN, 0) > yield_in(WINTER, 0) * 2.0);
    assert!(yield_in(SUMMER, 0) < 1.0 && yield_in(SUMMER, 1) >= 1.0, "the well holds the drought");
    assert!(yield_in(AUTUMN, 2) > yield_in(AUTUMN, 0) * 1.15, "the well waters all year");
    yield_in(SUMMER, 0);

    // a hot dry world lights itself in summer
    let g = &mut w.grid;
    for i in 0..g.total {
        if g.is_land(i) {
            (g.temp[i], g.humidity[i], g.vegetation[i]) = (210, 40, 220);
        }
    }
    let before = w.count_of(EventKind::DryLightning);
    (0..40).for_each(|_| ecology::summer_fire(&mut w));
    assert!(w.count_of(EventKind::DryLightning) > before);

    w.tick = middle_of(WINTER) + 3;
    assert_eq!(season_of(reload(&w).tick), WINTER);
}

/// The same fire, in the same place, adds up to less fire inside a village with a well.
#[test]
fn well_puts_out_fires() {
    let mut base = civilized("chk-poco");
    run(&mut base, 400);
    let burning = |well: bool| {
        let mut total = 0;
        for _ in 0..3 {
            let mut w = reload(&base);
            let v = active(&w).find(|v| v.territory > 80).unwrap().id;
            if well {
                plant(&mut w, v, building::WELL);
            }
            for i in 0..w.grid.total {
                if w.grid.village[i] as usize == v && w.grid.is_land(i) {
                    w.grid.vegetation[i] = 240;
                }
            }
            w.tick = middle_of(SPRING);
            let (x, y) = (w.villages[v].x, w.villages[v].y);
            for (dx, dy) in [(2, 2), (-2, 1)] {
                let i = w.grid.idx(x + dx, y + dy);
                ecology::ignite(&mut w, i);
            }
            for _ in 0..300 {
                run(&mut w, 1);
                total += w.flames.iter().filter(|i| w.grid.village[*i] as usize == v).count();
            }
        }
        total
    };
    let (without, with) = (burning(false), burning(true));
    assert!((with as f64) < without as f64 * 0.6, "{with} with a well, {without} without");
}

#[test]
fn bank_keeps_and_grows_gold() {
    let mut w = civilized("chk-banco");
    run(&mut w, 200);
    let v = first_active(&w);
    let before = w.villages[v].gold_cap;
    plant(&mut w, v, building::BANK);
    assert!(w.villages[v].gold_cap >= before * bal::BANK_VAULT * 0.99);
    let r = w.villages[v].realm as usize;
    w.villages[v].stock[material::GOLD] = 500.0;
    w.realms[r].treasury = 1000.0;
    w.tick = bal::TRADE_INTERVAL * 100;
    economy::run(&mut w);
    assert!(w.villages[v].stock[material::GOLD] > 500.0 && w.realms[r].treasury > 1000.0);
    w.villages[v].stock[material::GOLD] = w.villages[v].gold_cap;
    economy::run(&mut w);
    assert!(w.villages[v].stock[material::GOLD] <= w.villages[v].gold_cap + 0.001);
}

#[test]
fn prices_follow_scarcity() {
    let mut w = civilized("chk-preco");
    run(&mut w, 200);
    let price = |w: &World| w.prices[material::FOOD] as f64;
    assert!((price(&w) - 1.0).abs() < 0.05);
    let mut market = |rounds: usize, food: fn(&Village) -> f64| {
        for _ in 0..rounds {
            w.villages.iter_mut().filter(|v| v.active).for_each(|v| v.stock[material::FOOD] = food(v));
            economy::run(&mut w);
        }
        price(&w)
    };
    let hunger = market(20, |_| 0.0);
    let plenty = market(40, |v| v.stock_cap);
    assert!(hunger > 1.3 && hunger <= bal::PRICE_MAX, "{hunger}");
    assert!((bal::PRICE_MIN..0.9).contains(&plenty), "{plenty}");
    assert!((price(&reload(&w)) - plenty).abs() < 1e-4);
}

#[test]
fn professions() {
    let mut w = civilized("chk-oficios");
    run(&mut w, 6000);
    let c = &w.creatures;
    let alive = || (0..c.limit()).filter(|i| c.is_alive(*i));
    let is_adult = |i: usize| c.age[i] as f64 >= c.longevity[i] as f64 * bal::ADULT_FRACTION;
    let mut count = [0; jobs::PROFESSIONS];
    for i in alive() {
        if !SPECIES[c.species[i] as usize].intelligent {
            assert_eq!(c.profession(i), jobs::NONE, "an animal with a trade");
        } else if c.village[i] >= 0 && !is_adult(i) {
            assert_eq!(c.profession(i), jobs::NONE, "a child with a trade");
        } else if c.village[i] >= 0 {
            count[c.profession(i) as usize] += 1;
            let v = &w.villages[c.village[i] as usize];
            assert!(c.profession(i) != jobs::MERCHANT || v.buildings[building::MARKET] > 0);
            assert!(c.profession(i) != jobs::SMITH || v.buildings[building::FORGE] > 0);
        }
    }
    let adults: i32 = count.iter().sum();
    assert!(adults > 20 && count[0] as f64 <= adults as f64 * 0.05, "{count:?}");
    assert!([jobs::FARMER, jobs::WOODCUTTER, jobs::BUILDER].iter().all(|j| count[*j as usize] > 0), "{count:?}");
    assert!(alive().filter(|i| c.skill[*i] > 0.3).count() as f64 > adults as f64 * 0.1);

    // the village shares its people by what is missing
    let v = active(&w).find(|v| v.population > 5).unwrap().id;
    let mut village = w.villages[v].clone();
    village.stock[material::FOOD] = 0.0;
    let hungry = jobs::quotas(&village, 40)[jobs::FARMER as usize];
    village.stock[material::FOOD] = village.stock_cap;
    let full = jobs::quotas(&village, 40)[jobs::FARMER as usize];
    assert!(hungry >= full * 1.5, "{hungry} and {full} of 40");
    let farmers_with = |food: fn(&Village) -> f64| {
        let mut o = reload(&w);
        for _ in 0..12 {
            o.villages.iter_mut().filter(|v| v.active).for_each(|v| v.stock[material::FOOD] = food(v));
            jobs::run(&mut o);
        }
        active(&o).map(|v| v.professions[jobs::FARMER as usize]).sum::<i32>()
    };
    let (hungry, full) = (farmers_with(|v| v.population as f64 * 3.0), farmers_with(|v| v.stock_cap));
    assert!(hungry > full, "{hungry} and {full}");

    // what each one goes out for
    village.stock[material::WOOD] = 0.0;
    assert_eq!(jobs::what_to_fetch(&village, jobs::SCHOLAR), None);
    assert_eq!(jobs::what_to_fetch(&village, jobs::WOODCUTTER), Some(material::WOOD));
    village.stock[material::FOOD] = 0.0;
    assert_eq!(jobs::what_to_fetch(&village, jobs::SCHOLAR), Some(material::FOOD));
    assert_eq!(jobs::what_to_fetch(&village, jobs::WOODCUTTER), Some(material::FOOD));

    // the same load delivered by a master and by an apprentice
    let someone = |o: &World, adult: bool| {
        let c = &o.creatures;
        (0..c.limit())
            .find(|i| {
                c.is_alive(*i)
                    && c.village[*i] as usize == v
                    && SPECIES[c.species[*i] as usize].intelligent
                    && (!adult || c.age[*i] as f64 > c.longevity[*i] as f64 * bal::ADULT_FRACTION)
            })
            .unwrap()
    };
    let delivery = |skill: f32| {
        let mut o = reload(&w);
        o.villages[v].stock = village.stock;
        let who = someone(&o, false);
        let (x, y) = (o.villages[v].x as f32 + 0.5, o.villages[v].y as f32 + 0.5);
        let c = &mut o.creatures;
        set_profession(c, who, jobs::WOODCUTTER);
        c.skill[who] = skill;
        (c.x[who], c.y[who]) = (x, y);
        c.load[who] = bal::WORK_LOAD as f32;
        c.load_material[who] = material::WOOD as u8;
        c.state[who] = state::RETURNING;
        o.advance();
        o.villages[v].stock[material::WOOD]
    };
    let (master, apprentice) = (delivery(1.0), delivery(0.0));
    assert!(master > apprentice * 1.3, "{master} and {apprentice}");

    let training = |barracks: i32| {
        let mut o = reload(&w);
        o.villages[v].buildings[building::BARRACKS] = barracks;
        let who = someone(&o, true);
        o.creatures.marks[who] |= MARK_SOLDIER;
        o.creatures.xp[who] = 0.0;
        (0..10).for_each(|_| jobs::run(&mut o));
        o.creatures.xp[who]
    };
    assert!(training(1) > 1.0 && training(0) == 0.0);

    let back = reload(&w);
    assert!((0..c.limit()).all(|i| {
        c.profession(i) == back.creatures.profession(i) && (c.skill[i] - back.creatures.skill[i]).abs() <= 1e-6
    }));
}

/// A flat field with a lake shaped as a U, open to the left, and a deer at the bottom of it.
fn cove() -> (World, usize) {
    let mut w = World::new(sim::MAP_SIZES[0], "chk-caminho");
    let g = &mut w.grid;
    g.alt.fill(SEA_LEVEL + 30);
    g.biome.fill(biome::PLAINS as u8);
    g.temp.fill(140);
    let mut water = |x: i32, y: i32| {
        let i = g.idx(x, y);
        g.alt[i] = SEA_LEVEL - 20;
        g.biome[i] = biome::LAKE as u8;
    };
    for e in 0..3 {
        (60..=90).for_each(|x| {
            water(x, 50 + e);
            water(x, 90 + e);
        });
        (50..=92).for_each(|y| water(90 + e, y));
    }
    let deer = w.spawn(species::DEER, 85.5, 71.5, 999999.0, Origin::Natural).unwrap();
    (w, deer)
}

/// Keeps sending the creature to the tile. Ticks it took, or none.
fn walk(w: &mut World, who: usize, to: (i16, i16), most: usize) -> Option<usize> {
    (0..most).find(|_| {
        let c = &mut w.creatures;
        (c.dest_x[who], c.dest_y[who]) = to;
        c.state[who] = state::SEEKING_FOOD;
        movement::run(w);
        w.tick += 1;
        let c = &w.creatures;
        (c.x[who] as f64 - to.0 as f64 - 0.5).hypot(c.y[who] as f64 - to.1 as f64 - 0.5) < 1.5
    })
}

#[test]
fn path_search_goes_around() {
    let (mut w, deer) = cove();
    w.routes.per_tick = 0;
    assert_eq!(walk(&mut w, deer, (110, 71), 1500), None, "without the search it stays in the cove");
    let (mut w, deer) = cove();
    assert!(walk(&mut w, deer, (110, 71), 1500).is_some());

    // and the fish goes around the land the same way
    let mut w = World::new(sim::MAP_SIZES[0], "chk-caminho-agua");
    let g = &mut w.grid;
    g.alt.fill(SEA_LEVEL - 30);
    g.biome.fill(biome::OCEAN as u8);
    for y in 30..=110 {
        for x in 70..=73 {
            let i = g.idx(x, y);
            g.alt[i] = SEA_LEVEL + 20;
            g.biome[i] = biome::PLAINS as u8;
        }
    }
    let fish = w.spawn(species::FISH, 60.5, 70.5, 999999.0, Origin::Natural).unwrap();
    assert!(walk(&mut w, fish, (85, 70), 3000).is_some());
}

/// A hundred creatures stuck in the same tick do not make a hundred searches.
#[test]
fn searches_per_tick_have_a_cap() {
    let (mut w, _) = cove();
    for k in 0..100 {
        let i = w.spawn(species::DEER, 89.4, 60.0 + k as f64 * 0.25, 999999.0, Origin::Natural).unwrap();
        (w.creatures.dest_x[i], w.creatures.dest_y[i]) = (110, 71);
        w.creatures.state[i] = state::SEEKING_FOOD;
    }
    let before = w.routes.total_searches;
    (0..8).for_each(|_| movement::run(&mut w));
    let made = w.routes.total_searches - before;
    assert!(made > 0 && made <= bal::PATHS_PER_TICK as u64, "{made} searches");
}
