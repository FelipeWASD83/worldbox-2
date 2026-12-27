//! The main menu, on the sand around the world that was left, and the screens that lead in and out of a world.

use egui::{Color32, Rect, Vec2, pos2, vec2};
use game_ui_kit::{Page, Pen};
use sim::world::MAP_SIZES;

use super::look::{self, D, Kind, Size, a, area, snap};
use super::{labelled, mold, panel, room};
use crate::app::{App, Draft, SIZES, Waiting};
use crate::update::{Error, Step, VERSION};
use crate::word::number;

/// Left edge of the title and of the world under it, and where the world starts, in pixels of the drawings.
const LEFT: f32 = 42.0;
const TOP: f32 = 112.0;

/// Below this there is no room for the toys.
fn small(width: f32) -> bool {
    width < a(860.0)
}

/// Room left for the world, in pixels of the drawings.
fn window(w: f32, h: f32) -> [f32; 4] {
    if small(w * D) { [12.0, 40.0, w - 214.0, h - 80.0] } else { [LEFT, TOP, if w > 1080.0 { 560.0 } else { w - 384.0 }, h - TOP - 44.0] }
}

/// The world stands on the sand, in whole pixels, beside the toys.
pub fn frame_backdrop(app: &mut App, ppp: f32) {
    let dot = D * ppp;
    let [sw, sh] = app.camera.screen;
    let [x, y, w, h] = window(sw / dot, sh / dot);
    let [ww, wh] = app.camera.world;
    let fit = (w * dot / ww).min(h * dot / wh);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let c = &mut app.camera;
    c.loose = true;
    c.look_at((sw / 2.0 - (x * dot).round()) / scale, (sh / 2.0 - (y * dot).round()) / scale, scale);
}

/// A plastic toy that is a button. `text` is drawn over it, from its upper left corner.
fn toy(p: &mut Page, app: &App, id: &str, name: &str, at: Vec2, text: impl FnOnce(&mut Pen, Vec2)) -> bool {
    let pics = &app.pics;
    let size = pics.size(&format!("toy_{name}"));
    let busy = app.waiting.is_some() && id == "continue";
    p.loading(busy).at(Rect::from_min_size(at.to_pos2(), size), |p| {
        p.item(id, size, |pen, r, st| {
            pics.put(pen, &format!("mask_{name}"), r.min + vec2(a(7.0), a(7.0)), Color32::from_rgba_unmultiplied(96, 56, 30, 120));
            let lift = if st.press > 0.4 { a(3.0) } else if st.focus > 0.5 { -a(3.0) } else { 0.0 };
            let min = r.min + vec2(0.0, lift);
            if st.focus > 0.3 {
                pics.put(pen, &format!("rim_{name}"), min - Vec2::splat(a(3.0)), Color32::WHITE);
            }
            pics.put(pen, &format!("toy_{name}"), min, Color32::WHITE);
            text(pen, min.to_vec2());
        })
    })
}

fn title(p: &mut Page, big: bool) {
    let all = p.ui.max_rect();
    let text = p.t("title");
    p.draw("title", false, |pen| {
        let (at, size, far) = if big { (vec2(a(LEFT), a(58.0)), Size::Giant, 3.0) } else { (vec2(a(12.0), a(20.0)), Size::Head, 1.0) };
        let at = all.min + at;
        // pressed into the sand: lit below, dark above
        let painter = pen.painter;
        for (dx, dy, c) in [(2.0f32, 3.0f32, Color32::from_rgb(0xfa, 0xe2, 0xa8)), (-1.0, -2.0, Color32::from_rgb(0x96, 0x68, 0x34))] {
            look::press(painter, at.x + a((dx * far / 3.0).round()), at.y + a((dy * far / 3.0).round()), &text, size, c);
        }
        look::say(pen, at.x, at.y, 0.0, &text, size, Color32::from_rgb(0x70, 0x46, 0x28));
    });
}

