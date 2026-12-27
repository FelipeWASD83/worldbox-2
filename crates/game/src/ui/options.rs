//! The choices of the player. Everything takes effect at once.

use egui::{Vec2, pos2, vec2};
use game_ui_kit::{Page, Rebind, dot_px};

use super::look::{self, Kind, a, area, snap};
use super::{labelled, menu, room};
use crate::app::App;
use crate::files::{ACTIONS, Choices, Hud, LIMITS, usual_bindings};

fn percent(v: f32) -> String {
    format!("{v:.0}%")
}

/// Sizes of the interface: whole pixels of the screen for each pixel of the drawings, never so small that it cannot be read.
fn steps(height: f32) -> (u32, Vec<u32>) {
    let usual = dot_px(height, 1.0);
    (usual, (1..=usual * 2).filter(|n| *n as f32 / usual as f32 >= 0.6).collect())
}

pub fn draw(p: &mut Page, app: &mut App) {
    let title = p.t("options");
    let inside = menu::sheet(p, app, &title, vec2(a(500.0), a(430.0)));
    let tabs: Vec<String> = ["game", "video", "sound", "controls"].iter().map(|k| p.t(&format!("options.{k}"))).collect();
    let before = app.choices.clone();
    p.at(area(inside.left(), inside.top(), inside.width(), a(28.0)), |p| {
        p.ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        p.tabs("tabs", &tabs, &mut app.option_tab);
    });
    let rows = egui::Rect::from_min_max(pos2(inside.left(), inside.top() + a(34.0)), pos2(inside.right(), inside.bottom() - a(32.0)));
    let tab = app.option_tab;
    p.at(rows, |p| {
        p.ui.spacing_mut().item_spacing = Vec2::ZERO;
        p.list(&format!("options_{tab}"), rows.height(), |p| {
            room(p, a(4.0));
            match tab {
                0 => game(p, &mut app.choices),
                1 => video(p, &mut app.choices),
                2 => sound(p, &mut app.choices),
                _ => controls(p, app),
            }
            room(p, a(4.0));
        });
    });
    p.at(area(inside.left(), inside.bottom() - a(28.0), inside.width(), a(26.0)), |p| p.tip_here(a(26.0)));
    let f = menu::foot(inside);
    let label = p.t("options.usual");
    let w = snap(look::width(p.ui.painter(), &label, look::Size::Text)) + a(24.0);
    if labelled(p, &app.pics, "usual", area(f.right() - w, f.top() + a(7.0), w, a(28.0)), Kind::Plain, "", &label) {
        usual(app);
    }
    menu::way_back(p, inside);
    if app.choices != before {
        app.obey_choices(p.kit);
        app.files.write(&app.choices);
    }
}

/// Only what is in the tab that is open.
fn usual(app: &mut App) {
    let d = Choices::default();
    let c = &mut app.choices;
    match app.option_tab {
        0 => (c.hud, c.scale, c.names, c.borders, c.notices, c.shake, c.calm, c.numbers) = (d.hud, d.scale, d.names, d.borders, d.notices, d.shake, d.calm, d.numbers),
        1 => (c.fullscreen, c.limit, c.shadows, c.bloom, c.clouds, c.day) = (d.fullscreen, d.limit, d.shadows, d.bloom, d.clouds, d.day),
        2 => (c.master, c.effects, c.ambient, c.music) = (d.master, d.effects, d.ambient, d.music),
        _ => {
            app.keys = usual_bindings();
            c.keep_bindings(&app.keys);
        }
    }
}

fn switch(p: &mut Page, id: &str, on: &mut bool) {
    let (label, tip) = (p.t(&format!("opt.{id}")), p.t(&format!("opt.{id}.tip")));
    p.tip(tip).toggle(id, &label, on);
}

fn pick(p: &mut Page, id: &str, index: &mut usize, names: &[String]) -> bool {
    let (label, tip) = (p.t(&format!("opt.{id}")), p.t(&format!("opt.{id}.tip")));
    p.tip(tip).choice(id, &label, index, names)
}

