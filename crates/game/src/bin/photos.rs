//! Photos of the running game, with no window: `photos HOME FOLDER [WIDTH HEIGHT] [moment...]`. `HOME` is a data
//! folder with saved worlds (never the one of the player). Every photo has its layout beside it, for the check of
//! the interface. A moment may bring `@x,y,scale` for the camera.

use game_ui_kit::Input;
use sim::world::USUAL_SPEED;
use worldbox2::app::{Game, Notice};
use worldbox2::chronicle::{Line, Mood};
use worldbox2::facts::Pick;
use worldbox2::files::Files;
use worldbox2::show::Host;
use worldbox2::ui::look;
use worldbox2::word;
use worldbox2::worker::Order;

fn settle(host: &mut Host) {
    for _ in 0..3 {
        host.game.app.worker.wait();
        host.run(0.15);
    }
}

fn power(id: &str) -> usize {
    sim::powers::POWERS.iter().position(|p| p.id == id).unwrap_or_else(|| panic!("power {id}"))
}

fn stage(host: &mut Host, moment: &str, look: Option<[f32; 3]>) {
    let world = std::env::var("WORLD").unwrap_or_else(|_| "Vale de Durheim".into());
    settle(host);
    if !moment.starts_with("menu") && !moment.starts_with("fresh") {
        let (kit, app) = (&mut host.game.kit, &mut host.game.app);
        let saved = app.files.list().into_iter().find(|w| w.name == world).expect("the world to photograph");
        app.load(kit, &saved);
        settle(host);
        // `AHEAD` runs the world this many steps first, to photograph another season
        if let Some(n) = std::env::var("AHEAD").ok().and_then(|v| v.parse().ok()) {
            host.game.app.worker.order(Order::Ahead(n));
            settle(host);
        }
        let app = &mut host.game.app;
        app.set_speed(USUAL_SPEED);
        if let Some(hour) = std::env::var("HOUR").ok().and_then(|v| v.parse().ok()) {
            app.hour = hour;
        }
        host.run(0.5);
        if let Some([x, y, scale]) = look {
            host.game.app.camera.look_at(x, y, scale);
        }
    }
    let (kit, app) = (&mut host.game.kit, &mut host.game.app);
    let id = kit.place();
    assert!(id == "menu" || id == "world", "started at {id}");
    match moment.split('_').next().unwrap_or("") {
        "menu" | "fresh" if moment.ends_with("create") => {
            app.seed.insert("morsunla");
            kit.open("create");
        }
        "menu" | "fresh" if moment.contains("worlds") => {
            app.worlds = app.files.list();
            kit.open("worlds");
        }
        "options" => {
            app.option_tab = moment.rsplit('_').next().and_then(|n| n.parse().ok()).unwrap_or(0);
            kit.open("options");
        }
        "pause" => kit.open("pause"),
        "save" => {
            app.worlds = app.files.list();
            app.name.insert("Vale de Durheim");
            kit.open("pause");
            kit.open("save");
        }
        "power" => {
            app.tab = moment.rsplit('_').next().and_then(|n| n.parse().ok());
            let name = std::env::var("POWER").unwrap_or_else(|_| "meteoro".into());
            app.choose(power(&name));
        }
        "tray" => {
            app.tab = Some(3);
            app.choose(power("criar"));
            app.open_tray(kit);
        }
        "village" | "orders" | "realm" => {
            let n = std::env::var("VILLAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            app.pick(Pick::Village(n));
            app.side_tab = ["village", "orders", "realm"].iter().position(|k| *k == moment.split('_').next().unwrap_or("")).unwrap_or(0);
        }
        "being" => {
            let b = {
                let s = app.worker.lock();
                let v = &s.view;
                let [x, y, _] = look.unwrap_or([0.0; 3]);
                *v.beings.iter().filter(|b| sim::data::SP_CIVILIZED[b.species as usize] != 0).min_by(|a, b| (a.x - x).hypot(a.y - y).total_cmp(&(b.x - x).hypot(b.y - y))).expect("somebody")
            };
            app.pick(Pick::Being { slot: b.slot as usize, generation: b.generation });
        }
        "tile" => {
            let [x, y, _] = look.unwrap_or([10.0; 3]);
            let w = app.facts.width;
            app.pick(Pick::Tile(y as usize * w + x as usize));
        }
        "numbers" | "chronicle" => {
            app.side = worldbox2::app::Side::World;
            app.side_tab = usize::from(moment.starts_with("chronicle"));
        }
        "strike" => {
            let [w, h] = [host.size[0] as f32, host.size[1] as f32];
            let name = std::env::var("POWER").unwrap_or_else(|_| "meteoro".into());
            app.choose(power(&name));
            app.strike(power(&name), [w * 0.5, h * 0.45]);
            host.run(std::env::var("AFTER").ok().and_then(|v| v.parse().ok()).unwrap_or(0.4));
        }
        "skip" => app.skip_open = true,
        "skipping" => app.skip(200),
        "sheet" => kit.go("sheet"),
        "notice" => {
            let line = |mood, icon, text, loud| Line { year: 65, text, mood, icon, place: Some([343.0, 33.0]), loud };
            let war = word::fill("tale.war", vec![("a", word::raw("Fortaleza de Kalddum")), ("b", word::raw("Bando de Droorgrod")), ("motive", word::key("motive.god"))]);
            app.tales.push_front(line(Mood::Good, "ensinar_moeda", word::fill("tale.crowned", vec![("a", word::raw("Clã Brodadbard")), ("who", word::raw("Kaldadrok"))]), false));
            app.tales.push_front(line(Mood::Bad, "guerra_geral", war.clone(), true));
            app.notices.push_back(Notice { line: line(Mood::Bad, "guerra_geral", war, true), born: app.time });
            app.side = worldbox2::app::Side::World;
            app.side_tab = 1;
        }
        "loading" => {
            app.worker.order(Order::Ahead(4000));
            app.waiting = Some(worldbox2::app::Waiting::World);
        }
        _ => {}
    }
    if moment.starts_with("strike") {
        return;
    }
    host.run(0.7);
    if moment.ends_with("waiting") {
        host.game.app.waiting = Some(worldbox2::app::Waiting::World);
        host.run(0.3);
    }
    if moment.ends_with("found") {
        host.game.app.updater.step = worldbox2::update::Step::Found(worldbox2::update::Release::pretend("3.1.0"));
        host.run(0.3);
    }
    if moment.ends_with("confirm") {
        let kit = &mut host.game.kit;
        let [title, body, yes, no] = [kit.texts.fill("erase.title", &["Vale de Durheim"]), kit.texts.get("erase.body"), look::danger(&kit.texts.get("erase.yes")), kit.texts.get("erase.no")];
        kit.confirm("erase", &title, &body, &yes, &no);
        host.run(0.5);
    }
    if !moment.starts_with("loading") {
        settle(host);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let folder = std::path::PathBuf::from(args.get(1).expect("home and folder"));
    std::fs::create_dir_all(&folder).expect("folder");
    let numbers: Vec<u32> = args[2..].iter().map_while(|a| a.parse().ok()).collect();
    let size = if numbers.len() == 2 { [numbers[0], numbers[1]] } else { [3440, 1440] };
    let env = |k: &str| std::env::var(k).ok();
    for arg in &args[2 + numbers.len()..] {
        let (moment, look) = arg.split_once('@').unwrap_or((arg, ""));
        let look: Vec<f32> = look.split(',').filter_map(|n| n.parse().ok()).collect();
        let look = (look.len() == 3).then(|| [look[0], look[1], look[2]]);
        let mut game = Game::new(Files { home: Some(args[0].clone().into()) }, Input::headless());
        if let Some(scale) = env("UI_SCALE").and_then(|v| v.parse().ok()) {
            game.app.choices.scale = scale;
        }
        game.app.choices.english = env("ENGLISH").is_some();
        game.app.choices.numbers = env("NUMBERS").is_some();
        game.app.obey_choices(&mut game.kit);
        let mut host = Host::new(game, size).expect("no graphics card");
        stage(&mut host, moment, look);
        let name = env("NAME").unwrap_or_else(|| moment.to_owned());
        println!("{moment}: {} on {}", host.game.kit.place(), host.card());
        host.photo().save(folder.join(format!("{name}.png"))).expect("could not save");
        std::fs::write(folder.join(format!("{name}.layout.json")), host.game.kit.layout_json()).expect("could not save");
        let missing = host.game.kit.texts.missing();
        assert!(missing.is_empty(), "texts that do not exist: {missing:?}");
        if env("FPS").is_some() {
            measure(&mut host, moment);
        }
    }
}

/// Time of whole frames, card included, one after the other, with the world running.
fn measure(host: &mut Host, moment: &str) {
    if let Some(speed) = std::env::var("SPEED").ok().and_then(|v| v.parse().ok()) {
        host.game.app.set_speed(speed);
    }
    let mut times: Vec<f64> = (0..600)
        .map(|_| {
            let start = std::time::Instant::now();
            host.frame(vec![], 1.0 / 60.0);
            host.finish();
            let spent = start.elapsed();
            // The world has to keep walking as it does in a real second.
            std::thread::sleep(std::time::Duration::from_millis(4));
            spent.as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("{moment}: {}x{} median {:.2} ms ({:.0} fps), slowest 1% {:.2} ms, {}", host.size[0], host.size[1], times[300], 1000.0 / times[300], times[594], host.card());
}
