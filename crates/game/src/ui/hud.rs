//! The world being played, with the trays around it.

use egui::{Color32, Pos2, Rect, pos2, vec2};
use game_ui_kit::{Device, Page};
use sim::data::{SP_CIVILIZED, SP_MONSTER, SPECIES, SPECIES_COUNT, TICKS_PER_YEAR};
use sim::powers::{CATEGORIES, POWERS, Tip};

use super::look::{self, D, Kind, Size, a, area, snap};
use super::{mold, panel, pics, side};
use crate::app::{App, BIGGEST_BRUSH, Side, tint};
use crate::files::Hud;
use crate::word::{capital, number};
use crate::world::Brush;

/// The powers of each drawer, in groups of what goes together.
const GROUPS: [&[&str]; 8] = [
    &["elevar rebaixar nivelar erodir ilha depressao", "planicie floresta deserto montanha neve pantano lava agua", "umedecer ressecar aquecer resfriar", "limpar pavimentar despavimentar"],
    &[
        "bioma_oceano_profundo bioma_oceano bioma_raso bioma_rio bioma_lago bioma_gelo",
        "bioma_praia bioma_deserto bioma_oasis bioma_terra_rachada bioma_savana",
        "bioma_planicie bioma_campo_fertil bioma_floresta bioma_selva bioma_pantano bioma_mangue",
        "bioma_taiga bioma_tundra bioma_neve bioma_montanha bioma_pico",
        "bioma_vulcao bioma_lava bioma_cinzas",
    ],
    &[
        "chuva nevasca nublar dissipar virar_vento",
        "apagar_fogo estiagem capim desmatar",
        "cardume revoada matilha rebanho",
        "plantar_arvore plantar_arvore_selva plantar_pinheiro plantar_arvore_pantano plantar_arvore_seca plantar_arbusto plantar_palmeira plantar_cacto",
        "plantar_pedra plantar_ferro plantar_carvao plantar_cobre plantar_estanho plantar_ouro plantar_gema",
    ],
    &[
        "criar aldeia",
        "curar saciar esfomear fecundar estancar envelhecer rejuvenescer",
        "acalmar enfurecer espantar domesticar converter mutar fertilizar",
        "dom_forte dom_franzino dom_agil dom_lento dom_gordo dom_magro dom_robusto dom_doentio dom_sabio dom_tolo dom_ganancioso dom_generoso dom_destemido dom_covarde dom_belo dom_feio dom_fertil dom_esteril dom_imortal",
    ],
    &[
        "demolir arruinar",
        "erguer_fogueira erguer_casa erguer_celeiro erguer_fazenda erguer_poco erguer_moinho",
        "erguer_serraria erguer_mina erguer_ferraria erguer_porto",
        "erguer_mercado erguer_banco erguer_templo erguer_taverna erguer_biblioteca erguer_prefeitura",
        "erguer_muralha erguer_torre erguer_quartel erguer_castelo",
    ],
    &["raio tempestade fogo queimada", "meteoro chuva_de_meteoros bomba_atomica raio_orbital buraco_negro", "terremoto abismo vulcao_novo tsunami tornado", "chuva_acida granizo era_do_gelo desertificar gafanhotos", "praga pestilencia horda fome_geral maldicao dizimar bomba", "arrasar apagar_reino"],
    &["iluminar revelar presente inspirar desanimar", "enriquecer confiscar coroar novo_cla", "expandir retrair povoar_vila", "unir tregua", "odio separar revoltar guerra_geral"],
    &[
        "sabedoria ignorancia esquecer",
        "ensinar_coleta ensinar_caca ensinar_abrigo ensinar_agricultura ensinar_cestaria ensinar_arco_e_flecha ensinar_carpintaria ensinar_fermentacao ensinar_alvenaria ensinar_moagem ensinar_metalurgia ensinar_navegacao ensinar_escrita ensinar_moeda ensinar_cantaria ensinar_aco ensinar_banca",
    ],
];

/// The piece where the keys start in a drawer.
pub fn first_of(tab: usize) -> &'static str {
    GROUPS[tab][0].split(' ').next().unwrap_or("")
}

fn by_id(id: &str) -> usize {
    POWERS.iter().position(|p| p.id == id).unwrap_or(0)
}

/// Spring, summer, autumn and winter on the strip of the year.
const SEASONS: [Color32; 4] = [Color32::from_rgb(0xf4, 0x9c, 0xb8), Color32::from_rgb(0xf6, 0xc4, 0x3c), Color32::from_rgb(0xdc, 0x74, 0x34), Color32::from_rgb(0x8c, 0xc4, 0xee)];

