use egui::{Align2, Color32, FontId, Painter, Rect, Stroke, Vec2, pos2, vec2};

use crate::export::Pen;
use crate::input::{Device, Prompt};
use crate::kit::{Cue, ToastKind};

/// How the piece is right now. `focus` and `press` go from 0 to 1 and can turn back halfway.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub focus: f32,
    pub press: f32,
    pub focused: bool,
    pub disabled: bool,
    pub loading: bool,
    pub error: bool,
    pub device: Device,
    pub time: f64,
}

/// What has to be drawn, with the data of the piece and nothing about its look.
#[derive(Clone, Debug)]
pub enum Part<'a> {
    Button { label: &'a str },
    /// `progress` goes from 0 to 1 while the player holds.
    HoldButton { label: &'a str, progress: f32, prompt: &'a Prompt },
    Slider { label: &'a str, fraction: f32, value: &'a str },
    Toggle { label: &'a str, on: bool },
    Choice { label: &'a str, value: &'a str, index: usize, count: usize },
    Tab { label: &'a str, selected: bool },
    KeyBind { label: &'a str, binding: &'a Prompt, listening: bool },
    /// Button glyph with what it does.
    Hint { prompt: &'a Prompt, label: &'a str },
    Tip { text: &'a str, reason: bool },
    Toast { text: &'a str, kind: ToastKind, age: f32, left: f32 },
    /// Behind a dialog or a pause: covers the whole screen.
    Shade,
    DialogPanel { title: &'a str, body: &'a str },
    ScrollBar { start: f32, end: f32 },
    /// Empty, loading and error, where the content would be.
    Status { text: &'a str },
}

/// The whole look of the game. One implementation per game; never shared between two.
pub trait Skin {
    /// True only in the placeholder, which puts the warning on every screen.
    fn unstyled(&self) -> bool {
        false
    }
    /// Room the piece asks for, in pixels of a 1080-line screen. `room` is the width available.
    fn size(&self, painter: &Painter, part: &Part, room: f32) -> Vec2;
    fn paint(&mut self, pen: &mut Pen, rect: Rect, part: &Part, state: &State);
    /// Called in the same frame as the press.
    fn sound(&mut self, _cue: Cue) {}
}

/// Deliberately ugly: hazard colours and a warning, so that no game ships with it.
pub struct Unstyled;

const INK: Color32 = Color32::BLACK;
const PAPER: Color32 = Color32::from_rgb(255, 90, 220);
const FOCUS: Color32 = Color32::from_rgb(255, 235, 0);

impl Skin for Unstyled {
    fn unstyled(&self) -> bool {
        true
    }

    fn size(&self, painter: &Painter, part: &Part, room: f32) -> Vec2 {
        let width = |text: &str| painter.layout_no_wrap(text.to_owned(), FontId::monospace(22.0), INK).size().x;
        match part {
            Part::Button { label } | Part::Tab { label, .. } => vec2(width(label) + 32.0, 44.0),
            Part::HoldButton { label, .. } => vec2(width(label) + 90.0, 44.0),
            Part::Hint { prompt, label } => vec2(width(label) + width(&prompt.name) + 34.0, 40.0),
            Part::Tip { text, .. } => {
                let galley = painter.layout((*text).to_owned(), FontId::monospace(20.0), INK, room.min(520.0) - 20.0);
                galley.size() + vec2(20.0, 16.0)
            }
            Part::Toast { text, .. } => vec2(width(text) + 32.0, 44.0),
            Part::DialogPanel { .. } => vec2(620.0, 300.0),
            Part::ScrollBar { .. } => vec2(12.0, 0.0),
            Part::Shade => Vec2::ZERO,
            _ => vec2(room.min(760.0), 48.0),
        }
    }

    fn paint(&mut self, pen: &mut Pen, rect: Rect, part: &Part, st: &State) {
        let font = FontId::monospace(22.0);
        let ink = if st.disabled { Color32::from_gray(70) } else { INK };
        let left = pos2(rect.left() + 14.0, rect.center().y);
        let right = pos2(rect.right() - 14.0, rect.center().y);
        if !matches!(part, Part::Shade | Part::ScrollBar { .. }) {
            let fill = if st.focused { FOCUS } else { PAPER };
            let fill = if st.disabled && !st.focused { Color32::from_gray(190) } else { fill };
            let border = if st.focused { 4.0 } else { 1.0 };
            pen.plate(rect.shrink(st.press * 3.0), 0.0, fill, Stroke::new(border, INK));
        }
        match part {
            Part::Button { label } => {
                let text = if st.loading { "..." } else { label };
                pen.text(rect.center(), Align2::CENTER_CENTER, text, font, ink);
            }
            Part::Tab { label, selected } => {
                pen.text(rect.center(), Align2::CENTER_CENTER, label, font, ink);
                if *selected {
                    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 6.0), rect.max);
                    pen.painter.rect_filled(bar, 0.0, INK);
                }
            }
            Part::HoldButton { label, progress, prompt } => {
                let bar = Rect::from_min_size(rect.min, vec2(rect.width() * progress, rect.height()));
                pen.painter.rect_filled(bar, 0.0, Color32::from_rgb(120, 255, 120));
                pen.text(left, Align2::LEFT_CENTER, label, font.clone(), ink);
                pen.text(right, Align2::RIGHT_CENTER, &prompt.name, font, ink);
            }
            Part::Slider { label, fraction, value } => {
                pen.text(left, Align2::LEFT_CENTER, label, font.clone(), ink);
                let track = crate::page::slider_track(rect);
                pen.painter.rect_filled(track, 0.0, Color32::WHITE);
                let done = Rect::from_min_size(track.min, vec2(track.width() * fraction, track.height()));
                pen.painter.rect_filled(done, 0.0, INK);
                pen.text(right, Align2::RIGHT_CENTER, value, font, ink);
            }
            Part::Toggle { label, on } => {
                pen.text(left, Align2::LEFT_CENTER, label, font.clone(), ink);
                pen.text(right, Align2::RIGHT_CENTER, if *on { "[X]" } else { "[ ]" }, font, ink);
            }
            Part::Choice { label, value, .. } => {
                pen.text(left, Align2::LEFT_CENTER, label, font.clone(), ink);
                pen.text(right, Align2::RIGHT_CENTER, format!("< {value} >"), font, ink);
            }
            Part::KeyBind { label, binding, listening } => {
                pen.text(left, Align2::LEFT_CENTER, label, font.clone(), ink);
                pen.text(right, Align2::RIGHT_CENTER, if *listening { "???" } else { &binding.name }, font, ink);
            }
            Part::Hint { prompt, label } => {
                pen.text(left, Align2::LEFT_CENTER, format!("{} {label}", prompt.name), font, ink);
            }
            Part::Tip { text, .. } => {
                pen.wrapped(rect.shrink2(vec2(10.0, 8.0)), text, FontId::monospace(20.0), INK);
            }
            Part::Toast { text, .. } => {
                pen.text(rect.center(), Align2::CENTER_CENTER, text, font, INK);
            }
            Part::Shade => {
                pen.painter.rect_filled(rect, 0.0, Color32::from_black_alpha(170));
            }
            Part::DialogPanel { title, body } => {
                pen.text(rect.min + vec2(24.0, 24.0), Align2::LEFT_TOP, title, FontId::monospace(30.0), INK);
                let text = Rect::from_min_max(rect.min + vec2(24.0, 80.0), rect.max - vec2(24.0, 90.0));
                pen.wrapped(text, body, font, INK);
            }
            Part::ScrollBar { start, end } => {
                pen.painter.rect_filled(rect, 0.0, Color32::WHITE);
                let (a, b) = (rect.top() + rect.height() * start, rect.top() + rect.height() * end);
                let bar = Rect::from_min_max(pos2(rect.left(), a), pos2(rect.right(), b));
                pen.painter.rect_filled(bar, 0.0, INK);
            }
            Part::Status { text } => {
                pen.text(rect.center(), Align2::CENTER_CENTER, text, font, INK);
            }
        }
    }
}