pub fn draw(p: &mut Page, app: &mut App) {
    let all = p.ui.max_rect();
    let small = small(all.width());
    title(p, !small);
    let left = app.choices.left.clone().filter(|_| app.left_is_open);
    let words = ["continue", "create_world", "worlds", "options", "quit"].map(|k| p.t(k));
    let year = left.as_ref().map(|l| p.kit.texts.fill("year", &[&l.year.to_string()])).unwrap_or_default();
    let mut used = "";
    if small {
        let x = all.right() - a(194.0);
        let mut y = all.top() + a(16.0);
        let first = usize::from(left.is_none());
        let busy = first == 0 && app.waiting.is_some();
        let label = look::main(&words[first]);
        if p.at(area(x, y, a(180.0), a(42.0)), |p| p.width(a(180.0)).loading(busy).button(["continue", "create"][first], &label)) {
            used = ["continue", "create"][first];
        }
        y += a(50.0);
        for (k, id) in [(1, "create"), (2, "worlds"), (3, "options"), (4, "quit")].into_iter().skip(first) {
            if labelled(p, &app.pics, id, area(x, y, a(180.0), a(28.0)), Kind::Plain, "", &words[k]) {
                used = id;
            }
            y += a(if k == 3 { 38.0 } else { 32.0 });
        }
    } else {
        let wide = all.width() > a(1080.0);
        // At 1920 x 1080 there is no room for the fish beside the bucket: it goes under it.
        let spots = if wide {
            let (dx, dy) = ((all.width() / D - 1147.0) * 0.5, (all.height() / D - 480.0) * 0.5);
            [[612.0, 118.0], [822.0, 62.0], [946.0, 176.0], [822.0, 240.0], [972.0, 296.0]].map(|[x, y]| all.min.to_vec2() + vec2(snap(a(x + dx)), snap(a(y + dy))))
        } else {
            let x = all.width() / D - 334.0;
            [[x, 116.0], [x + 186.0, 112.0], [x + 16.0, 316.0], [x + 204.0, 236.0], [x + 212.0, 356.0]].map(|[x, y]| all.min.to_vec2() + vec2(snap(a(x)), snap(a(y))))
        };
        let say = |pen: &mut Pen, o: Vec2, x: f32, y: f32, text: &str, size: Size, room: f32| {
            if size == Size::Head && look::width(pen.painter, text, size) > a(room) && let Some((first, second)) = text.split_once(' ') {
                for (text, up) in [(first, -13.0), (second, 13.0)] {
                    let text = look::clip(pen.painter, text, size, a(room));
                    look::say(pen, o.x + a(x), o.y + a(y + up), 0.5, &text, size, look::WHITE);
                }
                return;
            }
            let text = look::clip(pen.painter, text, size, a(room));
            look::say(pen, o.x + a(x), o.y + a(y), 0.5, &text, size, look::WHITE);
        };
        let first = if left.is_some() { &words[0] } else { &words[1] };
        let busy = app.waiting == Some(Waiting::Backdrop) && left.is_some();
        let hit = toy(p, app, if left.is_some() { "continue" } else { "create" }, "bucket", spots[0], |pen, o| {
            say(pen, o, 87.0, if left.is_some() { 82.0 } else { 94.0 }, first, Size::Head, 132.0);
            if let Some(l) = &left {
                say(pen, o, 87.0, 106.0, &l.name, Size::Text, 124.0);
                say(pen, o, 87.0, 122.0, &year, Size::Text, 120.0);
                if busy {
                    look::dots(pen.painter, pos2(o.x + a(87.0), o.y + a(140.0)), look::WHITE, app.time);
                }
            }
        });
        if hit {
            used = if left.is_some() { "continue" } else { "create" };
        }
        if left.is_some() && toy(p, app, "create", "castle", spots[1], |pen, o| say(pen, o, 66.0, 62.0, &words[1], Size::Text, 116.0)) {
            used = "create";
        }
        if toy(p, app, "worlds", "fish", spots[2], |pen, o| say(pen, o, 63.0, 44.0, &words[2], Size::Text, 100.0)) {
            used = "worlds";
        }
        if toy(p, app, "options", "wheel", spots[3], |pen, o| say(pen, o, 54.0, 41.0, &words[3], Size::Text, 92.0)) {
            used = "options";
        }
        if toy(p, app, "quit", "boat", spots[4], |pen, o| say(pen, o, 46.0, 61.0, &words[4], Size::Text, 76.0)) {
            used = "quit";
        }
    }
    update(p, app, all);
    match used {
        "continue" if app.waiting.is_none() => app.continue_world(p.kit),
        "create" => {
            if app.seed.text.is_empty() {
                let seed = app.random_seed();
                app.seed.insert(&seed);
            }
            p.kit.open("create");
        }
        "worlds" => {
            app.worlds = app.files.list();
            p.kit.open("worlds");
        }
        "options" => p.kit.open("options"),
        "quit" => app.quit = true,
        _ => {}
    }
}