fn game(p: &mut Page, c: &mut Choices) {
    let mut lang = usize::from(c.english);
    if pick(p, "language", &mut lang, &["Português".into(), "English".into()]) {
        c.english = lang == 1;
    }
    let (usual, all) = steps(p.kit.size[1] as f32);
    let now = dot_px(p.kit.size[1] as f32, c.scale);
    let mut at = all.iter().position(|n| *n == now).unwrap_or(0);
    let names: Vec<String> = all.iter().map(|n| percent(*n as f32 / usual as f32 * 100.0)).collect();
    if pick(p, "scale", &mut at, &names) {
        c.scale = all[at] as f32 * 540.0 / p.kit.size[1] as f32;
    }
    let kinds = [Hud::Full, Hud::Minimal, Hud::None];
    let mut hud = kinds.iter().position(|h| *h == c.hud).unwrap_or(0);
    let names = ["full", "minimal", "none"].map(|k| p.t(&format!("hud.{k}")));
    if pick(p, "hud", &mut hud, &names) {
        c.hud = kinds[hud];
    }
    switch(p, "names", &mut c.names);
    switch(p, "borders", &mut c.borders);
    switch(p, "notices", &mut c.notices);
    switch(p, "shake", &mut c.shake);
    switch(p, "calm", &mut c.calm);
    switch(p, "numbers", &mut c.numbers);
}

fn video(p: &mut Page, c: &mut Choices) {
    switch(p, "fullscreen", &mut c.fullscreen);
    let names: Vec<String> = LIMITS.iter().map(|l| if *l == 0.0 { p.t("limit.screen") } else if l.is_infinite() { p.t("limit.none") } else { format!("{l:.0}") }).collect();
    pick(p, "limit", &mut c.limit, &names);
    switch(p, "shadows", &mut c.shadows);
    switch(p, "bloom", &mut c.bloom);
    switch(p, "clouds", &mut c.clouds);
    switch(p, "day", &mut c.day);
    let [w, h] = p.kit.size;
    let text = p.kit.texts.fill("video.about", &[&w.to_string(), &h.to_string()]);
    let r = room(p, a(44.0));
    p.draw("about", false, |pen| {
        pen.wrapped(r.shrink2(vec2(a(4.0), a(10.0))), &text, look::Size::Text.font(), look::SOFT);
    });
}

fn sound(p: &mut Page, c: &mut Choices) {
    for (id, v) in [("master", &mut c.master), ("music", &mut c.music), ("effects", &mut c.effects), ("ambient", &mut c.ambient)] {
        let (label, tip) = (p.t(&format!("opt.{id}")), p.t(&format!("opt.{id}.tip")));
        let mut whole = (*v * 100.0).round();
        if p.tip(tip).slider(id, &label, &mut whole, 0.0..=100.0, 5.0, percent) {
            *v = whole / 100.0;
        }
    }
}

fn controls(p: &mut Page, app: &mut App) {
    let pad = matches!(p.kit.device(), game_ui_kit::Device::Gamepad(_));
    let mut changed = None;
    for action in ACTIONS.iter().map(|x| x.0).chain(["hud"]) {
        // On a controller only what has a button there.
        if pad && !app.keys.buttons.contains_key(action) {
            continue;
        }
        let label = p.t(&format!("key.{action}"));
        let tip = p.t("key.tip");
        if let Some(r) = p.tip(tip).key_bind(&format!("key_{action}"), &label, &mut app.keys, action) {
            changed = Some(r);
        }
    }
    if let Some(r) = changed {
        app.choices.keep_bindings(&app.keys);
        if let Rebind::Swapped(other) = r {
            let text = p.kit.texts.fill("key.swapped", &[&p.t(&format!("key.{other}"))]);
            p.kit.toast(text, game_ui_kit::ToastKind::Info);
        }
    }
}
