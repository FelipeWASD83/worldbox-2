use std::ops::RangeInclusive;

use egui::{Rect, Response, ScrollArea, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

use crate::export::Pen;
use crate::input::{Action, Bindings, Device, Rebind};
use crate::kit::{Cue, Kit};
use crate::nav::Item;
use crate::skin::{Part, State};

/// Applied to the next widget only.
#[derive(Clone, Default)]
struct Next {
    tip: String,
    disabled: Option<String>,
    loading: bool,
    error: bool,
    is_back: bool,
    width: Option<f32>,
    height: Option<f32>,
}

/// Where the widgets of a screen are placed. Everything takes an `id` that stays the same between frames.
pub struct Page<'a> {
    pub kit: &'a mut Kit,
    pub ui: &'a mut Ui,
    next: Next,
}

struct Touch {
    rect: Rect,
    response: Response,
    focused: bool,
    /// Confirm by keyboard or controller, or a click finished on the item.
    activated: bool,
    state: State,
}

/// Where the bar of a slider is, inside its row. The skin and the mouse have to agree.
pub fn slider_track(rect: Rect) -> Rect {
    let (left, right) = (rect.left() + rect.width() * 0.41, rect.right() - rect.width() * 0.36);
    Rect::from_min_max(pos2(left, rect.center().y - 5.0), pos2(right, rect.center().y + 5.0))
}

impl<'a> Page<'a> {
    pub(crate) fn new(kit: &'a mut Kit, ui: &'a mut Ui) -> Self {
        Self { kit, ui, next: Next::default() }
    }

    pub fn screen(&self) -> String {
        self.kit.screen().to_owned()
    }

    pub fn t(&self, key: &str) -> String {
        self.kit.texts.get(key)
    }

    // ------------------------------------------------------------------ about the next widget

    /// Shown while the item has the focus, by mouse, keyboard or controller.
    pub fn tip(&mut self, text: impl Into<String>) -> &mut Self {
        self.next.tip = text.into();
        self
    }

    /// Still receives the focus, and tells why it cannot be used.
    pub fn disabled(&mut self, reason: Option<String>) -> &mut Self {
        self.next.disabled = reason;
        self
    }

    pub fn loading(&mut self, on: bool) -> &mut Self {
        self.next.loading = on;
        self
    }

    pub fn error(&mut self, on: bool) -> &mut Self {
        self.next.error = on;
        self
    }

    pub fn is_back(&mut self) -> &mut Self {
        self.next.is_back = true;
        self
    }

    pub fn width(&mut self, width: f32) -> &mut Self {
        self.next.width = Some(width);
        self
    }

    pub fn height(&mut self, height: f32) -> &mut Self {
        self.next.height = Some(height);
        self
    }

    // ------------------------------------------------------------------ placing

    pub fn row<R>(&mut self, add: impl FnOnce(&mut Page) -> R) -> R {
        let kit = &mut *self.kit;
        self.ui.horizontal(|ui| add(&mut Page::new(kit, ui))).inner
    }

    pub fn column<R>(&mut self, add: impl FnOnce(&mut Page) -> R) -> R {
        let kit = &mut *self.kit;
        self.ui.vertical(|ui| add(&mut Page::new(kit, ui))).inner
    }

    /// Free placing: the rectangle is in the same units as the page.
    pub fn at<R>(&mut self, rect: Rect, add: impl FnOnce(&mut Page) -> R) -> R {
        let mut ui = self.ui.new_child(UiBuilder::new().max_rect(rect));
        add(&mut Page::new(self.kit, &mut ui))
    }

    pub fn space(&mut self, amount: f32) {
        self.ui.add_space(amount);
    }

