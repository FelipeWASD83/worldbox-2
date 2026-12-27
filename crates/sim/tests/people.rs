//! Regression tests of the peoples: houses, sea, politics, fog, technology, traits, powers.

mod common;

use common::*;
use sim::data::*;
use sim::events::Origin;
use sim::generation::Options;
use sim::systems::{culture, genetics, knowledge};
use sim::{Cause, Event, EventKind, Motive, World, powers, save};

/// Runs and hands every event to `see`.
fn watch(w: &mut World, ticks: usize, mut see: impl FnMut(&Event)) {
    for _ in 0..ticks {
        w.advance();
        w.events.drain(..).for_each(|e| see(&e));
    }
}

#[test]
fn migration_choice_survives_the_save() {
    let mut w = world("pequeno", "chk-save", 2);
    w.migration = false;
    run(&mut w, 50);
    let back = reload(&w);
    assert!(!back.migration);
    assert_eq!(back.tick, w.tick);
    assert_eq!(back.creatures.count(), w.creatures.count());
}

#[test]
fn slow_systems_are_timed_too() {
    let mut w = world("pequeno", "chk-medidor", 2);
    // an idle system can take less than the clock can see, so "was timed" is "the mark is gone", not "above zero"
    w.systems.iter_mut().for_each(|s| s.cost_ms = -1.0);
    run(&mut w, 1200);
    let never: Vec<&str> = w.systems.iter().filter(|s| s.cost_ms < 0.0).map(|s| s.id).collect();
    assert!(never.is_empty(), "never timed: {never:?}");
}

/// The save once matched field by field and the game still froze on the first tick after loading.
#[test]
fn loaded_world_keeps_running() {
    let mut w = world("medio", "chk-continuar", 3);
    run(&mut w, 3000);
    let mut back = reload(&w);
    run(&mut back, 600);
    let mut villages = active(&back).peekable();
    if villages.peek().is_some() {
        assert!(villages.any(|v| v.buildings.iter().any(|n| *n > 0)));
    }
    assert!(active(&back).all(|v| v.stock[material::WOOD].is_finite()));
}

/// Counts by origin, over three seeds. The first version added up every birth and passed with the whole
/// housing system deleted.
#[test]
fn houses_are_the_main_way_to_grow() {
    let (mut inside, mut outside) = (0, 0);
    let (mut mines, mut in_rock) = (0, 0);
    for seed in ["chk-v4", "chk-v4b", "chk-v4c"] {
        let mut w = civilized(seed);
        watch(&mut w, 20000, |e| {
            if let Event::Born { species, origin, .. } = e
                && SPECIES[*species].intelligent
            {
                inside += (*origin == Origin::House) as i32;
                outside += (*origin == Origin::Immigration) as i32;
            }
        });
        let g = &w.grid;
        for i in buildings(g, building::MINE) {
            let (x, y) = g.xy(i);
            let [wide, deep] = BUILDINGS[building::MINE].footprint.map(|v| v as i32);
            mines += 1;
            in_rock += (0..deep).any(|dy| (0..wide).any(|dx| g.is_mountain(g.idx(x + dx, y + dy)))) as i32;
        }
        if seed != "chk-v4" {
            continue;
        }
        for v in active(&w) {
            let real = tiles(g, |i| g.village[i] as usize == v.id) as f64;
            let off = (real - v.territory as f64).abs() / real;
            assert!(real < 30.0 || off < 0.12, "{}: {real} tiles, {} counted", v.name, v.territory);
        }
        let c = &w.creatures;
        let sheltered: Vec<usize> = (0..c.limit()).filter(|i| c.is_alive(*i) && c.shelter[*i] >= 0).collect();
        assert!(!sheltered.is_empty());
        assert!(sheltered.iter().all(|i| c.shelter_time[*i] > 0.0), "someone is stuck indoors");
    }
    assert!(inside > 450 && inside > outside, "{inside} at home, {outside} from outside");
    assert!(mines == 0 || in_rock > 0, "none of the {mines} mines goes into the rock");
}