/// The version, and the way to a newer one.
fn update(p: &mut Page, app: &mut App, all: Rect) {
    let fill = |key: &str, v: &str| p.kit.texts.fill(key, &[v]);
    let (text, busy) = match &app.updater.step {
        Step::Idle => (fill("update.ask", VERSION), false),
        Step::Asking => (p.t("update.asking"), true),
        Step::Newest => (fill("update.newest", VERSION), false),
        Step::Found(r) => (fill("update.found", &r.version), false),
        Step::Fetching => (p.t("update.fetching"), true),
        Step::Done => (p.t("update.done"), true),
        Step::Failed(e) => {
            let key = match e {
                Error::Offline => "update.offline",
                Error::NotFound | Error::Refused => "update.not_found",
                Error::Broken => "update.broken",
                Error::CannotReplace => "update.cannot_replace",
            };
            (p.t(key), false)
        }
    };
    let found = matches!(app.updater.step, Step::Found(_));
    let w = snap(look::width(p.ui.painter(), &text, Size::Text)) + a(18.0);
    let r = area(all.left() + a(8.0), all.bottom() - a(32.0), w, a(24.0));
    p.loading(busy);
    if labelled(p, &app.pics, "update", r, if found { Kind::Main } else { Kind::Plain }, "", &text) {
        match app.updater.step {
            Step::Found(_) => {
                if let Some(home) = app.files.home.clone() {
                    app.updater.fetch(home);
                }
            }
            Step::Asking | Step::Fetching | Step::Done => {}
            _ if app.files.home.is_some() => app.updater.ask(),
            _ => {}
        }
    }
}

/// A tray with a title: beside the world of the menu, or in the middle of the world being played.
/// Returns where the content goes. The way back is under it, on the left.
pub fn sheet(p: &mut Page, app: &mut App, title: &str, size: Vec2) -> Rect {
    let all = p.ui.max_rect();
    let size = vec2(snap(size.x.min(all.width() - a(16.0))), snap(size.y.min(all.height() - a(16.0))));
    let r = if app.playing.is_some() || small(all.width()) {
        p.draw("shade", false, |pen| {
            pen.painter.rect_filled(all, 0.0, Color32::from_rgba_unmultiplied(36, 20, 51, 110));
        });
        look::snapped(Rect::from_center_size(all.center(), size))
    } else {
        area(snap(all.right() - size.x - a(28.0)), snap(all.center().y - size.y / 2.0), size.x, size.y)
    };
    panel(p, app, "sheet", r);
    p.draw("sheet", false, |pen| {
        look::say(pen, r.left() + a(14.0), r.top() + a(22.0), 0.0, title, Size::Head, look::INK);
    });
    Rect::from_min_max(r.min + vec2(a(14.0), a(42.0)), r.max - vec2(a(14.0), a(60.0)))
}

/// The row under the content of a sheet.
pub fn foot(inside: Rect) -> Rect {
    Rect::from_min_max(pos2(inside.left(), inside.bottom() + a(6.0)), pos2(inside.right(), inside.bottom() + a(48.0)))
}

/// The way back, always in the same corner.
pub fn way_back(p: &mut Page, inside: Rect) {
    let f = foot(inside);
    let label = p.t("back");
    p.at(area(f.left(), f.top() + a(7.0), a(120.0), a(28.0)), |p| p.back(&label));
}

pub fn head(p: &mut Page, text: &str) {
    let r = room(p, a(20.0));
    p.draw("heading", false, |pen| {
        look::say(pen, r.left(), r.bottom() - a(8.0), 0.0, text, Size::Text, look::INK);
    });
}