    /// A list taller than its window. The wheel, the bar and the focus move it.
    pub fn list(&mut self, id: &str, height: f32, add: impl FnOnce(&mut Page)) {
        let bar = self.kit.measure(self.ui, &Part::ScrollBar { start: 0.0, end: 1.0 }, 0.0).x;
        let place = self.kit.place();
        let room = self.ui.available_width();
        let start = self.kit.log.len();
        let kit = &mut *self.kit;
        // Where the player dragged the bar to, in the last frame.
        let dragged = egui::Id::unique(("list drag", place.as_str(), id));
        let mut area = ScrollArea::vertical();
        if let Some(offset) = self.ui.data_mut(|d| d.remove_temp::<f32>(dragged)) {
            area = area.vertical_scroll_offset(offset);
        }
        let out = area
            .id_salt((place.as_str(), id))
            .max_height(height)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(self.ui, |ui| {
                ui.set_max_width(room - bar - 8.0);
                add(&mut Page::new(kit, ui));
            });
        let (window, whole) = (out.inner_rect, out.content_size.y);
        // Rows out of the window are not on the screen, and the one cut by its border is a list that goes on.
        let rows = self.kit.log.split_off(start);
        self.kit.log.extend(rows.into_iter().filter(|r| r.rect.intersects(window)).map(|mut r| {
            r.optional = r.rect.top() < window.top() - 1.0 || r.rect.bottom() > window.bottom() + 1.0;
            r
        }));
        if whole > window.height() + 1.0 {
            let rect = Rect::from_min_max(pos2(window.left() + room - bar, window.top()), pos2(window.left() + room, window.bottom()));
            let start = out.state.clamped_offset().y / whole;
            let part = Part::ScrollBar { start, end: start + window.height() / whole };
            self.kit.draw(self.ui, id, rect, &part, &State::default());
            let drag = self.ui.interact(rect.expand(6.0), self.ui.scope_id().with((id, "bar")), Sense::click_and_drag());
            if let Some(p) = drag.interact_pointer_pos() {
                let to = ((p.y - rect.top()) / rect.height() * whole - window.height() / 2.0).clamp(0.0, whole - window.height());
                self.ui.data_mut(|d| d.insert_temp(dragged, to));
                self.ui.ctx().request_repaint();
            }
        }
    }

    /// Anything the game draws itself, such as the HUD: it is measured in the same way.
    pub fn draw(&mut self, id: &str, urgent: bool, add: impl FnOnce(&mut Pen)) {
        let mut pen = Pen {
            painter: self.ui.painter(),
            log: &mut self.kit.log,
            owner: id.to_owned(),
            parent: None,
            disabled: false,
            urgent,
        };
        add(&mut pen);
    }

    // ------------------------------------------------------------------ widgets

