//! The look of the interface: sandbox molds. A panel is the white tray they come in, a button is one of the molds,
//! a bar is a channel of coloured sand. Nothing here is shared with another game.
//!
//! One pixel of the drawings is two units, and every edge falls on that grid.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Vec2, pos2, vec2};
use game_ui_kit::{Cue, Device, Family, Part, Pen, Prompt, Skin, State, ToastKind};

/// One pixel of the drawings, in units.
pub const D: f32 = 2.0;

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub const TRAY: Color32 = rgb(0xe8f1f5);
pub const LIP: Color32 = Color32::WHITE;
pub const UNDER: Color32 = rgb(0xa9bfcc);
pub const MOLD: Color32 = rgb(0xcedee7);
pub const EMPTY: Color32 = rgb(0xbeced8);
pub const INK: Color32 = rgb(0x33204a);
pub const SOFT: Color32 = rgb(0x5e4e78);
pub const LINE: Color32 = rgb(0x241433);
pub const SUN: Color32 = rgb(0xffcb2e);
pub const SUN_LINE: Color32 = rgb(0x8a5a00);
pub const BLUE: Color32 = rgb(0x1f6fe0);
pub const RED: Color32 = rgb(0xc8321f);
pub const GREEN: Color32 = rgb(0x1e7a40);
pub const ORANGE: Color32 = rgb(0xd98214);
pub const VIOLET: Color32 = rgb(0x7a4bb0);
pub const WHITE: Color32 = Color32::WHITE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    /// 24 units: everything that is read.
    Text,
    /// 48: names and titles.
    Head,
    /// 144: the name of the game.
    Giant,
}

impl Size {
    pub fn font(self) -> FontId {
        let (size, name) = match self {
            Size::Text => (24.0, "small"),
            Size::Head => (48.0, "head"),
            Size::Giant => (144.0, "giant"),
        };
        FontId::new(size, FontFamily::Name(name.into()))
    }
}

thread_local! {
    /// What the pieces asked to be heard in this frame.
    pub static CUES: RefCell<Vec<Cue>> = const { RefCell::new(vec![]) };
    /// Words of the pieces: "on", "off", in the language of now.
    pub static ON_OFF: RefCell<[String; 2]> = RefCell::new(["sim".into(), "não".into()]);
    pub static SPACE: RefCell<String> = RefCell::new("Espaço".into());
    static CALM: Cell<bool> = const { Cell::new(false) };
}

/// Less movement: nothing swings nor jumps.
pub fn set_calm(on: bool) {
    CALM.set(on);
}

pub fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::empty();
    let files: [(&str, &[u8]); 3] = [
        ("small", include_bytes!("../../../../assets/fonts/Galmuri11-Bold.ttf")),
        ("head", include_bytes!("../../../../assets/fonts/Forminha24.ttf")),
        ("giant", include_bytes!("../../../../assets/fonts/Forminha72.ttf")),
    ];
    for (name, bytes) in files {
        f.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        f.families.insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    f.families.insert(FontFamily::Proportional, vec!["small".into()]);
    f.families.insert(FontFamily::Monospace, vec!["small".into()]);
    f
}

/// On the grid of the drawings.
pub fn snap(v: f32) -> f32 {
    (v / D).round() * D
}

pub fn snapped(r: Rect) -> Rect {
    Rect::from_min_max(pos2(snap(r.left()), snap(r.top())), pos2(snap(r.right()), snap(r.bottom())))
}

/// Pixels of the drawings to units.
pub fn a(v: f32) -> f32 {
    v * D
}

pub fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

pub fn width(p: &Painter, text: &str, size: Size) -> f32 {
    p.layout_no_wrap(text.to_owned(), size.font(), INK).size().x
}

/// Text with the middle of its capitals at `mid`. `align` is 0 for left, 0.5 for the middle and 1 for right.
/// Returns where it ends.
pub fn say(pen: &mut Pen, x: f32, mid: f32, align: f32, text: &str, size: Size, color: Color32) -> f32 {
    if text.is_empty() {
        return x;
    }
    let cap = pen.painter.layout_no_wrap("H".into(), size.font(), color).mesh_bounds;
    let w = width(pen.painter, text, size);
    let left = snap(x - w * align);
    let top = snap(mid - cap.height() / 2.0) - cap.top();
    pen.text(pos2(left, top), egui::Align2::LEFT_TOP, text, size.font(), color);
    left + w
}

