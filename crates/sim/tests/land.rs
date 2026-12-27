//! Regression tests of the ground: generation, resources, fire, volcanoes, rivers, buildings on the map.
//! Each case was a real defect that went unnoticed once.

mod common;

use common::*;
use sim::data::*;
use sim::generation::Options;
use sim::{MAP_SIZES, balance as bal, powers};

/// Size and land combinations that used to break.
#[test]
fn every_size_generates() {
    for size in MAP_SIZES {
        for land in [0.15, 0.25, 0.4, 0.7] {
            let w = with(size.id, &format!("chk-{}-{land}", size.id), Options { land, civilizations: 2, ..Options::default() });
            assert!(w.creatures.count() > 0, "{} with {land} of land", size.id);
        }
    }
}

#[test]
fn search_around_respects_the_radius() {
    let mut w = world("pequeno", "chk-raio", 0);
    w.spatial.rebuild(&w.creatures);
    let c = &w.creatures;
    let who = (0..c.limit()).find(|i| c.is_alive(*i)).unwrap();
    let (x, y) = (c.x[who] as f64, c.y[who] as f64);
    let mut visited = 0;
    w.spatial.around(c, x, y, 2.2, |i, _| {
        visited += 1;
        assert!((c.x[i] as f64 - x).hypot(c.y[i] as f64 - y) <= 2.201);
        true
    });
    assert!(visited > 0);
}

#[test]
fn born_with_resources() {
    let w = world("medio", "chk-recursos", 2);
    let g = &w.grid;
    let mut count = [0; RESOURCE_COUNT];
    (0..g.total).filter(|i| g.resource[*i] != 0).for_each(|i| count[g.resource[i] as usize - 1] += 1);
    assert!(count.iter().filter(|n| **n > 0).count() >= 5, "{count:?}");
    let most = |m: usize| (0..RESOURCE_COUNT).filter(|r| RES_MATERIAL[*r] == m).map(|r| count[r]).max().unwrap();
    assert!(most(material::WOOD) > 50);
    assert!(most(material::FOOD) > 20);
    assert!(count[resource::IRON] > 0);
    assert_eq!(reload(&w).grid.resource, g.resource);
}

#[test]
fn wildlife_stays_lean() {
    let mut w = world("medio", "chk-fauna", 0);
    assert!(w.creatures.count() < 1400, "{}", w.creatures.count());
    run(&mut w, 6000);
    assert!(w.creatures.count() < 2600, "{}", w.creatures.count());
}

/// Objects of more than one tile: occupancy, roads and windmill.
#[test]
fn buildings_own_their_tiles() {
    let mut w = civilized("chk-urbano");
    run(&mut w, 9000);
    let g = &w.grid;
    for i in (0..g.total).filter(|i| g.building[*i] != 0) {
        let k = g.building[i] as usize - 1;
        let (x, y) = g.xy(i);
        for dy in 0..BD_FOOTPRINT[k * 2 + 1] as i32 {
            for dx in 0..BD_FOOTPRINT[k * 2] as i32 {
                if g.inside(x + dx, y + dy) {
                    assert_eq!(g.occupancy[g.idx(x + dx, y + dy)], i as i32, "{} at {x},{y}", BUILDINGS[k].id);
                }
            }
        }
    }
    assert!(tiles(g, |i| g.road[i] == 1) > 40, "villages open roads");
    assert_eq!(tiles(g, |i| g.road[i] == 1 && (g.building[i] != 0 || g.is_water(i))), 0);
    assert!(!buildings(g, building::WINDMILL).is_empty());
    assert!(buildings(g, building::FARM).len() > 10);
    assert!(active(&w).map(|v| v.houses).sum::<i32>() > 20);
}

/// The house is the ruler of the scale: nothing that grows from the ground is taller, and a person is about a
/// quarter of its height.
#[test]
fn sizes_respect_the_house() {
    let house = [BD_SPRITE[building::HOUSE * 2], BD_SPRITE[building::HOUSE * 2 + 1]];
    assert!(house[0] <= 3.0 && house[1] <= 4.0);
    for (r, def) in RESOURCES.iter().enumerate() {
        let limit = if r == resource::BERRY_BUSH { [1.0, 1.0] } else { [2.6, 3.8] };
        let (w, h) = (RES_SPRITE[r * 2], RES_SPRITE[r * 2 + 1]);
        assert!(w <= limit[0] && h <= limit[1], "{} {w}x{h}", def.id);
        assert!(h <= house[1], "{} is taller than a house", def.id);
    }
    for (s, def) in SPECIES.iter().enumerate() {
        let monster = def.category == Category::Monster;
        let limit = if def.intelligent { [1.0, 1.3] } else if monster { [3.0, 2.0] } else { [1.5, 1.1] };
        let (w, h) = (SP_BUILD[s * 2], SP_BUILD[s * 2 + 1]);
        assert!(w <= limit[0] && h <= limit[1], "{} {w}x{h}", def.id);
        assert!(!def.intelligent || h <= house[1] * 0.4, "{} next to a house", def.id);
    }
}

