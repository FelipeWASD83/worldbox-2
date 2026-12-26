use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind};

/// One line of the file that `ui_check.py` reads.
#[derive(Clone, Debug)]
pub struct LayoutItem {
    pub id: String,
    pub kind: &'static str,
    pub rect: Rect,
    pub clip: Rect,
    pub text: String,
    pub color: Option<Color32>,
    pub parent: Option<String>,
    pub interactive: bool,
    pub disabled: bool,
    pub urgent: bool,
    /// Row cut by the border of its list, which goes on: not a defect.
    pub optional: bool,
}

/// The painter given to the skin. What is drawn through it is measured on its own: the skin has nothing to declare.
pub struct Pen<'a> {
    pub painter: &'a Painter,
    pub(crate) log: &'a mut Vec<LayoutItem>,
    pub(crate) owner: String,
    pub(crate) parent: Option<String>,
    pub(crate) disabled: bool,
    pub(crate) urgent: bool,
}

impl Pen<'_> {
    fn record(&mut self, kind: &'static str, rect: Rect, text: &str, color: Option<Color32>) {
        let id = format!("{}.{}{}", self.owner, kind, self.log.len());
        self.log.push(LayoutItem {
            id,
            kind,
            rect,
            clip: self.painter.clip_rect(),
            text: text.to_owned(),
            color,
            parent: self.parent.clone(),
            interactive: false,
            disabled: self.disabled,
            urgent: self.urgent,
            optional: false,
        });
    }

    /// Returns the ink of the text, not the line of the font.
    pub fn text(&mut self, pos: Pos2, align: Align2, text: impl ToString, font: FontId, color: Color32) -> Rect {
        let text = text.to_string();
        let galley = self.painter.layout_no_wrap(text.clone(), font, color);
        let rect = align.anchor_size(pos, galley.size());
        let ink = galley.mesh_bounds.translate(rect.min.to_vec2());
        self.painter.galley(rect.min, galley, color);
        if ink.is_positive() {
            self.record("text", ink, &text, Some(color));
        }
        ink
    }

    pub fn wrapped(&mut self, rect: Rect, text: impl ToString, font: FontId, color: Color32) -> Rect {
        let text = text.to_string();
        let galley = self.painter.layout(text, font, color, rect.width());
        let rows: Vec<_> =
            galley.rows.iter().map(|r| (r.text(), r.visuals.mesh_bounds.translate(r.pos.to_vec2()))).collect();
        let used = Rect::from_min_size(rect.min, galley.size());
        self.painter.galley(rect.min, galley, color);
        for (line, ink) in rows {
            if ink.is_positive() {
                self.record("text", ink.translate(rect.min.to_vec2()), &line, Some(color));
            }
        }
        used
    }

    pub fn plate(&mut self, rect: Rect, radius: impl Into<CornerRadius>, fill: Color32, stroke: Stroke) {
        self.painter.rect(rect, radius, fill, stroke, StrokeKind::Inside);
        self.record("panel", rect, "", None);
    }

    /// An icon drawn by the game with any shapes, inside `rect`.
    pub fn icon(&mut self, rect: Rect, color: Color32, draw: impl FnOnce(&Painter, Rect, Color32)) {
        draw(self.painter, rect, color);
        self.record("icon", rect, "", Some(color));
    }

    /// Part of a bigger picture, such as a drawing of the sprite sheet.
    pub fn sprite(&mut self, rect: Rect, texture: egui::TextureId, uv: Rect, tint: Color32) {
        self.painter.image(texture, rect, uv, tint);
        self.record("image", rect, "", None);
    }

    pub fn image(&mut self, rect: Rect, texture: egui::TextureId, tint: Color32) {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        self.painter.image(texture, rect, uv, tint);
        self.record("image", rect, "", None);
    }
}

pub fn to_json(items: &[LayoutItem], size: [u32; 2], scale: f32, screen: &str) -> String {
    let px = |r: Rect| {
        [r.left(), r.top(), r.width(), r.height()].map(|v| (v * scale * 10.0).round() / 10.0).map(f64::from).to_vec()
    };
    let list: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(n, i)| {
            let mut o = serde_json::json!({ "id": i.id, "kind": i.kind, "rect": px(i.rect) });
            if !i.text.is_empty() {
                o["text"] = i.text.clone().into();
            }
            if let Some(c) = i.color {
                o["color"] = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b()).into();
            }
            if let Some(p) = &i.parent {
                o["parent"] = p.clone().into();
            }
            if i.clip.is_finite() {
                o["clip"] = px(i.clip).into();
            }
            // What is drawn later and wholly inside a panel is what the panel holds.
            if i.kind == "panel" {
                let inside = |x: &LayoutItem| i.rect.expand(0.5).contains_rect(x.rect.intersect(x.clip));
                // A tab is stuck to the edge of the panel it opens, by less than a row of its pixels.
                let stuck = |x: &LayoutItem| x.id.starts_with("tab_") && i.rect.intersect(x.rect).height() < x.rect.height() * 0.15;
                let held: Vec<_> = items[n + 1..].iter().filter(|x| inside(x) || stuck(x)).map(|x| x.id.clone()).collect();
                if !held.is_empty() {
                    o["overlap_ok"] = held.into();
                }
            }
            if i.interactive {
                o["interactive"] = true.into();
            }
            if i.disabled {
                o["state"] = "disabled".into();
            }
            if i.optional {
                o["optional"] = true.into();
            }
            if i.urgent {
                o["urgent"] = true.into();
            }
            o
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({ "size": size, "screen": screen, "items": list }))
        .unwrap_or_default()
}