/// Where the player writes. Whoever has the focus receives the letters.
fn field(p: &mut Page, app: &App, seed: bool, tip: String, r: Rect) {
    let f = if seed { &app.seed } else { &app.name };
    let writing = app.typing.is_some();
    let (time, idle) = (app.time, f.idle);
    p.at(r, |p| {
        p.tip(tip).item("field", r.size(), |pen, r, st| {
            look::ring(pen.painter, r, st);
            look::notch(pen.painter, r, look::LINE, 2);
            look::notch(pen.painter, r.shrink(D), look::WHITE, 1);
            pen.painter.rect_filled(area(r.left() + a(2.0), r.top() + D, r.width() - a(4.0), a(2.0)), 0.0, look::EMPTY);
            pen.plate(r.shrink(D), 0.0, Color32::TRANSPARENT, egui::Stroke::NONE);
            let (x, mid) = (r.left() + a(8.0), r.center().y);
            // the end of what is written is what matters
            let mut text: String = f.text.clone();
            let before: String = f.text.chars().take(f.caret).collect();
            let mut cut = 0;
            while look::width(pen.painter, &text, Size::Text) > r.width() - a(18.0) && !text.is_empty() {
                text.remove(0);
                cut += 1;
            }
            look::say(pen, x, mid, 0.0, &text, Size::Text, look::INK);
            if writing && (idle < 0.5 || (time * 2.0) as i64 % 2 == 0) {
                let before: String = before.chars().skip(cut).collect();
                let at = x + look::width(pen.painter, &before, Size::Text);
                pen.painter.rect_filled(area(snap(at) + D * 0.0, mid - a(6.0), D, a(12.0)), 0.0, look::BLUE);
            }
        });
    });
}

/// One of the words for a value between two ends.
fn degree(p: &Page, key: &str, v: f32, low: f32, high: f32) -> String {
    const N: f32 = 5.0;
    let k = (((v - low) / (high - low) * N).floor()).clamp(0.0, N - 1.0);
    p.t(&format!("{key}.{k:.0}"))
}

fn draft_rows(p: &mut Page, d: &mut Draft, part: usize) {
    let none = p.t("none");
    let lang = p.kit.texts.lang;
    let slide = |p: &mut Page, id: &str, v: &mut f32, low: f32, high: f32, step: f32, show: &dyn Fn(&Page, f32) -> String| {
        let (label, tip, now) = (p.t(&format!("new.{id}")), p.t(&format!("new.{id}.tip")), show(p, *v));
        p.tip(tip);
        let old = *v;
        let _ = p.slider(id, &label, v, low..=high, step, |_| now.clone());
        if *v != old {
            p.ui.ctx().request_repaint();
        }
    };
    if part == 0 {
        let t = p.t("new.map");
        head(p, &t);
        let names = SIZES.map(|s| p.t(&format!("size.{s}")));
        let label = p.t("new.size");
        let (w, h) = MAP_SIZES.iter().find(|m| m.id == SIZES[d.size]).map_or((0, 0), |m| (m.width, m.height));
        let tip = p.kit.texts.fill("new.size.tip", &[&number(lang, w as f64, 0), &number(lang, h as f64, 0)]);
        p.tip(tip).choice("size", &label, &mut d.size, &names);
        let names = ["continents", "pangea", "archipelago", "inner_sea", "two_lands"].map(|s| p.t(&format!("new.shape.{s}")));
        let (label, tip) = (p.t("new.shape"), p.t("new.shape.tip"));
        p.tip(tip).choice("shape", &label, &mut d.shape, &names);
        slide(p, "land", &mut d.land, 15.0, 70.0, 1.0, &|_, v| format!("{v:.0}%"));
        slide(p, "mountains", &mut d.mountains, 0.0, 100.0, 5.0, &|p, v| degree(p, "new.mountains", v, 0.0, 100.0));
        slide(p, "islands", &mut d.islands, 0.0, 100.0, 5.0, &|p, v| degree(p, "new.islands", v, 0.0, 100.0));
        slide(p, "rivers", &mut d.rivers, 0.0, 300.0, 20.0, &|p, v| degree(p, "new.rivers", v, 0.0, 300.0));
        slide(p, "richness", &mut d.richness, 20.0, 200.0, 10.0, &|p, v| degree(p, "new.richness", v, 20.0, 200.0));
    } else {
        let t = p.t("new.weather");
        head(p, &t);
        slide(p, "climate", &mut d.climate, -100.0, 100.0, 10.0, &|p, v| degree(p, "new.climate", v, -100.0, 100.0));
        slide(p, "humidity", &mut d.humidity, 0.0, 100.0, 5.0, &|p, v| degree(p, "new.humidity", v, 0.0, 100.0));
        let t = p.t("new.life");
        head(p, &t);
        let nothing = none.clone();
        slide(p, "animals", &mut d.wildlife, 0.0, 30.0, 1.0, &|p, v| if v < 1.0 { nothing.clone() } else { degree(p, "new.animals", v, 1.0, 30.0) });
        slide(p, "realms", &mut d.realms, 0.0, 8.0, 1.0, &|_, v| if v < 1.0 { none.clone() } else { format!("{v:.0}") });
        let (label, tip) = (p.t("new.migration"), p.t("new.migration.tip"));
        p.tip(tip).toggle("migration", &label, &mut d.migration);
    }
}