/// The light or the shade of a text that `say` writes over it.
pub fn press(painter: &Painter, x: f32, mid: f32, text: &str, size: Size, color: Color32) {
    let cap = painter.layout_no_wrap("H".into(), size.font(), color).mesh_bounds;
    painter.text(pos2(snap(x), snap(mid - cap.height() / 2.0) - cap.top()), egui::Align2::LEFT_TOP, text, size.font(), color);
}

/// Cut at the end when it does not fit.
pub fn clip(p: &Painter, text: &str, size: Size, room: f32) -> String {
    if width(p, text, size) <= room {
        return text.to_owned();
    }
    let mut out: String = text.to_owned();
    while out.pop().is_some() {
        let shorter = format!("{}...", out.trim_end());
        if width(p, &shorter, size) <= room {
            return shorter;
        }
    }
    out
}

pub fn wrapped_height(p: &Painter, text: &str, room: f32) -> f32 {
    p.layout(text.to_owned(), Size::Text.font(), INK, room).size().y
}

/// Rectangle with stepped corners.
pub fn notch(p: &Painter, r: Rect, c: Color32, steps: i32) {
    for k in 0..steps {
        let (x, y) = ((steps - k) as f32 * D, k as f32 * D);
        p.rect_filled(r.shrink2(vec2(x, y)), 0.0, c);
    }
    p.rect_filled(r.shrink2(vec2(0.0, steps as f32 * D)), 0.0, c);
}

fn trim(r: Rect, left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect::from_min_max(r.min + vec2(left, top) * D, r.max - vec2(right, bottom) * D)
}

pub fn shadow(p: &Painter, r: Rect) {
    p.rect_filled(Rect::from_min_max(r.min + vec2(3.0, 3.0) * D, r.max + vec2(2.0, 3.0) * D), 0.0, Color32::from_rgba_unmultiplied(36, 20, 51, 90));
}

/// The tray: what every panel is made of.
pub fn tray(pen: &mut Pen, r: Rect) {
    let r = snapped(r);
    shadow(pen.painter, r);
    let p = pen.painter;
    notch(p, r, LINE, 3);
    notch(p, trim(r, 1.0, 1.0, 1.0, 1.0), UNDER, 2);
    notch(p, trim(r, 1.0, 1.0, 1.0, 4.0), LIP, 2);
    notch(p, trim(r, 2.0, 3.0, 2.0, 4.0), TRAY, 1);
    pen.plate(r, 0.0, Color32::TRANSPARENT, egui::Stroke::NONE);
}