/// The margin around everything.
const EDGE: f32 = 16.0;

pub fn draw(p: &mut Page, app: &mut App) {
    let all = p.ui.max_rect();
    if app.choices.names {
        names(p, app);
    }
    let turn = p.tab_keys(8);
    if turn != 0 {
        let from = app.tab.map_or(if turn > 0 { -1 } else { 8 }, |t| t as i32);
        app.tab = Some((from + turn).rem_euclid(8) as usize);
        app.open_tray(p.kit);
    }
    aim(p, app);
    let hud = if p.screen() == "tray" { Hud::Full } else { app.choices.hud };
    if hud == Hud::None {
        return;
    }
    let mut roof = all.bottom();
    let mut floor = all.bottom() - EDGE;
    let mut left = all.right();
    if hud == Hud::Full {
        let narrow = all.width() < a(848.0);
        let tools = tools(p, app, all, narrow);
        roof = clock(p, app, all, if narrow { Some(tools.top()) } else { None });
        if tools.right() > all.right() - a(256.0) {
            floor = tools.top() - a(8.0);
        }
    }
    // With letters twice as big and a full drawer, there may be no room left up here.
    if roof > all.top() + EDGE + a(32.0) {
        stats(p, app, all);
    }
    if app.side_open() {
        let r = side::draw(p, app, all, floor);
        left = r.left();
    }
    notice(p, app, all, left);
    if p.screen() == "tray" && p.kit.device() != Device::Mouse {
        tray_hint(p, app, all);
    }
}

/// The circle of the tool, and a cross for whoever has no pointer.
fn aim(p: &mut Page, app: &mut App) {
    if p.kit.place() != "world" {
        return;
    }
    let ctx = p.ui.ctx().clone();
    let Some(px) = app.aim(&ctx, p.kit) else { return };
    if let Some(power) = app.power {
        let danger = CATEGORIES[POWERS[power].category] == "destruicao" || matches!(POWERS[power].id.as_str(), "demolir" | "arruinar" | "limpar" | "desmatar");
        app.brush_at = Some(Brush { at: app.camera.to_world(px[0], px[1]), radius: app.brush.round(), harm: danger, tip: app.tip });
    }
    if p.kit.device() == Device::Mouse {
        return;
    }
    let ppp = ctx.pixels_per_point();
    let mid = pos2(snap(px[0] / ppp), snap(px[1] / ppp));
    p.draw("cross", false, |pen| {
        for (out, c) in [(D, look::LINE), (0.0, look::WHITE)] {
            for (x, y, w, h) in [(-9.0, -1.0, 6.0, 2.0), (3.0, -1.0, 6.0, 2.0), (-1.0, -9.0, 2.0, 6.0), (-1.0, 3.0, 2.0, 6.0)] {
                pen.painter.rect_filled(area(mid.x + a(x), mid.y + a(y), a(w), a(h)).expand(out), 0.0, c);
            }
        }
    });
}

/// A colour of a realm dark enough for white letters.
pub fn plate_color(c: [u8; 3]) -> Color32 {
    let mut c = Color32::from_rgb(c[0], c[1], c[2]);
    let lum = |c: Color32| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    while lum(c) > 0.165 {
        c = look::dark(c, 0.06);
    }
    c
}

fn names(p: &mut Page, app: &mut App) {
    let ppp = p.ui.ctx().pixels_per_point();
    let lang = p.kit.texts.lang;
    let all = p.ui.max_rect();
    let cam = app.camera;
    let near = cam.scale >= 5.0;
    let mut tags: Vec<(Pos2, String, String, [u8; 3], i32)> = if near {
        app.facts
            .labels
            .iter()
            .map(|l| {
                let [x, y] = cam.to_screen(l.x + 0.5, l.y - 3.0);
                (pos2(x / ppp, y / ppp), l.name.clone(), String::new(), l.color, l.people)
            })
            .collect()
    } else {
        app.facts
            .banners
            .iter()
            .map(|b| {
                let [x, y] = cam.to_screen(b.x + 0.5, b.y + 0.5);
                (pos2(x / ppp, y / ppp), b.name.clone(), number(lang, f64::from(b.people), 0), b.color, b.people)
            })
            .collect()
    };
    // The most peopled ones have the right of way.
    tags.sort_by_key(|t| -t.4);
    let mut taken: Vec<Rect> = vec![];
    let covered = &app.covered;
    p.draw("names", false, |pen| {
        for (at, name, people, color, _) in tags {
            let w = look::width(pen.painter, &name, Size::Text);
            let more = if people.is_empty() { 0.0 } else { look::width(pen.painter, &people, Size::Text) + a(10.0) };
            let r = look::snapped(Rect::from_center_size(at, vec2(w + a(10.0) + more, a(17.0))));
            if !all.contains_rect(r) || covered.iter().any(|t| t.intersects(r)) || taken.iter().any(|t| t.intersects(r)) {
                continue;
            }
            taken.push(r.expand(D));
            look::notch(pen.painter, r, look::LINE, 2);
            let c = plate_color(color);
            look::notch(pen.painter, r.shrink(D), c, 1);
            pen.painter.rect_filled(area(r.left() + a(2.0), r.top() + D, r.width() - a(4.0), D), 0.0, look::light(c, 0.35));
            look::say(pen, r.left() + a(5.0) + D * 0.5, r.center().y, 0.0, &name, Size::Text, look::WHITE);
            if more > 0.0 {
                look::say(pen, r.right() - a(5.0), r.center().y, 1.0, &people, Size::Text, look::light(c, 0.8));
            }
        }
    });
}

