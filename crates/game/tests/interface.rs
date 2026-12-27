//! The whole interface used by the machine, once with each device, and every label in every size.

use std::collections::BTreeSet;
use std::sync::OnceLock;
use std::time::SystemTime;

use game_ui_kit::crawl::{Driver, Hand, Report, crawl_with};
use game_ui_kit::{Action, Input, PadButton, PadEvent};
use sim::generation;
use worldbox2::app::{Game, Notice, Side, Waiting};
use worldbox2::chronicle::{Line, Mood};
use worldbox2::facts::{Facts, Pick, Sheet, facts, sheet};
use worldbox2::files::{Choices, Files, Hud, Saved};
use worldbox2::update::{Release, Step};
use worldbox2::word;
use worldbox2::worker::Worker;

const WIDE: [f32; 2] = [3440.0, 1440.0];

/// What is told of a small world some years old, and what its panels say.
fn told() -> &'static (Facts, Vec<Sheet>) {
    static TOLD: OnceLock<(Facts, Vec<Sheet>)> = OnceLock::new();
    TOLD.get_or_init(|| {
        let mut w = generation::new_world(generation::size_by_id("pequeno"), "aurora", &Default::default());
        for _ in 0..2500 {
            w.advance();
        }
        let village = w.villages.iter().find(|v| v.active).expect("a village").id;
        let person = (0..w.creatures.limit()).find(|&i| w.creatures.is_alive(i) && w.creatures.village[i] as usize == village).expect("somebody");
        let picks = [Pick::Village(village), Pick::Being { slot: person, generation: w.creatures.generation[person] }, Pick::Tile(w.grid.total / 2)];
        (facts(&w), picks.into_iter().filter_map(|p| sheet(&w, p)).collect())
    })
}

fn saved() -> Vec<Saved> {
    ["Vale de Durheim", "Ilhas do Sal", "Um nome comprido de quarenta letras ao to"].map(|n| Saved { name: n.into(), path: n.into(), bytes: 4_000_000, when: SystemTime::now() }).into()
}

fn menu() -> Game {
    let (facts, sheets) = told();
    let mut app = worldbox2::app::App::new(Worker::still(facts.clone(), sheets.clone()), Files { home: None }, Choices::default());
    app.backdrop();
    app.facts = facts.clone();
    Game::with(app, Input::headless())
}

fn left() -> Game {
    let mut g = menu();
    g.app.left_is_open = true;
    g.app.choices.left = Some(worldbox2::files::Left { name: "Vale de Durheim".into(), year: 65, ..Default::default() });
    g.app.waiting = None;
    g.app.worker.lock().news.clear();
    g
}

fn world() -> Game {
    let mut g = left();
    g.app.playing = Some("Vale de Durheim".into());
    g.app.set_speed(sim::world::USUAL_SPEED);
    g.kit.go("world");
    g
}

fn told_of(kind: usize, tab: usize) -> Game {
    let mut g = world();
    g.app.pick(told().1[kind].pick);
    g.app.side_tab = tab;
    g
}

fn tray(mut g: Game, tab: usize) -> Game {
    g.app.tab = Some(tab);
    g.app.open_tray(&mut g.kit);
    g
}

fn chronicle() -> Game {
    let mut g = world();
    let line = |mood, loud| Line { year: 65, text: word::raw("Fortaleza de Kalddum declara guerra a Bando de Droorgrod"), mood, icon: "guerra_geral", place: Some([20.0, 20.0]), loud };
    g.app.tales.extend([line(Mood::Bad, true), line(Mood::Good, false), line(Mood::Plain, false)]);
    g.app.notices.push_back(Notice { line: line(Mood::Bad, true), born: 0.0 });
    (g.app.side, g.app.side_tab) = (Side::World, 1);
    g
}

fn numbers() -> Game {
    let mut g = world();
    (g.app.side, g.app.side_tab) = (Side::World, 0);
    g
}

fn worlds() -> Game {
    let mut g = left();
    g.app.worlds = saved();
    g.kit.open("worlds");
    g
}

fn saving() -> Game {
    let mut g = world();
    g.app.worlds = saved();
    g.app.name.insert("Vale de Durheim");
    g.kit.open("pause");
    g.kit.open("save");
    g
}