pub fn create(p: &mut Page, app: &mut App) {
    let two = p.ui.max_rect().width() > a(560.0);
    let t = p.t("create_world");
    let inside = sheet(p, app, &t, vec2(a(540.0), a(394.0)));
    let label = p.t("new.seed");
    let head_r = Rect::from_min_size(inside.min, vec2(inside.width(), a(30.0)));
    let side = a(110.0);
    p.draw("seed", false, |pen| {
        look::say(pen, head_r.left(), head_r.center().y, 0.0, &label, Size::Text, look::INK);
    });
    let text = snap(look::width(p.ui.painter(), &label, Size::Text)) + a(10.0);
    let tip = p.t("new.seed.tip");
    field(p, app, true, tip, area(head_r.left() + text, head_r.top() + D, head_r.width() - text - side - a(8.0), a(26.0)));
    let (label, tip) = (p.t("new.draw"), p.t("new.draw.tip"));
    p.tip(tip);
    if labelled(p, &app.pics, "draw", area(head_r.right() - side, head_r.top() + D, side, a(26.0)), Kind::Plain, "", &label) {
        let seed = app.random_seed();
        app.seed.clear();
        app.seed.insert(&seed);
    }
    let rows = Rect::from_min_max(pos2(inside.left(), head_r.bottom() + a(2.0)), pos2(inside.right(), inside.bottom() - a(34.0)));
    let d = &mut app.draft;
    // A heading and seven rows is the tallest column.
    if two && rows.height() >= a(218.0) {
        let w = snap((rows.width() - a(20.0)) / 2.0);
        for part in 0..2 {
            p.at(area(rows.left() + (w + a(20.0)) * part as f32, rows.top(), w, rows.height()), |p| {
                p.ui.spacing_mut().item_spacing = Vec2::ZERO;
                draft_rows(p, d, part);
            });
        }
    } else {
        p.at(rows, |p| {
            p.ui.spacing_mut().item_spacing = Vec2::ZERO;
            p.list("draft", rows.height(), |p| {
                draft_rows(p, d, 0);
                draft_rows(p, d, 1);
            });
        });
    }
    p.at(area(inside.left(), inside.bottom() - a(28.0), inside.width(), a(26.0)), |p| p.tip_here(a(26.0)));
    let f = foot(inside);
    let busy = app.waiting == Some(Waiting::World);
    let label = look::main(&p.t("create"));
    if p.at(area(f.right() - a(200.0), f.top(), a(200.0), a(42.0)), |p| p.width(a(200.0)).loading(busy).button("go", &label)) {
        app.create(p.kit);
    }
    way_back(p, inside);
}

/// How long ago, in words.
fn ago(p: &Page, when: std::time::SystemTime) -> String {
    let s = when.elapsed().map_or(0, |d| d.as_secs());
    let (key, n) = match s {
        0..60 => return p.t("ago.now"),
        60..3600 => ("minute", s / 60),
        3600..86400 => ("hour", s / 3600),
        _ => ("day", s / 86400),
    };
    p.kit.texts.fill(&format!("ago.{key}{}", if n == 1 { "" } else { "s" }), &[&n.to_string()])
}