fn stats(p: &mut Page, app: &mut App, all: Rect) {
    let lang = p.kit.texts.lang;
    let mut parts = vec![("populacao", app.facts.people), ("reinos", app.facts.realms)];
    if app.facts.wars > 0 {
        parts.push(("guerra_geral", app.facts.wars));
    }
    let parts: Vec<_> = parts.into_iter().map(|(i, n)| (i, number(lang, f64::from(n), 0))).collect();
    let painter = p.ui.painter().clone();
    let wide: f32 = parts.iter().map(|(_, n)| a(24.0 + 12.0) + look::width(&painter, n, Size::Text)).sum();
    let r = area(all.left() + EDGE, all.top() + EDGE, snap(wide) + a(6.0), a(30.0));
    app.panels.push(r);
    let tip = p.t("stats.tip");
    let pics = &app.pics;
    let used = p.at(r, |p| {
        p.tip(tip).item("stats", r.size(), |pen, r, st| {
            look::ring(pen.painter, r, st);
            look::tray(pen, r);
            let mid = r.center().y - D;
            let mut x = r.left() + a(8.0);
            for (icon, n) in &parts {
                pics.mid(pen, icon, pos2(x + a(10.0), mid));
                x = look::say(pen, x + a(24.0), mid, 0.0, n, Size::Text, look::INK) + a(12.0);
            }
        })
    });
    if used {
        app.side = if app.side == Side::World { Side::Sheet } else { Side::World };
        app.side_tab = 0;
    }
    if app.choices.numbers {
        let (ticks, cost) = {
            let s = app.worker.lock();
            (s.ticks, s.cost_ms)
        };
        let [fps, ticks, cost] = [number(lang, f64::from(app.fps()), 0), number(lang, f64::from(ticks), 0), number(lang, f64::from(cost), 1)];
        let text = p.kit.texts.fill("numbers", &[&fps, &ticks, &cost]);
        let w = look::width(&painter, &text, Size::Text) + a(14.0);
        let r = area(r.left(), r.bottom() + a(6.0), snap(w), a(22.0));
        panel(p, app, "numbers", r);
        p.draw("numbers", false, |pen| {
            look::say(pen, r.left() + a(7.0), r.center().y - D, 0.0, &text, Size::Text, look::SOFT);
        });
    }
}