pub fn light(c: Color32, t: f32) -> Color32 {
    let f = |v: u8| (v as f32 + (255.0 - v as f32) * t) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

pub fn dark(c: Color32, t: f32) -> Color32 {
    let f = |v: u8| (v as f32 * (1.0 - t)) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Plain,
    /// The one in use.
    Chosen,
    /// What the screen is there for.
    Main,
    Danger,
}

impl Kind {
    pub fn text(self) -> Color32 {
        if matches!(self, Kind::Main | Kind::Danger) { WHITE } else { INK }
    }
}

/// The yellow ring around what has the focus.
pub fn ring(p: &Painter, r: Rect, st: &State) {
    if st.focus < 0.3 {
        return;
    }
    notch(p, r.expand(3.0 * D), LINE, 3);
    notch(p, r.expand(2.0 * D), SUN, 3);
}

/// A mold. Returns where its face is now: pressed it sinks, chosen it rises.
pub fn mold(pen: &mut Pen, r: Rect, kind: Kind, st: &State) -> Rect {
    let mut r = snapped(r);
    let p = pen.painter;
    if st.disabled {
        // only the mark left in the tray
        ring(p, r, st);
        notch(p, r, UNDER, 2);
        notch(p, trim(r, 1.0, 1.0, 1.0, 1.0), rgb(0xd6e2e9), 1);
        return r;
    }
    let down = st.press > 0.4;
    if kind == Kind::Chosen && !down {
        r = r.translate(vec2(0.0, -D));
    }
    ring(p, r, st);
    let c = match kind {
        Kind::Plain if st.focus > 0.5 => light(MOLD, 0.45),
        Kind::Plain => MOLD,
        Kind::Chosen => SUN,
        Kind::Main if st.focus > 0.5 => light(BLUE, 0.08),
        Kind::Main => BLUE,
        Kind::Danger => RED,
    };
    notch(p, r, if kind == Kind::Chosen { SUN_LINE } else { LINE }, 2);
    if down {
        notch(p, trim(r, 1.0, 1.0, 1.0, 1.0), dark(c, 0.32), 1);
        notch(p, trim(r, 2.0, 3.0, 2.0, 2.0), dark(c, 0.06), 1);
        return r.translate(vec2(0.0, D));
    }
    notch(p, trim(r, 1.0, 1.0, 1.0, 1.0), dark(c, 0.32), 1);
    notch(p, trim(r, 1.0, 1.0, 1.0, 3.0), light(c, 0.55), 1);
    notch(p, trim(r, 2.0, 2.0, 2.0, 3.0), c, 1);
    r
}

/// Channel of coloured sand, from 0 to 1.
pub fn channel(p: &Painter, r: Rect, full: f32, c: Color32) {
    let r = snapped(r);
    notch(p, r, LINE, 1);
    let inside = trim(r, 1.0, 1.0, 1.0, 1.0);
    p.rect_filled(inside, 0.0, EMPTY);
    let w = snap(inside.width() * full.clamp(0.0, 1.0));
    let sand = Rect::from_min_size(inside.min, vec2(w, inside.height()));
    p.rect_filled(sand, 0.0, c);
    if w > 0.0 {
        p.rect_filled(Rect::from_min_size(sand.min, vec2(w, D)), 0.0, light(c, 0.45));
    }
}

/// A triangle in steps. `right` or left, `h` rows tall.
pub fn arrow(p: &Painter, tip: Pos2, rows: i32, right: bool, c: Color32) {
    for k in 0..rows {
        let w = (k.min(rows - 1 - k) + 1) as f32 * D;
        let y = snap(tip.y) + (k as f32 - (rows as f32 / 2.0).floor()) * D;
        let x = if right { snap(tip.x) - a((rows / 2 + 1) as f32) } else { snap(tip.x) + a((rows / 2 + 1) as f32) - w };
        p.rect_filled(area(x, y, w, D), 0.0, c);
    }
}

pub fn cross(p: &Painter, mid: Pos2, c: Color32) {
    let m = pos2(snap(mid.x), snap(mid.y));
    for k in -4..4 {
        let k = k as f32;
        p.rect_filled(area(m.x + a(k), m.y + a(k), a(2.0), a(1.0)), 0.0, c);
        p.rect_filled(area(m.x + a(-k - 2.0), m.y + a(k), a(2.0), a(1.0)), 0.0, c);
    }
}

fn key_name(prompt: &Prompt) -> String {
    if prompt.name == "Space" { SPACE.with_borrow(String::clone) } else { prompt.name.clone() }
}

/// How wide `keycap` will be.
pub fn key_width(painter: &egui::Painter, prompt: &Prompt) -> f32 {
    (width(painter, &key_name(prompt), Size::Text) + a(10.0)).max(a(18.0))
}

/// Small key or button with its name. Returns where it ends.
pub fn keycap(pen: &mut Pen, x: f32, mid: f32, prompt: &Prompt) -> f32 {
    let h = a(18.0);
    if let Device::Gamepad(family) = prompt.device {
        let face = match (prompt.name.as_str(), family) {
            ("A", Family::Xbox) | ("Triangle", _) => Some((GREEN, prompt.name.as_str())),
            ("B", Family::Xbox) | ("Circle", _) => Some((RED, prompt.name.as_str())),
            ("X", Family::Xbox) | ("Cross", _) => Some((BLUE, prompt.name.as_str())),
            ("Y", Family::Xbox) => Some((ORANGE, "Y")),
            ("Square", _) => Some((VIOLET, "Square")),
            ("A" | "B" | "X" | "Y", _) => Some((INK, prompt.name.as_str())),
            _ => None,
        };
        if let Some((c, name)) = face {
            let r = snapped(area(x, mid - h / 2.0, h, h));
            notch(pen.painter, r, LINE, 5);
            notch(pen.painter, r.shrink(D), c, 4);
            let m = r.center();
            let p = pen.painter;
            match name {
                "Cross" => cross(p, m, WHITE),
                "Circle" => {
                    notch(p, Rect::from_center_size(m, Vec2::splat(a(10.0))), WHITE, 3);
                    notch(p, Rect::from_center_size(m, Vec2::splat(a(6.0))), c, 2);
                }
                "Square" => {
                    p.rect_filled(Rect::from_center_size(m, Vec2::splat(a(10.0))), 0.0, WHITE);
                    p.rect_filled(Rect::from_center_size(m, Vec2::splat(a(6.0))), 0.0, c);
                }
                "Triangle" => {
                    for k in 0..5 {
                        p.rect_filled(area(m.x - a(k as f32 + 1.0), m.y - a(5.0 - k as f32 * 2.0), a(k as f32 * 2.0 + 2.0), a(2.0)), 0.0, WHITE);
                    }
                }
                _ => {
                    say(pen, m.x + D, m.y, 0.5, name, Size::Text, WHITE);
                }
            }
            return r.right();
        }
    }
    let name = key_name(prompt);
    let w = key_width(pen.painter, prompt);
    let r = snapped(area(x, mid - h / 2.0, w, h));
    mold(pen, r, Kind::Plain, &State::default());
    say(pen, r.center().x + D * 0.5, r.center().y - D, 0.5, &name, Size::Text, INK);
    r.right()
}

/// The kit has one kind of button: a mark in the text says which one it is.
const MAIN: char = '\u{2060}';
const DANGER: char = '\u{200b}';

pub fn main(label: &str) -> String {
    format!("{MAIN}{label}")
}

pub fn danger(label: &str) -> String {
    format!("{DANGER}{label}")
}

fn read(label: &str) -> (Kind, &str) {
    match label.chars().next() {
        Some(MAIN) => (Kind::Main, &label[MAIN.len_utf8()..]),
        Some(DANGER) => (Kind::Danger, &label[DANGER.len_utf8()..]),
        _ => (Kind::Plain, label),
    }
}

pub struct Look;

/// Height of a row of options.
pub const ROW: f32 = 56.0;

/// Same place the kit uses for the mouse.
fn track(rect: Rect) -> Rect {
    Rect::from_min_max(pos2(snap(rect.left() + rect.width() * 0.41), snap(rect.center().y) - a(4.0)), pos2(snap(rect.right() - rect.width() * 0.36), snap(rect.center().y) + a(4.0)))
}

impl Skin for Look {
    fn size(&self, p: &Painter, part: &Part, room: f32) -> Vec2 {
        let up = |v: f32| (v / D).ceil() * D;
        match part {
            Part::Button { label } => {
                let (kind, text) = read(label);
                if kind == Kind::Main { vec2(up(width(p, text, Size::Head)) + a(28.0), a(42.0)) } else { vec2(up(width(p, text, Size::Text)) + a(24.0), a(28.0)) }
            }
            Part::HoldButton { label, .. } => vec2(up(width(p, label, Size::Text)) + a(30.0), a(28.0)),
            Part::Tab { label, .. } => vec2(up(width(p, label, Size::Text)) + a(20.0), a(26.0)),
            Part::Hint { prompt, label } => vec2(up(width(p, label, Size::Text) + key_width(p, prompt)) + a(14.0), a(22.0)),
            Part::Tip { text, .. } => {
                let g = p.layout((*text).to_owned(), Size::Text.font(), INK, room.min(640.0) - a(16.0));
                vec2(up(g.size().x) + a(16.0), up(g.size().y) + a(12.0))
            }
            Part::Toast { text, .. } => vec2((up(width(p, text, Size::Text)) + a(34.0)).min(room), a(28.0)),
            Part::DialogPanel { body, title } => {
                let w = room.min((width(p, title, Size::Head) + a(40.0)).max(840.0));
                vec2(snap(w), up(wrapped_height(p, body, w - a(32.0))) + a(96.0))
            }
            Part::ScrollBar { .. } => vec2(a(10.0), 0.0),
            Part::Shade => Vec2::ZERO,
            Part::Status { text } => vec2(room, up(wrapped_height(p, text, room - a(24.0))) + a(24.0)),
            Part::Slider { .. } | Part::Toggle { .. } | Part::Choice { .. } | Part::KeyBind { .. } => vec2(snap(room), ROW),
        }
    }

    fn paint(&mut self, pen: &mut Pen, rect: Rect, part: &Part, st: &State) {
        let rect = snapped(rect);
        let (left, right, mid) = (rect.left() + a(10.0), rect.right() - a(10.0), rect.center().y);
        let ink = if st.disabled { SOFT } else { INK };
        let row = |pen: &mut Pen, label: &str| {
            let r = rect.shrink2(vec2(0.0, D));
            ring(pen.painter, r, st);
            notch(pen.painter, r, if st.focus > 0.5 { WHITE } else { rgb(0xdbe7ee) }, 2);
            pen.plate(r, 0.0, Color32::TRANSPARENT, egui::Stroke::NONE);
            say(pen, left, mid, 0.0, label, Size::Text, ink);
        };
        match part {
            Part::Button { label } => {
                let (kind, text) = read(label);
                let r = mold(pen, rect, kind, st);
                let c = if st.disabled { SOFT } else { kind.text() };
                let size = if kind == Kind::Main { Size::Head } else { Size::Text };
                if st.loading {
                    dots(pen.painter, r.center(), c, st.time);
                } else {
                    say(pen, r.center().x, r.center().y - D, 0.5, text, size, c);
                }
                if st.error {
                    notch(pen.painter, area(r.right() - a(8.0), r.top() - a(3.0), a(10.0), a(10.0)), RED, 2);
                }
            }
            Part::HoldButton { label, progress, .. } => {
                let r = mold(pen, rect, Kind::Plain, st);
                let inside = r.shrink2(vec2(a(3.0), a(4.0)));
                pen.painter.rect_filled(Rect::from_min_size(inside.min, vec2(snap(inside.width() * progress), inside.height())), 0.0, SUN);
                say(pen, r.center().x, r.center().y - D, 0.5, label, Size::Text, ink);
            }
            Part::Tab { label, selected } => {
                let r = mold(pen, rect, if *selected { Kind::Chosen } else { Kind::Plain }, st);
                say(pen, r.center().x, r.center().y - D, 0.5, label, Size::Text, INK);
            }
            Part::Slider { label, fraction, value } => {
                row(pen, label);
                let t = track(rect);
                channel(pen.painter, t, *fraction, SUN);
                let x = snap(t.left() + t.width() * fraction);
                mold(pen, Rect::from_center_size(pos2(x, t.center().y), vec2(a(10.0), a(18.0))), Kind::Plain, &State::default());
                say(pen, right, mid, 1.0, value, Size::Text, ink);
            }
            Part::Toggle { label, on } => {
                row(pen, label);
                let b = snapped(area(rect.right() - a(50.0), mid - a(8.0), a(40.0), a(16.0)));
                notch(pen.painter, b, LINE, 2);
                notch(pen.painter, b.shrink(D), if *on { GREEN } else { EMPTY }, 1);
                let x = if *on { b.right() - a(20.0) } else { b.left() };
                mold(pen, area(x, b.top() - D, a(20.0), a(18.0)), Kind::Plain, &State::default());
                let text = ON_OFF.with_borrow(|t| t[usize::from(!*on)].clone());
                say(pen, b.left() - a(8.0), mid, 1.0, &text, Size::Text, ink);
            }
            Part::Choice { label, value, .. } => {
                row(pen, label);
                let t = track(rect);
                let (l, r) = (t.left(), rect.right() - a(10.0));
                let c = if st.focus > 0.5 { BLUE } else { SOFT };
                arrow(pen.painter, pos2(l, mid), 11, false, c);
                arrow(pen.painter, pos2(r, mid), 11, true, c);
                say(pen, (l + r) / 2.0, mid, 0.5, value, Size::Text, ink);
            }
            Part::KeyBind { label, binding, listening } => {
                row(pen, label);
                if *listening {
                    dots(pen.painter, pos2(rect.right() - a(30.0), mid), INK, st.time);
                } else {
                    let w = key_width(pen.painter, binding);
                    keycap(pen, right - w, mid, binding);
                }
            }
            Part::Hint { prompt, label } => {
                let x = keycap(pen, rect.left(), mid, prompt) + a(5.0);
                say(pen, x, mid, 0.0, label, Size::Text, INK);
            }
            Part::Tip { text, reason } => {
                tray(pen, rect);
                if *reason {
                    pen.painter.rect_filled(area(rect.left() + a(2.0), rect.top() + a(4.0), a(3.0), rect.height() - a(9.0)), 0.0, RED);
                }
                pen.wrapped(rect.shrink2(vec2(a(8.0), a(5.0))), text, Size::Text.font(), INK);
            }
            Part::Toast { text, kind, age, left } => {
                // three whole steps down, two up
                let k = if CALM.get() { 1.0 } else { ((age / 0.12).min(left / 0.08) * 3.0).floor().clamp(0.0, 3.0) / 3.0 };
                let r = snapped(rect.translate(vec2(0.0, a(8.0) - (1.0 - k) * (rect.height() + a(24.0)))));
                tray(pen, r);
                let c = match kind {
                    ToastKind::Info => BLUE,
                    ToastKind::Good => GREEN,
                    ToastKind::Bad => RED,
                };
                notch(pen.painter, area(r.left() + a(9.0), r.center().y - a(6.0), a(10.0), a(10.0)), LINE, 2);
                notch(pen.painter, area(r.left() + a(10.0), r.center().y - a(5.0), a(8.0), a(8.0)), c, 1);
                let text = clip(pen.painter, text, Size::Text, r.width() - a(32.0));
                say(pen, r.left() + a(25.0), r.center().y - D, 0.0, &text, Size::Text, INK);
            }
            Part::Shade => {
                pen.painter.rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(36, 20, 51, 150));
            }
            Part::DialogPanel { title, body } => {
                tray(pen, rect);
                say(pen, rect.left() + a(16.0), rect.top() + a(24.0), 0.0, title, Size::Head, INK);
                let text = Rect::from_min_max(rect.min + vec2(a(16.0), a(44.0)), rect.max - vec2(a(16.0), a(46.0)));
                pen.wrapped(text, body, Size::Text.font(), SOFT);
            }
            Part::ScrollBar { start, end } => {
                notch(pen.painter, rect, EMPTY, 2);
                let (y0, y1) = (rect.top() + rect.height() * start, rect.top() + rect.height() * end);
                let bar = snapped(Rect::from_min_max(pos2(rect.left(), y0), pos2(rect.right(), y1.max(y0 + a(14.0)))));
                notch(pen.painter, bar, SOFT, 2);
            }
            Part::Status { text } => {
                if st.loading {
                    dots(pen.painter, pos2(rect.center().x, rect.top() + a(6.0)), INK, st.time);
                }
                let g = pen.painter.layout((*text).to_owned(), Size::Text.font(), INK, rect.width() - a(24.0));
                let x = snap(rect.center().x - g.size().x / 2.0);
                pen.wrapped(Rect::from_min_max(pos2(x, rect.top() + a(14.0)), rect.max), text, Size::Text.font(), if st.error { RED } else { SOFT });
            }
        }
    }

    fn sound(&mut self, cue: Cue) {
        CUES.with(|c| c.borrow_mut().push(cue));
    }
}

/// Three grains of sand that jump in turns.
pub fn dots(p: &Painter, mid: Pos2, c: Color32, time: f64) {
    let on = (time * 5.0) as i64 % 3;
    for k in 0..3 {
        let up = if k == on { 4.0 } else { 0.0 };
        p.rect_filled(area(snap(mid.x) + a(k as f32 * 7.0 - 9.0), snap(mid.y) - a(2.0 + up), a(4.0), a(4.0)), 0.0, c);
    }
}
