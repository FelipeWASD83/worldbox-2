//! The tray on the right: the sheet of what is selected, or the numbers and the chronicle of the world.

use egui::{Color32, Rect, Vec2, pos2, vec2};
use game_ui_kit::{Page, Pen};
use sim::commands::{FOCUSES, TAXES};
use sim::data::{BUILDINGS, MATERIAL_IDS, SPECIES};

use super::hud::plate_color;
use super::look::{self, D, Kind, Size, a, area, snap};
use super::pics::Pics;
use super::{close, labelled, panel, room};
use crate::app::{App, Side, tint};
use crate::facts::{Orders, Pick, Portrait, Sheet, Tone};
use crate::word::{Word, capital, number};
use crate::worker::{Diplomacy, Order};

const WIDE: f32 = 240.0;
const LINE: f32 = 17.0;

pub fn draw(p: &mut Page, app: &mut App, all: Rect, floor: f32) -> Rect {
    let top = all.top() + a(8.0);
    let most = floor - top;
    let id = egui::Id::unique("side height");
    let wanted: f32 = p.ui.data(|d| d.get_temp(id)).unwrap_or(most);
    let r = area(all.right() - a(8.0 + WIDE), top, a(WIDE), snap(wanted.min(most)));
    panel(p, app, "side", r);
    let used = if app.side == Side::World { world(p, app, r) } else { sheet(p, app, r) };
    p.ui.data_mut(|d| d.insert_temp(id, used));
    r
}

/// The part under the head, that scrolls when it does not fit. Returns the height the whole panel would like.
fn body(p: &mut Page, name: &str, r: Rect, top: f32, add: impl FnOnce(&mut Page)) -> f32 {
    let inside = Rect::from_min_max(pos2(r.left() + a(8.0), top), pos2(r.right() - a(6.0), r.bottom() - a(8.0)));
    let mut tall = 0.0;
    p.at(inside, |p| {
        p.ui.spacing_mut().item_spacing = Vec2::ZERO;
        p.list(name, inside.height(), |p| {
            // The right stick and the page keys turn the list even where there is nothing to select.
            let turn = p.kit.input.sticks[1][1] * 14.0 + p.ui.input(|i| f32::from(i8::from(i.key_pressed(egui::Key::PageUp)) - i8::from(i.key_pressed(egui::Key::PageDown))) * a(80.0));
            if turn != 0.0 {
                p.ui.scroll_with_delta(vec2(0.0, turn));
            }
            add(p);
            tall = p.ui.min_rect().height();
        });
    });
    top - r.top() + tall + a(10.0)
}

fn heading(p: &mut Page, text: &str) {
    let r = room(p, a(22.0));
    p.draw("heading", false, |pen| {
        look::say(pen, r.left(), r.bottom() - a(8.0), 0.0, text, Size::Text, look::INK);
    });
}

/// Name at the left, value at the right; a long value goes under the name.
fn row(p: &mut Page, name: &str, value: &str) {
    let painter = p.ui.painter().clone();
    let full = p.ui.available_width();
    let fits = look::width(&painter, name, Size::Text) + look::width(&painter, value, Size::Text) + a(8.0) <= full;
    let tall = if fits { 0.0 } else { look::wrapped_height(&painter, value, full - a(8.0)) };
    let r = room(p, a(LINE) + snap(tall + if fits { 0.0 } else { a(3.0) }));
    p.draw("row", false, |pen| {
        let mid = r.top() + a(LINE / 2.0);
        look::say(pen, r.left(), mid, 0.0, name, Size::Text, look::SOFT);
        if fits {
            look::say(pen, r.right(), mid, 1.0, value, Size::Text, look::INK);
        } else {
            pen.wrapped(Rect::from_min_size(pos2(r.left() + a(8.0), r.top() + a(LINE)), vec2(full - a(8.0), tall)), value, Size::Text.font(), look::INK);
        }
    });
}

