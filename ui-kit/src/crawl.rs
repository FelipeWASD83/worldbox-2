//! Walks every screen of a game as a player would, once per device, with no window: real key, button and pointer
//! events go in, and what the interface did comes out. It accuses what cannot be reached, clicks that are swallowed,
//! screens without a way back, focus that forgets, missing texts and labels that do not fit.

use std::collections::{BTreeSet, VecDeque};

use egui::{Context, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, Ui, pos2, vec2};

use crate::input::{Action, Family, PadButton, PadEvent};
use crate::kit::Kit;
use crate::nav::Item;

pub trait Game {
    fn ui(&mut self, ui: &mut Ui);
    fn kit(&mut self) -> &mut Kit;
    /// Fonts and whatever else the window would have prepared.
    fn setup(&mut self, _: &Context) {}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Mouse,
    Keyboard,
    Gamepad,
}

pub const HANDS: [Hand; 3] = [Hand::Mouse, Hand::Keyboard, Hand::Gamepad];

#[derive(Clone, Debug)]
enum Step {
    Use(String),
    Tab,
    Back,
}

#[derive(Default, Debug)]
pub struct Report {
    pub problems: Vec<String>,
    pub places: BTreeSet<String>,
    /// Items used, counting each device on its own.
    pub used: usize,
}

const FRAME: f64 = 1.0 / 30.0;
/// How long a press lasts: enough for the pieces that ask to be held.
const HOLD: usize = 6;

pub struct Driver<G> {
    pub ctx: Context,
    pub game: G,
    pub size: [f32; 2],
    time: f64,
    pointer: Pos2,
}

impl<G: Game> Driver<G> {
    pub fn new(game: G, size: [f32; 2]) -> Self {
        let mut driver = Self { ctx: Context::default(), game, size, time: 0.0, pointer: pos2(-10.0, -10.0) };
        driver.game.setup(&driver.ctx);
        driver.wait(3);
        driver
    }

    pub fn step(&mut self, events: Vec<Event>) {
        self.time += FRAME;
        let points = vec2(self.size[0], self.size[1]) / self.ctx.pixels_per_point();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, points)),
            time: Some(self.time),
            predicted_dt: FRAME as f32,
            focused: true,
            events,
            ..Default::default()
        };
        let game = &mut self.game;
        let mut out = self.ctx.run_ui(input, |ui| game.ui(ui));
        // Nothing is drawn here, and egui complains about pictures left behind.
        out.textures_delta.clear();
    }

    pub fn wait(&mut self, frames: usize) {
        for _ in 0..frames {
            self.step(vec![]);
        }
    }

    /// Presses and holds for some frames, then lets go.
    pub fn act(&mut self, hand: Hand, action: Action, frames: usize) {
        let (key, button) = match action {
            Action::Up => (Key::ArrowUp, PadButton::Up),
            Action::Down => (Key::ArrowDown, PadButton::Down),
            Action::Left => (Key::ArrowLeft, PadButton::Left),
            Action::Right => (Key::ArrowRight, PadButton::Right),
            Action::Confirm => (Key::Enter, PadButton::South),
            Action::Back => (Key::Escape, PadButton::East),
            Action::TabPrev => (Key::Q, PadButton::LeftShoulder),
            Action::TabNext => (Key::E, PadButton::RightShoulder),
        };
        for down in [true, false] {
            if hand == Hand::Gamepad {
                let kit = self.game.kit();
                kit.input.push(PadEvent::Family(Family::PlayStation));
                kit.input.push(PadEvent::Button(button, down));
                self.step(vec![]);
            } else {
                let modifiers = Modifiers::NONE;
                self.step(vec![Event::Key { key, physical_key: None, pressed: down, repeat: false, modifiers }]);
            }
            self.wait(if down { frames } else { 1 });
        }
    }

    pub fn point(&mut self, to: Pos2) {
        self.pointer = to;
        self.step(vec![Event::PointerMoved(to)]);
        self.wait(1);
    }

    pub fn click(&mut self, at: Pos2, frames: usize) {
        self.point(at);
        for pressed in [true, false] {
            let modifiers = Modifiers::NONE;
            self.step(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers }]);
            if pressed {
                self.wait(frames);
            }
        }
    }

    pub fn item(&mut self, id: &str) -> Option<Item> {
        self.game.kit().items().iter().find(|i| i.id == id).cloned()
    }

    /// Turns the wheel until the item shows whole in its list.
    fn show(&mut self, id: &str) -> Option<Rect> {
        for _ in 0..200 {
            let item = self.item(id)?;
            let window = item.clip.expand(1.0);
            if window.contains_rect(item.rect) {
                return Some(item.rect);
            }
            let up = item.rect.top() < window.top();
            // Over the list itself: the window it scrolls in may be as wide as the screen.
            self.point(pos2(item.rect.center().x, item.clip.center().y));
            self.step(vec![Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, if up { 40.0 } else { -40.0 }),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            }]);
            self.wait(6);
        }
        None
    }

    fn state(&mut self) -> (String, usize) {
        let kit = self.game.kit();
        (kit.place(), kit.depth())
    }
}