#[test]
fn ships_fish_and_colonize() {
    let op = Options { islands: 0.85, land: 0.32, ..Options::default() };
    let mut w = with("medio", "chk-mar", op);
    teach_everything(&mut w);
    run(&mut w, 40000);
    let g = &w.grid;
    let ports = buildings(g, building::PORT);
    assert!(ports.len() >= 2, "{} ports", ports.len());
    for i in ports {
        let (x, y) = g.xy(i);
        let (width, depth) = (BD_FOOTPRINT[building::PORT * 2] as i32, BD_FOOTPRINT[building::PORT * 2 + 1] as i32);
        let sea = (-1..=depth).flat_map(|dy| (-1..=width).map(move |dx| (x + dx, y + dy))).filter(|(x, y)| {
            g.inside(*x, *y) && g.is_water(g.idx(*x, *y)) && g.biome[g.idx(*x, *y)] as usize != biome::RIVER
        });
        assert!(sea.count() >= 3, "port at {x},{y} far from the water");
    }
    assert!(w.boats.len() >= 2);
    assert!(w.count_of(EventKind::BoatDocked) > 0);
    assert!(w.count_of(EventKind::BoatColonized) > 0);
    for b in &w.boats {
        assert!(g.is_water(g.idx(g.clamp_x(b.x as i32), g.clamp_y(b.y as i32))), "boat aground");
    }
    assert_eq!(reload(&w).boats.len(), w.boats.len());
}

#[test]
fn offices_wealth_and_dynasties() {
    let mut w = civilized("chk-politica");
    let (mut crowned, mut same_house, mut seen) = (0, 0, Vec::new());
    watch(&mut w, 30000, |e| {
        if let Event::Crowned { house, .. } = e {
            crowned += 1;
            same_house += seen.contains(house) as i32;
            seen.push(*house);
        }
    });
    let c = &w.creatures;
    let people: Vec<usize> =
        (0..c.limit()).filter(|i| c.is_alive(*i) && SP_CIVILIZED[c.species[*i] as usize] == 1).collect();
    let share = |test: &dyn Fn(usize) -> bool| {
        people.iter().filter(|i| test(**i)).count() as f64 / people.len().max(1) as f64
    };
    assert!(people.is_empty() || share(&|i| c.wealth[i] > 0.0) > 0.5, "work becomes money");
    assert!(people.is_empty() || share(&|i| c.family[i] >= 0) > 0.7, "families go on");
    for v in active(&w) {
        assert!(v.ruler >= 0 && c.is_alive(v.ruler as usize), "{} has no ruler", v.name);
        let richest = (0..c.limit())
            .filter(|i| c.is_alive(*i) && c.village[*i] as usize == v.id)
            .map(|i| c.wealth[i])
            .fold(-1.0, f32::max);
        // the holder has the bonus of the office, so it may be a little below the top
        assert!(c.wealth[v.ruler as usize] >= richest * 0.8, "{} is not ruled by the richest", v.name);
    }
    let realms: Vec<_> = w.realms.iter().filter(|r| r.active).collect();
    for r in &realms {
        assert!(r.king >= 0 && c.is_alive(r.king as usize), "{} has no king", r.name);
        assert!(r.royal_house < 0 || c.family[r.king as usize] as i32 == r.royal_house);
    }
    assert!(crowned > 3 && same_house > 0, "{crowned} crowned, {same_house} of the same house");
    assert!(realms.is_empty() || realms.iter().any(|r| r.treasury > 0.0));

    let back = reload(&w);
    for (a, b) in back.realms.iter().zip(&w.realms).filter(|(a, _)| a.active) {
        assert_eq!((a.king, a.royal_house), (b.king, b.royal_house));
    }
    for (a, b) in back.villages.iter().zip(&w.villages).filter(|(a, _)| a.active) {
        assert_eq!(a.ruler, b.ruler);
    }
    assert!((0..c.limit()).all(|i| (back.creatures.wealth[i] - c.wealth[i]).abs() <= 0.01));
}

