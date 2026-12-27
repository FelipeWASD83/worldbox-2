//! The game between the world and the screens: what is chosen, where the camera looks, what was heard, what is saved.

use std::collections::VecDeque;
use std::path::PathBuf;

use egui::{Key, PointerButton, Pos2, Rect, TextureId, Ui, pos2};
use game_ui_kit::{Bindings, Cue, Device, Input, Kit, PadButton, Page, Texts, ToastKind};
use sim::events::Cause;
use sim::events::Event;
use sim::generation;
use sim::data::TICKS_PER_YEAR;
use sim::powers::{CATEGORIES, POWERS, Tip};
use sim::world::{SPEEDS, USUAL_SPEED};

use crate::chronicle::{LONGEST, Line, Mood};
use crate::facts::{Facts, Pick, Sheet};
use crate::field::Field;
use crate::files::{Choices, Files, Left, Saved};
use crate::sound::Noise;
use crate::ui::{self, look, pics::Pics};
use crate::word::{Word, capital};
use crate::worker::{News, Order, Worker};
use crate::world::{Brush, Camera, Effect, EffectKind, Options, Overlay, Painter};

/// Everything written on the screen, in both languages. The later file corrects the earlier one.
pub const TEXTS: &str = concat!(include_str!("../../../assets/text/sim.tsv"), "\n", include_str!("../../../assets/text/ui.tsv"));

pub const SIZES: [&str; 8] = ["pequeno", "medio", "grande", "enorme", "imenso", "continental", "colossal", "planeta"];

/// Seconds between two uses of a power that goes on.
const REPEAT: f64 = 0.035;
/// Real seconds of a whole day at speed 1.
const DAY_SECONDS: f32 = 150.0;
const MORNING: f32 = 0.04;
pub const BIGGEST_BRUSH: f32 = 60.0;

/// What was heard since the last frame, for the speakers.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fx {
    Interface(Cue),
    /// Something of the world: which, side from -1 to 1, and how loud.
    World(Noise, f32, f32),
}

/// The choices of the screen that creates a world.
#[derive(Clone, PartialEq, Debug)]
pub struct Draft {
    pub size: usize,
    /// Which of `generation::SHAPES`.
    pub shape: usize,
    pub rivers: f32,
    pub land: f32,
    pub wildlife: f32,
    pub realms: f32,
    pub mountains: f32,
    pub islands: f32,
    pub climate: f32,
    pub humidity: f32,
    pub richness: f32,
    pub migration: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Self { size: 1, shape: 0, rivers: 100.0, land: 40.0, wildlife: 10.0, realms: 4.0, mountains: 30.0, islands: 15.0, climate: 0.0, humidity: 50.0, richness: 100.0, migration: true }
    }
}