/// The time and its speed, with the small map when there is room. Returns its top.
fn clock(p: &mut Page, app: &mut App, all: Rect, above: Option<f32>) -> f32 {
    let map = above.is_none();
    let h = if map { a(153.0) } else { a(59.0) };
    let bottom = above.map_or(all.bottom() - EDGE, |y| y - a(8.0));
    let r = area(all.left() + EDGE, bottom - h, a(172.0), h);
    panel(p, app, "clock", r);
    let mut y = r.top() + a(6.0);
    if map {
        let at = area(r.left() + a(6.0), r.top() + a(7.0), a(160.0), a(90.0));
        let mini = app.mini.as_ref().map(egui::TextureHandle::id);
        let [x0, y0, x1, y1] = app.camera.area();
        let [w, h] = app.camera.world;
        let tip = p.t("map.tip");
        let used = p.at(at, |p| {
            p.tip(tip).item("map", at.size(), |pen, r, st| {
                look::ring(pen.painter, r, st);
                pen.painter.rect_filled(r.expand(D), 0.0, look::LINE);
                if let Some(id) = mini {
                    pen.image(r, id, Color32::WHITE);
                }
                let to = |x: f32, y: f32| pos2(snap(r.left() + (x / w).clamp(0.0, 1.0) * r.width()), snap(r.top() + (y / h).clamp(0.0, 1.0) * r.height()));
                let (from, to) = (to(x0, y0), to(x1, y1));
                let frame = Rect::from_min_max(from, to);
                for (grow, c) in [(D, look::LINE), (0.0, look::SUN)] {
                    let f = frame.expand(-D).expand(-grow);
                    if f.width() > a(3.0) && f.height() > a(3.0) {
                        for side in [area(f.left(), f.top(), f.width(), D), area(f.left(), f.bottom() - D, f.width(), D), area(f.left(), f.top(), D, f.height()), area(f.right() - D, f.top(), D, f.height())] {
                            pen.painter.rect_filled(side, 0.0, c);
                        }
                    }
                }
            })
        });
        let ctx = p.ui.ctx().clone();
        let held = ctx.input(|i| i.pointer.primary_down().then(|| i.pointer.interact_pos().filter(|q| at.contains(*q) && i.pointer.press_origin().is_some_and(|o| at.contains(o)))).flatten());
        if let Some(q) = held {
            app.camera.glide_to((q.x - at.left()) / at.width() * w, (q.y - at.top()) / at.height() * h, None);
        } else if used && p.kit.device() != Device::Mouse {
            app.camera.frame_all();
        }
        y = r.top() + a(101.0);
    }
    for (k, label) in ["", "½", "1", "2", "4", "8", "16"].into_iter().enumerate() {
        let at = area(r.left() + a(6.0 + 20.0 * k as f32), y, a(20.0), a(20.0));
        let kind = if app.speed == k && app.skipping.is_none() { Kind::Chosen } else { Kind::Plain };
        let tip = if k == 0 { p.t("speed.pause") } else { p.kit.texts.fill("speed.tip", &[label]) };
        p.tip(tip);
        let used = mold(p, &format!("speed_{k}"), at.shrink2(vec2(D * 0.5, 0.0)), kind, |pen, r, _| {
            let m = r.center() - vec2(0.0, D);
            if label.is_empty() {
                for x in [-4.0, 1.0] {
                    pen.painter.rect_filled(area(snap(m.x) + a(x), snap(m.y) - a(4.0), a(3.0), a(8.0)), 0.0, look::INK);
                }
            } else {
                look::say(pen, m.x + D * 0.5, m.y, 0.5, label, Size::Text, look::INK);
            }
        });
        if used {
            if k == 0 { app.toggle_pause() } else { app.set_speed(k) }
        }
    }
    let at = area(r.left() + a(146.0), y, a(20.0), a(20.0));
    let kind = if app.skip_open || app.skipping.is_some() { Kind::Chosen } else { Kind::Plain };
    let tip = p.t("skip.tip");
    p.tip(tip);
    if mold(p, "skip", at.shrink2(vec2(D * 0.5, 0.0)), kind, |pen, r, _| {
        let (x, y) = (snap(r.center().x), snap(r.center().y - D));
        for from in [-6.0, 0.0] {
            for k in 0..4 {
                let k = k as f32;
                pen.painter.rect_filled(area(x + a(from + k), y - a(4.0 - k), a(1.0), a(8.0 - k * 2.0)), 0.0, look::INK);
            }
        }
        pen.painter.rect_filled(area(x + a(5.0), y - a(4.0), a(2.0), a(8.0)), 0.0, look::INK);
    }) {
        app.skip_open = !app.skip_open && app.skipping.is_none();
        app.stop_skip();
    }
    let season = p.t(&format!("season.{}", app.facts.season));
    let text = p.kit.texts.fill("date", &[&capital(&season), &app.facts.year.to_string()]);
    let year = app.facts.of_year;
    let icon = ["primavera", "verao", "outono", "inverno"][app.facts.season.min(3)];
    let pics = &app.pics;
    p.draw("date", false, |pen| {
        let mid = r.bottom() - a(22.0);
        pics.mid(pen, icon, pos2(r.left() + a(17.0), mid));
        look::say(pen, r.left() + a(30.0), mid, 0.0, &text, Size::Text, look::INK);
        // the year as a strip: one colour for each season, and where it is now
        let strip = area(r.left() + a(7.0), r.bottom() - a(11.0), a(158.0), a(4.0));
        pen.painter.rect_filled(strip.expand(D), 0.0, look::LINE);
        let quarter = snap(strip.width() / 4.0);
        for (k, c) in SEASONS.into_iter().enumerate() {
            let left = strip.left() + quarter * k as f32;
            let right = if k == 3 { strip.right() } else { left + quarter };
            pen.painter.rect_filled(Rect::from_min_max(pos2(left, strip.top()), pos2(right, strip.bottom())), 0.0, c);
        }
        let x = snap(strip.left() + strip.width() * year);
        pen.painter.rect_filled(area(x - a(2.0), strip.top() - a(2.0), a(4.0), a(8.0)), 0.0, look::LINE);
        pen.painter.rect_filled(area(x - a(1.0), strip.top() - a(1.0), a(2.0), a(6.0)), 0.0, look::WHITE);
    });
    if app.skip_open || app.skipping.is_some() {
        return ahead(p, app, r);
    }
    r.top()
}

