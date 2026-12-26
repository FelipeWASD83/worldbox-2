//! How a village settles on the ground: works go to the lots of a grid anchored at the plaza, and each new
//! lot is linked to the center by a road.

use crate::balance as bal;
use crate::data::*;
use crate::grid::Grid;
use crate::js;
use crate::rng::Rng;
use crate::world::{Village, World};

/// Side of the lot, in tiles. What is left between lots becomes street and yard.
const LOT: i32 = 4;
/// Distance between lots. Six tiles of slack looks too much and is not: with less, the roofs read as one
/// solid block. If lots run out, look at the territory before tightening this.
const STEP: i32 = LOT + 6;

/// How far what belongs to the village goes, in tiles. The only measure of the size of a village: with three
/// different radii there were houses out of the count and ghost buildings that never left the map.
pub fn village_reach(v: &Village) -> i32 {
    rings(v) * STEP + LOT + 2
}

/// Rings of lots around the plaza. They follow the territory, not the radius of the level: since the border
/// grows in free form the two are no longer the same.
pub fn rings(v: &Village) -> i32 {
    let by_territory = ((v.territory as f64).sqrt() / STEP as f64).ceil() as i32;
    2.max((v.radius as f64 / STEP as f64).ceil() as i32).max(by_territory)
}

fn footprint(kind: usize) -> (i32, i32) {
    (BD_FOOTPRINT[kind * 2] as i32, BD_FOOTPRINT[kind * 2 + 1] as i32)
}

/// Finds the free lot nearest to the plaza where the building fits: its top left tile.
pub fn find_lot(w: &mut World, village: usize, kind: usize) -> Option<usize> {
    let World { grid: g, villages, rng, .. } = w;
    let v = &villages[village];
    // the wall is the exception: it goes to the border of the territory, where a wall is good for something
    if kind == building::WALL || kind == building::TOWER {
        return find_on_border(g, rng, v, kind);
    }
    // Once there is a mill, farms are only its fields: with no room around any mill the farm is not built.
    // Letting it fall in a common lot undid the design little by little.
    if kind == building::FARM && !v.mill_tiles.is_empty() {
        return find_near_mill(g, rng, v);
    }
    // the mill goes to the middle of the farms that already exist
    if kind == building::WINDMILL
        && let Some(i) = find_amid_farms(g, rng, v)
    {
        return Some(i);
    }
    // the mine first looks for a lot that enters the rock
    if kind == building::MINE
        && let Some(i) = sweep_rings(g, rng, v, kind, true)
    {
        return Some(i);
    }
    sweep_rings(g, rng, v, kind, false)
}

fn lot_has_rock(g: &Grid, x: i32, y: i32, (width, depth): (i32, i32)) -> bool {
    (0..depth).any(|dy| (0..width).any(|dx| g.is_mountain(g.idx(x + dx, y + dy))))
}

/// The offsets a work tries inside one cell of the grid. The first gives the straight streets; the half steps
/// are the way out when the terrain, and not a building, is in the way.
const HALF_STEPS: [(i32, i32); 4] = [(0, 0), (3, 3), (3, 0), (0, 3)];

fn sweep_rings(g: &Grid, rng: &mut Rng, v: &Village, kind: usize, only_rock: bool) -> Option<usize> {
    let size = footprint(kind);
    for ring in 0..=rings(v) {
        let mut cells = ring_cells(ring);
        // drawn order, so villages do not always grow to the same side
        rng.shuffle(&mut cells);
        for (cx, cy) in cells {
            for (ox, oy) in HALF_STEPS {
                let x = v.x + cx * STEP + ox - (size.0 >> 1);
                let y = v.y + cy * STEP + oy - (size.1 >> 1);
                match check_lot(g, v.id, x, y, kind) {
                    Lot::Fits => {
                        if !only_rock || lot_has_rock(g, x, y, size) {
                            return Some(g.idx(x, y));
                        }
                    }
                    // A cell is worth one work: refused because of a building, it is used up. Without this
                    // each cell got four houses and the wide step was good for nothing.
                    Lot::Built => break,
                    Lot::BadGround => {}
                }
            }
        }
    }
    None
}