#[test]
fn fog_war_and_rebellion() {
    let mut w = civilized("chk-politica2");
    let start: Vec<i32> = w.realms.iter().filter(|r| r.active).map(|r| r.id as i32).collect();
    assert!(start.iter().all(|r| w.realms[*r as usize].known.is_empty()), "nobody is born knowing the others");
    w.change_relation(start[0], start[1], -50.0);
    assert_eq!(w.relation(start[0], start[1]), 0.0, "no diplomacy inside the fog");
    watch(&mut w, 30000, |e| {
        if let Event::WarDeclared { motive, .. } = e {
            assert_ne!(*motive, Motive::Undeclared);
        }
    });
    assert!(w.realms.iter().filter(|r| r.active).any(|r| !r.known.is_empty()));
    assert!(w.clans.len() > 8);

    let v = could_rebel(&w, 20).expect("a village to rebel");
    let old = w.villages[v].realm;
    let land = |w: &World| tiles(&w.grid, |i| w.grid.village[i] as usize == v);
    let before = land(&w);
    assert!(culture::try_rebel(&mut w, v, true));
    let new = w.villages[v].realm;
    assert_ne!(new, old);
    assert_eq!(w.realms[new as usize].species, w.realms[old as usize].species);
    assert!(w.at_war(new, old));
    let after = tiles(&w.grid, |i| w.grid.village[i] as usize == v && w.grid.territory[i] as i32 == new);
    assert!(before > 0 && before == after, "{after} of {before} tiles went along");
    assert!(w.creatures.is_alive(w.realms[new as usize].king as usize));

    let back = reload(&w);
    assert!(back.realms.iter().zip(&w.realms).all(|(a, b)| !a.active || a.known.len() == b.known.len()));
    assert_eq!(back.clans.len(), w.clans.len());
}

#[test]
fn discovery_and_building_material() {
    let mut w = world("medio", "chk-tecnologia", 4);
    for r in w.realms.iter().filter(|r| r.active) {
        assert_eq!((r.era, r.techs.len()), (0, STARTING_TECHS.len()));
        assert!(!r.techs.has(tech::SHELTER as i32));
    }
    run(&mut w, 3000);
    let newest = |w: &World| {
        (0..w.grid.total).filter(|i| w.grid.building[*i] != 0).map(|i| material_at(w, i)).max().unwrap_or(0)
    };
    assert!(newest(&w) < 2, "the young world does not know stone");
    // Nothing is raised above what the realm knows. Looked at as each work appears: later the building may be of
    // whoever conquered the village or took the ground.
    let mut used = [false; 4];
    let mut stood = w.grid.building.clone();
    for _ in 0..900 {
        run(&mut w, 10);
        for i in 0..w.grid.total {
            let b = w.grid.building[i] as usize;
            if b != 0 && stood[i] == 0 && BD_NATURAL[b - 1] == 0 && b - 1 != building::RUIN {
                let Some(r) = realm_of_tile(&w, i) else { continue };
                used[material_at(&w, i)] = true;
                assert!(material_at(&w, i) <= knowledge::best_material(Some(&w.realms[r])) as usize);
            }
        }
        stood.copy_from_slice(&w.grid.building);
    }
    assert!(used.iter().filter(|u| **u).count() > 1, "{used:?}");
    assert!(w.count_of(EventKind::TechDiscovered) > 6);
    let realms = || w.realms.iter().filter(|r| r.active);
    assert!(realms().any(|r| r.era > 0));
    assert!(realms().all(|r| r.techs.iter().all(|t| TECHS[t as usize].requires.iter().all(|q| r.techs.has(*q as i32)))));
    assert!(!buildings(&w.grid, building::CAMPFIRE).is_empty());

    // whoever learns masonry builds in stone from then on
    let ahead = w.realms.iter().find(|r| r.active && r.villages.len() > 1).expect("a realm to push ahead").id;
    knowledge::learn(&mut w, ahead, tech::MASONRY);
    assert_eq!(knowledge::best_material(Some(&w.realms[ahead])), 2);
    let mine = |w: &World| -> Vec<bool> {
        (0..w.grid.total).map(|i| w.grid.building[i] != 0 && realm_of_tile(w, i) == Some(ahead)).collect()
    };
    let before = mine(&w);
    run(&mut w, 4000);
    let after = mine(&w);
    assert!((0..w.grid.total).any(|i| {
        after[i] && !before[i] && BD_NATURAL[w.grid.building[i] as usize - 1] == 0 && material_at(&w, i) >= 2
    }));
    assert!(BUILD_MATERIALS[3].factor > BUILD_MATERIALS[0].factor * 1.8);

    if let Some(v) = could_rebel(&w, -1) {
        let old = w.villages[v].realm as usize;
        let (knew, era) = (w.realms[old].techs.len(), w.realms[old].era);
        if culture::try_rebel(&mut w, v, true) {
            let new = &w.realms[w.villages[v].realm as usize];
            assert_eq!((new.techs.len(), new.era), (knew, era), "the rebel keeps what it knew");
        }
    }
    let back = reload(&w);
    assert!(back.realms.iter().zip(&w.realms).all(|(a, b)| !a.active || a.techs == b.techs));
    assert_eq!(back.grid.finish, w.grid.finish);
}

