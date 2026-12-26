//! Every key the simulation promises exists in `assets/text/sim.tsv`, in both languages.

use sim::commands::{FOCUSES, TAXES};
use sim::data::*;
use sim::{Cause, MAP_SIZES, powers};
use std::collections::HashMap;

#[test]
fn every_text_exists() {
    let file = include_str!("../../../assets/text/sim.tsv");
    let mut texts = HashMap::new();
    for line in file.lines() {
        let part: Vec<&str> = line.split('\t').collect();
        assert_eq!(part.len(), 3, "{line}");
        assert!(part.iter().all(|p| !p.trim().is_empty()), "{line}");
        assert!(!line.contains('\u{2014}'), "em dash: {line}");
        for hole in ["{realm}", "{village}", "{people}", "{tech}", "{percent}"] {
            assert_eq!(part[1].contains(hole), part[2].contains(hole), "{line}");
        }
        assert!(texts.insert(part[0], (part[1], part[2])).is_none(), "twice: {}", part[0]);
    }
    let mut missing = Vec::new();
    let mut need = |key: String| {
        if !texts.contains_key(key.as_str()) {
            missing.push(key);
        }
    };
    for s in &SPECIES {
        need(format!("species.{}", s.id));
        need(format!("species.{}.plural", s.id));
    }
    BIOMES.iter().for_each(|b| need(format!("biome.{}", b.id)));
    BUILDINGS.iter().for_each(|b| need(format!("building.{}", b.id)));
    RESOURCES.iter().for_each(|r| need(format!("resource.{}", r.id)));
    MATERIAL_IDS.iter().for_each(|m| need(format!("material.{m}")));
    BUILD_MATERIALS.iter().for_each(|m| need(format!("build_material.{}", m.id)));
    EQUIPMENT.iter().for_each(|e| need(format!("equipment.{}", e.id)));
    let mut with_about = |key: String| {
        need(format!("{key}.about"));
        need(key);
    };
    TECHS.iter().for_each(|t| with_about(format!("tech.{}", t.id)));
    TRAITS.iter().for_each(|t| with_about(format!("trait.{}", t.id)));
    FOCUSES.iter().for_each(|f| with_about(format!("focus.{f}")));
    TAXES.iter().for_each(|t| with_about(format!("tax.{}", t.0)));
    powers::POWERS.iter().for_each(|p| with_about(format!("power.{}", p.id)));
    powers::CATEGORIES.iter().for_each(|c| need(format!("category.{c}")));
    (0..8).for_each(|n| need(format!("profession.{n}")));
    (0..4).for_each(|n| need(format!("season.{n}")));
    (0..4).for_each(|n| need(format!("era.{n}")));
    (1..6).for_each(|n| need(format!("level.{n}")));
    (0..10).for_each(|n| need(format!("state.{n}")));
    Cause::ALL.iter().for_each(|c| need(format!("cause.{}", c.id())));
    MAP_SIZES.iter().for_each(|s| need(format!("size.{}", s.id)));
    // these two have data in their variants: the ids are read from the source
    for (kind, source) in
        [("motive", include_str!("../src/events.rs")), ("reply", include_str!("../src/commands.rs"))]
    {
        let owner = if kind == "motive" { "Motive::" } else { "Reply::" };
        let ids: Vec<&str> = source
            .lines()
            .filter(|l| l.trim_start().starts_with(owner) && l.contains("=> \""))
            .map(|l| l.split('"').nth(1).unwrap())
            .collect();
        assert!(ids.len() > 10, "{kind}: {ids:?}");
        ids.iter().for_each(|id| need(format!("{kind}.{id}")));
    }
    assert!(missing.is_empty(), "missing: {missing:?}");
}