/// A farm lot next to one of the mills, from near to far.
fn find_near_mill(g: &Grid, rng: &mut Rng, v: &Village) -> Option<usize> {
    let (width, depth) = footprint(building::FARM);
    for &i in &v.mill_tiles {
        if g.building[i] as usize != building::WINDMILL + 1 {
            continue;
        }
        let (mx, my) = g.xy(i);
        for ring in 1..=FIELD_RADIUS {
            let mut cells = ring_cells(ring);
            rng.shuffle(&mut cells);
            for (cx, cy) in cells {
                let (x, y) = (mx + cx * width, my + cy * depth);
                if lot_fits(g, v.id, x, y, building::FARM) {
                    return Some(g.idx(x, y));
                }
            }
        }
    }
    None
}

fn find_amid_farms(g: &Grid, rng: &mut Rng, v: &Village) -> Option<usize> {
    if v.buildings[building::FARM] == 0 {
        return None;
    }
    let reach = village_reach(v);
    let (mut sum_x, mut sum_y, mut n) = (0.0, 0.0, 0.0);
    for y in (v.y - reach).max(0)..=(v.y + reach).min(g.height as i32 - 1) {
        for x in (v.x - reach).max(0)..=(v.x + reach).min(g.width as i32 - 1) {
            let i = g.idx(x, y);
            if g.building[i] as usize != building::FARM + 1 || g.village[i] as i32 != v.id as i32 {
                continue;
            }
            sum_x += x as f64;
            sum_y += y as f64;
            n += 1.0;
        }
    }
    if n == 0.0 {
        return None;
    }
    let (cx, cy) = (js::round(sum_x / n) as i32, js::round(sum_y / n) as i32);
    for ring in 0..=FIELD_RADIUS + 1 {
        let mut cells = ring_cells(ring);
        rng.shuffle(&mut cells);
        for (dx, dy) in cells {
            let (x, y) = (cx + dx * 2, cy + dy * 2);
            if lot_fits(g, v.id, x, y, building::WINDMILL) {
                return Some(g.idx(x, y));
            }
        }
    }
    None
}

/// Rings of fields around a mill: large enough to read as a plantation from afar.
const FIELD_RADIUS: i32 = 3;

/// The cells of a square ring around the origin. The corners come twice, as they always did.
fn ring_cells(ring: i32) -> Vec<(i32, i32)> {
    if ring == 0 {
        return vec![(0, 0)];
    }
    (-ring..=ring).flat_map(|d| [(d, -ring), (d, ring), (-ring, d), (ring, d)]).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    Fits,
    /// Refused by the terrain.
    BadGround,
    /// Refused because there is a building there or right next to it.
    Built,
}

pub fn lot_fits(g: &Grid, village: usize, x: i32, y: i32, kind: usize) -> bool {
    check_lot(g, village, x, y, kind) == Lot::Fits
}