/// There were once three radiuses, one to choose the lot, one to count and one to clean, and the world filled
/// with ghost buildings.
#[test]
fn village_sees_what_it_builds() {
    let mut w = civilized("chk-contagem");
    run(&mut w, 12000);
    let g = &w.grid;
    let on_map = tiles(g, |i| g.building[i] != 0);
    let ruins = buildings(g, building::RUIN).len();
    let natural = tiles(g, |i| g.building[i] != 0 && BD_NATURAL[g.building[i] as usize - 1] == 1);
    let counted = active(&w).flat_map(|v| v.buildings).sum::<i32>() as usize;
    let ownerless = tiles(g, |i| g.building[i] != 0 && w.active_village(g.village[i] as i32).is_none());
    assert!((counted + ruins + natural) as f64 >= on_map as f64 * 0.9, "{counted} + {ruins} + {natural} of {on_map}");
    assert!(ownerless <= ruins + natural, "{ownerless} without a living owner, {ruins} ruins");
    assert_eq!(tiles(g, |i| g.occupancy[i] >= 0 && g.building[g.occupancy[i] as usize] == 0), 0);
}

#[test]
fn ruins_crumble() {
    let mut w = world("pequeno", "chk-ruinas", 2);
    let mut placed = 0;
    for i in (0..w.grid.total).step_by(37) {
        let g = &mut w.grid;
        if placed < 120 && g.is_land(i) && g.building[i] == 0 && g.occupancy[i] == -1 {
            g.building[i] = building::RUIN as u8 + 1;
            g.occupy(i, 1, 1);
            placed += 1;
        }
    }
    run(&mut w, 4000);
    let left = buildings(&w.grid, building::RUIN).len();
    assert!((left as f64) < placed as f64 * 0.5, "{placed} became {left}");
}

/// One lightning once burned 36% of the land and left three thousand fires lit forever, because lava and burnt
/// ground lit themselves again.
#[test]
fn one_fire_does_not_burn_the_world() {
    let mut w = world("medio", "chk-fogo", 0);
    w.volcanoes.clear();
    w.summer_lightning = false;
    let at = (0..w.grid.total).find(|i| w.grid.biome[*i] as usize == biome::FOREST).unwrap();
    let (x, y) = w.grid.xy(at);
    powers::use_power(&mut w, powers::by_id("raio").unwrap(), x as f64, y as f64, 2.0, 0);
    let land = tiles(&w.grid, |i| w.grid.is_land(i));
    run(&mut w, 4000);
    let burnt = tiles(&w.grid, |i| w.grid.biome[i] as usize == biome::ASHES);
    assert_eq!(w.flames.len(), 0);
    assert!((burnt as f64) < land as f64 * 0.15, "{burnt} of {land}");
}

#[test]
fn volcano_throws_lava() {
    let mut w = with("medio", "chk-vulcao", Options { mountains: 0.9, civilizations: 0, ..Options::default() });
    assert!(!w.volcanoes.is_empty());
    let lava = |w: &sim::World| tiles(&w.grid, |i| w.grid.biome[i] as usize == biome::LAVA);
    let before = lava(&w);
    let mut in_the_air = false;
    for _ in 0..3000 {
        run(&mut w, 1);
        in_the_air |= !w.bombs.is_empty();
    }
    assert!(in_the_air);
    assert!(lava(&w) > before, "{before} became {}", lava(&w));
    assert!(w.bombs.len() < 400);
}

