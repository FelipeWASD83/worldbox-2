use std::collections::{HashMap, VecDeque};

use egui::{Align2, Color32, Context, FontId, Id, LayerId, Order, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use crate::export::{LayoutItem, Pen, to_json};
use crate::input::{Action, Device, Input};
use crate::nav::{Item, closest, neighbour};
use crate::page::Page;
use crate::skin::{Part, Skin, State};
use crate::texts::Texts;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Move,
    Confirm,
    Back,
    Change,
    Denied,
    Notice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Good,
    Bad,
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub kind: ToastKind,
    born: f64,
    life: f64,
}

/// What the player chose in the options and the kit has to obey.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Size of the interface: 0.8 to 2.0.
    pub scale: f32,
    /// Widest shape the interface may take, as width / height. 16:9 keeps it in the middle of an ultrawide.
    pub max_aspect: f32,
    /// Part of the height left free on every side.
    pub margin: f32,
    /// False turns "hold to confirm" into a press.
    pub hold: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { scale: 1.0, max_aspect: 16.0 / 9.0, margin: 0.03, hold: true }
    }
}

/// Pixels of the screen that one pixel of the drawings covers.
pub fn dot_px(height: f32, scale: f32) -> u32 {
    (height / 540.0 * scale.clamp(0.5, 2.5)).round().max(1.0) as u32
}

struct Dialog {
    id: String,
    texts: [String; 4],
    under: Option<String>,
}

pub struct Kit {
    pub input: Input,
    pub texts: Texts,
    pub settings: Settings,
    pub skin: Option<Box<dyn Skin>>,
    pub(crate) items: Vec<Item>,
    last: Vec<Item>,
    pub log: Vec<LayoutItem>,
    stack: Vec<String>,
    focus: HashMap<String, (String, Rect)>,
    pub(crate) scroll_to_focus: bool,
    dialog: Option<Dialog>,
    answer: Option<(String, bool)>,
    toasts: VecDeque<Toast>,
    pub(crate) listening: Option<String>,
    pub(crate) hold: Option<(String, f32)>,
    pub(crate) tip_drawn: bool,
    back_at_root: bool,
    pub(crate) blocked: bool,
    /// The pieces over the world answer to the pointer only: the arrows and the buttons are moving the world.
    pub pointer_only: bool,
    /// Last item activated: the tests compare it with what they meant to press.
    pub activated: Option<String>,
    pub size: [u32; 2],
    ppp: f32,
}

const DIALOG: &str = "#dialog";

impl Kit {
    pub fn new(root: &str, texts: Texts, skin: impl Skin + 'static, input: Input) -> Self {
        Self {
            input,
            texts,
            settings: Settings::default(),
            skin: Some(Box::new(skin)),
            items: vec![],
            last: vec![],
            log: vec![],
            stack: vec![root.to_owned()],
            focus: HashMap::new(),
            scroll_to_focus: false,
            dialog: None,
            answer: None,
            toasts: VecDeque::new(),
            listening: None,
            hold: None,
            tip_drawn: false,
            back_at_root: false,
            blocked: false,
            pointer_only: false,
            activated: None,
            size: [0, 0],
            ppp: 1.0,
        }
    }

    // ------------------------------------------------------------------ screens

    pub fn screen(&self) -> &str {
        self.stack.last().map_or("", String::as_str)
    }

    /// Screen and dialog together: what the player is looking at.
    pub fn place(&self) -> String {
        if self.dialog.is_some() { format!("{}{DIALOG}", self.screen()) } else { self.screen().to_owned() }
    }

    pub fn open(&mut self, screen: &str) {
        self.stack.push(screen.to_owned());
        self.arrive();
    }

    /// Changes the screen with nothing to go back to, such as from the menu into the match.
    pub fn go(&mut self, screen: &str) {
        self.stack = vec![screen.to_owned()];
        self.arrive();
    }

