use egui::{Rect, Vec2};

use crate::input::Action;

/// Something of the current screen that can receive the focus.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub rect: Rect,
    /// Part of the screen where the item may show: the window of its list.
    pub clip: Rect,
    /// Left and right change its value instead of moving the focus.
    pub takes_horizontal: bool,
    pub disabled: Option<String>,
    pub tip: String,
    /// Leaves the screen, so that the mouse has a way back too.
    pub is_back: bool,
    /// Reached by its own button, such as tabs and prompts, never by the arrows.
    pub shortcut: Option<Action>,
    /// Drawn as the focused one in this frame.
    pub lit: bool,
}

fn gap(a0: f32, a1: f32, b0: f32, b1: f32) -> f32 {
    (b0 - a1).max(a0 - b1).max(0.0)
}

/// The neighbour in a direction, by geometry. Lists wrap around; grids do not.
pub fn neighbour<'a>(items: &'a [Item], from: &Rect, id: &str, dir: Action) -> Option<&'a Item> {
    let v = match dir {
        Action::Up => Vec2::UP,
        Action::Down => Vec2::DOWN,
        Action::Left => Vec2::LEFT,
        Action::Right => Vec2::RIGHT,
        _ => return None,
    };
    let across = |r: &Rect| {
        if v.x == 0.0 {
            gap(from.left(), from.right(), r.left(), r.right())
        } else {
            gap(from.top(), from.bottom(), r.top(), r.bottom())
        }
    };
    let along = |r: &Rect| (r.center() - from.center()).dot(v);
    let others = || items.iter().filter(|i| i.id != id && i.shortcut.is_none());
    let ahead = others()
        .filter(|i| along(&i.rect) > 1.0)
        // Beside it, not ahead: overlapping rows do not count as down.
        .filter(|i| {
            if v.x == 0.0 {
                gap(from.top(), from.bottom(), i.rect.top(), i.rect.bottom()) > 0.0
                    || along(&i.rect) > from.height().min(i.rect.height()) * 0.5
            } else {
                gap(from.left(), from.right(), i.rect.left(), i.rect.right()) > 0.0 || across(&i.rect) == 0.0
            }
        })
        .min_by(|a, b| {
            let cost = |r: &Rect| {
                let drift = if v.x == 0.0 { r.center().x - from.center().x } else { r.center().y - from.center().y };
                along(r) + 3.0 * across(r) + 0.05 * drift.abs()
            };
            cost(&a.rect).total_cmp(&cost(&b.rect))
        });
    if ahead.is_some() || v.x != 0.0 {
        return ahead;
    }
    let in_grid = others().any(|i| gap(from.top(), from.bottom(), i.rect.top(), i.rect.bottom()) == 0.0);
    if in_grid {
        return None;
    }
    others().filter(|i| across(&i.rect) == 0.0).min_by(|a, b| along(&a.rect).total_cmp(&along(&b.rect)))
}

/// Where the focus goes when its item is gone: the closest one, not the first.
pub fn closest<'a>(items: &'a [Item], to: &Rect) -> Option<&'a Item> {
    items
        .iter()
        .filter(|i| i.shortcut.is_none())
        .min_by(|a, b| a.rect.center().distance(to.center()).total_cmp(&b.rect.center().distance(to.center())))
}