/// How far to run ahead, or how far it already went. Returns its top.
fn ahead(p: &mut Page, app: &mut App, clock: Rect) -> f32 {
    let h = a(54.0);
    let r = area(clock.left(), clock.top() - h - a(8.0), clock.width(), h);
    panel(p, app, "ahead", r);
    let (title, share) = match app.skipping {
        Some((done, total)) => (p.kit.texts.fill("skip.running", &[&(done / TICKS_PER_YEAR).to_string(), &(total / TICKS_PER_YEAR).to_string()]), Some(done as f32 / total.max(1) as f32)),
        None => (p.t("skip.title"), None),
    };
    p.draw("ahead", false, |pen| {
        look::say(pen, r.left() + a(8.0), r.top() + a(13.0), 0.0, &title, Size::Text, look::INK);
        if let Some(share) = share {
            let bar = area(r.left() + a(8.0), r.top() + a(30.0), a(88.0), a(8.0));
            pen.painter.rect_filled(bar.expand(D), 0.0, look::LINE);
            pen.painter.rect_filled(bar, 0.0, look::light(look::BLUE, 0.7));
            pen.painter.rect_filled(area(bar.left(), bar.top(), snap(bar.width() * share.clamp(0.0, 1.0)), bar.height()), 0.0, look::SUN);
        }
    });
    if share.is_some() {
        let stop = p.t("skip.stop");
        if mold(p, "skip_stop", area(r.right() - a(66.0), r.top() + a(24.0), a(60.0), a(22.0)), Kind::Plain, |pen, r, _| {
            look::say(pen, r.center().x, r.center().y - D, 0.5, &stop, Size::Text, look::INK);
        }) {
            app.stop_skip();
        }
        return r.top();
    }
    for (k, years) in [1, 10, 50].into_iter().enumerate() {
        let tip = p.kit.texts.fill(if years == 1 { "skip.years.one" } else { "skip.years" }, &[&years.to_string()]);
        p.tip(tip);
        let text = format!("+{years}");
        if mold(p, &format!("skip_{years}"), area(r.left() + a(6.0 + 54.0 * k as f32), r.top() + a(24.0), a(52.0), a(22.0)), Kind::Plain, |pen, r, _| {
            look::say(pen, r.center().x, r.center().y - D, 0.5, &text, Size::Text, look::INK);
        }) {
            app.skip(years);
        }
    }
    r.top()
}

/// The shape of the brush and the way back, beside its size.
fn brush_kinds(p: &mut Page, app: &mut App, right: f32, top: f32) -> f32 {
    let w = 24.0;
    let from = right - a(w * 4.0 + 6.0);
    for (k, (id, tip)) in [("tip_round", Tip::Round), ("tip_square", Tip::Square), ("tip_loose", Tip::Loose)].into_iter().enumerate() {
        let about = p.t(id);
        p.tip(about);
        let kind = if app.tip == tip { Kind::Chosen } else { Kind::Plain };
        let used = mold(p, id, area(from + a(w * k as f32), top, a(w - 1.0), a(20.0)), kind, |pen, r, _| {
            let mid = pos2(snap(r.center().x), snap(r.center().y - D));
            let rows: &[&str] = match tip {
                Tip::Round => &["..####..", ".######.", "########", "########", "########", "########", ".######.", "..####.."],
                Tip::Square => &["########"; 8],
                Tip::Loose => &["..#....#", "#...#...", "......#.", ".#......", "....#..#", "#.......", "..#...#.", ".....#.."],
            };
            dots(pen, mid, rows);
        });
        if used {
            app.tip = tip;
        }
    }
    let why = (app.undo == 0).then(|| p.t("undo.none"));
    let about = p.t("undo.tip");
    p.tip(about).disabled(why);
    if mold(p, "undo", area(from + a(w * 3.0 + 6.0), top, a(w - 1.0), a(20.0)), Kind::Plain, |pen, r, _| {
        let mid = pos2(snap(r.center().x), snap(r.center().y - D));
        dots(pen, mid, &["..#.....", ".##.....", "######..", ".##...#.", "..#....#", ".......#", "......#.", "..####.."]);
    }) {
        app.take_back();
    }
    from
}