#[test]
fn traits_and_mixed_peoples() {
    let mut w = civilized("chk-genetica");
    // They start knowing each other: the fog has its own tests, and here the question is whether peoples in
    // contact mix without anyone ordering it.
    let ids: Vec<i32> = w.realms.iter().map(|r| r.id as i32).collect();
    for r in &mut w.realms {
        ids.iter().filter(|o| **o != r.id as i32).for_each(|o| r.known.add(*o));
    }
    run(&mut w, 30000);
    assert!(w.count_of(EventKind::HybridBorn) > 0);
    let c = &w.creatures;
    let (mut people, mut with_trait) = (0, 0);
    for i in (0..c.limit()).filter(|i| c.is_alive(*i)) {
        if SPECIES[c.species[i] as usize].intelligent {
            people += 1;
            with_trait += (c.traits[i] != 0) as i32;
        } else {
            assert_eq!(c.traits[i], 0, "an animal with a trait");
        }
        for t in (0..TRAIT_COUNT).filter(|t| c.traits[i] & (1 << t) != 0) {
            assert_eq!(c.traits[i] & TRAIT_OPPOSITES[t], 0, "a trait and its opposite");
        }
    }
    assert!(people == 0 || with_trait as f64 > people as f64 * 0.3, "{with_trait} of {people}");

    let mut life_with = |mask: u32| {
        let i = w.spawn(species::HUMAN, 10.0, 10.0, 0.0, Origin::Natural).unwrap();
        w.creatures.traits[i] = mask;
        let life = genetics::max_life(&w.creatures, i);
        w.kill(i, Cause::Player, None);
        life
    };
    let (strong, common, puny) = (life_with(1 << trait_::STRONG), life_with(0), life_with(1 << trait_::PUNY));
    assert!(strong > common && common > puny);

    let i = w.spawn(species::HUMAN, 10.0, 10.0, 0.0, Origin::Natural).unwrap();
    w.creatures.traits[i] = 1 << trait_::IMMORTAL;
    w.creatures.age[i] = w.creatures.longevity[i] + 1e6;
    w.advance();
    assert!(w.creatures.is_alive(i), "the immortal died of old age");
    w.kill(i, Cause::Player, None);

    use species::{DWARF, ELF, FOX, HUMAN, HUMAN_ELF, ORC, WOLF};
    assert!(genetics::can_cross(HUMAN, ELF) && genetics::can_cross(HUMAN, DWARF));
    assert!(!genetics::can_cross(ELF, DWARF), "they hate each other too much");
    assert!(!genetics::can_cross(HUMAN, ORC) && !genetics::can_cross(ELF, ORC));
    assert!(!genetics::can_cross(WOLF, FOX));
    assert_eq!(genetics::child_species(&mut w.rng, HUMAN, ELF), HUMAN_ELF);
    assert!([HUMAN, HUMAN_ELF].contains(&genetics::child_species(&mut w.rng, HUMAN_ELF, HUMAN)));
    assert_eq!(reload(&w).creatures.traits, w.creatures.traits);
}

/// The square brush reaches its corners, and the loose one leaves ground untouched.
#[test]
fn brushes_have_their_shapes() {
    use sim::powers::Tip;
    let paint = powers::by_id("bioma_deserto").unwrap();
    let count = |tip| {
        let mut w = world("pequeno", "chk-pincel", 0);
        w.grid.alt.fill(150);
        w.grid.biome.fill(biome::PLAINS as u8);
        sim::powers::use_tool(&mut w, paint, 60.0, 60.0, 10.0, 0, tip);
        (tiles(&w.grid, |i| w.grid.biome[i] as usize == biome::DESERT), w.grid.biome[w.grid.idx(69, 69)] as usize == biome::DESERT)
    };
    let (round, square, loose) = (count(Tip::Round), count(Tip::Square), count(Tip::Loose));
    assert!(!round.1 && square.1 && square.0 > round.0, "{round:?} {square:?}");
    assert!(loose.0 > 0 && loose.0 < round.0 / 2, "{loose:?} of {round:?}");
}

