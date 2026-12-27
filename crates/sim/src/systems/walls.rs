//! The wall of a town: one line around it, with a gate to each side and towers at the gates and corners.

use crate::balance as bal;
use crate::data::*;
use crate::grid::Grid;
use crate::systems::urbanism::{lot_fits, raise};
use crate::world::{Village, World};

/// How much of each corner is cut.
const CUT: i32 = 6;

/// Distances from the plaza to the walls a village of that level may have, the inner one first. They run between two
/// rings of lots. A village too small has none.
fn distances(level: i32) -> &'static [i32] {
    match level {
        ..=2 => &[],
        3 | 4 => &[20],
        _ => &[20, 36],
    }
}

/// The tiles of the wall in order, from the south gate on, and whether each one is a tower.
fn line(v: &Village, r: i32) -> Vec<(i32, i32, bool)> {
    let mut side: Vec<(i32, i32)> = (0..=r - CUT).map(|x| (x, r)).collect();
    for k in 0..CUT {
        side.push((r - CUT + k, r - k - 1));
        side.push((r - CUT + k + 1, r - k - 1));
    }
    side.extend((1..r - CUT).rev().map(|y| (r, y)));
    let mut all = Vec::with_capacity(side.len() * 4);
    let mut turn = |f: fn(i32, i32) -> (i32, i32)| {
        for &(x, y) in &side {
            // the gates stay open: three tiles in the middle of each side
            if x < 2 || y < 2 {
                continue;
            }
            let tower = x == 2 || y == 2 || (x, y) == (r - CUT, r) || (x, y) == (r, r - CUT);
            let (x, y) = f(x, y);
            all.push((v.x + x, v.y + y, tower));
        }
    };
    turn(|x, y| (x, y));
    turn(|x, y| (y, -x));
    turn(|x, y| (-x, -y));
    turn(|x, y| (-y, x));
    all
}

/// The next piece still missing, wall or tower.
pub fn missing(g: &Grid, v: &Village, kind: usize) -> Option<usize> {
    let tower = kind == building::TOWER;
    distances(v.level).iter().find_map(|r| {
        line(v, *r).into_iter().find(|&(x, y, t)| t == tower && lot_fits(g, v.id, x, y, kind)).map(|(x, y, _)| g.idx(x, y))
    })
}

/// One work raises a whole stretch: tile by tile no town ever closed its wall.
pub fn extend(w: &mut World, village: usize, material: u8) {
    let knows_towers = w.realm_knows_tech(w.villages[village].realm, BD_TECH[building::TOWER] as i32);
    for _ in 1..bal::WALL_STRETCH {
        let Some(i) = missing(&w.grid, &w.villages[village], building::WALL) else { return };
        raise(w, village, i, building::WALL, material);
        // the towers go up with the stretch that reaches them
        let (x, y) = w.grid.xy(i);
        if knows_towers
            && let Some(t) = missing(&w.grid, &w.villages[village], building::TOWER)
            && (w.grid.xy(t).0 - x).abs() + (w.grid.xy(t).1 - y).abs() <= 2
        {
            raise(w, village, t, building::TOWER, material);
        }
    }
}