/// Is the lot good for that building? The same rules for the village and for the hand of the player.
pub fn check_lot(g: &Grid, village: usize, x: i32, y: i32, kind: usize) -> Lot {
    let (width, depth) = footprint(kind);
    if x < 0 || y < 0 || x + width > g.width as i32 || y + depth > g.height as i32 {
        return Lot::BadGround;
    }
    let on_rock = BD_MOUNTAIN[kind] == 1;
    let pier = BD_NEEDS_WATER[kind] == 1;
    if pier && !has_mooring(g, x, y, width, depth) {
        return Lot::BadGround;
    }

    // The pier goes over the water, and that is what makes it fit: a rectangle all on land, by the sea and
    // aligned to the lots almost does not exist on a jagged coast.
    let (mut land, mut water) = (0, 0);
    for dy in 0..depth {
        for dx in 0..width {
            let i = g.idx(x + dx, y + dy);
            if !g.is_land(i) {
                if !pier || g.biome[i] as usize == biome::RIVER {
                    return Lot::BadGround;
                }
                water += 1;
                continue;
            }
            land += 1;
            // only the mine goes up on rock
            if g.is_mountain(i) && !on_rock || g.fire[i] > 0 {
                return Lot::BadGround;
            }
            if g.building[i] != 0 || g.occupancy[i] != -1 {
                return Lot::Built;
            }
            if !on_rock && BIOME_HABITABLE[g.biome[i] as usize] <= 0.0 {
                return Lot::BadGround;
            }
            // Only inside its own territory: owning comes first, building after. Trees and ore do not veto:
            // the woods are cut, the stone is pulled out and both go to the stock.
            if g.village[i] as i32 != village as i32 {
                return Lot::BadGround;
            }
        }
    }
    if pier && (land < 2 || water < 2) {
        return Lot::BadGround;
    }

    // a free strip around, or the village becomes one block of roof with no yard
    for (bx, by) in around_lot(x, y, width, depth) {
        if !g.inside(bx, by) {
            continue;
        }
        let i = g.idx(bx, by);
        if g.building[i] != 0 || g.occupancy[i] != -1 {
            return Lot::Built;
        }
    }
    Lot::Fits
}

/// The tiles right around a lot, row by row.
pub fn around_lot(x: i32, y: i32, width: i32, depth: i32) -> impl Iterator<Item = (i32, i32)> {
    (-1..=depth).flat_map(move |dy| {
        (-1..=width)
            .filter(move |dx| !(*dx >= 0 && *dx < width && dy >= 0 && dy < depth))
            .map(move |dx| (x + dx, y + dy))
    })
}

/// Sea or lake against this lot, with room for a boat? Three tiles, or the port was planted by a puddle.
fn has_mooring(g: &Grid, x: i32, y: i32, width: i32, depth: i32) -> bool {
    around_lot(x, y, width, depth)
        .filter(|(bx, by)| g.inside(*bx, *by))
        .filter(|(bx, by)| {
            let i = g.idx(*bx, *by);
            g.is_water(i) && g.biome[i] as usize != biome::RIVER
        })
        .nth(2)
        .is_some()
}

fn find_on_border(g: &Grid, rng: &mut Rng, v: &Village, kind: usize) -> Option<usize> {
    for _ in 0..40 {
        let angle = rng.f() * std::f64::consts::PI * 2.0;
        let d = v.radius as f64 * rng.range(0.82, 1.0);
        let x = js::round(v.x as f64 + js::cos(angle) * d) as i32;
        let y = js::round(v.y as f64 + js::sin(angle) * d) as i32;
        if lot_fits(g, v.id, x, y, kind) {
            return Some(g.idx(x, y));
        }
    }
    None
}

/// Links a point to the plaza with an L-shaped road. As the lots share one grid, the stretches meet and make
/// real streets.
pub fn link_to_center(g: &mut Grid, center: (i32, i32), x: i32, y: i32) {
    let x_first = (x + y) & 1 == 0;
    let (mut cx, mut cy) = (x, y);
    pave(g, cx, cy);
    for along_x in [x_first, !x_first] {
        if along_x {
            while cx != center.0 {
                cx += (center.0 - cx).signum();
                pave(g, cx, cy);
            }
        } else {
            while cy != center.1 {
                cy += (center.1 - cy).signum();
                pave(g, cx, cy);
            }
        }
    }
}

/// Lays road on a tile, if possible. It goes around the trees instead of cutting them: when it did cut, the
/// village ended up surrounded by bare ground and without wood.
pub fn pave(g: &mut Grid, x: i32, y: i32) {
    if !g.inside(x, y) {
        return;
    }
    let i = g.idx(x, y);
    if g.is_water(i) || g.is_mountain(i) || g.road[i] == 1 || g.resource[i] != 0 {
        return;
    }
    // a street does not go through a house
    if g.building[i] != 0 || g.occupancy[i] != -1 {
        return;
    }
    g.road[i] = 1;
    g.vegetation[i] = 0;
    g.mark_dirty(x, y);
}