/// A little drawing in dots of the interface around a middle.
fn dots(pen: &mut game_ui_kit::Pen, mid: Pos2, rows: &[&str]) {
    let (w, h) = (rows[0].len() as f32, rows.len() as f32);
    for (y, row) in rows.iter().enumerate() {
        for (x, _) in row.bytes().enumerate().filter(|(_, c)| *c == b'#') {
            pen.painter.rect_filled(area(mid.x + a(x as f32 - w / 2.0), mid.y + a(y as f32 - h / 2.0), a(1.0), a(1.0)), 0.0, look::INK);
        }
    }
}

/// Where each piece goes, row by row. A group stays together while there is room for it.
fn arrange(tab: usize, room: f32) -> (Vec<(usize, Pos2)>, usize) {
    let mut out = vec![];
    let (mut x, mut row) = (0.0, 0);
    for group in GROUPS[tab] {
        let ids: Vec<usize> = group.split(' ').map(by_id).collect();
        let wide = ids.len() as f32 * 30.0;
        if x > 0.0 && x + wide > room {
            (x, row) = (0.0, row + 1);
        }
        for id in ids {
            if x + 29.0 > room {
                (x, row) = (0.0, row + 1);
            }
            out.push((id, pos2(x, row as f32 * 31.0)));
            x += 30.0;
        }
        x += 11.0;
    }
    (out, row + 1)
}

