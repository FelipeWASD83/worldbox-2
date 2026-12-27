//! The picture of a new world, to judge the making of the ground without opening the game.

use crate::args::Args;
use sim::data::{BIOME_COUNT, BIOMES};
use sim::generation::{generate_terrain, size_by_id};
use sim::{World, parity};
use std::time::Instant;

pub fn run(args: &Args) {
    let options = parity::options(&args.text("options", "{}"));
    let mut w = World::new(size_by_id(&args.text("size", "medio")), &args.text("seed", "teste"));
    let start = Instant::now();
    generate_terrain(&mut w, &options);
    let took = start.elapsed();
    let g = &w.grid;
    let mut count = [0usize; BIOME_COUNT];
    let mut out = format!("P6 {} {} 255\n", g.width, g.height).into_bytes();
    for i in 0..g.total {
        let b = g.biome[i] as usize;
        count[b] += 1;
        let (x, y) = g.xy(i);
        let before = if x > 0 && y > 0 { g.alt[g.idx(x - 1, y - 1)] as f64 } else { g.alt[i] as f64 };
        let light = if g.is_land(i) { 1.0 + (g.alt[i] as f64 - before).clamp(-8.0, 8.0) * 0.03 } else { 1.0 };
        out.extend(BIOMES[b].color.map(|c| (c as f64 * light).clamp(0.0, 255.0) as u8));
    }
    if let Err(e) = std::fs::write(args.text("write", "map.ppm"), out) {
        eprintln!("{e}");
    }
    let parts: Vec<String> = (0..BIOME_COUNT)
        .filter(|b| count[*b] > 0)
        .map(|b| format!("{} {:.1}%", BIOMES[b].id, 100.0 * count[b] as f64 / g.total as f64))
        .collect();
    println!("{} ms, {} volcanoes: {}", took.as_millis(), w.volcanoes.len(), parts.join(", "));
}
