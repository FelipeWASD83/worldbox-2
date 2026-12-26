//! Screens. Units: two for each pixel of the drawings (`look::D`).

pub mod hud;
pub mod look;
pub mod menu;
pub mod options;
pub mod pics;
pub mod sheet;
pub mod side;

use egui::{Color32, Rect, pos2};
use game_ui_kit::{Page, Pen, State};

use crate::app::App;
use look::{Kind, Size, a, area};
use pics::Pics;

pub fn draw(p: &mut Page, app: &mut App) {
    let all = p.ui.max_rect();
    if let Some(id) = app.picture {
        p.draw("world", false, |pen| {
            pen.painter.image(id, all, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        });
    } else {
        p.draw("world", false, |pen| {
            pen.painter.rect_filled(all, 0.0, Color32::from_rgb(0xe6, 0xc0, 0x80));
        });
    }
    match p.screen().as_str() {
        "menu" => menu::draw(p, app),
        "create" => menu::create(p, app),
        "worlds" => menu::worlds(p, app),
        "save" => menu::save(p, app),
        "pause" => menu::pause(p, app),
        "options" => options::draw(p, app),
        "world" | "tray" => hud::draw(p, app),
        "sheet" => sheet::draw(p, app),
        _ => {}
    }
}

/// A tray that the world behind does not hear through.
pub fn panel(p: &mut Page, app: &mut App, id: &str, r: Rect) {
    let r = look::snapped(r);
    app.panels.push(r);
    p.draw(id, false, |pen| look::tray(pen, r));
}

/// A mold anywhere, with whatever goes on its face.
pub fn mold(p: &mut Page, id: &str, r: Rect, kind: Kind, face: impl FnOnce(&mut Pen, Rect, &State)) -> bool {
    p.at(r, |p| {
        p.item(id, r.size(), |pen, r, st| {
            let r = look::mold(pen, r, kind, st);
            face(pen, r, st);
        })
    })
}

/// A mold with a picture and a word. Without a picture the word goes to the middle.
pub fn labelled(p: &mut Page, pics: &Pics, id: &str, r: Rect, kind: Kind, icon: &str, label: &str) -> bool {
    mold(p, id, r, kind, |pen, r, st| {
        let c = if st.disabled { look::SOFT } else { kind.text() };
        let mid = r.center().y - look::D;
        if icon.is_empty() {
            let text = look::clip(pen.painter, label, Size::Text, r.width() - a(8.0));
            look::say(pen, r.center().x, mid, 0.5, &text, Size::Text, c);
        } else {
            pics.mid(pen, icon, pos2(r.left() + a(14.0), mid));
            let text = look::clip(pen.painter, label, Size::Text, r.width() - a(30.0));
            look::say(pen, r.left() + a(26.0), mid, 0.0, &text, Size::Text, c);
        }
    })
}

/// The way out of a panel, always in its upper right corner.
pub fn close(p: &mut Page, id: &str, r: Rect) -> bool {
    let at = area(r.right() - a(28.0), r.top() + a(7.0), a(20.0), a(20.0));
    mold(p, id, at, Kind::Plain, |pen, r, _| look::cross(pen.painter, r.center() - egui::vec2(0.0, look::D), look::INK))
}

/// Space inside a list or a column, in units.
pub fn room(p: &mut Page, height: f32) -> Rect {
    let w = p.ui.available_width();
    p.ui.allocate_exact_size(egui::vec2(w, height), egui::Sense::hover()).0
}