fn rows(p: &mut Page, list: &[(&'static str, Word)]) {
    for (name, value) in list {
        let (name, value) = (p.t(name), value.say(&p.kit.texts));
        row(p, &name, &value);
    }
}

/// Buttons side by side, `across` in each row. Returns the one used.
fn grid(p: &mut Page, pics: &Pics, across: usize, items: &[(String, Kind, &str, String, String)]) -> Option<usize> {
    let mut used = None;
    let gap = a(3.0);
    for (n, line) in items.chunks(across).enumerate() {
        let r = room(p, a(28.0) + gap);
        let w = snap((r.width() - gap * (across as f32 - 1.0)) / across as f32);
        for (k, (id, kind, icon, label, tip)) in line.iter().enumerate() {
            p.tip(tip.clone());
            if labelled(p, pics, id, area(r.left() + (w + gap) * k as f32, r.top() + D, w, a(26.0)), *kind, icon, label) {
                used = Some(n * across + k);
            }
        }
    }
    used
}

/// A row of tabs drawn as molds. Returns where the content starts.
fn tabs(p: &mut Page, app: &mut App, r: Rect, top: f32, names: &[&str]) -> f32 {
    let w = snap((r.width() - a(14.0)) / names.len() as f32);
    for (k, key) in names.iter().enumerate() {
        let label = p.t(key);
        let kind = if app.side_tab == k { Kind::Chosen } else { Kind::Plain };
        if labelled(p, &app.pics, &format!("side_{k}"), area(r.left() + a(7.0) + w * k as f32, top, w - D, a(24.0)), kind, "", &label) {
            app.side_tab = k;
        }
    }
    top + a(30.0)
}

fn portrait(pen: &mut Pen, pics: &Pics, r: Rect, what: Portrait) {
    let (back, floor, name) = match what {
        Portrait::Being(s) => (0x6db554, 0x4f9a3a, format!("portrait_{s}")),
        Portrait::Building { kind, .. } => (0x9fd3ea, 0x6db554, format!("tall_{kind}")),
        Portrait::Resource(k) => (0x9fd3ea, 0x6db554, format!("resource_{k}")),
        Portrait::Biome(b) => (0x9fd3ea, 0x6db554, format!("bioma_{}", sim::data::BIOMES[b].id)),
    };
    let c = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    look::notch(pen.painter, r, look::LINE, 2);
    look::notch(pen.painter, r.shrink(D), c(back), 1);
    pen.painter.rect_filled(Rect::from_min_max(pos2(r.left() + D, r.bottom() - a(9.0)), pos2(r.right() - D, r.bottom() - D)), 0.0, c(floor));
    if matches!(what, Portrait::Biome(_)) {
        pics.mid(pen, &name, r.center());
    } else {
        let size = pics.size(&name);
        let tall = size.y.min(r.height() - a(4.0));
        pics.bust(pen, &name, r.center().x, r.bottom() - a(4.0) - tall, vec2(r.width() - a(4.0), tall));
    }
}

fn sheet(p: &mut Page, app: &mut App, r: Rect) -> f32 {
    let Some(s) = app.sheet.clone() else { return r.height() };
    let title = capital(&s.title.say(&p.kit.texts));
    let under: Vec<String> = s.under.iter().map(|w| w.start(&p.kit.texts)).collect();
    let pics = &app.pics;
    p.draw("sheet", false, |pen| {
        portrait(pen, pics, area(r.left() + a(8.0), r.top() + a(8.0), a(46.0), a(48.0)), s.portrait);
        let x = r.left() + a(60.0);
        let big = look::width(pen.painter, &title, Size::Head) <= a(148.0);
        let title = look::clip(pen.painter, &title, if big { Size::Head } else { Size::Text }, a(148.0));
        look::say(pen, x, r.top() + a(17.0), 0.0, &title, if big { Size::Head } else { Size::Text }, look::INK);
        for (k, line) in under.iter().enumerate() {
            let line = look::clip(pen.painter, line, Size::Text, a(WIDE - 68.0));
            look::say(pen, x, r.top() + a(36.0 + 14.0 * k as f32), 0.0, &line, Size::Text, look::SOFT);
        }
    });
    let mut top = r.top() + a(62.0);
    let used;
    if let Some(o) = &s.orders {
        let names: &[&str] = if s.realm_rows.is_empty() { &["side.village", "side.orders"] } else { &["side.village", "side.orders", "side.realm"] };
        app.side_tab = app.side_tab.min(names.len() - 1);
        top = tabs(p, app, r, top, names);
        used = match app.side_tab {
            0 => body(p, "village", r, top, |p| village(p, app, &s)),
            1 => body(p, "orders", r, top, |p| orders(p, app, o)),
            _ => body(p, "realm", r, top, |p| realm(p, app, &s, o)),
        };
    } else {
        used = body(p, "facts", r, top, |p| {
            bars(p, &s);
            if let Some(now) = &s.now {
                let (name, now) = (p.t("now"), now.start(&p.kit.texts));
                row(p, &name, &now);
            }
            rows(p, &s.rows);
            let mut items = vec![("center".to_owned(), Kind::Main, "", p.t("center"), p.t("center.tip"))];
            if s.home.is_some() {
                items.push(("home".to_owned(), Kind::Plain, "aldeia", p.t("see_village"), p.t("see_village.tip")));
            }
            room(p, a(4.0));
            match grid(p, &app.pics, items.len(), &items) {
                Some(0) => app.look_at(s.at[0], s.at[1]),
                Some(_) => {
                    if let Some(v) = s.home {
                        app.pick(Pick::Village(v));
                    }
                }
                None => {}
            }
        });
    }
    let _ = top;
    // Last of all, so that whoever arrives starts on the content and not on the way out.
    if close(p, "close", r) {
        app.close_side();
    }
    used
}

/// Something that is counted: its picture (or none), its name, how many, and the colour of the number.
type Counted = (String, String, String, Color32);

/// Two columns of counted things. A name too long for a column takes the whole line.
fn columns(p: &mut Page, pics: &Pics, list: &[Counted]) {
    let painter = p.ui.painter().clone();
    let full = p.ui.available_width();
    let half = snap(full / 2.0 - a(4.0));
    let pictures = list.iter().any(|c| !c.0.is_empty());
    let start = if pictures { a(24.0) } else { 0.0 };
    let long = |c: &Counted| start + look::width(&painter, &c.1, Size::Text) + look::width(&painter, &c.2, Size::Text) + a(4.0) > half;
    let mut k = 0;
    while k < list.len() {
        let pair = k + 1 < list.len() && !long(&list[k]) && !long(&list[k + 1]);
        let r = room(p, a(if pictures { 22.0 } else { LINE }));
        let wide = if long(&list[k]) { r.width() } else { half };
        p.draw("counted", false, |pen| {
            for (n, (picture, name, count, color)) in list[k..=k + usize::from(pair)].iter().enumerate() {
                let x = r.left() + (half + a(8.0)) * n as f32;
                if !picture.is_empty() {
                    let size = pics.size(picture);
                    if size.y > a(22.0) {
                        pics.bust(pen, picture, x + a(11.0), r.top() + a(1.0), Vec2::splat(a(20.0)));
                    } else {
                        pics.mid(pen, picture, pos2(x + a(11.0), r.center().y));
                    }
                }
                look::say(pen, x + start, r.center().y, 0.0, name, Size::Text, look::SOFT);
                look::say(pen, x + wide, r.center().y, 1.0, count, Size::Text, *color);
            }
        });
        k += 1 + usize::from(pair);
    }
}

fn bars(p: &mut Page, s: &Sheet) {
    if !s.bars.is_empty() {
        p.ui.add_space(a(2.0)); // the accent of a capital letter is higher than its line
    }
    let painter = p.ui.painter().clone();
    let names: Vec<String> = s.bars.iter().map(|b| p.t(b.key)).collect();
    let side = names.iter().map(|n| look::width(&painter, n, Size::Text)).fold(a(50.0), f32::max) + a(8.0);
    for (b, name) in s.bars.iter().zip(&names) {
        let r = room(p, a(LINE));
        let c = match b.tone {
            Tone::Life => look::RED,
            Tone::Food => look::ORANGE,
            Tone::Breath => look::GREEN,
            Tone::Loyalty => look::BLUE,
            Tone::Morale => look::VIOLET,
        };
        p.draw("bar", false, |pen| {
            look::say(pen, r.left(), r.center().y, 0.0, name, Size::Text, look::SOFT);
            look::channel(pen.painter, area(r.left() + snap(side), r.top() + a(3.0), r.width() - snap(side), a(10.0)), b.full, c);
        });
    }
}

fn village(p: &mut Page, app: &mut App, s: &Sheet) {
    bars(p, s);
    rows(p, &s.rows);
    let lang = p.kit.texts.lang;
    for (title, list) in [("row.trades", &s.trades), ("row.buildings", &s.built)] {
        if !list.is_empty() {
            let t = p.t(title);
            heading(p, &t);
            let things: Vec<Counted> = list
                .iter()
                .map(|(k, n)| {
                    let n = number(lang, f64::from(*n), 0);
                    if title == "row.trades" {
                        (String::new(), p.t(&format!("profession.{k}")), n, look::INK)
                    } else {
                        (format!("erguer_{}", BUILDINGS[*k].id), p.t(&format!("building.{}", BUILDINGS[*k].id)), n, look::INK)
                    }
                })
                .collect();
            columns(p, &app.pics, &things);
        }
    }
    let t = p.t("stock");
    heading(p, &t);
    let things: Vec<Counted> = s
        .stock
        .iter()
        .map(|(m, amount, most)| {
            // full to the brim: what comes now is lost
            let c = if *most > 0.0 && amount >= most { look::RED } else { look::INK };
            (format!("material_{}", MATERIAL_IDS[*m]), p.t(&format!("material.{}", MATERIAL_IDS[*m])), number(lang, amount.floor(), 0), c)
        })
        .collect();
    columns(p, &app.pics, &things);
    room(p, a(4.0));
    let items = [("center".to_owned(), Kind::Main, "", p.t("center"), p.t("center.tip"))];
    if grid(p, &app.pics, 1, &items).is_some() {
        app.look_at(s.at[0], s.at[1]);
    }
}

fn orders(p: &mut Page, app: &mut App, o: &Orders) {
    let t = p.t("orders.focus");
    heading(p, &t);
    let pick = |on: bool| if on { Kind::Chosen } else { Kind::Plain };
    let icons = ["aldeia", "saciar", "guerra_geral", "construcao"];
    let items: Vec<_> = FOCUSES.iter().enumerate().map(|(k, f)| (format!("focus_{f}"), pick(o.focus == k), icons[k], capital(&p.t(&format!("focus.{f}"))), p.t(&format!("focus.{f}.about")))).collect();
    if let Some(k) = grid(p, &app.pics, 2, &items) {
        app.worker.order(Order::Focus { village: o.village, focus: k });
    }
    let t = p.kit.texts.fill("orders.tax", &[&o.rate.to_string()]);
    heading(p, &t);
    let items: Vec<_> = TAXES.iter().enumerate().map(|(k, t)| (format!("tax_{}", t.0), pick(o.tax == Some(k)), "", capital(&p.t(&format!("tax.{}", t.0))), p.t(&format!("tax.{}.about", t.0)))).collect();
    if let Some(k) = grid(p, &app.pics, 3, &items) {
        app.worker.order(Order::Tax { village: o.village, tax: k });
    }
    let t = p.t("orders.orders");
    heading(p, &t);
    let mut items = vec![("colonize".to_owned(), Kind::Plain, "aldeia", p.t("colonize"), p.t("colonize.tip"))];
    if let Some((_, name)) = &o.hungry {
        items.push(("aid".to_owned(), Kind::Plain, "presente", p.kit.texts.fill("aid", &[name]), p.t("aid.tip")));
    }
    items.push(("revolt".to_owned(), Kind::Plain, "revoltar", p.t("revolt"), p.t("revolt.tip")));
    if let Some(k) = grid(p, &app.pics, 1, &items) {
        let what = match (items[k].0.as_str(), &o.hungry) {
            ("colonize", _) => Order::Colonize(o.village),
            ("aid", Some((to, _))) => Order::Aid { from: o.village, to: *to },
            _ => Order::Revolt(o.village),
        };
        app.worker.order(what);
    }
    if o.loyalty < 26.0 {
        let text = p.t("orders.loyalty_low");
        let tall = look::wrapped_height(p.ui.painter(), &text, p.ui.available_width() - a(8.0));
        let r = room(p, snap(tall) + a(6.0));
        p.draw("warning", false, |pen| {
            pen.painter.rect_filled(area(r.left(), r.top() + a(4.0), a(3.0), r.height() - a(6.0)), 0.0, look::RED);
            pen.wrapped(Rect::from_min_max(pos2(r.left() + a(8.0), r.top() + a(4.0)), r.max), &text, Size::Text.font(), look::RED);
        });
    }
}

fn realm(p: &mut Page, app: &mut App, s: &Sheet, o: &Orders) {
    if let Some((name, color)) = &s.realm_name {
        banner(p, name, *color, "");
    }
    rows(p, &s.realm_rows);
    let Some(me) = o.realm else { return };
    room(p, a(3.0));
    let items = [("research".to_owned(), Kind::Plain, "iluminar", p.t("research"), p.t("research.tip"))];
    if grid(p, &app.pics, 1, &items).is_some() {
        app.worker.order(Order::Research(me));
    }
    if !o.neighbours.is_empty() {
        let t = p.t("diplomacy");
        heading(p, &t);
    }
    for n in &o.neighbours {
        let mut state = if n.war {
            p.t("state.war")
        } else if n.ally {
            p.t("state.ally")
        } else {
            p.kit.texts.fill("state.relation", &[&n.relation.to_string()])
        };
        if n.grudge > 0 {
            state = format!("{state}, {}", p.kit.texts.fill("state.grudge", &[&n.grudge.to_string()]));
        }
        banner(p, &n.name, n.color, &state);
        let act = |p: &Page, what: &str, icon: &'static str| (format!("{what}_{}", n.id), Kind::Plain, icon, p.t(&format!("do.{what}")), p.t(&format!("do.{what}.tip")));
        let mut items = vec![];
        let mut acts = vec![];
        if n.war {
            items.push(act(p, "peace", ""));
            acts.push(Diplomacy::Peace);
        } else {
            items.push(act(p, "war", ""));
            acts.push(Diplomacy::War);
            items.push(act(p, if n.ally { "break" } else { "ally" }, ""));
            acts.push(if n.ally { Diplomacy::Break } else { Diplomacy::Ally });
        }
        items.push(act(p, "hatred", ""));
        acts.push(Diplomacy::Hatred);
        if let Some(k) = grid(p, &app.pics, 3, &items) {
            app.worker.order(Order::Diplomacy { what: acts[k], a: me, b: n.id });
        }
    }
    if !o.strangers.is_empty() {
        let t = p.t("strangers");
        heading(p, &t);
    }
    for n in &o.strangers {
        banner(p, &n.name, n.color, "");
        let items = [(format!("reveal_{}", n.id), Kind::Plain, "revelar", p.t("do.reveal"), p.t("do.reveal.tip"))];
        if grid(p, &app.pics, 1, &items).is_some() {
            app.worker.order(Order::Diplomacy { what: Diplomacy::Reveal, a: me, b: n.id });
        }
    }
}

/// Name of a realm in its own colour.
fn banner(p: &mut Page, name: &str, color: [u8; 3], state: &str) {
    let r = room(p, a(23.0));
    p.draw("banner", false, |pen| {
        let taken = if state.is_empty() { 0.0 } else { look::width(pen.painter, state, Size::Text) + a(6.0) };
        let name = look::clip(pen.painter, name, Size::Text, r.width() - taken - a(10.0));
        let w = look::width(pen.painter, &name, Size::Text) + a(10.0);
        let plate = look::snapped(area(r.left(), r.top() + a(3.0), w, a(17.0)));
        look::notch(pen.painter, plate, look::LINE, 2);
        look::notch(pen.painter, plate.shrink(D), plate_color(color), 1);
        look::say(pen, plate.left() + a(5.0), plate.center().y, 0.0, &name, Size::Text, look::WHITE);
        look::say(pen, r.right(), plate.center().y, 1.0, state, Size::Text, look::SOFT);
    });
}

fn world(p: &mut Page, app: &mut App, r: Rect) -> f32 {
    let title = app.playing.clone().unwrap_or_default();
    p.draw("sheet", false, |pen| {
        let big = look::width(pen.painter, &title, Size::Head) <= a(WIDE - 44.0);
        let title = look::clip(pen.painter, &title, if big { Size::Head } else { Size::Text }, a(WIDE - 44.0));
        look::say(pen, r.left() + a(9.0), r.top() + a(17.0), 0.0, &title, if big { Size::Head } else { Size::Text }, look::INK);
    });
    app.side_tab = app.side_tab.min(1);
    let top = tabs(p, app, r, r.top() + a(32.0), &["side.numbers", "side.chronicle"]);
    let used = if app.side_tab == 0 { body(p, "numbers", r, top, |p| numbers(p, app)) } else { body(p, "chronicle", r, top, |p| chronicle(p, app)) };
    if close(p, "close", r) {
        app.close_side();
    }
    used
}

fn numbers(p: &mut Page, app: &mut App) {
    let lang = p.kit.texts.lang;
    let f = &app.facts;
    let seed = Word::Raw(f.seed.clone());
    let n = |v: i32| Word::Num(f64::from(v), 0);
    rows(p, &[("row.people", n(f.people)), ("row.creatures", n(f.creatures)), ("row.realms", n(f.realms)), ("row.villages", n(f.villages)), ("row.wars", n(f.wars)), ("row.seed", seed)]);
    let t = p.t("alive");
    heading(p, &t);
    if f.alive.is_empty() {
        let t = p.t("alive.none");
        row(p, &t, "");
    }
    let things: Vec<Counted> =
        f.alive.iter().map(|(s, n)| (format!("being_{s}"), capital(&p.t(&format!("species.{}.plural", SPECIES[*s].id))), number(lang, f64::from(*n), 0), look::INK)).collect();
    columns(p, &app.pics, &things);
    let t = p.t("prices");
    heading(p, &t);
    for (m, price, times) in &f.prices {
        let name = capital(&p.t(&format!("material.{}", MATERIAL_IDS[*m])));
        let r = room(p, a(21.0));
        let pics = &app.pics;
        let price = p.kit.texts.fill("unit.price", &[&number(lang, *price, 2)]);
        p.draw("price", false, |pen| {
            pics.mid(pen, &format!("material_{}", MATERIAL_IDS[*m]), pos2(r.left() + a(10.0), r.center().y));
            look::say(pen, r.left() + a(23.0), r.center().y, 0.0, &name, Size::Text, look::SOFT);
            look::say(pen, r.right() - a(14.0), r.center().y, 1.0, &price, Size::Text, look::INK);
            let up = *times > 1.08;
            if up || *times < 0.92 {
                for k in 0..5 {
                    let w = if up { k + 1 } else { 5 - k } as f32;
                    let c = if up { look::RED } else { look::GREEN };
                    pen.painter.rect_filled(area(r.right() - a(5.0 + w), snap(r.center().y) + a(k as f32 - 3.0), a(w * 2.0), D), 0.0, c);
                }
            }
        });
    }
}

fn chronicle(p: &mut Page, app: &mut App) {
    if app.tales.is_empty() {
        let t = p.t("chronicle.empty");
        p.status(&t, false, false);
        return;
    }
    let mut go = None;
    let window = p.ui.clip_rect();
    for (n, line) in app.tales.iter().enumerate() {
        let text = line.text.start(&p.kit.texts);
        let full = p.ui.available_width() - a(30.0);
        let tall = snap(look::wrapped_height(p.ui.painter(), &text, full)) + a(6.0) + a(14.0);
        let size = vec2(p.ui.available_width(), tall);
        let year = p.kit.texts.fill("year", &[&line.year.to_string()]);
        let c = tint(line.mood);
        let pics = &app.pics;
        let paint = |pen: &mut Pen, r: Rect| {
            pics.mid(pen, line.icon, pos2(r.left() + a(13.0), r.top() + a(15.0)));
            look::say(pen, r.left() + a(28.0), r.top() + a(9.0), 0.0, &year, Size::Text, c);
            pen.wrapped(Rect::from_min_size(pos2(r.left() + a(28.0), r.top() + a(17.0)), vec2(full, tall)), &text, Size::Text.font(), look::INK);
        };
        if let Some(place) = line.place {
            // The number counts from the oldest, so that a new line does not take the focus away.
            let id = format!("tale_{}", app.tales.len() - n);
            if p.item(&id, size, |pen, r, st| {
                if st.focus > 0.3 {
                    look::notch(pen.painter, r, look::SUN, 1);
                }
                paint(pen, r);
                look::arrow(pen.painter, pos2(r.right() - a(4.0), r.top() + a(9.0)), 7, true, look::BLUE);
            }) {
                go = Some(place);
            }
        } else {
            let r = room(p, tall);
            if r.intersects(window) {
                p.draw("tale", false, |pen| paint(pen, r));
            }
        }
    }
    if let Some([x, y]) = go {
        app.look_at(x, y);
    }
}