/// Sows farms around a building that asks for it (today, the mill).
pub fn sow_around(w: &mut World, village: usize, anchor: usize, radius: i32) {
    let (ax, ay) = w.grid.xy(anchor);
    let (width, depth) = footprint(building::FARM);
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx.abs() + dy.abs() < 2 {
                continue; // leaves the foot of the mill free
            }
            let (x, y) = (ax + dx * width, ay + dy * depth);
            if lot_fits(&w.grid, village, x, y, building::FARM) && w.rng.chance(0.65) {
                raise(w, village, w.grid.idx(x, y), building::FARM, 0);
            }
        }
    }
}

/// Puts a building on the map: marks the anchor, takes the area and hands the ground to the village. Charges
/// nothing.
pub fn raise(w: &mut World, village: usize, anchor: usize, kind: usize, material: u8) {
    let World { grid: g, villages, .. } = w;
    let (width, depth) = footprint(kind);
    let (ax, ay) = g.xy(anchor);
    let (species, realm) = (villages[village].species, villages[village].realm);

    g.building[anchor] = kind as u8 + 1;
    // What it is made of and who made it. Never recomputed: the straw house of the tribe is still straw after
    // the realm discovers stonecutting, and that mix tells the story of the village.
    g.finish[anchor] = pack_finish(material, species);
    g.occupy(anchor, width, depth);
    for dy in 0..depth {
        for dx in 0..width {
            let i = g.idx(ax + dx, ay + dy);
            let r = g.resource[i] as usize;
            if r != 0 {
                // clearing the lot pays: the wood and the stone go to the stock
                let v = &mut villages[village];
                let m = RES_MATERIAL[r - 1];
                v.stock[m] = v.stock_cap.min(v.stock[m] + g.resource_amount[i] as f64 * 0.5);
                g.clear_resource(i);
            }
            // Building takes ground too, and it counts as territory. Without it the limit that should force
            // new villages held nothing.
            if g.village[i] as i32 != village as i32 {
                if let Some(loser) = usize::try_from(g.village[i]).ok().and_then(|o| villages.get_mut(o))
                    && loser.active
                {
                    loser.territory = (loser.territory - 1).max(0);
                }
                villages[village].territory += 1;
            }
            g.village[i] = village as i16;
            g.territory[i] = realm as i16;
            g.vegetation[i] = 0;
            g.road[i] = 0;
        }
    }
    g.mark_dirty(ax, ay);
}

/// Takes a building off the map and gives the ground back.
pub fn knock_down(g: &mut Grid, anchor: usize, leave_ruin: bool) {
    if g.building[anchor] == 0 {
        return;
    }
    let kind = g.building[anchor] as usize - 1;
    // a feature of the terrain does not come down
    if BD_NATURAL[kind] == 1 {
        return;
    }
    let (width, depth) = footprint(kind);
    g.vacate(anchor, width, depth);
    g.building[anchor] = if leave_ruin && kind != building::RUIN { building::RUIN as u8 + 1 } else { 0 };
    if g.building[anchor] != 0 {
        let (width, depth) = footprint(building::RUIN);
        g.occupy(anchor, width, depth);
    }
    g.mark_dirty_at(anchor);
}

/// The anchor tile of the building that covers this tile.
pub fn building_anchor(g: &Grid, i: usize) -> Option<usize> {
    if g.building[i] != 0 {
        return Some(i);
    }
    let owner = usize::try_from(g.occupancy[i]).ok()?;
    (g.building[owner] != 0).then_some(owner)
}

/// Works per village radius table, kept here so `balance` stays plain numbers.
pub fn radius_of_level(level: i32) -> i32 {
    bal::LEVEL_RADIUS[(level as usize).min(bal::LEVEL_RADIUS.len() - 1)]
}