impl Draft {
    pub fn options(&self) -> generation::Options {
        let share = |v: f32| f64::from(v.round()) / 100.0;
        generation::Options {
            shape: generation::SHAPES[self.shape.min(generation::SHAPES.len() - 1)],
            land: share(self.land),
            rivers: share(self.rivers),
            wildlife: f64::from(self.wildlife.round()) / 10.0,
            civilizations: self.realms.round() as usize,
            migration: self.migration,
            mountains: share(self.mountains),
            islands: share(self.islands),
            climate: share(self.climate),
            humidity: share(self.humidity),
            richness: share(self.richness),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Notice {
    pub line: Line,
    pub born: f64,
}

/// What the player asked for that takes a while.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Waiting {
    /// The world behind the menu.
    Backdrop,
    World,
    /// Saved, and then to the menu.
    Leave,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    #[default]
    Sheet,
    World,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Typing {
    Seed,
    Name,
}

pub struct App {
    pub worker: Worker,
    pub files: Files,
    pub choices: Choices,
    pub keys: Bindings,
    pub pics: Pics,
    pub camera: Camera,
    pub picture: Option<TextureId>,
    painter: Option<Painter>,
    pub facts: Facts,
    pub sheet: Option<Box<Sheet>>,
    pub tales: VecDeque<Line>,
    pub notices: VecDeque<Notice>,
    pub speed: usize,
    /// The speed before the pause.
    pub usual: usize,
    pub tab: Option<usize>,
    pub power: Option<usize>,
    pub species: usize,
    pub brush: f32,
    pub tip: Tip,
    /// The tool used before this one.
    last_power: Option<usize>,
    /// Where the stroke last touched, in tiles.
    stroke: Option<[f32; 2]>,
    /// Strokes that can be taken back.
    pub undo: usize,
    /// The choices of how far to run ahead are open.
    pub skip_open: bool,
    pub skipping: Option<(i64, i64)>,
    /// Hour of the day over the world, 0 to 1. Only light: nobody in the world knows of it.
    pub hour: f32,
    pub side: Side,
    pub side_tab: usize,
    pub draft: Draft,
    pub seed: Field,
    pub name: Field,
    pub typing: Option<Typing>,
    pub worlds: Vec<Saved>,
    /// The world of which something was asked: erase it, write over it.
    pub asked: Option<Saved>,
    pub option_tab: usize,
    /// Name of the world being played. None behind the menu of somebody with no world yet.
    pub playing: Option<String>,
    /// The world behind the menu is the one that was left.
    pub left_is_open: bool,
    pub waiting: Option<Waiting>,
    /// Where the interface is in this frame: the world does not hear the pointer there.
    pub panels: Vec<Rect>,
    /// The same, in the frame before.
    pub covered: Vec<Rect>,
    pub sounds: Vec<Fx>,
    effects: Vec<Effect>,
    shake: f32,
    pub time: f64,
    pub dt: f32,
    pub quit: bool,
    /// The speed the world was told.
    sent: usize,
    /// Worlds asked for and then given up before they arrived.
    given_up: u32,
    /// The name the world being played was last saved with, and the year it had then.
    pub saved_name: Option<String>,
    kept_year: Option<i64>,
    pub updater: crate::update::Updater,
    /// Colours of the small map, made again now and then.
    pub mini: Option<egui::TextureHandle>,
    mini_at: f64,
    saved_at: f64,
    /// Where the left button went down on the world, and whether it already became a drag.
    press: Option<(Pos2, bool)>,
    used_at: f64,
    pub frames: VecDeque<f32>,
    loud_at: f64,
    /// The circle of the tool in this frame.
    pub brush_at: Option<Brush>,
}

pub struct Game {
    pub kit: Kit,
    pub app: App,
}

impl Game {
    pub fn new(files: Files, input: Input) -> Self {
        let choices = files.read();
        let mut app = App::new(Worker::new(), files, choices);
        app.backdrop();
        Self::with(app, input)
    }

    pub fn with(app: App, input: Input) -> Self {
        let mut kit = Kit::new("menu", Texts::parse(TEXTS), look::Look, input);
        kit.settings.margin = 0.0;
        kit.settings.max_aspect = 4.0;
        let mut game = Self { kit, app };
        game.app.obey_choices(&mut game.kit);
        game
    }

    /// The interface and the hands on the world. The picture of the world comes after, in `paint`.
    pub fn frame(&mut self, ui: &mut Ui, dt: f32) {
        let ctx = ui.ctx().clone();
        let (kit, app) = (&mut self.kit, &mut self.app);
        app.pics.load(&ctx);
        if let Some(s) = &app.sheet {
            app.pics.pose(&ctx, s.portrait);
        }
        app.time += f64::from(dt);
        app.dt = dt.min(0.1);
        app.frames.push_back(dt);
        if app.frames.len() > 240 {
            app.frames.pop_front();
        }
        // egui has a focus of its own, which would click by itself when Enter is pressed.
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        app.hear(kit);
        app.updater.poll();
        let hands_on = kit.place() == "world";
        kit.pointer_only = hands_on;
        kit.input.playing = hands_on;
        app.read_field(&ctx, kit);
        kit.input.typing = app.typing.is_some();
        app.covered = std::mem::take(&mut app.panels);
        kit.frame(ui, |p| ui::draw(p, app));
        if kit.take_back_at_root() {
            app.back(kit);
        }
        app.hands(&ctx, kit);
        app.live(&ctx, kit);
        look::CUES.with_borrow_mut(|c| app.sounds.extend(c.drain(..).map(Fx::Interface)));
    }

    /// Draws the world of this frame. True when the texture is another one and has to be shown to egui again.
    pub fn paint(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        self.app.paint(device, queue)
    }

    pub fn picture(&self) -> Option<&wgpu::Texture> {
        self.app.painter.as_ref()?.picture()
    }
}

impl game_ui_kit::crawl::Game for Game {
    fn ui(&mut self, ui: &mut Ui) {
        self.frame(ui, 1.0 / 30.0);
    }

    fn kit(&mut self) -> &mut Kit {
        &mut self.kit
    }

    fn setup(&mut self, ctx: &egui::Context) {
        ctx.set_fonts(look::fonts());
    }
}

impl App {
    pub fn new(worker: Worker, files: Files, choices: Choices) -> Self {
        let keys = choices.bindings();
        Self {
            worker,
            files,
            keys,
            choices,
            pics: Pics::new(),
            camera: Camera::new([384.0, 216.0]),
            picture: None,
            painter: None,
            facts: Facts::default(),
            sheet: None,
            tales: VecDeque::new(),
            notices: VecDeque::new(),
            tip: Tip::Round,
            last_power: None,
            stroke: None,
            undo: 0,
            skip_open: false,
            skipping: None,
            hour: MORNING,
            speed: 0,
            usual: 1,
            tab: None,
            power: None,
            species: 0,
            brush: 4.0,
            side: Side::Sheet,
            side_tab: 0,
            draft: Draft::default(),
            seed: Field::default(),
            name: Field::default(),
            typing: None,
            worlds: vec![],
            asked: None,
            option_tab: 0,
            playing: None,
            left_is_open: false,
            waiting: None,
            panels: vec![],
            covered: vec![],
            sounds: vec![],
            effects: vec![],
            shake: 0.0,
            time: 0.0,
            dt: 0.0,
            quit: false,
            sent: 0,
            given_up: 0,
            saved_name: None,
            kept_year: None,
            updater: crate::update::Updater::default(),
            mini: None,
            mini_at: -9.0,
            saved_at: 0.0,
            press: None,
            used_at: -9.0,
            frames: VecDeque::new(),
            loud_at: -99.0,
            brush_at: None,
        }
    }

    pub fn obey_choices(&mut self, kit: &mut Kit) {
        kit.texts.lang = self.choices.lang();
        kit.settings.scale = self.choices.scale;
        look::set_calm(self.choices.calm);
        look::ON_OFF.set([kit.texts.get("on"), kit.texts.get("off")]);
        look::SPACE.set(kit.texts.get("key.space"));
    }

    /// The world that is seen behind the menu: the one that was left, or one made to be looked at.
    pub fn backdrop(&mut self) {
        self.waiting = Some(Waiting::Backdrop);
        self.set_speed(0);
        self.playing = None;
        let left = self.files.left().filter(|p| p.is_file() && self.choices.left.is_some());
        self.left_is_open = left.is_some();
        match left {
            Some(path) => self.worker.order(Order::Load(path)),
            None => {
                self.worker.order(Order::New { size: "medio", seed: "morsunla".into(), options: Default::default() });
                self.worker.order(Order::Ahead(600));
            }
        }
    }

    pub fn has_left(&self) -> bool {
        self.left_is_open && self.waiting != Some(Waiting::Backdrop)
    }

    // ------------------------------------------------------------ news of the world

    fn hear(&mut self, kit: &mut Kit) {
        let (news, heard) = {
            let mut s = self.worker.lock();
            let s = &mut *s;
            self.facts.clone_from(&s.facts);
            self.sheet.clone_from(&s.sheet);
            (self.undo, self.skipping) = (s.undo, s.skipping);
            (std::mem::take(&mut s.news), std::mem::take(&mut s.heard))
        };
        for e in &heard {
            self.notice_event(e);
        }
        for n in news {
            if self.given_up > 0 && matches!(n, News::Arrived | News::Failed(_)) {
                self.given_up -= 1;
                continue;
            }
            match n {
                News::Arrived => self.arrive(kit),
                News::Saved(path) => self.saved(kit, path),
                News::Failed(why) => {
                    kit.toast(why.start(&kit.texts), ToastKind::Bad);
                    match self.waiting.take() {
                        // The world that was left cannot be opened: another one behind the menu, and the file stays.
                        Some(Waiting::Backdrop) => {
                            self.choices.left = None;
                            self.backdrop();
                        }
                        _ => {}
                    }
                }
                News::Said(text) => kit.toast(text.start(&kit.texts), ToastKind::Info),
                News::Gone(text) => {
                    if kit.screen() != "menu" {
                        kit.toast(text.start(&kit.texts), ToastKind::Info);
                    }
                }
                News::Tale(line) => self.tell(line),
                News::Undone(lines) => {
                    self.tales.drain(..lines.min(self.tales.len()));
                    self.notices.clear();
                    self.effects.clear();
                    kit.toast(kit.texts.get("undone"), ToastKind::Info);
                }
            }
        }
    }

    fn arrive(&mut self, kit: &mut Kit) {
        self.tales.clear();
        self.notices.clear();
        self.effects.clear();
        self.mini_at = -9.0;
        self.side = Side::Sheet;
        let screen = self.camera.screen;
        self.camera = Camera::new([self.facts.width as f32, self.facts.height as f32]);
        self.camera.screen = screen;
        self.camera.frame_all();
        match self.waiting.take() {
            Some(Waiting::World) => {
                (self.power, self.tab, self.last_power, self.skip_open) = (None, None, None, false);
                self.hour = MORNING;
                self.saved_at = self.time;
                self.kept_year = self.saved_name.as_ref().map(|_| self.facts.year);
                self.set_speed(USUAL_SPEED);
                kit.go("world");
            }
            _ => self.set_speed(0),
        }
    }

    fn saved(&mut self, kit: &mut Kit, path: PathBuf) {
        if self.waiting == Some(Waiting::Leave) || self.files.left().as_ref() == Some(&path) {
            if self.waiting.take_if(|w| *w == Waiting::Leave).is_some() {
                self.left_is_open = true;
                self.playing = None;
                self.sheet = None;
                self.worker.order(Order::Pick(Pick::None));
                kit.go("menu");
            }
            return;
        }
        self.worlds = self.files.list();
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.playing = Some(name.clone());
        self.saved_name = Some(name.clone());
        self.kept_year = Some(self.facts.year);
        kit.toast(kit.texts.fill("saved", &[&name]), ToastKind::Good);
        if kit.screen() == "save" {
            kit.go("world");
        }
    }

    fn tell(&mut self, line: Line) {
        if line.loud && self.choices.notices && self.playing.is_some() && self.time - self.loud_at > 2.5 {
            self.loud_at = self.time;
            self.notices.push_back(Notice { line: line.clone(), born: self.time });
            if self.notices.len() > 2 {
                self.notices.pop_front();
            }
        }
        self.tales.push_front(line);
        self.tales.truncate(LONGEST);
    }

    /// Side and loudness of a place, or `None` when it is out of what is seen.
    pub fn place(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let [x0, y0, x1, y1] = self.camera.area();
        let slack = (x1 - x0).max(y1 - y0) * 0.15;
        if x < x0 - slack || x > x1 + slack || y < y0 - slack || y > y1 + slack {
            return None;
        }
        let side = (((x - x0) / (x1 - x0).max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0);
        Some((side * 0.8, 0.45 + (self.camera.scale / 26.0).min(1.0) * 0.55))
    }

    fn noise(&mut self, n: Noise, at: Option<(f32, f32)>, volume: f32, always: bool) {
        let place = match at {
            Some((x, y)) => self.place(x, y).or(always.then_some((0.0, 0.25))),
            None => Some((0.0, 1.0)),
        };
        if let Some((side, near)) = place {
            self.sounds.push(Fx::World(n, side, volume * near));
        }
    }

    fn effect(&mut self, kind: EffectKind, x: f32, y: f32, radius: f32) {
        // While the button is held the same light is asked for many times each second.
        let wide = matches!(kind, EffectKind::Bless | EffectKind::Curse | EffectKind::Water | EffectKind::Dust);
        if wide && self.effects.iter().any(|e| e.kind == kind && e.at < 0.35 && (e.x - x).hypot(e.y - y) < radius) {
            return;
        }
        self.effects.push(Effect { kind, x, y, radius, at: 0.0, seed: self.time.to_bits() as u32 ^ (self.time.to_bits() >> 32) as u32 });
    }

    fn notice_event(&mut self, e: &Event) {
        if self.playing.is_none() {
            return;
        }
        let village = |v: usize| self.facts.labels.iter().find(|l| l.id == v).map(|l| (l.x, l.y));
        match *e {
            Event::PowerUsed { power, x, y } => self.power_used(power, x as f32, y as f32),
            Event::Eruption { x, y, .. } => {
                let (x, y) = (x as f32, y as f32);
                self.effect(EffectKind::Blast, x, y, 5.0);
                self.noise(Noise::Eruption, Some((x, y)), 0.7, false);
                self.shake_from(x, y, 5.0);
            }
            Event::Impact { kind, x, y, radius } => {
                use sim::systems::disasters as d;
                let (x, y, radius) = (x as f32, y as f32, radius as f32);
                let (effect, noise, volume, shake) = match kind {
                    d::NUKE => (EffectKind::Mushroom, Noise::Nuke, 1.0, 16.0),
                    d::BLACK_HOLE => (EffectKind::Release, Noise::Release, 0.9, 10.0),
                    _ => (EffectKind::Blast, Noise::Boom, (0.35 + radius * 0.04).min(0.9), 3.0 + radius * 0.6),
                };
                self.effect(effect, x, y, radius);
                self.noise(noise, Some((x, y)), volume, true);
                self.shake_from(x, y, shake);
            }
            Event::DryLightning { x, y } => {
                self.effect(EffectKind::Bolt, x as f32, y as f32, 2.0);
                self.noise(Noise::Thunder, Some((x as f32, y as f32)), 0.5, false);
            }
            Event::FireStarted { x, y } => self.noise(Noise::Crackle, Some((x as f32, y as f32)), 0.25, false),
            Event::Died { x, y, cause: c, .. } if c == Cause::Combat || c == Cause::Preyed => {
                if self.camera.scale >= 5.0 {
                    self.noise(Noise::Hit, Some((x as f32, y as f32)), 0.3, false);
                }
            }
            Event::VillageFounded { village: v, .. } => self.noise(Noise::Bell, village(v), 0.35, true),
            Event::VillageDestroyed { village: v, .. } => self.noise(Noise::Crumble, village(v), 0.45, false),
            Event::VillageGrew { village: v, .. } => self.noise(Noise::Fanfare, village(v), 0.25, false),
            Event::BoatLaunched { village: v, .. } => self.noise(Noise::Splash, village(v), 0.3, false),
            Event::WarDeclared { .. } => self.noise(Noise::Horn, None, 0.32, true),
            Event::PeaceSigned { .. } => self.noise(Noise::Peace, None, 0.2, true),
            Event::VillageJoined { village: v, .. } => self.noise(Noise::Bell, village(v), 0.3, true),
            Event::AllianceSigned { .. } => self.noise(Noise::Alliance, None, 0.2, true),
            Event::Rebellion { .. } => self.noise(Noise::Drum, None, 0.35, true),
            Event::TechDiscovered { .. } => self.noise(Noise::Discovery, None, 0.08, true),
            _ => {}
        }
    }

    fn power_used(&mut self, power: usize, x: f32, y: f32) {
        let p = &POWERS[power];
        let radius = self.brush;
        let kind = match p.id.as_str() {
            "raio" => Some(EffectKind::Bolt),
            "bomba" | "arrasar" => Some(EffectKind::Blast),
            "horda" | "arruinar" | "demolir" => Some(EffectKind::Dust),
            id if id.starts_with("erguer_") => Some(EffectKind::Dust),
            "chuva" | "apagar_fogo" => Some(EffectKind::Water),
            "praga" | "pestilencia" | "maldicao" | "odio" | "dizimar" | "fome_geral" | "esfomear" | "ignorancia" | "esquecer" | "desanimar" => Some(EffectKind::Curse),
            id if p.continuous => (["vida", "reino", "saber"].contains(&CATEGORIES[p.category]) && id != "criar").then_some(EffectKind::Spark),
            id if ["vida", "reino", "saber"].contains(&CATEGORIES[p.category]) && id != "criar" => Some(EffectKind::Bless),
            _ => None,
        };
        if let Some(k) = kind {
            let radius = if p.id.starts_with("erguer_") { 1.5 } else { radius.max(1.5) };
            self.effect(k, x, y, radius);
        }
        let at = Some((x, y));
        match p.id.as_str() {
            "raio" => self.noise(Noise::Thunder, at, 0.8, true),
            "tempestade" => self.noise(Noise::Thunder, at, 0.5, true),
            "bomba" | "arrasar" => self.noise(Noise::Boom, at, 0.8, true),
            "meteoro" | "chuva_de_meteoros" => self.noise(Noise::Fall, at, 0.5, true),
            "bomba_atomica" => self.noise(Noise::Drop, at, 0.5, true),
            "terremoto" | "abismo" | "vulcao_novo" => self.noise(Noise::Rumble, at, 0.7, true),
            "fogo" | "queimada" | "lava" | "aquecer" => self.noise(Noise::Crackle, at, 0.5, true),
            "tsunami" | "agua" | "chuva" | "umedecer" | "apagar_fogo" | "cardume" => self.noise(Noise::Splash, at, 0.4, true),
            "tornado" | "virar_vento" | "dissipar" | "nublar" | "revoada" => self.noise(Noise::Gust, at, 0.45, true),
            "neve" | "nevasca" | "resfriar" | "era_do_gelo" => self.noise(Noise::Freeze, at, 0.35, true),
            "elevar" | "rebaixar" | "nivelar" | "montanha" | "erodir" | "ilha" | "depressao" | "limpar" | "deserto" | "pantano" => self.noise(Noise::Earth, at, 0.3, true),
            "planicie" | "floresta" | "capim" | "desmatar" | "fertilizar" => self.noise(Noise::Leaves, at, 0.3, true),
            "demolir" | "arruinar" => self.noise(Noise::Crumble, at, 0.4, true),
            "pavimentar" | "despavimentar" => self.noise(Noise::Build, at, 0.3, true),
            "guerra_geral" | "separar" => self.noise(Noise::Drum, at, 0.4, true),
            "criar" | "aldeia" | "matilha" | "rebanho" => self.noise(Noise::Pop, at, 0.35, true),
            "praga" | "pestilencia" | "esfomear" | "enfurecer" | "revoltar" | "odio" | "horda" | "envelhecer" | "estancar" | "desanimar" | "esquecer" | "ignorancia" | "confiscar" => self.noise(Noise::Curse, at, 0.35, true),
            "curar" | "saciar" | "acalmar" | "fecundar" | "rejuvenescer" | "iluminar" | "tregua" | "presente" | "inspirar" | "converter" | "domesticar" | "revelar" | "enriquecer" | "sabedoria" | "coroar" | "unir" => self.noise(Noise::Bless, at, 0.3, true),
            id if id.starts_with("erguer_") => self.noise(Noise::Build, at, 0.4, true),
            id if id.starts_with("bioma_") => self.noise(Noise::Earth, at, 0.3, true),
            id if id.starts_with("dom_") => self.noise(Noise::Bless, at, 0.25, true),
            id if id.starts_with("plantar_") => self.noise(Noise::Leaves, at, 0.3, true),
            id if id.starts_with("ensinar_") => self.noise(Noise::Discovery, at, 0.2, true),
            _ => self.noise(Noise::Tap, at, 0.25, true),
        }
        let force = match p.id.as_str() {
            "terremoto" => 9.0,
            "abismo" | "vulcao_novo" => 7.0,
            "bomba" | "arrasar" => 5.0,
            "raio" => 2.5,
            _ => 0.0,
        };
        self.shake_from(x, y, force);
    }

    fn shake_from(&mut self, x: f32, y: f32, force: f32) {
        if self.choices.shake && !self.choices.calm && self.place(x, y).is_some() {
            self.shake = self.shake.max(force);
        }
    }

    /// The ground goes on shaking while a quake runs or the beam digs.
    fn shake_with_disasters(&mut self) {
        use sim::systems::disasters as d;
        if self.playing.is_none() || self.speed == 0 {
            return;
        }
        let shaking: Vec<_> = {
            let s = self.worker.lock();
            let force = |q: &crate::view::Disaster| match q.kind {
                _ if q.age < 0.0 => 0.0,
                d::QUAKE => 7.0 * (1.0 - q.age / q.life) + 1.0,
                d::NEW_VOLCANO | d::CHASM => 3.5,
                d::RAY if q.age > 14.0 => 2.0,
                d::BLACK_HOLE => 2.5 * q.age / q.life,
                d::TORNADO | d::TSUNAMI => 1.2,
                _ => 0.0,
            };
            s.view.disasters.iter().map(|q| (q.x, q.y, force(q))).filter(|q| q.2 > 0.0).collect()
        };
        for (x, y, force) in shaking {
            self.shake_from(x, y, force);
        }
    }

    // ------------------------------------------------------------ orders of the player

    pub fn set_speed(&mut self, s: usize) {
        self.stop_skip();
        self.speed = s.min(SPEEDS.len() - 1);
        if self.speed > 0 {
            self.usual = self.speed;
        }
    }

    /// Runs so many years ahead as fast as the machine can.
    pub fn skip(&mut self, years: i64) {
        self.skip_open = false;
        self.worker.order(Order::Skip(years * TICKS_PER_YEAR));
    }

    pub fn stop_skip(&mut self) {
        if self.skipping.take().is_some() {
            self.worker.order(Order::Skip(0));
        }
    }

    /// The world goes back to where it was before the last stroke.
    pub fn take_back(&mut self) {
        if self.undo > 0 {
            self.undo -= 1;
            self.worker.order(Order::Undo);
            self.sounds.push(Fx::World(Noise::Release, 0.0, 0.25));
        }
    }

    /// 0 by day, 1 in the middle of the night.
    pub fn night(&self) -> f32 {
        if self.choices.day { sun(self.hour)[3] } else { 0.0 }
    }

    pub fn toggle_pause(&mut self) {
        self.set_speed(if self.speed == 0 { self.usual } else { 0 });
    }

    pub fn choose(&mut self, power: usize) {
        if self.power == Some(power) {
            (self.power, self.last_power) = (None, self.power);
            return;
        }
        if self.power.is_some() {
            self.last_power = self.power;
        }
        self.power = Some(power);
        self.brush = POWERS[power].radius as f32;
    }

    pub fn pick(&mut self, p: Pick) {
        self.side = Side::Sheet;
        self.side_tab = 0;
        self.worker.order(Order::Pick(p));
    }

    pub fn close_side(&mut self) {
        if self.side == Side::World {
            self.side = Side::Sheet;
        } else {
            self.sheet = None;
            self.worker.order(Order::Pick(Pick::None));
        }
    }

    /// The panel on the right: what is selected, or the whole world.
    pub fn side_open(&self) -> bool {
        self.side == Side::World || self.sheet.is_some()
    }

    pub fn look_at(&mut self, x: f32, y: f32) {
        let near = self.camera.scale.max(8.0);
        self.camera.glide_to(x, y, Some(near));
    }

    pub fn continue_world(&mut self, kit: &mut Kit) {
        let left = self.choices.left.clone().unwrap_or_default();
        self.kept_year = left.kept.then_some(left.year);
        self.saved_name = left.saved;
        self.playing = Some(left.name);
        let screen = self.camera.screen;
        self.camera = Camera::new([self.facts.width as f32, self.facts.height as f32]);
        self.camera.screen = screen;
        self.camera.frame_all();
        self.saved_at = self.time;
        self.set_speed(USUAL_SPEED);
        kit.go("world");
    }

    pub fn create(&mut self, kit: &mut Kit) {
        let mut seed = self.seed.text.trim().to_owned();
        if seed.is_empty() {
            seed = self.random_seed();
        }
        self.shelve(kit);
        self.playing = Some(crate::files::clean_name(&capital(&seed)));
        self.saved_name = None;
        self.expect_world();
        self.worker.order(Order::New { size: SIZES[self.draft.size], seed, options: self.draft.options() });
    }

    fn expect_world(&mut self) {
        if self.waiting == Some(Waiting::Backdrop) {
            self.given_up += 1;
        }
        self.left_is_open = false;
        self.waiting = Some(Waiting::World);
    }

    /// The world on the bucket is about to be replaced: if it was never saved by name, it goes to the saved ones.
    fn shelve(&mut self, kit: &mut Kit) {
        let Some(left) = self.choices.left.take() else { return };
        self.files.write(&self.choices);
        if left.kept {
            return;
        }
        if let Some(name) = self.files.shelve(&format!("{} {}", left.name, kit.texts.fill("year", &[&left.year.to_string()]))) {
            kit.toast(kit.texts.fill("shelved", &[&name]), ToastKind::Info);
        }
    }

    pub fn random_seed(&self) -> String {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        generation::random_seed(now)
    }

    pub fn load(&mut self, kit: &mut Kit, s: &Saved) {
        self.shelve(kit);
        self.playing = Some(s.name.clone());
        self.saved_name = Some(s.name.clone());
        self.expect_world();
        self.worker.order(Order::Load(s.path.clone()));
    }

    pub fn save_as(&mut self, name: &str) {
        if let Some(path) = self.files.path_of(name) {
            self.worker.order(Order::Save(path));
        }
    }

    /// Writes the world for the next "continue".
    pub fn keep_left(&mut self) {
        let (Some(name), Some(path)) = (self.playing.clone(), self.files.left()) else { return };
        self.choices.left = Some(Left { name, year: self.facts.year, kept: self.kept_year == Some(self.facts.year), saved: self.saved_name.clone() });
        self.worker.order(Order::Save(path));
        self.files.write(&self.choices);
        self.saved_at = self.time;
    }

    pub fn leave(&mut self) {
        self.waiting = Some(Waiting::Leave);
        if self.files.left().is_some() {
            self.keep_left();
        } else {
            self.worker.order(Order::Save(PathBuf::new()));
        }
    }

    /// Before the program ends.
    pub fn finish(&mut self) {
        if self.playing.is_some() && self.waiting.is_none() {
            self.keep_left();
        }
        self.files.write(&self.choices);
        self.worker.wait();
    }

    fn back(&mut self, kit: &mut Kit) {
        if kit.screen() != "world" {
            return;
        }
        // First what is in the hand, then what is open, then the pause.
        if self.power.take().is_some() {
            return;
        }
        let drawer = self.tab.take().is_some();
        if self.side_open() {
            self.close_side();
        } else if !drawer {
            self.pause(kit);
        }
    }

    pub fn pause(&mut self, kit: &mut Kit) {
        kit.open("pause");
    }

    // ------------------------------------------------------------ hands on the world

    /// The letters go to the field that has the focus, or that was clicked last.
    fn read_field(&mut self, ctx: &egui::Context, kit: &mut Kit) {
        let which = match kit.place().as_str() {
            "create" => Some(Typing::Seed),
            "save" => Some(Typing::Name),
            _ => None,
        };
        if kit.focus() == Some("field") {
            self.typing = which;
        } else {
            let left = ctx.input(|i| i.pointer.any_pressed() || [Key::ArrowUp, Key::ArrowDown, Key::Enter, Key::Tab].iter().any(|k| i.key_pressed(*k)));
            if left || kit.input.raw_button.is_some() || which.is_none() {
                self.typing = None;
            }
        }
        let Some(which) = self.typing else { return };
        let events = ctx.input(|i| i.events.clone());
        let dt = self.dt;
        let field = if which == Typing::Seed { &mut self.seed } else { &mut self.name };
        field.read(&events, dt);
    }

    fn key(&self, ctx: &egui::Context, kit: &Kit, name: &str) -> bool {
        self.keys.keys.get(name).is_some_and(|k| ctx.input(|i| i.key_pressed(*k))) || kit.input.raw_button.is_some() && kit.input.raw_button == self.keys.buttons.get(name).copied()
    }

    fn held(&self, ctx: &egui::Context, kit: &Kit, name: &str) -> bool {
        self.keys.keys.get(name).is_some_and(|k| ctx.input(|i| i.key_down(*k))) || self.keys.buttons.get(name).is_some_and(|b| kit.input.pad(*b))
    }

    /// Where the tool is, in pixels of the screen: the pointer, or the middle for whoever plays with keys or a controller.
    pub fn aim(&self, ctx: &egui::Context, kit: &Kit) -> Option<[f32; 2]> {
        if kit.device() != Device::Mouse {
            return Some([self.camera.screen[0] / 2.0, self.camera.screen[1] / 2.0]);
        }
        let p = ctx.input(|i| i.pointer.hover_pos())?;
        let ppp = ctx.pixels_per_point();
        (!self.over_panel(p)).then_some([p.x * ppp, p.y * ppp])
    }

    fn over_panel(&self, p: Pos2) -> bool {
        self.panels.iter().any(|r| r.contains(p))
    }

    fn hands(&mut self, ctx: &egui::Context, kit: &mut Kit) {
        let ppp = ctx.pixels_per_point();
        let place = kit.place();
        if place != "world" && place != "tray" {
            self.press = None;
            return;
        }
        // ---- pointer
        let (pointer, delta, wheel) = ctx.input(|i| {
            let wheel: f32 = i.events.iter().map(|e| if let egui::Event::MouseWheel { delta, .. } = e { delta.y } else { 0.0 }).sum();
            (i.pointer.interact_pos(), i.pointer.delta(), wheel)
        });
        let down = |b| ctx.input(|i| i.pointer.button_down(b));
        let went = |b| ctx.input(|i| i.pointer.button_pressed(b));
        if let Some(p) = pointer {
            let px = [p.x * ppp, p.y * ppp];
            let free = !self.over_panel(p);
            if wheel != 0.0 && free && self.power.is_some() && ctx.input(|i| i.modifiers.shift || i.modifiers.ctrl) {
                self.resize_brush(wheel.signum() * (self.brush * 0.12).ceil());
            } else if wheel != 0.0 && free {
                self.camera.zoom(wheel > 0.0, px);
            }
            if (down(PointerButton::Secondary) || down(PointerButton::Middle)) && (free || self.press.is_none()) && delta != egui::Vec2::ZERO {
                self.camera.drag(delta.x * ppp, delta.y * ppp);
            }
            if went(PointerButton::Primary) && free {
                if place == "tray" {
                    kit.back();
                }
                self.press = Some((p, false));
                if let Some(power) = self.power {
                    self.begin(power, px);
                }
            }
            if let Some((from, dragging)) = self.press {
                if down(PointerButton::Primary) {
                    match self.power {
                        Some(power) if POWERS[power].continuous && free => self.go_on(power, px),
                        None if dragging || from.distance(p) > 6.0 => {
                            self.press = Some((from, true));
                            self.camera.drag(delta.x * ppp, delta.y * ppp);
                        }
                        _ => {}
                    }
                } else {
                    if !dragging && self.power.is_none() && free {
                        self.pick_at(px);
                    }
                    self.press = None;
                }
            }
        }
        if place != "world" {
            // The same key that opened the tools closes them.
            if self.key(ctx, kit, "tools") {
                kit.back();
            }
            return;
        }
        // ---- keys and controller
        let centre = [self.camera.screen[0] / 2.0, self.camera.screen[1] / 2.0];
        let step = 1.15 * self.camera.screen[1] * self.dt;
        let arrow = |k: Key| ctx.input(|i| i.key_down(k));
        let axis = |plus: bool, minus: bool| f32::from(i8::from(plus) - i8::from(minus));
        let [sx, sy] = kit.input.sticks[0];
        let x = axis(self.held(ctx, kit, "right") || arrow(Key::ArrowRight), self.held(ctx, kit, "left") || arrow(Key::ArrowLeft)) + sx;
        let y = axis(self.held(ctx, kit, "down") || arrow(Key::ArrowDown), self.held(ctx, kit, "up") || arrow(Key::ArrowUp)) - sy;
        if x != 0.0 || y != 0.0 {
            self.camera.drag(-x * step, -y * step);
        }
        let at = if kit.device() == Device::Mouse { self.aim(ctx, kit).unwrap_or(centre) } else { centre };
        if self.key(ctx, kit, "zoom_in") {
            self.camera.zoom(true, at);
        }
        if self.key(ctx, kit, "zoom_out") {
            self.camera.zoom(false, at);
        }
        let pressed = self.key(ctx, kit, "use");
        if pressed || self.held(ctx, kit, "use") {
            match self.power {
                Some(power) if pressed => self.begin(power, at),
                Some(power) if POWERS[power].continuous => self.go_on(power, at),
                None if pressed => self.pick_at(at),
                _ => {}
            }
        }
        if self.key(ctx, kit, "pause_time") {
            self.toggle_pause();
        }
        for (name, s) in [("speed_1", 2), ("speed_2", 3), ("speed_3", 4), ("speed_4", 5), ("speed_5", 6)] {
            if self.key(ctx, kit, name) {
                self.set_speed(s);
            }
        }
        if self.key(ctx, kit, "slower") {
            self.set_speed(self.speed.saturating_sub(1));
        }
        if self.key(ctx, kit, "faster") {
            self.set_speed(self.speed + 1);
        }
        if self.key(ctx, kit, "brush_less") {
            self.resize_brush(-1.0);
        }
        if self.key(ctx, kit, "brush_more") {
            self.resize_brush(1.0);
        }
        if self.key(ctx, kit, "undo") {
            self.take_back();
        }
        if self.key(ctx, kit, "last_tool")
            && let Some(power) = self.last_power.filter(|k| Some(*k) != self.power)
        {
            self.choose(power);
        }
        if self.key(ctx, kit, "sheet") {
            self.side = if self.side == Side::World { Side::Sheet } else { Side::World };
            self.side_tab = 0;
        }
        if self.key(ctx, kit, "follow")
            && let Some(at) = self.notices.back().and_then(|n| n.line.place)
        {
            self.look_at(at[0], at[1]);
            self.notices.clear();
        }
        if self.key(ctx, kit, "hud") {
            use crate::files::Hud;
            self.choices.hud = match self.choices.hud {
                Hud::Full => Hud::Minimal,
                Hud::Minimal => Hud::None,
                Hud::None => Hud::Full,
            };
        }
        if kit.input.raw_button == Some(PadButton::Start) {
            self.pause(kit);
        } else if self.key(ctx, kit, "tools") {
            self.open_tray(kit);
        }
    }

    /// The keys go to the interface.
    pub fn open_tray(&mut self, kit: &mut Kit) {
        if kit.screen() != "tray" {
            kit.open("tray");
        }
        match (self.power.filter(|p| Some(POWERS[*p].category) == self.tab), self.tab) {
            (Some(p), _) => kit.set_focus(&POWERS[p].id),
            (None, Some(tab)) => kit.set_focus(ui::hud::first_of(tab)),
            _ => kit.set_focus("tab_0"),
        }
    }

    pub fn strike(&mut self, power: usize, px: [f32; 2]) {
        let [x, y] = self.camera.to_world(px[0], px[1]);
        if x < 0.0 || y < 0.0 || x >= self.camera.world[0] || y >= self.camera.world[1] {
            return;
        }
        self.touch(power, [x, y]);
    }

    fn touch(&mut self, power: usize, at: [f32; 2]) {
        (self.used_at, self.stroke) = (self.time, Some(at));
        self.worker.order(Order::Power { power, x: at[0].into(), y: at[1].into(), radius: self.brush.round().into(), species: self.species, tip: self.tip });
    }

    /// The first touch of a stroke: from here on it is taken back all at once.
    fn begin(&mut self, power: usize, px: [f32; 2]) {
        self.stop_skip();
        self.worker.order(Order::Mark);
        self.stroke = None;
        self.strike(power, px);
    }

    /// The button is still down. A quick hand leaves no holes: the way since the last touch is filled.
    fn go_on(&mut self, power: usize, px: [f32; 2]) {
        let [x, y] = self.camera.to_world(px[0], px[1]);
        if let Some([fx, fy]) = self.stroke {
            let step = (self.brush * 0.5).max(1.0);
            let far = (x - fx).hypot(y - fy);
            let count = (far / step).floor().min(40.0);
            for k in 1..=count as i32 {
                let t = k as f32 * step / far;
                let at = [fx + (x - fx) * t, fy + (y - fy) * t];
                if at[0] >= 0.0 && at[1] >= 0.0 && at[0] < self.camera.world[0] && at[1] < self.camera.world[1] {
                    self.touch(power, at);
                }
            }
            if count > 0.0 {
                return;
            }
        }
        if self.time - self.used_at > REPEAT {
            self.strike(power, px);
        }
    }

    fn resize_brush(&mut self, by: f32) {
        self.brush = (self.brush + by).round().clamp(1.0, BIGGEST_BRUSH);
    }

    fn pick_at(&mut self, px: [f32; 2]) {
        let [x, y] = self.camera.to_world(px[0], px[1]);
        let reach = (24.0 / self.camera.scale).max(1.2);
        self.side = Side::Sheet;
        self.side_tab = 0;
        self.worker.order(Order::PickAt { x: x.into(), y: y.into(), reach: reach.into() });
    }

    // ------------------------------------------------------------ each frame

    fn live(&mut self, ctx: &egui::Context, kit: &Kit) {
        // Time only goes on with the world on the screen.
        let speed = if matches!(kit.screen(), "world" | "tray") && self.waiting.is_none() { self.speed } else { 0 };
        if self.sent != speed {
            self.sent = speed;
            self.worker.order(Order::Speed(speed));
        }
        if !matches!(kit.screen(), "world" | "tray") {
            self.skip_open = false;
            self.stop_skip();
        }
        // The day follows the speed from afar, or the nights would blink.
        let pace = if self.skipping.is_some() { SPEEDS[SPEEDS.len() - 1] } else { SPEEDS[self.sent] };
        if pace > 0.0 {
            self.hour = (self.hour + self.dt / DAY_SECONDS * pace.powf(0.35) as f32).fract();
        }
        let ppp = ctx.pixels_per_point();
        let size = ctx.viewport_rect().size() * ppp;
        let size = [size.x.round(), size.y.round()];
        if self.camera.screen != size {
            self.camera.resize(size[0], size[1]);
        }
        if matches!(kit.screen(), "menu" | "create" | "worlds") || self.playing.is_none() {
            ui::menu::frame_backdrop(self, ppp);
        }
        self.camera.step(self.dt);
        for e in &mut self.effects {
            e.at += self.dt
                / match e.kind {
                    EffectKind::Bolt => 0.45,
                    EffectKind::Mushroom => 5.0,
                    EffectKind::Release => 1.4,
                    _ => 0.9,
                };
        }
        self.effects.retain(|e| e.at < 1.0);
        self.shake *= (-self.dt * 5.0).exp();
        self.shake_with_disasters();
        self.notices.retain(|n| self.time - n.born < 7.0);
        if self.playing.is_some() && self.sent > 0 && self.time - self.saved_at > 300.0 {
            self.keep_left();
        }
        if self.time - self.mini_at > 1.0 && self.facts.ready {
            self.mini_at = self.time;
            self.draw_mini(ctx);
        }
    }

    fn draw_mini(&mut self, ctx: &egui::Context) {
        const W: usize = 160;
        const H: usize = 90;
        let image = {
            let s = self.worker.lock();
            let v = &s.view;
            if v.width == 0 || v.base.is_empty() {
                return;
            }
            let mut image = egui::ColorImage::filled([W, H], egui::Color32::BLACK);
            for y in 0..H {
                for x in 0..W {
                    let i = v.idx(x * v.width / W, y * v.height / H);
                    let [height, biome, plants, _] = v.base[i];
                    let c = crate::world::looks::flat(biome as usize, f32::from(plants) / 255.0);
                    let relief = 0.86 + f32::from(height) / 255.0 * 0.28;
                    let mut rgb = c.map(|c| (f32::from(c) * relief).min(255.0) as u8);
                    if let Some(realm) = v.realms.get(v.territory[i].max(0) as usize).filter(|_| v.territory[i] >= 0) {
                        rgb = std::array::from_fn(|k| (f32::from(rgb[k]) * 0.6 + f32::from(realm[k]) * 0.4) as u8);
                    }
                    if v.extra[i][0] > 0 {
                        rgb = [255, 120, 30];
                    }
                    image[(x, y)] = egui::Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                }
            }
            image
        };
        match &mut self.mini {
            Some(t) => t.set(image, egui::TextureOptions::NEAREST),
            None => self.mini = Some(ctx.load_texture("small map", image, egui::TextureOptions::NEAREST)),
        }
    }

    fn overlay(&self) -> Overlay {
        let mut o = Overlay { effects: self.effects.clone(), calm: self.choices.calm, ..Default::default() };
        if let Some(s) = self.sheet.as_ref().filter(|_| self.playing.is_some()) {
            match s.pick {
                Pick::Being { slot, .. } => o.being = Some(slot as u32),
                Pick::Village(id) => o.village = self.facts.labels.iter().find(|l| l.id == id).map(|l| ([l.x + 0.5, l.y + 0.5], l.radius, l.color)),
                Pick::Tile(_) => o.tile = Some(s.at.map(f32::floor)),
                Pick::None => {}
            }
        }
        if self.shake > 0.3 {
            // whole pixels, never a fraction
            let t = (self.time * 30.0).floor() as f32;
            o.shake = [(t * 12.9).sin() * self.shake, (t * 78.2).sin() * self.shake].map(f32::round);
        }
        o
    }

    fn paint(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let mut overlay = self.overlay();
        overlay.brush = self.brush_at.take();
        let options = Options { realms: self.choices.borders && self.playing.is_some(), shadows: self.choices.shadows, bloom: self.choices.bloom, clouds: self.choices.clouds, sun: if self.choices.day && self.playing.is_some() { sun(self.hour) } else { [1.0, 1.0, 1.0, 0.0] } };
        let mut s = self.worker.lock();
        if s.view.width == 0 {
            return false;
        }
        let painter = self.painter.get_or_insert_with(|| Painter::new(device, queue));
        let blend = s.fed.map_or(1.0, |t| (t.elapsed().as_secs_f32() / s.interval.max(0.001)).min(1.0));
        painter.draw(device, queue, &mut s.view, &self.camera, &options, &overlay, blend, self.dt)
    }

    /// Frames per second: the middle of the last ones.
    pub fn fps(&self) -> f32 {
        let mut f: Vec<f32> = self.frames.iter().copied().collect();
        f.sort_by(f32::total_cmp);
        f.get(f.len() / 2).map_or(0.0, |m| 1.0 / m.max(1e-6))
    }

    pub fn word(&self, p: &Page, w: &Word) -> String {
        w.say(&p.kit.texts)
    }
}

/// The light at an hour: white by day, golden as it goes down, blue at night.
fn sun(hour: f32) -> [f32; 4] {
    let high = (hour * std::f32::consts::TAU).sin();
    let smooth = |a: f32, b: f32| {
        let t = ((high - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let night = 1.0 - smooth(-0.62, -0.18);
    let low = smooth(-0.55, -0.12) * (1.0 - smooth(-0.05, 0.38));
    let day = [1.0, 1.0, 1.0];
    let gold = [1.0, 0.74, 0.60];
    let dark = [0.24, 0.31, 0.62];
    let c: [f32; 3] = std::array::from_fn(|k| {
        let c = day[k] + (gold[k] - day[k]) * low;
        c + (dark[k] - c) * night
    });
    [c[0], c[1], c[2], night]
}

pub fn tint(m: Mood) -> egui::Color32 {
    match m {
        Mood::Plain => look::BLUE,
        Mood::Good => look::GREEN,
        Mood::Bad => look::RED,
    }
}

/// The middle of a rectangle at the top.
pub fn top_mid(r: Rect) -> Pos2 {
    pos2(r.center().x, r.top())
}
