//! Writes each picture of the game to its own file: `art_export DIR`. Used for studies of the interface.

use worldbox2::art::{beings, buildings, nature, pen::Pen};

fn main() {
    let dir = std::env::args().nth(1).expect("a folder");
    let save = |name: String, p: Pen| p.map.save_png(format!("{dir}/{name}.png")).expect("save");
    for k in 0..nature::SIZE.len() {
        save(format!("res{k}"), worldbox2::art::icons::resource(k));
    }
    for k in 0..buildings::SIZE.len() {
        save(format!("bld{k}"), worldbox2::art::icons::building(k, 0));
    }
    for k in 0..beings::SIZE.len() {
        save(format!("spc{k}"), worldbox2::art::icons::being(k, 20.0));
        save(format!("por{k}"), worldbox2::art::icons::being(k, 44.0));
    }
    for id in worldbox2::art::icons::ALL {
        save(format!("ico_{id}"), worldbox2::art::icons::icon(id).expect("known"));
    }
    for m in worldbox2::art::molds::MOLDS {
        save(format!("mold_{}", m.0), worldbox2::art::molds::mold(m.0).expect("known"));
    }
    for k in 0..10 {
        save(format!("eqp{k}"), beings::equipment(k));
    }
}
