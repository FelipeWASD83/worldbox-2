//! The world lives in a thread of its own: a heavy step never holds a frame of the screen. Orders go in by a
//! channel; what the screen needs comes out in `Shared`.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use sim::commands::{self, Reply};
use sim::data::TECHS;
use sim::events::Event;
use sim::generation;
use sim::world::{SPEEDS, TICKS_PER_SECOND, World};

use crate::chronicle::{Line, Writer};
use crate::facts::{Facts, Pick, Sheet, facts, pick_at, sheet};
use crate::feed::feed;
use crate::view::View;
use crate::word::{Word, fill, key, num, raw};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Diplomacy {
    War,
    Peace,
    Ally,
    Break,
    Hatred,
    Reveal,
}

#[derive(Clone, Debug)]
pub enum Order {
    New { size: &'static str, seed: String, options: generation::Options },
    Load(PathBuf),
    Save(PathBuf),
    Speed(usize),
    Power { power: usize, x: f64, y: f64, radius: f64, species: usize },
    PickAt { x: f64, y: f64, reach: f64 },
    Pick(Pick),
    Focus { village: usize, focus: usize },
    Tax { village: usize, tax: usize },
    Colonize(usize),
    Aid { from: usize, to: usize },
    Revolt(usize),
    Research(usize),
    Diplomacy { what: Diplomacy, a: usize, b: usize },
    /// Steps at once, for photos and tests. Answers through `Shared::busy`.
    Ahead(u32),
    Quit,
}

#[derive(Clone, PartialEq, Debug)]
pub enum News {
    /// Another world took the place of the last one.
    Arrived,
    Saved(PathBuf),
    Failed(Word),
    /// The answer to an order.
    Said(Word),
    /// The selected being died, or the village fell.
    Gone(Word),
    Tale(Line),
}

#[derive(Default)]
pub struct Shared {
    pub view: View,
    pub facts: Facts,
    pub sheet: Option<Box<Sheet>>,
    pub news: Vec<News>,
    /// For the sounds and the lights.
    pub heard: Vec<Event>,
    /// When the view was last fed, and how long until the next time.
    pub fed: Option<Instant>,
    pub interval: f32,
    /// Orders that were not finished yet.
    pub busy: usize,
    pub world_id: u64,
    /// Steps of the simulation in the last second, and what each one costs.
    pub ticks: f32,
    pub cost_ms: f32,
}

pub struct Worker {
    /// None in the tests of the screens: there the orders are answered at once, with no world behind them.
    send: Option<Sender<Order>>,
    canned: Vec<Sheet>,
    pub shared: Arc<Mutex<Shared>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Default for Worker {
    fn default() -> Self {
        Self::new()
    }
}

impl Worker {
    pub fn new() -> Self {
        let (send, receive) = channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let theirs = shared.clone();
        let thread = std::thread::Builder::new().name("world".into()).spawn(move || Life::new(theirs).run(receive)).ok();
        Self { send: Some(send), canned: vec![], shared, thread }
    }

    /// A world that stands still, for the tests that walk through the screens.
    pub fn still(facts: Facts, canned: Vec<Sheet>) -> Self {
        let shared = Shared { facts, world_id: 1, news: vec![News::Arrived], ..Default::default() };
        Self { send: None, canned, shared: Arc::new(Mutex::new(shared)), thread: None }
    }

    fn pretend(&self, o: Order) {
        let mut s = self.lock();
        match o {
            Order::New { .. } | Order::Load(_) => s.news.push(News::Arrived),
            Order::Save(path) => s.news.push(News::Saved(path)),
            Order::Pick(p) => s.sheet = self.canned.iter().find(|c| std::mem::discriminant(&c.pick) == std::mem::discriminant(&p)).cloned().map(Box::new),
            _ => {}
        }
    }