/// Each one ends by itself, costs lives in the middle of a town and survives a save halfway.
#[test]
fn disasters_live_and_end() {
    use sim::systems::disasters as d;
    let start = {
        let mut w = civilized("chk-desastres");
        run(&mut w, 6000);
        sim::save::pack(&w)
    };
    for kind in 0..d::KINDS.len() as u8 {
        let mut w = save::unpack(&start).unwrap();
        let (x, y) = active(&w).max_by_key(|v| v.population).map(|v| (v.x as f64, v.y as f64)).unwrap();
        let radius = if kind == d::RAY { 6.0 } else { 14.0 };
        d::start(&mut w, kind, x, y, radius, 0.0);
        run(&mut w, 12);
        let mut w = reload(&w);
        assert_eq!(w.disasters.len(), 1, "{} was lost in the save", d::KINDS[kind as usize]);
        let (mut dead, mut wrecked) = (0, 0);
        watch(&mut w, 1000, |e| {
            if let Event::DisasterOver { dead: a, wrecked: b, .. } = e {
                dead += a;
                wrecked += b;
            }
        });
        assert!(w.disasters.is_empty(), "{} never ends", d::KINDS[kind as usize]);
        let mild = matches!(kind, d::DROUGHT | d::LOCUSTS | d::FALLOUT | d::STORM | d::ICE_AGE | d::HAIL | d::ACID);
        println!("{}: {dead} dead, {wrecked} down", d::KINDS[kind as usize]);
        assert!(mild || dead + wrecked > 0, "{} did nothing", d::KINDS[kind as usize]);
    }
}

/// Every power on the center, on a village and in a corner of the sea.
#[test]
fn powers_never_break_the_world() {
    let mut w = world("pequeno", "chk-poderes", 3);
    teach_everything(&mut w);
    run(&mut w, 2000);
    let v = first_active(&w);
    let points = [
        (w.grid.width as f64 / 2.0, w.grid.height as f64 / 2.0),
        (w.villages[v].x as f64, w.villages[v].y as f64),
        (2.0, 2.0),
    ];
    for k in 0..powers::POWERS.len() {
        for (x, y) in points {
            powers::use_power(&mut w, k, x, y, powers::POWERS[k].radius, 0);
        }
    }
    run(&mut w, 400);
    let (c, g) = (&w.creatures, &w.grid);
    for i in (0..c.limit()).filter(|i| c.is_alive(*i)) {
        assert!(c.x[i] >= 0.0 && c.y[i] >= 0.0 && c.x[i] < g.width as f32 && c.y[i] < g.height as f32);
    }
    assert_eq!(tiles(g, |i| g.occupancy[i] >= 0 && g.building[g.occupancy[i] as usize] == 0), 0);
    save::unpack(&save::pack(&w)).unwrap();
    for k in 0..powers::CATEGORIES.len() {
        assert!(powers::POWERS.iter().any(|p| p.category == k), "empty tab: {}", powers::CATEGORIES[k]);
    }
    assert!(powers::POWERS.iter().all(|p| p.category < powers::CATEGORIES.len()));
}

/// No globals: two worlds in two threads give what each would give alone.
#[test]
fn worlds_run_side_by_side() {
    fn can_move_between_threads<T: Send>() {}
    can_move_between_threads::<World>();
    let alone = |seed: &str| {
        let mut w = world("pequeno", seed, 3);
        run(&mut w, 1500);
        save::pack(&w)
    };
    let expected = [alone("x"), alone("y")];
    let together = std::thread::scope(|s| {
        let threads = ["x", "y"].map(|seed| s.spawn(move || alone(seed)));
        threads.map(|t| t.join().unwrap())
    });
    assert!(expected == together);
}
