//! The same seed gives the same world, field by field, after thousands of ticks, a save and a reload.
//!
//! The hashes in `golden/worlds.txt` say how each world has to come out. If one of these fails, the change altered
//! the game: either it is a bug, or it is a new rule and the seeds of the players will give other worlds. In the
//! second case write them again, in the same change, and say so in the changelog:
//!
//!     cargo test -p sim --profile quick --test golden -- --ignored rewrite
//!
//! They were first written by the TypeScript original, which proved the port (3.0 and 3.1). Since 3.2 the rules
//! are others, and since 4.0 the ground is too: it has shapes to choose, rivers and other lakes.

use sim::generation::{generate_terrain, size_by_id};
use sim::{World, parity, save};

const FILE: &str = include_str!("golden/worlds.txt");

/// Runs the world of these lines again. Hands back what the lines should be and the names of the fields.
fn play(lines: &[&str]) -> (Vec<String>, Vec<&'static str>) {
    let head: Vec<&str> = lines[0].split(' ').collect();
    let options = parity::options(head[3]);
    let powers = head[4] == "powers";

    let mut w = World::new(size_by_id(head[1]), head[2]);
    let names: Vec<&str> = parity::fields(&w).iter().map(|f| f.0).collect();
    let mut player = parity::Player::new();
    let mut saved = String::new();
    let mut out = vec![lines[0].to_owned(), format!("N {}", names.join(" "))];
    for line in &lines[2..] {
        let part: Vec<&str> = line.split(' ').collect();
        if part[0] == "S" {
            saved = save::pack(&w);
            out.push(format!("S {} {:x}", saved.encode_utf16().count(), parity::hash_text(&saved)));
            continue;
        }
        let tick: i64 = part[1].parse().unwrap();
        match part[2] {
            "terrain" => generate_terrain(&mut w, &options),
            "start" => parity::start(&mut w, head[3]),
            "reload" => w = save::unpack(&saved).unwrap(),
            label => {
                while w.tick < tick {
                    if powers && label == "tick" {
                        player.play(&mut w);
                    }
                    w.advance();
                    w.events.clear();
                }
            }
        }
        let hashes: Vec<String> = parity::hashes(&w).iter().map(|h| format!("{h:x}")).collect();
        assert_eq!(hashes.len(), names.len());
        out.push(format!("C {tick} {} {}", part[2], hashes.join(" ")));
    }
    (out, names)
}

/// The lines of each world of the file.
fn worlds() -> Vec<Vec<&'static str>> {
    let mut out: Vec<Vec<&str>> = vec![];
    for line in FILE.lines() {
        if line.starts_with("W ") {
            out.push(vec![]);
        }
        out.last_mut().expect("the file begins with a world").push(line);
    }
    out
}

fn check(seed: &str) {
    let all = worlds();
    let lines = all.iter().find(|l| l[0].split(' ').nth(2) == Some(seed)).expect("the world is in the file");
    let (mine, names) = play(lines);
    for (mine, golden) in mine.iter().zip(lines) {
        if mine == golden {
            continue;
        }
        let (m, g): (Vec<&str>, Vec<&str>) = (mine.split(' ').collect(), golden.split(' ').collect());
        assert_ne!(m[0], "N", "{seed}: a field was added or taken away, write the file again");
        assert_eq!(m[0], "C", "{seed}: the save file, {mine} and not {golden}");
        let wrong: Vec<&str> = (0..names.len()).filter(|k| m[3 + k] != g[3 + k]).map(|k| names[k]).collect();
        panic!("{seed}, tick {}, {}: {wrong:?}", g[1], g[2]);
    }
}

#[test]
#[ignore = "writes the golden file again, for when a rule changes on purpose"]
fn rewrite() {
    let all = worlds();
    let texts = std::thread::scope(|s| {
        let threads: Vec<_> = all.iter().map(|lines| s.spawn(|| play(lines).0.join("\n"))).collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect::<Vec<_>>()
    });
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden/worlds.txt");
    std::fs::write(path, texts.join("\n") + "\n").unwrap();
}

#[test]
fn small_world() {
    check("a");
}

#[test]
fn every_power() {
    check("powers");
}

#[test]
fn archipelago_with_ships() {
    check("mar");
}

#[test]
fn cold_mountains() {
    check("b");
}

#[test]
fn large_hot_world() {
    check("g");
}