/// One saved world: its name, when, and how much it weighs.
fn saved_row(p: &mut Page, app: &App, k: usize, r: Rect) -> bool {
    let s = &app.worlds[k];
    let lang = p.kit.texts.lang;
    let about = p.kit.texts.fill("worlds.about", &[&ago(p, s.when), &number(lang, s.bytes as f64 / 1e6, 1)]);
    let pics = &app.pics;
    mold(p, &format!("world_{k}"), r, Kind::Plain, |pen, r, _| {
        let mid = r.center().y - D;
        pics.mid(pen, "mundo", pos2(r.left() + a(18.0), mid));
        let w = look::width(pen.painter, &about, Size::Text);
        let name = look::clip(pen.painter, &s.name, Size::Text, r.width() - w - a(56.0));
        look::say(pen, r.left() + a(34.0), mid, 0.0, &name, Size::Text, look::INK);
        look::say(pen, r.right() - a(8.0), mid, 1.0, &about, Size::Text, look::SOFT);
    })
}

pub fn worlds(p: &mut Page, app: &mut App) {
    let t = p.t("worlds");
    let inside = sheet(p, app, &t, vec2(a(520.0), a(370.0)));
    let mut open = None;
    let mut erase = None;
    let busy = app.waiting == Some(Waiting::World);
    if busy {
        let t = p.t("loading");
        p.at(inside, |p| p.status(&t, true, false));
    } else if app.worlds.is_empty() {
        let (t, make) = (p.t("worlds.none"), look::main(&p.t("create_world")));
        p.at(inside, |p| p.status(&t, false, false));
        if p.at(area(snap(inside.center().x - a(110.0)), inside.top() + a(60.0), a(220.0), a(42.0)), |p| p.width(a(220.0)).button("create", &make)) {
            p.kit.back();
            p.kit.open("create");
        }
    } else {
        p.at(inside, |p| {
            p.ui.spacing_mut().item_spacing = Vec2::ZERO;
            p.list("worlds", inside.height(), |p| {
                room(p, a(4.0));
                for k in 0..app.worlds.len() {
                    let r = room(p, a(36.0));
                    let r = Rect::from_min_max(r.min + vec2(a(4.0), 0.0), pos2(r.right() - a(4.0), r.top() + a(32.0)));
                    if saved_row(p, app, k, Rect::from_min_max(r.min, pos2(r.right() - a(36.0), r.bottom()))) {
                        open = Some(app.worlds[k].clone());
                    }
                    let tip = p.t("worlds.erase");
                    p.tip(tip);
                    let pics = &app.pics;
                    if mold(p, &format!("erase_{k}"), area(r.right() - a(32.0), r.top(), a(32.0), a(32.0)), Kind::Plain, |pen, r, _| {
                        pics.mid(pen, "apagar", r.center() - vec2(0.0, D));
                    }) {
                        erase = Some(app.worlds[k].clone());
                    }
                }
            });
        });
    }
    if let Some(s) = open {
        app.load(p.kit, &s);
    }
    if let Some(s) = erase {
        let [title, body, yes, no] = [p.kit.texts.fill("erase.title", &[&s.name]), p.t("erase.body"), look::danger(&p.t("erase.yes")), p.t("erase.no")];
        app.asked = Some(s);
        p.kit.confirm("erase", &title, &body, &yes, &no);
    }
    if p.kit.answer("erase") == Some(true)
        && let Some(s) = app.asked.take()
    {
        if std::fs::remove_file(&s.path).is_err() {
            let t = p.t("erase.failed");
            p.kit.toast(t, game_ui_kit::ToastKind::Bad);
        }
        app.worlds = app.files.list();
    }
    way_back(p, inside);
}