    fn touch(&mut self, id: &str, size: Vec2, takes_horizontal: bool, shortcut: Option<Action>) -> (Touch, Next) {
        let loose = self.kit.pointer_only && !self.kit.blocked;
        let shortcut = shortcut.or(loose.then_some(Action::Back));
        let next = std::mem::take(&mut self.next);
        let size = vec2(next.width.unwrap_or(size.x), next.height.unwrap_or(size.y));
        let (rect, _) = self.ui.allocate_exact_size(size, Sense::hover());
        let sense = if self.kit.blocked { Sense::hover() } else { Sense::click_and_drag() };
        let response = self.ui.interact(rect, self.ui.scope_id().with(id), sense);
        let kit = &mut *self.kit;
        if !kit.blocked && shortcut.is_none() && response.hovered() && kit.input.pointer_moved && kit.listening.is_none() {
            if kit.focus() != Some(id) {
                kit.set_focus(id);
                kit.cue(Cue::Move);
            }
        }
        if loose && response.hovered() {
            kit.set_focus(id);
        }
        let focused = if loose { response.hovered() } else { shortcut.is_none() && kit.has_focus(id) };
        if focused && kit.scroll_to_focus {
            if kit.device() != Device::Mouse {
                self.ui.scroll_to_rect(rect.expand(12.0), None);
            }
            kit.scroll_to_focus = false;
        }
        // With the mouse, only what is under it lights up. The focus stays where it was for when the keys come back.
        let clip = self.ui.clip_rect();
        let under = self.ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| rect.intersect(clip).contains(p));
        let lit = focused && (kit.device() != Device::Mouse || !kit.input.pointed || under || response.is_pointer_button_down_on());
        kit.items.push(Item {
            id: id.to_owned(),
            rect,
            clip: self.ui.clip_rect(),
            takes_horizontal,
            disabled: next.disabled.clone(),
            tip: next.tip.clone(),
            is_back: next.is_back,
            shortcut,
            lit,
        });
        let pressed = focused && !loose && kit.input.pressed(Action::Confirm) && kit.listening.is_none();
        // egui stops calling it a click after 0.8 s; whoever presses slowly has the right to the button too.
        let clicked = response.clicked() || response.drag_stopped() && response.contains_pointer();
        let activated = (pressed || clicked) && !next.loading;
        if activated {
            kit.activated = Some(id.to_owned());
        }
        let usable = next.disabled.is_none();
        if pressed || response.is_pointer_button_down_on() && self.ui.input(|i| i.pointer.any_pressed()) {
            kit.cue(if !usable { Cue::Denied } else if next.is_back { Cue::Back } else { Cue::Confirm });
        }
        let held = response.is_pointer_button_down_on() || focused && !loose && kit.input.down(Action::Confirm);
        let ctx = self.ui.ctx();
        let state = State {
            focus: ctx.animate_bool_with_time(response.id.with("focus"), lit, 0.12),
            press: ctx.animate_bool_with_time(response.id.with("press"), held && usable, 0.06),
            focused: lit,
            disabled: !usable,
            loading: next.loading,
            error: next.error,
            device: kit.device(),
            time: ctx.input(|i| i.time),
        };
        let touch = Touch { rect, response, focused, activated: activated && usable, state };
        (touch, next)
    }

    fn finish(&mut self, id: &str, touch: &Touch, part: &Part) {
        let start = self.kit.log.len();
        self.kit.draw(self.ui, id, touch.rect, part, &touch.state);
        self.close(id, touch, start);
    }

    fn close(&mut self, id: &str, touch: &Touch, start: usize) {
        for item in &mut self.kit.log[start..] {
            item.parent = Some(id.to_owned());
        }
        let button = crate::export::LayoutItem {
            id: id.to_owned(),
            kind: "button",
            rect: touch.rect,
            clip: self.ui.clip_rect(),
            text: String::new(),
            color: None,
            parent: None,
            interactive: true,
            disabled: touch.state.disabled,
            urgent: false,
            optional: false,
        };
        self.kit.log.push(button);
    }

    fn room(&self) -> f32 {
        self.ui.available_width()
    }

    pub fn button(&mut self, id: &str, label: &str) -> bool {
        let part = Part::Button { label };
        let size = self.kit.measure(self.ui, &part, self.room());
        let (touch, _) = self.touch(id, size, false, None);
        self.finish(id, &touch, &part);
        touch.activated
    }

    /// A piece only this game has: the behaviour is the one of a button and `draw` gives the look.
    pub fn item(&mut self, id: &str, size: Vec2, draw: impl FnOnce(&mut Pen, Rect, &State)) -> bool {
        self.piece(id, size, None, draw)
    }

    fn piece(&mut self, id: &str, size: Vec2, shortcut: Option<Action>, draw: impl FnOnce(&mut Pen, Rect, &State)) -> bool {
        let (touch, _) = self.touch(id, size, false, shortcut);
        let start = self.kit.log.len();
        let mut pen = Pen {
            painter: self.ui.painter(),
            log: &mut self.kit.log,
            owner: id.to_owned(),
            parent: Some(id.to_owned()),
            disabled: touch.state.disabled,
            urgent: false,
        };
        draw(&mut pen, touch.rect, &touch.state);
        self.close(id, &touch, start);
        touch.activated
    }

    /// The way back for the mouse. Every screen that is not the first has one.
    pub fn back(&mut self, label: &str) -> bool {
        let clicked = self.is_back().button("back", label);
        if clicked {
            self.kit.back();
        }
        clicked
    }

    /// Confirms only after `seconds` held. With `Settings::hold` off, a press is enough.
    pub fn hold_button(&mut self, id: &str, label: &str, seconds: f32) -> bool {
        let prompt = self.kit.input.prompt(Action::Confirm);
        let mut progress = self.kit.hold.as_ref().filter(|(h, _)| h == id).map_or(0.0, |(_, p)| *p);
        let size = self.kit.measure(self.ui, &Part::HoldButton { label, progress, prompt: &prompt }, self.room());
        let (touch, _) = self.touch(id, size, false, None);
        let down = !touch.state.disabled
            && (touch.response.is_pointer_button_down_on() || touch.focused && self.kit.input.down(Action::Confirm));
        // Starts with a press on this item, so a button still held from the last screen does nothing.
        let started = touch.focused && self.kit.input.pressed(Action::Confirm)
            || touch.response.is_pointer_button_down_on() && self.ui.input(|i| i.pointer.any_pressed());
        let mut done = false;
        if !self.kit.settings.hold {
            done = touch.activated;
        } else if down && (started || self.kit.hold.as_ref().is_some_and(|(h, _)| h == id)) {
            progress += self.ui.input(|i| i.stable_dt.min(0.1)) / seconds;
            done = progress >= 1.0;
            self.kit.hold = if done { None } else { Some((id.to_owned(), progress)) };
            self.ui.ctx().request_repaint();
        } else if progress > 0.0 {
            self.kit.hold = None;
        }
        self.finish(id, &touch, &Part::HoldButton { label, progress: progress.min(1.0), prompt: &prompt });
        done
    }

    pub fn toggle(&mut self, id: &str, label: &str, on: &mut bool) -> bool {
        let size = self.kit.measure(self.ui, &Part::Toggle { label, on: *on }, self.room());
        let (touch, _) = self.touch(id, size, false, None);
        if touch.activated {
            *on = !*on;
            self.kit.cue(Cue::Change);
        }
        self.finish(id, &touch, &Part::Toggle { label, on: *on });
        touch.activated
    }

    /// Left and right of the focused item, as -1, 0 or 1.
    fn sideways(&self, touch: &Touch) -> i32 {
        if !touch.focused || touch.state.disabled || self.kit.listening.is_some() {
            return 0;
        }
        i32::from(self.kit.input.pressed(Action::Right)) - i32::from(self.kit.input.pressed(Action::Left))
    }

    pub fn slider(&mut self, id: &str, label: &str, value: &mut f32, range: RangeInclusive<f32>, step: f32, show: impl Fn(f32) -> String) -> bool {
        let (low, high) = (*range.start(), *range.end());
        let old = *value;
        let part = Part::Slider { label, fraction: 0.0, value: "" };
        let size = self.kit.measure(self.ui, &part, self.room());
        let (touch, _) = self.touch(id, size, true, None);
        *value += step * self.sideways(&touch) as f32;
        let track = slider_track(touch.rect);
        if let Some(p) = touch.response.interact_pointer_pos().filter(|_| !touch.state.disabled) {
            let started = self.ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
            if started.x >= track.left() - 20.0 && started.x <= track.right() + 20.0 {
                *value = low + (high - low) * ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
            }
        }
        *value = (low + ((*value - low) / step).round() * step).clamp(low, high);
        let changed = *value != old;
        if changed {
            self.kit.cue(Cue::Change);
        }
        let fraction = (*value - low) / (high - low);
        self.finish(id, &touch, &Part::Slider { label, fraction, value: &show(*value) });
        changed
    }

    /// Few options, all one press away: left, right, confirm, or a click on either half.
    pub fn choice(&mut self, id: &str, label: &str, index: &mut usize, options: &[String]) -> bool {
        let count = options.len().max(1);
        let old = *index;
        let shown = |i: usize| options.get(i).map_or("", String::as_str);
        let part = Part::Choice { label, value: shown(*index), index: *index, count };
        let size = self.kit.measure(self.ui, &part, self.room());
        let (touch, _) = self.touch(id, size, true, None);
        let mut step = self.sideways(&touch);
        if touch.activated {
            let track = slider_track(touch.rect);
            let left = touch.response.interact_pointer_pos().is_some_and(|p| p.x < track.center().x && p.x > track.left());
            step = if left { -1 } else { 1 };
        }
        if step != 0 {
            *index = (*index as i32 + step).rem_euclid(count as i32) as usize;
            self.kit.cue(Cue::Change);
        }
        self.finish(id, &touch, &Part::Choice { label, value: shown(*index), index: *index, count });
        *index != old
    }

    /// Changed by the shoulder buttons, by Q and E, or by a click: the arrows stay with the content.
    pub fn tabs(&mut self, id: &str, labels: &[String], index: &mut usize) -> bool {
        let old = *index;
        let count = labels.len();
        if !self.kit.blocked && self.kit.listening.is_none() && count > 0 {
            let step = i32::from(self.kit.input.pressed(Action::TabNext)) - i32::from(self.kit.input.pressed(Action::TabPrev));
            *index = (*index as i32 + step).rem_euclid(count as i32) as usize;
        }
        let kit = &mut *self.kit;
        self.ui.horizontal(|ui| {
            let mut page = Page::new(kit, ui);
            for (n, label) in labels.iter().enumerate() {
                let name = format!("{id}.{n}");
                let part = Part::Tab { label, selected: *index == n };
                let size = page.kit.measure(page.ui, &part, page.room());
                let (touch, _) = page.touch(&name, size, false, Some(Action::TabNext));
                if touch.activated {
                    *index = n;
                }
                page.finish(&name, &touch, &Part::Tab { label, selected: *index == n });
            }
        });
        if *index != old {
            self.kit.cue(Cue::Change);
            self.kit.scroll_to_focus = true;
        }
        *index != old
    }

    /// The same row of tabs with each one drawn by the game: `piece(page, n, chosen)` returns true when used.
    pub fn tab_keys(&mut self, count: usize) -> i32 {
        if self.kit.blocked || self.kit.listening.is_some() || count == 0 {
            return 0;
        }
        i32::from(self.kit.input.pressed(Action::TabNext)) - i32::from(self.kit.input.pressed(Action::TabPrev))
    }

    /// A piece drawn by the game that is reached by its own button, never by the arrows.
    pub fn tab_item(&mut self, id: &str, size: Vec2, draw: impl FnOnce(&mut Pen, Rect, &State)) -> bool {
        self.piece(id, size, Some(Action::TabNext), draw)
    }

    /// Waits for the next key, or button when the player is on a controller. Esc gives up.
    pub fn key_bind(&mut self, id: &str, label: &str, bindings: &mut Bindings, action: &str) -> Option<Rebind> {
        let pad = matches!(self.kit.device(), Device::Gamepad(_));
        let binding = bindings.prompt(action, self.kit.device());
        let listening = self.kit.listening.as_deref() == Some(id);
        let part = Part::KeyBind { label, binding: &binding, listening };
        let size = self.kit.measure(self.ui, &part, self.room());
        let (touch, _) = self.touch(id, size, false, None);
        let mut result = None;
        if listening {
            if self.kit.input.raw_key == Some(egui::Key::Escape) {
                self.kit.listening = None;
            } else if let Some(key) = self.kit.input.raw_key {
                result = Some(bindings.set_key(action, key));
            } else if let Some(b) = self.kit.input.raw_button.filter(|_| pad) {
                result = Some(bindings.set_button(action, b));
            } else if touch.response.clicked_elsewhere() {
                self.kit.listening = None;
            }
            if result.is_some() {
                self.kit.listening = None;
                self.kit.cue(Cue::Change);
            }
            self.kit.input.consume();
        } else if touch.activated {
            self.kit.listening = Some(id.to_owned());
        }
        let listening = self.kit.listening.as_deref() == Some(id);
        let binding = bindings.prompt(action, self.kit.device());
        self.finish(id, &touch, &Part::KeyBind { label, binding: &binding, listening });
        result
    }

    /// Button glyph with its verb, following the device in use. Clicking does the same as the button.
    pub fn hint(&mut self, action: Action, label: &str) -> bool {
        let prompt = self.kit.input.prompt(action);
        let part = Part::Hint { prompt: &prompt, label };
        let size = self.kit.measure(self.ui, &part, self.room());
        let id = format!("hint.{action:?}");
        self.next.is_back = action == Action::Back;
        let (touch, _) = self.touch(&id, size, false, Some(action));
        self.finish(&id, &touch, &part);
        if touch.activated && action == Action::Back {
            self.kit.back();
        }
        touch.activated
    }

    /// Help of the focused item in a place chosen by the game, instead of floating beside it.
    pub fn tip_here(&mut self, height: f32) {
        self.kit.tip_drawn = true;
        let item = self.kit.focus().and_then(|f| self.kit.items.iter().chain(self.kit.items()).find(|i| i.id == f)).cloned();
        let (rect, _) = self.ui.allocate_exact_size(vec2(self.room(), height), Sense::hover());
        let Some(item) = item else { return };
        let (text, reason) = item.disabled.map_or((item.tip, false), |r| (r, true));
        if !text.is_empty() {
            self.kit.draw(self.ui, "tip", rect, &Part::Tip { text: &text, reason }, &State::default());
        }
    }

    /// Empty, loading and error, where the content would be.
    pub fn status(&mut self, text: &str, loading: bool, error: bool) {
        let part = Part::Status { text };
        let (rect, _) = self.ui.allocate_exact_size(self.kit.measure(self.ui, &part, self.room()), Sense::hover());
        let time = self.ui.ctx().input(|i| i.time);
        self.kit.draw(self.ui, "status", rect, &part, &State { loading, error, time, ..Default::default() });
    }
}