fn screen(name: &str) -> Game {
    let (kind, tab) = name.split_once(' ').map_or((name, 0), |(a, b)| (a, b.parse().unwrap()));
    let open = |mut g: Game, id: &str| {
        g.kit.open(id);
        g
    };
    match kind {
        "menu" => menu(),
        "left" => left(),
        "found" => {
            let mut g = left();
            g.app.updater.step = Step::Found(Release::pretend("3.10.0"));
            g
        }
        "create" => open(menu(), "create"),
        "worlds" => worlds(),
        "save" => saving(),
        "pause" => open(world(), "pause"),
        "options" => {
            let mut g = open(world(), "options");
            g.app.option_tab = tab;
            g
        }
        "tray" => tray(world(), tab),
        "village" => told_of(0, tab),
        "being" => told_of(1, tab),
        "tile" => told_of(2, tab),
        "numbers" => numbers(),
        "chronicle" => chronicle(),
        "minimal" => {
            let mut g = told_of(0, 0);
            g.app.choices.hud = Hud::Minimal;
            g
        }
        "loading" => {
            let mut g = menu();
            g.app.worker.lock().news.clear();
            g.app.waiting = Some(Waiting::World);
            g
        }
        _ => panic!("{name}"),
    }
}

fn walk(hand: Hand) -> Report {
    let makes: [fn() -> Game; 9] = [menu, left, worlds, saving, chronicle, numbers, || tray(told_of(0, 1), 5), || tray(told_of(0, 2), 0), || tray(told_of(1, 0), 3)];
    let mut all = Report::default();
    for mut one in std::thread::scope(|s| makes.map(|make| s.spawn(move || crawl_with(&make, WIDE, hand))).map(|t| t.join().unwrap())) {
        all.problems.append(&mut one.problems);
        all.places.append(&mut one.places);
        all.used += one.used;
    }
    all.problems.sort();
    all.problems.dedup();
    all
}