pub fn save(p: &mut Page, app: &mut App) {
    let t = p.t("save_world");
    let inside = sheet(p, app, &t, vec2(a(460.0), a(340.0)));
    let label = p.t("save.name");
    p.draw("name", false, |pen| {
        look::say(pen, inside.left(), inside.top() + a(8.0), 0.0, &label, Size::Text, look::INK);
    });
    field(p, app, false, String::new(), area(inside.left(), inside.top() + a(18.0), inside.width(), a(28.0)));
    let t = p.t("save.others");
    let list = Rect::from_min_max(pos2(inside.left(), inside.top() + a(54.0)), inside.max);
    let mut chosen = None;
    p.at(list, |p| {
        p.ui.spacing_mut().item_spacing = Vec2::ZERO;
        if app.worlds.is_empty() {
            return;
        }
        head(p, &t);
        p.list("others", list.height() - a(20.0), |p| {
            room(p, a(4.0));
            for k in 0..app.worlds.len() {
                let r = room(p, a(34.0));
                if saved_row(p, app, k, Rect::from_min_max(r.min + vec2(a(4.0), 0.0), pos2(r.right() - a(4.0), r.top() + a(30.0)))) {
                    chosen = Some(app.worlds[k].name.clone());
                }
            }
        });
    });
    if let Some(name) = chosen {
        app.name.clear();
        app.name.insert(&name);
    }
    let f = foot(inside);
    let label = look::main(&p.t("save"));
    let empty = app.name.text.trim().is_empty().then(|| p.t("save.empty"));
    if p.at(area(f.right() - a(180.0), f.top(), a(180.0), a(42.0)), |p| p.width(a(180.0)).disabled(empty).button("go", &label)) {
        let name = crate::files::clean_name(&app.name.text);
        let taken = app.worlds.iter().any(|w| w.name.eq_ignore_ascii_case(&name)) && app.saved_name.as_deref() != Some(&name);
        if taken {
            let [title, body, yes, no] = [p.kit.texts.fill("replace.title", &[&name]), p.t("replace.body"), look::danger(&p.t("replace.yes")), p.t("replace.no")];
            p.kit.confirm("replace", &title, &body, &yes, &no);
        } else {
            app.save_as(&name);
        }
    }
    if p.kit.answer("replace") == Some(true) {
        let name = crate::files::clean_name(&app.name.text);
        app.save_as(&name);
    }
    way_back(p, inside);
}

pub fn pause(p: &mut Page, app: &mut App) {
    let title = p.t("paused");
    let all = p.ui.max_rect();
    p.draw("shade", false, |pen| {
        pen.painter.rect_filled(all, 0.0, Color32::from_rgba_unmultiplied(36, 20, 51, 110));
    });
    let r = look::snapped(Rect::from_center_size(all.center(), vec2(a(248.0), a(262.0))));
    panel(p, app, "sheet", r);
    let name = app.playing.clone().unwrap_or_default();
    let about = p.kit.texts.fill("pause.about", &[&name, &app.facts.year.to_string()]);
    p.draw("sheet", false, |pen| {
        look::say(pen, r.left() + a(14.0), r.top() + a(22.0), 0.0, &title, Size::Head, look::INK);
        let about = look::clip(pen.painter, &about, Size::Text, r.width() - a(28.0));
        look::say(pen, r.left() + a(14.0), r.top() + a(45.0), 0.0, &about, Size::Text, look::SOFT);
    });
    let (x, w) = (r.left() + a(14.0), r.width() - a(28.0));
    let busy = app.waiting == Some(Waiting::Leave);
    let label = look::main(&p.t("resume"));
    if p.at(area(x, r.top() + a(60.0), w, a(42.0)), |p| p.width(w).is_back().button("resume", &label)) {
        p.kit.back();
    }
    let (save, options, leave) = (p.t("save_world"), p.t("options"), p.t("to_menu"));
    let mut y = r.top() + a(112.0);
    if labelled(p, &app.pics, "save", area(x, y, w, a(28.0)), Kind::Plain, "", &save) {
        app.worlds = app.files.list();
        app.name.clear();
        app.name.insert(&name);
        p.kit.open("save");
    }
    y += a(34.0);
    if labelled(p, &app.pics, "options", area(x, y, w, a(28.0)), Kind::Plain, "", &options) {
        p.kit.open("options");
    }
    y += a(50.0);
    let tip = p.t("to_menu.tip");
    p.draw("kept", false, |pen| {
        look::say(pen, r.center().x, y + a(38.0), 0.5, &tip, Size::Text, look::SOFT);
    });
    if p.at(area(x, y, w, a(28.0)), |p| p.width(w).loading(busy).button("leave", &leave)) {
        app.leave();
    }
}
