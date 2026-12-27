//! Command line tools for the simulation. No window.

mod args;
mod balance;
mod diag;
mod map;
mod pulse;
mod run;

const HELP: &str = "lab <command> [--name value] [--flag]

  run      runs a world and reports what became of it
           --size medio --seed teste --ticks 12000 --civs 4 --animals 1 --reports 6 --no-save --write FILE
  diag     who is born, who dies and of what, by species
           --size medio --seed teste --ticks 12000 --civs 4 --no-migration
  balance  the share of each people over many seeds
           --size medio --ticks 30000 --seeds 8 --prefix eq --threads 4
  pulse    is the game alive: who starves and why, trade, forges, levels, wars that end in something
           --size medio --ticks 20000 --seeds 8 --prefix eq --threads 4
  map      draws a new world in a picture, one pixel for each tile, and says what it is made of
           --size medio --seed teste --write map.ppm --options '{\"shape\":1}'";

fn main() {
    let args = args::Args::from_env();
    match args.command.as_str() {
        "run" => run::run(&args),
        "diag" => diag::run(&args),
        "pulse" => pulse::run(&args),
        "map" => map::run(&args),
        "balance" => balance::run(&args),
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    }
}

/// A world from the options that `run` and `diag` share.
fn new_world(args: &args::Args) -> sim::World {
    let options = sim::generation::Options {
        civilizations: args.number("civs", 4),
        wildlife: args.number("animals", 1.0),
        migration: !args.flag("no-migration"),
        ..Default::default()
    };
    let size = sim::generation::size_by_id(&args.text("size", "medio"));
    sim::generation::new_world(size, &args.text("seed", "teste"), &options)
}