/// One device at a time, each with its part of `navegacao.json`.
fn everything_is_reached(name: &str, hand: Hand) {
    static OUT: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let r = walk(hand);
    println!("{name}: {} places, {} pieces used\n  {:?}", r.places.len(), r.used, r.places);
    let _alone = OUT.lock().unwrap_or_else(|e| e.into_inner());
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/ui/navegacao.json");
    let mut out: serde_json::Map<String, serde_json::Value> = std::fs::read_to_string(docs).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    out.insert(name.into(), serde_json::json!({ "telas": r.places.len(), "usados": r.used, "problemas": r.problems, "lugares": r.places }));
    std::fs::write(docs, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    assert!(r.problems.is_empty(), "{} problems\n{}", r.problems.len(), r.problems.join("\n"));
}

#[test]
fn everything_is_reached_with_the_mouse() {
    everything_is_reached("mouse", Hand::Mouse);
}

#[test]
fn everything_is_reached_with_the_keyboard() {
    everything_is_reached("teclado", Hand::Keyboard);
}

#[test]
fn everything_is_reached_with_the_controller() {
    everything_is_reached("controle", Hand::Gamepad);
}

/// Labels that leave their piece or the screen, or fall over one another, in every screen, size and language.
#[test]
fn every_text_fits() {
    let names = ["menu", "left", "found", "create", "worlds", "save", "pause", "options 0", "options 1", "options 2", "options 3", "tray 0", "tray 1", "tray 2", "tray 3", "tray 4", "tray 5", "tray 6", "tray 7", "village 0", "village 1", "village 2", "being 0", "tile 0", "numbers", "chronicle", "minimal", "loading"];
    let bad = std::sync::Mutex::new(BTreeSet::new());
    std::thread::scope(|s| {
        for english in [false, true] {
            let bad = &bad;
            s.spawn(move || {
                for size in [WIDE, [1920.0, 1080.0]] {
                    for scale in [0.8, 1.0, 1.25, 1.5, 2.0] {
                        for name in names {
                            let found = misfits(name, size, scale, english);
                            bad.lock().unwrap().extend(found);
                        }
                    }
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "{} problems\n{}", bad.len(), bad.into_iter().collect::<Vec<_>>().join("\n"));
}

fn misfits(name: &str, size: [f32; 2], scale: f32, english: bool) -> Vec<String> {
    let mut bad = vec![];
    let mut g = screen(name);
    g.app.choices.scale = scale;
    g.app.choices.english = english;
    g.app.obey_choices(&mut g.kit);
    let mut d = Driver::new(g, size);
    d.wait(12);
    let edge = d.ctx.viewport_rect();
    let at = format!("{}x{} {scale} {} {name}", size[0], size[1], if english { "en" } else { "pt" });
    let missing = d.game.kit.texts.missing();
    if !missing.is_empty() {
        bad.push(format!("{at}: no text for {missing:?}"));
    }
    let log = d.game.kit.log.clone();
    // The name of the game is written twice, for its light and its shadow.
    let texts: Vec<_> = log.iter().filter(|i| i.kind == "text" && i.text != "WORLDBOX 2").collect();
    for (n, a) in texts.iter().enumerate() {
        let place = format!("{at}: \"{}\" ({})", a.text, a.id);
        let seen = a.clip.intersect(a.rect);
        if seen.is_positive() && !edge.expand(0.5).contains_rect(seen) {
            bad.push(format!("{place} leaves the screen"));
        }
        let owner = a.id.rsplit_once('.').map_or("", |(o, _)| o);
        if log.iter().any(|b| b.kind == "button" && b.id == owner && !b.rect.expand(2.0).contains_rect(a.rect)) {
            bad.push(format!("{place} leaves its button"));
        }
        for b in &texts[n + 1..] {
            let both = a.rect.intersect(b.rect);
            if both.width() > 3.0 && both.height() > a.rect.height().min(b.rect.height()) * 0.35 && a.clip.contains_rect(both) && b.clip.contains_rect(both) {
                bad.push(format!("{at}: \"{}\" over \"{}\"", a.text, b.text));
            }
        }
    }
    bad
}

fn key(d: &mut Driver<Game>, key: egui::Key) {
    for pressed in [true, false] {
        d.step(vec![egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }]);
    }
}

fn button(d: &mut Driver<Game>, b: PadButton) {
    for down in [true, false] {
        d.game.kit.input.push(PadEvent::Button(b, down));
        d.step(vec![]);
    }
}

/// From the first screen to a power falling on the world, with the keys only and with the controller only.
#[test]
fn a_power_without_the_mouse() {
    for pad in [false, true] {
        let mut d = Driver::new(left(), WIDE);
        d.game.kit.go("world");
        d.game.app.playing = Some("Vale".into());
        d.wait(3);
        if pad { button(&mut d, PadButton::West) } else { key(&mut d, egui::Key::Tab) }
        d.wait(3);
        assert_eq!(d.game.kit.screen(), "tray", "pad {pad}");
        let hand = if pad { Hand::Gamepad } else { Hand::Keyboard };
        d.act(hand, Action::TabNext, 1);
        d.act(hand, Action::Down, 1);
        d.act(hand, Action::Confirm, 1);
        d.wait(3);
        assert_eq!(d.game.kit.screen(), "world", "choosing gives the world back, pad {pad}");
        assert!(d.game.app.power.is_some(), "pad {pad}");
        if pad { button(&mut d, PadButton::East) } else { key(&mut d, egui::Key::Escape) }
        d.wait(2);
        assert_eq!((d.game.kit.screen(), d.game.app.power), ("world", None), "back first lets go of the power");
    }
}

/// Every power has a drawing, and no two powers of a tab share one.
#[test]
fn every_power_has_its_drawing() {
    let pics = worldbox2::ui::pics::Pics::new();
    let mut seen = BTreeSet::new();
    for p in sim::powers::POWERS.iter() {
        let id = worldbox2::ui::pics::power_pic(&p.id);
        assert!(pics.has(id), "{} has no drawing", p.id);
        assert!(seen.insert((p.category, id.to_owned())), "{} repeats {id}", p.id);
    }
}

/// A slow mouse walks less than a point in each frame: the item lights up from its first line to the last, not beside it.
#[test]
fn slow_mouse_lights_what_is_under_it() {
    let mut d = Driver::new(left(), WIDE);
    d.wait(3);
    let focus = d.game.kit.focus().unwrap().to_owned();
    assert!(d.item(&focus).unwrap().lit, "the focus shows before anyone touches the mouse");
    let rect = d.item("options").unwrap().rect;
    d.act(Hand::Keyboard, Action::Up, 0);
    d.point(rect.right_top() + egui::vec2(60.0, -3.0));
    let mut y = rect.top() - 3.0;
    while y < rect.bottom() + 3.0 {
        d.point(egui::pos2(rect.left() + 20.0, y));
        // egui gives the edge itself to the item: only what is clearly in or out counts.
        if (y - rect.top()).abs() > 0.5 && (y - rect.bottom()).abs() > 0.5 {
            assert_eq!(d.item("options").unwrap().lit, rect.y_range().contains(y), "{} below the top of the item", y - rect.top());
        }
        y += 0.4;
    }
    d.act(Hand::Keyboard, Action::Down, 0);
    let focus = d.game.kit.focus().unwrap().to_owned();
    assert!(d.item(&focus).unwrap().lit, "the keys came back and the focus is dark");
    d.point(egui::pos2(rect.left() + 20.3, y - 0.4));
    assert_eq!(d.game.kit.input.device, game_ui_kit::Device::Keyboard, "a tremor of the mouse took the turn of the keys");
}