#[test]
fn ground_does_not_fill_up() {
    let mut w = civilized("chk-chao");
    let cones = buildings(&w.grid, building::VOLCANO).len();
    assert!(cones > 0 && cones == w.volcanoes.len());
    let land = tiles(&w.grid, |i| w.grid.is_land(i)) as f64;
    let beach = tiles(&w.grid, |i| w.grid.biome[i] as usize == biome::BEACH) as f64;
    assert!(beach / land > 0.04, "the beach is a wide strip: {}", beach / land);

    // [wood, food, stone] shares of the land, and what grew where nothing should
    let census = |w: &sim::World| {
        let g = &w.grid;
        let (mut n, mut frozen, mut land) = ([0.0; 3], 0, 0.0);
        for i in (0..g.total).filter(|i| g.is_land(*i)) {
            land += 1.0;
            if g.resource[i] == 0 {
                continue;
            }
            n[match RES_MATERIAL[g.resource[i] as usize - 1] {
                material::WOOD => 0,
                material::FOOD => 1,
                _ => 2,
            }] += 1.0;
            frozen += [biome::PEAK, biome::ICE].contains(&(g.biome[i] as usize)) as i32;
        }
        (n.map(|v| v / land), frozen)
    };
    assert_eq!(census(&w).1, 0, "nothing grows on peaks and sea ice");
    run(&mut w, 30000);
    let (share, frozen) = census(&w);
    assert!(share.iter().sum::<f64>() < 0.5, "{share:?}");
    // 30% of slack: the cap is the target of a control that measures from time to time
    assert!(share[0] <= bal::GROUND_CAP[0] * 1.3, "{share:?}");
    assert!(share[1] <= bal::GROUND_CAP[1] * 1.3 && share[1] > 0.03, "{share:?}");
    assert_eq!(frozen, 0, "regrowth took a plant to the wrong biome");
    let g = &w.grid;
    assert!(tiles(g, |i| g.biome[i] as usize == biome::LAVA) * 100 < g.total, "lava cools down");
    assert_eq!(buildings(g, building::VOLCANO).len(), cones, "the volcano survives its own lava");

    // farms gather around the mill instead of being sprinkled over the village
    let farms = buildings(g, building::FARM);
    if !buildings(g, building::WINDMILL).is_empty() && !farms.is_empty() {
        let near = farms.iter().filter(|i| {
            let (x, y) = g.xy(**i);
            (-8..=8).any(|dy| {
                (-8..=8).any(|dx| {
                    g.inside(x + dx, y + dy)
                        && g.building[g.idx(x + dx, y + dy)] as usize == building::WINDMILL + 1
                })
            })
        });
        let share = near.count() as f64 / farms.len() as f64;
        assert!(share > 0.4, "{share} of {} farms", farms.len());
    }
}

#[test]
fn rivers_reach_the_sea() {
    let mut with_lake = 0;
    for seed in ["agua-a", "agua-b", "agua-c"] {
        let w = world("medio", seed, 0);
        let g = &w.grid;
        let is = |i: usize, b: usize| g.biome[i] as usize == b;
        let river = tiles(g, |i| is(i, biome::RIVER));
        let lake = tiles(g, |i| is(i, biome::LAKE));
        let land = tiles(g, |i| g.is_land(i));
        let wet = river as f64 / (land + river + lake) as f64;
        assert!((0.008..=0.08).contains(&wet), "{seed}: {wet} of river");
        let mouths = tiles(g, |i| {
            let (x, y) = g.xy(i);
            is(i, biome::RIVER)
                && g.neighbors8(x, y)
                    .as_slice()
                    .iter()
                    .any(|n| [biome::OCEAN, biome::SHALLOWS, biome::DEEP_OCEAN].contains(&(g.biome[*n as usize] as usize)))
        });
        assert!(mouths >= 8, "{seed}: {mouths} tiles of mouth");
        with_lake += (lake > 0) as i32;

        // thin at the spring and wide at the mouth: proof that the flow adds up
        let mut widths = Vec::new();
        for y in 0..g.height {
            let row: Vec<bool> = (0..g.width).map(|x| is(y * g.width + x, biome::RIVER)).collect();
            widths.extend(row.split(|r| !r).map(<[bool]>::len).filter(|n| *n > 0));
        }
        assert_eq!(widths.iter().min(), Some(&1), "{seed}: not one brook");
        assert!(widths.iter().max() >= Some(&3), "{seed}: {:?}", widths.iter().max());
    }
    assert!(with_lake >= 2);

    // fresh water never sits in a puddle by itself
    let w = world("pequeno", "agua-d", 0);
    let g = &w.grid;
    let alone = tiles(g, |i| {
        let (x, y) = g.xy(i);
        g.biome[i] as usize == biome::RIVER
            && !g.neighbors8(x, y).as_slice().iter().any(|n| g.is_water(*n as usize))
    });
    assert_eq!(alone, 0);
}

/// Penguins used to stroll across the desert and crocodiles over the snow. Most of each wild species is in its own land.
#[test]
fn animals_keep_to_their_land() {
    let mut w = world("medio", "chk-casa", 4);
    run(&mut w, 8000);
    let c = &w.creatures;
    let (mut all, mut home) = (0, 0);
    for s in WILD_SPECIES {
        let mine: Vec<usize> = (0..c.limit()).filter(|i| c.is_alive(*i) && c.species[*i] as usize == s).collect();
        let at_home = mine.iter().filter(|i| SPECIES[s].biomes.contains(&(w.grid.biome[w.grid.idx(c.x[**i] as i32, c.y[**i] as i32)] as usize))).count();
        println!("{} {at_home}/{}", SPECIES[s].id, mine.len());
        all += mine.len();
        home += at_home;
    }
    assert!(home * 100 >= all * 70, "{home} of {all}");
}
