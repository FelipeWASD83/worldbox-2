//! Every piece in every state, for the photo that checks the look. The game never opens it.

use egui::{Rect, vec2};
use game_ui_kit::{Device, Page, Part, Pen, Prompt, Skin, State, ToastKind};

use super::look::{self, Kind, Look, Size, a, area};
use crate::app::App;

pub fn draw(p: &mut Page, app: &mut App) {
    let all = p.ui.max_rect();
    let on = State { focus: 1.0, focused: true, ..Default::default() };
    let states = [
        ("normal", State::default()),
        ("em foco", on),
        ("apertado", State { press: 1.0, ..on }),
        ("bloqueado", State { disabled: true, ..Default::default() }),
        ("foco, bloqueado", State { disabled: true, ..on }),
        ("carregando", State { loading: true, time: 0.3, ..Default::default() }),
        ("erro", State { error: true, ..Default::default() }),
    ];
    let place = |x: f32, y: f32, w: f32, h: f32| area(all.left() + a(x), all.top() + a(y), a(w), a(h));
    let pics = &app.pics;
    p.draw("sheet", false, |pen: &mut Pen| {
        let mut l = Look;
        look::tray(pen, Rect::from_min_max(all.min + vec2(a(8.0), a(8.0)), all.max - vec2(a(8.0), a(8.0))));
        let main = look::main("Criar");
        let danger = look::danger("Apagar");
        for (n, (name, st)) in states.iter().enumerate() {
            let x = 24.0 + n as f32 * 130.0;
            look::say(pen, all.left() + a(x), all.top() + a(24.0), 0.0, name, Size::Text, look::SOFT);
            l.paint(pen, place(x, 38.0, 112.0, 42.0), &Part::Button { label: &main }, st);
            l.paint(pen, place(x, 90.0, 112.0, 28.0), &Part::Button { label: "Voltar" }, st);
            l.paint(pen, place(x, 128.0, 52.0, 28.0), &Part::Button { label: &danger }, st);
            let r = look::mold(pen, place(x + 62.0, 128.0, 29.0, 29.0), Kind::Plain, st);
            if !st.loading {
                pics.mid(pen, "raio", r.center() - vec2(0.0, look::D));
            }
        }
        let r = look::mold(pen, place(24.0, 166.0, 29.0, 29.0), Kind::Chosen, &State::default());
        pics.mid(pen, "chuva", r.center() - vec2(0.0, look::D));
        look::say(pen, all.left() + a(60.0), all.top() + a(180.0), 0.0, "em uso", Size::Text, look::SOFT);
        l.paint(pen, place(130.0, 166.0, 70.0, 26.0), &Part::Tab { label: "Jogo", selected: true }, &State::default());
        l.paint(pen, place(202.0, 166.0, 70.0, 26.0), &Part::Tab { label: "Vídeo", selected: false }, &State::default());
        let prompt = Prompt { device: Device::Keyboard, name: "Tab".into() };
        for (n, (_, st)) in states.iter().take(2).enumerate() {
            let x = 24.0 + n as f32 * 460.0;
            l.paint(pen, place(x, 206.0, 440.0, 28.0), &Part::Slider { label: "Efeitos", fraction: 0.7, value: "70%" }, st);
            l.paint(pen, place(x, 236.0, 440.0, 28.0), &Part::Toggle { label: "Sombras", on: n == 0 }, st);
            l.paint(pen, place(x, 266.0, 440.0, 28.0), &Part::Choice { label: "Interface", value: "Completa", index: 0, count: 3 }, st);
            l.paint(pen, place(x, 296.0, 440.0, 28.0), &Part::KeyBind { label: "Abrir as ferramentas", binding: &prompt, listening: false }, st);
        }
        for (n, (name, full, c)) in [("Vida", 0.9, look::RED), ("Comida", 0.55, look::ORANGE), ("Lealdade", 0.25, look::BLUE), ("Moral", 0.0, look::VIOLET)].into_iter().enumerate() {
            let y = 336.0 + n as f32 * 17.0;
            look::say(pen, all.left() + a(24.0), all.top() + a(y + 5.0), 0.0, name, Size::Text, look::SOFT);
            look::channel(pen.painter, place(90.0, y, 160.0, 10.0), full, c);
        }
        l.paint(pen, place(280.0, 336.0, 250.0, 26.0), &Part::Tip { text: "Sobe o chão sob o pincel", reason: false }, &State::default());
        l.paint(pen, place(280.0, 370.0, 250.0, 26.0), &Part::Tip { text: "Escreva um nome antes", reason: true }, &State::default());
        for (n, (kind, text)) in [(ToastKind::Info, "Todos já sabem disso"), (ToastKind::Good, "Morsunla foi salvo"), (ToastKind::Bad, "Não deu para salvar")].into_iter().enumerate() {
            l.paint(pen, place(560.0, 324.0 + n as f32 * 32.0, 200.0, 28.0), &Part::Toast { text, kind, age: 1.0, left: 1.0 }, &State::default());
        }
        l.paint(pen, place(24.0, 410.0, 300.0, 40.0), &Part::Status { text: "Nenhum mundo salvo ainda" }, &State::default());
        l.paint(pen, place(330.0, 410.0, 200.0, 40.0), &Part::Status { text: "Abrindo o mundo" }, &State { loading: true, ..Default::default() });
        l.paint(pen, place(560.0, 430.0, 300.0, 30.0), &Part::Status { text: "Não deu para abrir" }, &State { error: true, ..Default::default() });
    });
}