/// The eight drawers. Returns the whole place they take.
fn tools(p: &mut Page, app: &mut App, all: Rect, narrow: bool) -> Rect {
    let painter = p.ui.painter().clone();
    let names: Vec<String> = CATEGORIES.iter().map(|c| capital(&p.t(&format!("category.{c}")))).collect();
    let widths: Vec<f32> = names.iter().map(|n| snap(look::width(&painter, n, Size::Text)) + a(34.0)).collect();
    let icons_only = widths.iter().sum::<f32>() > all.width() - EDGE * 2.0;
    let widths = if icons_only { vec![a(34.0); 8] } else { widths };
    let tabs_wide: f32 = widths.iter().sum();
    let w = if narrow { all.width() - EDGE * 2.0 } else { a(636.0) };
    // In the middle, but never over the clock.
    let x = snap(if narrow { all.left() + EDGE } else { (all.center().x - w / 2.0).max(all.left() + a(188.0)) });
    let open = app.tab.filter(|_| !(narrow && app.side_open()));
    let mut top = all.bottom() - EDGE - a(26.0);
    if let Some(tab) = open {
        let (pieces, rows) = arrange(tab, w / D - 16.0);
        let chosen = app.power.map(|k| POWERS[k].id.as_str());
        let kinds: Vec<usize> = match chosen {
            // peoples first, with those of mixed blood; the animals in the line under them
            Some("criar") if CATEGORIES[tab] == "vida" => {
                let mut all: Vec<usize> = (0..SPECIES_COUNT).collect();
                all.sort_by_key(|s| (SP_CIVILIZED[*s] == 0, SP_MONSTER[*s] == 1));
                all
            }
            Some("aldeia") if CATEGORIES[tab] == "vida" => (0..SPECIES_COUNT).filter(|s| SP_CIVILIZED[*s] != 0).collect(),
            _ => vec![],
        };
        let most = ((w / D - 16.0) / 25.0).floor() as usize;
        let peoples = kinds.iter().filter(|s| SP_CIVILIZED[**s] != 0).count();
        // where each one goes
        let mut spots = vec![];
        let (mut line, mut col) = (0, 0);
        for n in 0..kinds.len() {
            if col == most || (n == peoples && col > 0) {
                (line, col) = (line + 1, 0);
            }
            spots.push((col, line));
            col += 1;
        }
        let kind_rows = if kinds.is_empty() { 0 } else { line + 1 };
        let more = if kind_rows > 0 { kind_rows as f32 * 25.0 + 5.0 } else { 0.0 };
        let h = a(47.0 + rows as f32 * 31.0 + more + 6.0);
        let r = area(x, all.bottom() - EDGE - h, w, h);
        panel(p, app, "drawer", r);
        let slider = area(r.right() - a(204.0), r.top() + a(4.0), a(196.0), a(20.0));
        let label = p.t("brush");
        p.at(slider, |p| p.height(a(20.0)).slider("brush", &label, &mut app.brush, 1.0..=BIGGEST_BRUSH, 1.0, |v| format!("{v:.0}")));
        let kinds_left = brush_kinds(p, app, slider.left() - a(4.0), r.top() + a(4.0));
        let origin = pos2(r.left() + a(8.0), r.top() + a(45.0));
        for (power, at) in pieces {
            let id = POWERS[power].id.as_str();
            let kind = if app.power == Some(power) { Kind::Chosen } else { Kind::Plain };
            let pics = &app.pics;
            let used = mold(p, id, area(origin.x + a(at.x), origin.y + a(at.y), a(29.0), a(29.0)), kind, |pen, r, _| {
                pics.mid(pen, pics::power_pic(id), r.center() - vec2(0.0, D));
            });
            if used {
                app.choose(power);
                if app.power.is_some() && p.screen() == "tray" && !matches!(id, "criar" | "aldeia") {
                    p.kit.back();
                }
            }
        }
        let y = origin.y + a(rows as f32 * 31.0 + 3.0);
        for (n, s) in kinds.iter().copied().enumerate() {
            let kind = if app.species == s { Kind::Chosen } else { Kind::Plain };
            let pics = &app.pics;
            let at = area(origin.x + a(spots[n].0 as f32 * 25.0), y + a(spots[n].1 as f32 * 25.0), a(24.0), a(24.0));
            let used = mold(p, &format!("species_{s}"), at, kind, |pen, r, _| {
                pics.bust(pen, &format!("being_{s}"), pos2(r.center().x, r.top() + a(20.0)), vec2(a(20.0), a(18.0)));
            });
            if used {
                app.species = s;
                if p.screen() == "tray" {
                    p.kit.back();
                }
            }
        }
        // Name and effect of what is under the pointer, or in use.
        let focus = p.kit.focus().map(str::to_owned).unwrap_or_default();
        let shown = POWERS.iter().position(|k| k.id == focus).or(app.power);
        let species = focus.strip_prefix("species_").and_then(|s| s.parse().ok()).unwrap_or(app.species);
        let (name, about) = match shown {
            Some(k) => {
                let id = &POWERS[k].id;
                let mut name = p.t(&format!("power.{id}"));
                let (group, rest) = id.split_once('_').unwrap_or((id, ""));
                if matches!(group, "ensinar" | "dom") {
                    name = p.kit.texts.fill(&format!("power.group.{group}"), &[&name]);
                }
                let mut name = capital(&name);
                if matches!(id.as_str(), "criar" | "aldeia") {
                    let kind = p.t(&format!("species.{}", SPECIES[species].id));
                    name = format!("{name}: {kind}");
                }
                let about = match group {
                    "ensinar" => format!("tech.{rest}.about"),
                    "dom" => format!("trait.{rest}.about"),
                    "erguer" => "power.erguer".into(),
                    _ => format!("power.{id}.about"),
                };
                (name, p.t(&about))
            }
            None => (names[tab].clone(), p.t(&format!("category.{}.about", CATEGORIES[tab]))),
        };
        p.draw("chosen", false, |pen| {
            let x = r.left() + a(9.0);
            let name = look::clip(pen.painter, &name, Size::Text, kinds_left - x - a(6.0));
            look::say(pen, x, r.top() + a(14.0), 0.0, &name, Size::Text, look::INK);
            let about = look::clip(pen.painter, &about, Size::Text, r.width() - a(18.0));
            look::say(pen, x, r.top() + a(31.0), 0.0, &about, Size::Text, look::SOFT);
        });
        top = r.top() - a(23.0);
    }
    let mut at = snap(if open.is_some() { x + a(4.0) } else { x + (w - tabs_wide) / 2.0 });
    let first = at;
    for (k, wide) in widths.iter().enumerate() {
        let kind = if app.tab == Some(k) { Kind::Chosen } else { Kind::Plain };
        let r = area(at, top, *wide - D, a(26.0));
        app.panels.push(r.expand2(vec2(D, D)));
        let (pics, name) = (&app.pics, &names[k]);
        if icons_only {
            p.tip(name.clone());
        }
        let used = p.at(r, |p| {
            p.tab_item(&format!("tab_{k}"), r.size(), |pen, r, st| {
                let r = look::mold(pen, r, kind, st);
                pics.mid(pen, CATEGORIES[k], pos2(r.left() + a(14.0), r.center().y - D));
                if !icons_only {
                    look::say(pen, r.left() + a(27.0), r.center().y - D, 0.0, name, Size::Text, look::INK);
                }
            })
        });
        if used {
            if app.tab == Some(k) && open.is_some() {
                (app.tab, app.power) = (None, None);
            } else {
                app.tab = Some(k);
                if narrow && app.side_open() {
                    app.close_side();
                }
            }
        }
        at += wide;
    }
    let whole = area(x, top, w, all.bottom() - EDGE - top);
    if open.is_some() { whole } else { area(first, top, tabs_wide, a(26.0)) }
}

