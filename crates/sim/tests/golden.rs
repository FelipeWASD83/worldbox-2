//! The same seed gives the same world as version 2 of the game, field by field. The hashes in
//! `golden/worlds.txt` were written by the TypeScript original. If one of these fails, the change altered the
//! game: either it is a bug, or it is a new rule and the seeds of the players will give other worlds.

use sim::generation::{generate_terrain, size_by_id};
use sim::{World, parity, save};

fn check(seed: &str) {
    let text = include_str!("golden/worlds.txt");
    let mut lines = text.lines().skip_while(|l| !(l.starts_with("W ") && l.split(' ').nth(2) == Some(seed)));
    let head: Vec<&str> = lines.next().expect("the world is in the file").split(' ').collect();
    let options = parity::options(head[3]);
    let powers = head[4] == "powers";
    let names: Vec<&str> = lines.next().unwrap().split(' ').skip(1).collect();

    let mut w = World::new(size_by_id(head[1]), seed);
    let mut player = parity::Player::new();
    let mut saved = String::new();
    for line in lines.take_while(|l| !l.starts_with("W ")) {
        let part: Vec<&str> = line.split(' ').collect();
        if part[0] == "S" {
            saved = save::pack(&w);
            let mine = format!("{} {:x}", saved.encode_utf16().count(), parity::hash_text(&saved));
            assert_eq!(mine, part[1..].join(" "), "{seed}: the save file");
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
        let mine = parity::hashes(&w);
        assert_eq!(mine.len(), names.len());
        let wrong: Vec<&str> =
            (0..names.len()).filter(|k| format!("{:x}", mine[*k]) != part[3 + k]).map(|k| names[k]).collect();
        assert!(wrong.is_empty(), "{seed}, tick {tick}, {}: {wrong:?}", part[2]);
    }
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