    pub fn order(&self, o: Order) {
        let Some(send) = &self.send else { return self.pretend(o) };
        self.lock().busy += 1;
        if send.send(o).is_err() {
            self.lock().busy -= 1;
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Until every order was obeyed.
    pub fn wait(&self) {
        while self.lock().busy > 0 && self.thread.as_ref().is_some_and(|t| !t.is_finished()) {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        if let Some(send) = &self.send {
            let _ = send.send(Order::Quit);
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Life {
    shared: Arc<Mutex<Shared>>,
    world: Option<Box<World>>,
    id: u64,
    speed: usize,
    pick: Pick,
    writer: Writer,
    /// Steps owed to the clock.
    debt: f64,
    news: Vec<News>,
    heard: Vec<Event>,
    tales: VecDeque<Line>,
    last_facts: Instant,
    counted: (Instant, u32, Duration),
}

/// Longest stretch of steps without looking at the orders.
const STRETCH: Duration = Duration::from_millis(14);

impl Life {
    fn new(shared: Arc<Mutex<Shared>>) -> Self {
        let now = Instant::now();
        Self {
            shared,
            world: None,
            id: 0,
            speed: 0,
            pick: Pick::None,
            writer: Writer::default(),
            debt: 0.0,
            news: vec![],
            heard: vec![],
            tales: VecDeque::new(),
            last_facts: now,
            counted: (now, 0, Duration::ZERO),
        }
    }

    fn run(mut self, orders: Receiver<Order>) {
        let mut last = Instant::now();
        loop {
            // The screen is fed at most sixty times each second, and at least once for each step.
            let period = (1.0 / (TICKS_PER_SECOND * f64::from(SPEEDS[self.speed]).max(1.0))).max(1.0 / 60.0);
            let running = self.speed > 0 && self.world.is_some();
            let rest = if running { Duration::from_secs_f64(period).saturating_sub(last.elapsed()) } else { Duration::from_millis(400) };
            let mut obeyed = 0;
            let mut next = match orders.recv_timeout(rest) {
                Ok(o) => Some(o),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            while let Some(o) = next {
                if matches!(o, Order::Quit) {
                    return;
                }
                self.obey(o);
                obeyed += 1;
                next = orders.try_recv().ok();
            }
            let mut stepped = 0;
            if running && last.elapsed().as_secs_f64() >= period * 0.95 {
                self.debt = (self.debt + last.elapsed().as_secs_f64() * TICKS_PER_SECOND * f64::from(SPEEDS[self.speed])).min(16.0);
                last = Instant::now();
                while self.debt >= 1.0 {
                    self.debt -= 1.0;
                    self.step();
                    stepped += 1;
                    if last.elapsed() > STRETCH {
                        // The machine cannot keep up with this speed: the world slows down instead of the screen.
                        self.debt = 0.0;
                    }
                }
            } else if !running {
                (last, self.debt) = (Instant::now(), 0.0);
            }
            if stepped > 0 || obeyed > 0 {
                self.publish(stepped > 0, period as f32, obeyed);
            }
        }
    }

    fn step(&mut self) {
        let Some(w) = &mut self.world else { return };
        let start = Instant::now();
        w.advance();
        self.counted.1 += 1;
        self.counted.2 += start.elapsed();
        self.listen();
    }

    fn listen(&mut self) {
        let Some(w) = &mut self.world else { return };
        for e in w.take_events() {
            if let Some(line) = self.writer.write(w, &e) {
                self.tales.push_back(line);
            }
            let quiet = matches!(e, Event::Born { .. } | Event::Trade { .. } | Event::NewRuler { .. } | Event::BoatDocked { .. });
            if !quiet && self.heard.len() < 96 {
                self.heard.push(e);
            }
        }
    }

    fn arrive(&mut self, w: World) {
        self.world = Some(Box::new(w));
        self.id += 1;
        (self.pick, self.writer, self.debt) = (Pick::None, Writer::default(), 0.0);
        self.tales.clear();
        self.heard.clear();
        self.news.push(News::Arrived);
        self.listen();
        self.heard.clear();
    }

    fn obey(&mut self, o: Order) {
        match o {
            Order::New { size, seed, options } => self.arrive(generation::new_world(generation::size_by_id(size), &seed, &options)),
            Order::Load(path) => match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| sim::save::unpack(&t).map_err(|e| format!("{e:?}"))) {
                Ok(w) => self.arrive(w),
                Err(e) => self.news.push(News::Failed(fill("fail.load", vec![("why", raw(e))]))),
            },
            Order::Speed(s) => self.speed = s.min(SPEEDS.len() - 1),
            Order::Quit => {}
            _ => self.touch(o),
        }
    }

    /// Orders that need a world.
    fn touch(&mut self, o: Order) {
        let Some(w) = &mut self.world else { return };
        let mut said = None;
        match o {
            Order::Save(path) => match write_whole(&path, &sim::save::pack(w)) {
                Ok(()) => self.news.push(News::Saved(path)),
                Err(e) => self.news.push(News::Failed(fill("fail.save", vec![("why", raw(e.to_string()))]))),
            },
            Order::Power { power, x, y, radius, species } => sim::powers::use_power(w, power, x, y, radius, species),
            Order::PickAt { x, y, reach } => self.pick = pick_at(w, x, y, reach),
            Order::Pick(p) => self.pick = p,
            Order::Focus { village, focus } if w.active_village(village as i32).is_some() => {
                commands::set_focus(w, village, focus);
                said = Some(fill("said.focus", vec![("village", raw(&w.villages[village].name)), ("focus", key(format!("focus.{}", commands::FOCUSES[focus])))]));
            }
            Order::Tax { village, tax } if w.active_village(village as i32).is_some() => said = Some(commands::set_tax(w, village, commands::TAXES[tax].1)).map(|r| reply(w, r)),
            Order::Colonize(v) if w.active_village(v as i32).is_some() => said = Some(commands::order_colonize(w, v)).map(|r| reply(w, r)),
            Order::Aid { from, to } => said = Some(commands::order_aid(w, from, to)).map(|r| reply(w, r)),
            Order::Revolt(v) if w.active_village(v as i32).is_some() => said = Some(commands::order_rebellion(w, v)).map(|r| reply(w, r)),
            Order::Research(r) if w.active_realm(r as i32).is_some() => said = Some(commands::order_research(w, r)).map(|r| reply(w, r)),
            Order::Diplomacy { what, a, b } => {
                let r = match what {
                    Diplomacy::War => commands::order_war(w, a, b),
                    Diplomacy::Peace => commands::order_peace(w, a, b),
                    Diplomacy::Ally => commands::order_alliance(w, a, b),
                    Diplomacy::Break => commands::order_break(w, a, b),
                    Diplomacy::Hatred => commands::order_hatred(w, a, b),
                    Diplomacy::Reveal => commands::order_reveal(w, a, b),
                };
                said = Some(reply(w, r));
            }
            Order::Ahead(n) => {
                for _ in 0..n {
                    self.step();
                }
            }
            _ => {}
        }
        self.news.extend(said.map(News::Said));
        self.listen();
    }

    fn publish(&mut self, stepped: bool, period: f32, obeyed: usize) {
        // The numbers sweep the whole world, so they are ready before the screen has to wait for the lock.
        let due = obeyed > 0 || self.last_facts.elapsed() > Duration::from_millis(200);
        let told = self.world.as_mut().filter(|_| due).map(|w| {
            w.recompute_stats();
            (facts(w), sheet(w, self.pick))
        });
        let mut out = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        out.busy -= obeyed.min(out.busy);
        if let Some((facts, new)) = told {
            self.last_facts = Instant::now();
            out.facts = facts;
            if new.is_none() && self.pick != Pick::None {
                let title = out.sheet.as_ref().map(|s| s.title.clone());
                let k = if matches!(self.pick, Pick::Being { .. }) { "gone.being" } else { "gone.village" };
                self.news.extend(title.map(|t| News::Gone(fill(k, vec![("who", t)]))));
                self.pick = Pick::None;
            }
            out.sheet = new.map(Box::new);
        }
        if let Some(w) = &mut self.world {
            feed(&mut out.view, w, self.id);
        }
        if stepped {
            (out.fed, out.interval) = (Some(Instant::now()), period);
        }
        let (since, steps, cost) = self.counted;
        if since.elapsed() > Duration::from_secs(1) {
            out.ticks = steps as f32 / since.elapsed().as_secs_f32();
            out.cost_ms = if steps > 0 { cost.as_secs_f32() * 1000.0 / steps as f32 } else { 0.0 };
            self.counted = (Instant::now(), 0, Duration::ZERO);
        }
        out.world_id = self.id;
        out.news.append(&mut self.news);
        out.news.extend(self.tales.drain(..).map(News::Tale));
        out.heard.append(&mut self.heard);
        let extra = out.heard.len().saturating_sub(256);
        out.heard.drain(..extra);
    }
}

/// The names in the text are those of whom the order was about.
fn reply(w: &World, r: Reply) -> Word {
    let village = |i: usize| ("village", raw(&w.villages[i].name));
    let realm = |i: usize| ("realm", raw(&w.realms[i].name));
    let holes = match r {
        Reply::TaxNone { village: v } => vec![village(v)],
        Reply::TaxSet { village: v, percent } | Reply::TaxHarsh { village: v, percent } => vec![village(v), ("percent", num(percent))],
        Reply::KnowsEverything { realm: r } | Reply::RevoltOnlyVillage { realm: r } | Reply::Revealed { realm: r } => vec![realm(r)],
        Reply::Discovered { realm: r, tech } => vec![realm(r), ("tech", key(format!("tech.{}", TECHS[tech].id)))],
        Reply::RevoltRose { village: v, realm: r } => vec![village(v), realm(r)],
        _ => vec![],
    };
    fill(format!("reply.{}", r.id()), holes)
}

/// Written beside and then put in place, so that a power cut never leaves half a world.
pub fn write_whole(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let beside = path.with_extension("new");
    std::fs::write(&beside, text)?;
    std::fs::rename(&beside, path)
}