struct Crawl<'a, G> {
    make: &'a dyn Fn() -> G,
    size: [f32; 2],
    hand: Hand,
    report: Report,
}

impl<G: Game> Crawl<'_, G> {
    fn blame(&mut self, place: &str, what: String) {
        let line = format!("[{:?}] {place}: {what}", self.hand);
        if !self.report.problems.contains(&line) {
            self.report.problems.push(line);
        }
    }

    /// A new game taken to a place by the shortest known way.
    fn travel(&self, path: &[Step]) -> Driver<G> {
        let mut d = Driver::new((self.make)(), self.size);
        for step in path {
            match step {
                // Where the keys play, the pieces belong to the pointer.
                Step::Use(id) if d.game.kit().pointer_only => {
                    if let Some(rect) = d.show(id) {
                        d.click(rect.center(), HOLD);
                    }
                    d.point(pos2(-10.0, -10.0));
                }
                Step::Use(id) => {
                    d.game.kit().set_focus(id);
                    d.act(Hand::Keyboard, Action::Confirm, HOLD);
                }
                Step::Tab => d.act(Hand::Keyboard, Action::TabNext, 1),
                Step::Back => d.act(Hand::Keyboard, Action::Back, 1),
            }
            d.wait(2);
        }
        if self.hand == Hand::Gamepad {
            // Some screens show other things to whoever holds a controller.
            d.game.kit().input.push(PadEvent::Family(Family::PlayStation));
            d.game.kit().input.push(PadEvent::Button(PadButton::LeftStick, true));
            d.step(vec![]);
            d.game.kit().input.push(PadEvent::Button(PadButton::LeftStick, false));
            d.wait(2);
        }
        d
    }

    /// Ids that the arrows reach from where the focus starts.
    fn reach(&mut self, place: &str, path: &[Step], items: &[Item]) -> BTreeSet<String> {
        let mut d = self.travel(path);
        d.act(self.hand, Action::Up, 0);
        d = self.travel(path);
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::from_iter(d.game.kit().focus().map(str::to_owned));
        while let Some(id) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            let wide = items.iter().any(|i| i.id == id && i.takes_horizontal);
            for dir in [Action::Up, Action::Down, Action::Left, Action::Right] {
                if wide && matches!(dir, Action::Left | Action::Right) {
                    continue;
                }
                d.game.kit().set_focus(&id);
                d.wait(1);
                d.act(self.hand, dir, 0);
                match d.game.kit().focus().map(str::to_owned) {
                    Some(next) if d.item(&next).is_some() => queue.push_back(next),
                    _ => self.blame(place, format!("o foco se perdeu ao sair de \"{id}\"")),
                }
            }
        }
        seen
    }

    fn try_item(&mut self, place: &str, path: &[Step], item: &Item) -> Option<Vec<Step>> {
        let mut d = self.travel(path);
        let id = &item.id;
        let before = d.state();
        let mut used = None;
        if self.hand == Hand::Mouse {
            let Some(rect) = d.show(id) else {
                self.blame(place, format!("o mouse não alcança \"{id}\""));
                return None;
            };
            d.point(rect.center());
            if item.shortcut.is_none() && d.game.kit().focus() != Some(id) {
                self.blame(place, format!("passar o mouse em \"{id}\" não seleciona"));
            }
            for pressed in [true, false] {
                let (pos, button, modifiers) = (rect.center(), PointerButton::Primary, Modifiers::NONE);
                d.step(vec![Event::PointerButton { pos, button, pressed, modifiers }]);
                used = used.or(d.game.kit().activated.clone());
                for _ in 0..if pressed { HOLD } else { 1 } {
                    d.step(vec![]);
                    used = used.or(d.game.kit().activated.clone());
                }
            }
        } else {
            if item.shortcut.is_some() {
                return None;
            }
            d.game.kit().set_focus(id);
            d.wait(1);
            let shown = d.item(id).is_some_and(|i| i.clip.expand(1.0).intersects(i.rect));
            // The list has to follow the focus when it arrives by the arrows; here it was placed by hand.
            let _ = shown;
            for down in [true, false] {
                if self.hand == Hand::Gamepad {
                    d.game.kit().input.push(PadEvent::Button(PadButton::South, down));
                    d.step(vec![]);
                } else {
                    let (key, modifiers) = (Key::Enter, Modifiers::NONE);
                    d.step(vec![Event::Key { key, physical_key: None, pressed: down, repeat: false, modifiers }]);
                }
                used = used.or(d.game.kit().activated.clone());
                d.wait(if down { HOLD } else { 1 });
            }
        }
        if used.as_deref() != Some(id) {
            let by = used.map_or("ninguém respondeu".to_owned(), |u| format!("quem respondeu foi \"{u}\""));
            self.blame(place, format!("acionar \"{id}\" não funciona: {by}"));
            return None;
        }
        self.report.used += 1;
        if d.game.kit().listening.is_some() {
            d.act(Hand::Keyboard, Action::Back, 1);
            if d.state() != before {
                self.blame(place, format!("Esc em \"{id}\" devia só desistir da troca de tecla"));
            }
            return None;
        }
        let after = d.state();
        if after.0 == before.0 {
            return None;
        }
        let mut next = path.to_vec();
        next.push(Step::Use(id.clone()));
        if after.1 > before.1 {
            if self.hand == Hand::Mouse {
                let door = d.game.kit().items().iter().find(|i| i.is_back).map(|i| i.id.clone());
                match door.and_then(|door| d.show(&door)) {
                    Some(rect) => d.click(rect.center(), 1),
                    None => self.blame(&after.0, "sem lugar para clicar e voltar".into()),
                }
            } else {
                d.act(self.hand, Action::Back, 1);
            }
            d.wait(2);
            if d.state() != before {
                self.blame(&after.0, format!("voltar não leva a {}", before.0));
            } else if self.hand != Hand::Mouse && d.game.kit().focus() != Some(id) {
                let now = d.game.kit().focus().unwrap_or("nada").to_owned();
                self.blame(place, format!("na volta o foco foi para \"{now}\", e tinha saído de \"{id}\""));
            }
        }
        Some(next)
    }

    fn texts(&mut self, place: &str, d: &mut Driver<G>) {
        let log = d.game.kit().log.clone();
        for text in log.iter().filter(|i| i.kind == "text") {
            if text.text.starts_with('?') && text.text.ends_with('?') && text.text.len() > 2 {
                self.blame(place, format!("texto sem tradução: {}", text.text));
            }
            let owner = text.id.rsplit_once('.').map_or("", |(o, _)| o);
            let holder = log.iter().find(|i| i.kind == "button" && i.id == owner);
            if holder.is_some_and(|b| !b.rect.expand(1.0).contains_rect(text.rect)) {
                self.blame(place, format!("\"{}\" não cabe em {owner}", text.text));
            }
        }
    }

    fn run(&mut self) {
        let mut seen = BTreeSet::new();
        // What is around every tab of a screen is used once for each screen.
        let mut used = BTreeSet::new();
        let mut queue = VecDeque::from([vec![]]);
        while let Some(path) = queue.pop_front() {
            let mut d = self.travel(&path);
            let tabs = path.iter().rev().take_while(|s| matches!(s, Step::Tab)).count();
            let place = format!("{}{}", d.state().0, if tabs > 0 { format!(" (aba {})", tabs + 1) } else { String::new() });
            if !seen.insert(place.clone()) {
                continue;
            }
            self.report.places.insert(place.clone());
            self.texts(&place, &mut d);
            let items = d.game.kit().items().to_vec();
            let count = items.iter().filter(|i| i.shortcut == Some(Action::TabNext)).count();
            if tabs + 1 < count {
                queue.push_back([path.clone(), vec![Step::Tab]].concat());
            }
            // Playing, with nothing to select: back has to open something, such as the pause.
            let playing = d.game.kit().pointer_only;
            if playing || !items.iter().any(|i| i.shortcut.is_none()) {
                let before = d.state().0;
                let hand = if self.hand == Hand::Mouse { Hand::Keyboard } else { self.hand };
                // Back may first let go of what is held or close what is open.
                let mut presses = 0;
                while presses < 3 && d.state().0 == before {
                    d.act(hand, Action::Back, 1);
                    d.wait(2);
                    presses += 1;
                }
                if d.state().0 == before {
                    self.blame(&place, "beco sem saída: nada para selecionar e voltar não faz nada".into());
                } else {
                    queue.push_back([path.clone(), vec![Step::Back; presses]].concat());
                }
                if !playing || self.hand != Hand::Mouse {
                    continue;
                }
            }
            let reached = if self.hand == Hand::Mouse { None } else { Some(self.reach(&place, &path, &items)) };
            for item in &items {
                if reached.as_ref().is_some_and(|r| item.shortcut.is_none() && !r.contains(&item.id)) {
                    self.blame(&place, format!("as direções não chegam em \"{}\"", item.id));
                }
                if used.insert((d.state().0, item.id.clone())) {
                    queue.extend(self.try_item(&place, &path, item));
                }
            }
        }
    }
}

/// `make` builds the game from scratch, always equal: the walk starts over many times.
pub fn crawl<G: Game>(make: impl Fn() -> G, size: [f32; 2]) -> Report {
    let mut total = Report::default();
    for hand in HANDS {
        let mut one = crawl_with(&make, size, hand);
        total.problems.append(&mut one.problems);
        total.places.append(&mut one.places);
        total.used += one.used;
    }
    total
}

/// The same walk with one device only.
pub fn crawl_with<G: Game>(make: &dyn Fn() -> G, size: [f32; 2], hand: Hand) -> Report {
    let mut one = Crawl { make, size, hand, report: Report::default() };
    one.run();
    one.report
}