    pub fn back(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
            self.arrive();
        } else {
            self.back_at_root = true;
        }
    }

    /// Back was asked for with nowhere to go: pause, or "do you want to leave?". True once per press.
    pub fn take_back_at_root(&mut self) -> bool {
        std::mem::take(&mut self.back_at_root)
    }

    fn arrive(&mut self) {
        self.last.clear();
        self.input.consume();
        self.listening = None;
        self.hold = None;
        self.scroll_to_focus = true;
    }

    // ------------------------------------------------------------------ focus

    /// Steps of "back" until there is nowhere to go.
    pub fn depth(&self) -> usize {
        self.stack.len() - 1 + usize::from(self.dialog.is_some())
    }

    pub fn focus(&self) -> Option<&str> {
        self.focus.get(&self.place()).map(|(id, _)| id.as_str())
    }

    pub fn set_focus(&mut self, id: &str) {
        let rect = self.items.iter().chain(&self.last).find(|i| i.id == id).map_or(Rect::NOTHING, |i| i.rect);
        self.focus.insert(self.place(), (id.to_owned(), rect));
    }

    /// Items of the last frame, for tests and for a skin that draws connections between them.
    pub fn items(&self) -> &[Item] {
        &self.last
    }

    pub(crate) fn cue(&mut self, cue: Cue) {
        if let Some(skin) = &mut self.skin {
            skin.sound(cue);
        }
    }

    // ------------------------------------------------------------------ notices and dialogs

    pub fn toast(&mut self, text: impl Into<String>, kind: ToastKind) {
        let text = text.into();
        let life = 2.0 + text.chars().count() as f64 * 0.05;
        self.toasts.push_back(Toast { text, kind, born: -1.0, life });
        self.cue(Cue::Notice);
    }

    /// Asks before something that cannot be undone. `yes` and `no` are verbs, and the focus starts on `no`.
    pub fn confirm(&mut self, id: &str, title: &str, body: &str, yes: &str, no: &str) {
        let texts = [title, body, yes, no].map(str::to_owned);
        self.dialog = Some(Dialog { id: id.to_owned(), texts, under: self.focus().map(str::to_owned) });
        self.focus.remove(&self.place());
        self.arrive();
    }

    /// The answer of the dialog `id`, once.
    pub fn answer(&mut self, id: &str) -> Option<bool> {
        if self.answer.as_ref().is_some_and(|(d, _)| d == id) { self.answer.take().map(|(_, yes)| yes) } else { None }
    }

    fn close_dialog(&mut self, yes: bool) {
        if let Some(dialog) = self.dialog.take() {
            self.answer = Some((dialog.id, yes));
            self.arrive();
            if let Some(under) = dialog.under {
                self.set_focus(&under);
            }
        }
    }

    // ------------------------------------------------------------------ frame

    /// Runs one frame of the interface over the whole of `ui`. Units inside are pixels of a 1080-line screen.
    pub fn frame(&mut self, ui: &mut Ui, add: impl FnOnce(&mut Page)) {
        let ctx = ui.ctx().clone();
        self.fit(&ctx);
        self.input.update(&ctx);
        self.navigate();
        self.items.clear();
        self.log.clear();
        self.tip_drawn = false;
        self.activated = None;

        let screen = ui.max_rect();
        let safe = self.safe_area(screen);
        self.blocked = self.dialog.is_some();
        let place = self.place();
        if self.pointer_only {
            // Lit only while the pointer is over it.
            self.focus.remove(&place);
        }
        {
            let mut inner = ui.new_child(UiBuilder::new().id_salt("page").max_rect(safe));
            add(&mut Page::new(self, &mut inner));
        }
        self.blocked = false;
        if self.dialog.is_some() {
            self.items.clear();
            self.dialog_page(ui, screen, safe);
        } else if !self.tip_drawn {
            self.floating_tip(ui, safe);
        }
        self.toasts(ui, safe);
        if self.skin.as_ref().is_some_and(|s| s.unstyled()) {
            warn_unstyled(&ctx, screen);
        }
        if self.place() == place {
            self.settle();
            self.last = std::mem::take(&mut self.items);
        } else {
            // The screen changed halfway: what was drawn belongs to the last one.
            self.items.clear();
            self.last.clear();
            ctx.request_repaint();
        }
    }

    /// One unit is one pixel of a 1080-line screen, times the size chosen by the player.
    fn fit(&mut self, ctx: &Context) {
        let native = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
        let px = ctx.viewport_rect().size() * ctx.pixels_per_point();
        self.size = [px.x.round() as u32, px.y.round() as u32];
        self.ppp = ctx.pixels_per_point();
        // Two units for each pixel of the drawings, and each of those covers whole pixels of the screen.
        let wanted = dot_px(px.y, self.settings.scale) as f32 / 2.0 / native;
        if (ctx.zoom_factor() - wanted).abs() > 0.001 && px.y > 0.0 {
            ctx.set_zoom_factor(wanted);
            ctx.request_repaint();
        }
    }

    pub fn safe_area(&self, screen: Rect) -> Rect {
        let margin = screen.height() * self.settings.margin;
        let width = screen.width().min(screen.height() * self.settings.max_aspect);
        Rect::from_center_size(screen.center(), vec2(width, screen.height())).shrink(margin)
    }

    fn navigate(&mut self) {
        if self.listening.is_some() {
            return;
        }
        if self.input.pressed(Action::Back) {
            self.input.consume();
            self.cue(Cue::Back);
            if self.dialog.is_some() { self.close_dialog(false) } else { self.back() }
            return;
        }
        let place = self.place();
        let Some((id, rect)) = self.focus.get(&place).cloned() else { return };
        let takes_horizontal = self.last.iter().any(|i| i.id == id && i.takes_horizontal);
        for dir in [Action::Up, Action::Down, Action::Left, Action::Right] {
            let sideways = matches!(dir, Action::Left | Action::Right);
            if !self.input.pressed(dir) || (sideways && takes_horizontal) {
                continue;
            }
            if let Some(next) = neighbour(&self.last, &rect, &id, dir).cloned() {
                self.focus.insert(place, (next.id, next.rect));
                self.scroll_to_focus = true;
                self.hold = None;
                self.cue(Cue::Move);
            }
            return;
        }
    }

    /// The focus never points to nothing: a missing item hands it to the closest one.
    fn settle(&mut self) {
        let place = self.place();
        let current = self.focus.get(&place).cloned();
        let found = current.as_ref().and_then(|(id, _)| self.items.iter().find(|i| &i.id == id));
        let next = match (found, &current) {
            (Some(item), _) => Some(item),
            (None, Some((_, rect))) if rect.is_positive() => closest(&self.items, rect),
            _ => self.items.iter().find(|i| i.shortcut.is_none()),
        };
        if let Some(item) = next {
            self.focus.insert(place, (item.id.clone(), item.rect));
        }
    }

    pub(crate) fn has_focus(&mut self, id: &str) -> bool {
        // First frame of a screen: the first item takes the focus at once, with no blink.
        if self.focus().is_none() && !self.blocked && self.items.iter().all(|i| i.shortcut.is_some()) {
            self.set_focus(id);
        }
        !self.blocked && self.focus() == Some(id)
    }

    // ------------------------------------------------------------------ drawing

    pub(crate) fn draw(&mut self, ui: &Ui, owner: &str, rect: Rect, part: &Part, state: &State) {
        let Some(mut skin) = self.skin.take() else { return };
        let mut pen = Pen {
            painter: ui.painter(),
            log: &mut self.log,
            owner: owner.to_owned(),
            parent: None,
            disabled: state.disabled,
            urgent: false,
        };
        skin.paint(&mut pen, rect, part, state);
        self.skin = Some(skin);
    }

    pub(crate) fn measure(&self, ui: &Ui, part: &Part, room: f32) -> egui::Vec2 {
        self.skin.as_ref().map_or(egui::Vec2::ZERO, |s| s.size(ui.painter(), part, room))
    }

    fn dialog_page(&mut self, ui: &mut Ui, screen: Rect, safe: Rect) {
        let Some(dialog) = &self.dialog else { return };
        let [title, body, yes, no] = dialog.texts.clone();
        // Takes every click meant for the page underneath.
        ui.interact(screen, Id::unique("dialog shield"), Sense::click_and_drag());
        let state = State { device: self.input.device, ..Default::default() };
        self.log.clear();
        self.draw(ui, "shade", screen, &Part::Shade, &state);
        let part = Part::DialogPanel { title: &title, body: &body };
        let rect = Rect::from_center_size(safe.center(), self.measure(ui, &part, safe.width()));
        self.draw(ui, "dialog", rect, &part, &state);
        let mut choice = None;
        let foot = Rect::from_min_max(pos2(rect.left() + 24.0, rect.bottom() - 74.0), rect.max - vec2(24.0, 20.0));
        let mut inner = ui.new_child(UiBuilder::new().id_salt("dialog").max_rect(foot));
        Page::new(self, &mut inner).row(|p| {
            if p.is_back().button("dialog.no", &no) {
                choice = Some(false);
            }
            if p.button("dialog.yes", &yes) {
                choice = Some(true);
            }
        });
        if let Some(yes) = choice {
            self.close_dialog(yes);
        }
    }

    fn floating_tip(&mut self, ui: &Ui, safe: Rect) {
        let Some(item) = self.focus().and_then(|f| self.items.iter().find(|i| i.id == f)).cloned() else { return };
        let (text, reason) = match &item.disabled {
            Some(reason) => (reason.clone(), true),
            None => (item.tip.clone(), false),
        };
        if text.is_empty() {
            return;
        }
        let part = Part::Tip { text: &text, reason };
        let size = self.measure(ui, &part, safe.width());
        let below = item.rect.left_bottom() + vec2(0.0, 6.0);
        let min = if below.y + size.y > safe.bottom() { item.rect.left_top() - vec2(0.0, size.y + 6.0) } else { below };
        let min = pos2(min.x.clamp(safe.left(), (safe.right() - size.x).max(safe.left())), min.y);
        self.draw(ui, "tip", Rect::from_min_size(min, size), &part, &State::default());
    }

    fn toasts(&mut self, ui: &Ui, safe: Rect) {
        let time = ui.ctx().input(|i| i.time);
        for toast in &mut self.toasts {
            if toast.born < 0.0 {
                toast.born = time;
            }
        }
        self.toasts.retain(|t| time - t.born < t.life);
        let mut y = safe.top();
        for toast in self.toasts.clone().iter().take(3) {
            let (age, left) = ((time - toast.born) as f32, (toast.life - (time - toast.born)) as f32);
            let part = Part::Toast { text: &toast.text, kind: toast.kind, age, left };
            let size = self.measure(ui, &part, safe.width());
            let rect = Rect::from_min_size(pos2(safe.center().x - size.x / 2.0, y), size);
            self.draw(ui, "toast", rect, &part, &State { time, ..Default::default() });
            y = rect.bottom() + 8.0;
        }
        if !self.toasts.is_empty() {
            ui.ctx().request_repaint();
        }
    }

    /// Positions of everything drawn in this frame, in the format of `ui_check.py`.
    pub fn layout_json(&self) -> String {
        let hud = if self.last.is_empty() { "hud" } else { "menu" };
        to_json(&self.log, self.size, self.ppp, hud)
    }

    pub fn device(&self) -> Device {
        self.input.device
    }
}

fn warn_unstyled(ctx: &Context, screen: Rect) {
    let painter = ctx.layer_painter(LayerId::new(Order::Debug, Id::unique("unstyled warning")));
    let band = Rect::from_min_size(screen.min, vec2(screen.width(), 40.0));
    painter.rect_filled(band, 0.0, Color32::BLACK);
    let text = "PEÇA SEM ESTILO: falta a aparência deste jogo (implementar Skin)";
    painter.text(band.center(), Align2::CENTER_CENTER, text, FontId::monospace(28.0), Color32::YELLOW);
}