fn notice(p: &mut Page, app: &mut App, all: Rect, right: f32) {
    let Some(n) = app.notices.back().cloned() else { return };
    let text = n.line.text.start(&p.kit.texts);
    let painter = p.ui.painter().clone();
    let key = n.line.place.map(|_| app.keys.prompt("follow", p.kit.device()));
    let arrow = if key.is_some() { a(20.0) } else { a(4.0) };
    let left = all.left() + a(150.0);
    let most = ((right - a(8.0)).min(all.right() - EDGE) - left).min(a(330.0));
    let inside = (look::width(&painter, &text, Size::Text) + a(4.0)).min(most - a(38.0) - arrow);
    let lines = look::wrapped_height(&painter, &text, inside);
    let h = snap(lines).max(a(20.0)) + a(18.0);
    let w = snap(inside) + a(38.0) + arrow;
    let mid = all.center().x.clamp(left + w / 2.0, (right - a(8.0) - w / 2.0).max(left + w / 2.0));
    // Comes down in four steps.
    let age = (app.time - n.born) as f32;
    let k = if app.choices.calm { 1.0 } else { ((age / 0.16).min((7.0 - age) / 0.12) * 4.0).floor().clamp(0.0, 4.0) / 4.0 };
    let r = look::snapped(area(mid - w / 2.0, all.top() + EDGE - (1.0 - k) * (h + a(16.0)), w, h));
    app.panels.push(r);
    let pics = &app.pics;
    let (icon, mood) = (n.line.icon, tint(n.line.mood));
    let used = p.at(r, |p| {
        p.item("notice", r.size(), |pen, r, st| {
            look::ring(pen.painter, r, st);
            look::tray(pen, r);
            pen.painter.rect_filled(area(r.left() + a(2.0), r.top() + a(4.0), a(3.0), r.height() - a(9.0)), 0.0, mood);
            pics.mid(pen, icon, pos2(r.left() + a(19.0), r.center().y - D));
            let y = r.center().y - D - lines / 2.0;
            pen.wrapped(Rect::from_min_size(pos2(r.left() + a(34.0), snap(y)), vec2(inside + D, lines)), &text, Size::Text.font(), look::INK);
            if key.is_some() {
                look::arrow(pen.painter, pos2(r.right() - a(9.0), r.center().y - D), 11, true, look::BLUE);
            }
        })
    });
    if used {
        if let Some([x, y]) = n.line.place {
            app.look_at(x, y);
        }
        app.notices.clear();
    }
}

/// The verbs of the tray for whoever has no pointer.
fn tray_hint(p: &mut Page, app: &mut App, all: Rect) {
    let _ = all;
    let device = p.kit.device();
    let keys = app.keys.prompt("tools", device);
    let text = p.t("hint.to_world");
    let painter = p.ui.painter().clone();
    let w = look::width(&painter, &text, Size::Text) + look::key_width(&painter, &keys) + a(24.0);
    let r = area(all.left() + EDGE, all.top() + a(46.0), snap(w), a(28.0));
    panel(p, app, "tray_hint", r);
    p.draw("tray_hint", false, |pen| {
        let x = look::keycap(pen, r.left() + a(6.0), r.center().y - D, &keys) + a(5.0);
        look::say(pen, x, r.center().y - D, 0.0, &text, Size::Text, look::INK);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_power_is_in_its_drawer_once() {
        let mut seen = vec![0; POWERS.len()];
        for (tab, groups) in GROUPS.iter().enumerate() {
            for id in groups.iter().flat_map(|g| g.split(' ')) {
                let k = POWERS.iter().position(|p| p.id == id).unwrap_or_else(|| panic!("no power {id}"));
                assert_eq!(POWERS[k].category, tab, "{id}");
                seen[k] += 1;
            }
        }
        let wrong: Vec<_> = seen.iter().enumerate().filter(|(_, n)| **n != 1).map(|(k, _)| &POWERS[k].id).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn white_letters_are_read_over_every_realm() {
        for c in [[255, 255, 255], [240, 200, 40], [30, 90, 200], [120, 220, 120]] {
            let p = plate_color(c);
            assert!(u16::from(p.r()) + u16::from(p.g()) + u16::from(p.b()) < 480);
        }
    }
}
