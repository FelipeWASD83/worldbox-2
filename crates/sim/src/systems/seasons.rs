//! The four seasons.
//!
//! The season is only where the tick falls inside the year: nothing is kept. The winter snow is computed, not
//! painted: a tile is under snow when its temperature is below the snow line of the moment, and the line goes
//! up and down along the year. No biome is changed.

use crate::balance as bal;
use crate::data::*;
use crate::grid::CHUNK;
use crate::js;
use crate::world::World;

pub const SPRING: usize = 0;
pub const SUMMER: usize = 1;
pub const AUTUMN: usize = 2;
pub const WINTER: usize = 3;

/// Where the tick falls in the year, 0 to 1.
pub fn phase_of_year(tick: i64) -> f64 {
    (tick % TICKS_PER_YEAR) as f64 / TICKS_PER_YEAR as f64
}

pub fn season_of(tick: i64) -> usize {
    (phase_of_year(tick) * 4.0).floor().min(3.0) as usize
}

/// 0 at midsummer, 1 at midwinter. A curve and not a step, or the map would blink white four times a minute.
pub fn cold_of_year(tick: i64) -> f64 {
    (1.0 + js::cos(2.0 * std::f64::consts::PI * (phase_of_year(tick) - 0.875))) / 2.0
}

/// The temperature below which the ground is under snow now. In steps, since each one redraws a band of the
/// map. Only the cold half of the year moves it, and the rounding is over the climb: rounding the whole line
/// painted a strip of tundra white in the middle of summer.
pub fn snow_line(tick: i64) -> f64 {
    let climb = 0f64.max(cold_of_year(tick) - 0.5) * 2.0;
    bal::SNOW_TEMPERATURE + js::round((bal::WINTER_SNOW * climb) / bal::SNOW_STEP) * bal::SNOW_STEP
}

/// Factor of the present season in one of the `SEASON_*` tables.
pub fn by_season(tick: i64, table: &[f64; 4]) -> f64 {
    table[season_of(tick)]
}

/// Is the tile under the seasonal snow? Water and what is always white do not count.
#[inline]
pub fn snowed(w: &World, i: usize) -> bool {
    let g = &w.grid;
    under_snow(w.snow_line, g.temp[i], g.biome[i])
}

#[inline]
pub(crate) fn under_snow(snow_line: f64, temp: u8, b: u8) -> bool {
    let (temp, b) = (temp as f64, b as usize);
    temp < snow_line
        && temp >= bal::SNOW_TEMPERATURE
        && BIOME_WATER[b] != 1
        && !matches!(b, biome::SNOW | biome::ICE | biome::PEAK | biome::LAVA)
}

/// Moves the snow line and tells the renderer where the ground changed: only the chunks with a tile between
/// the old line and the new one.
pub fn run(w: &mut World) {
    let new = snow_line(w.tick);
    let old = w.snow_line;
    if new == old {
        return;
    }
    w.snow_line = new;
    if old < 0.0 {
        w.grid.mark_all_dirty();
        return;
    }
    let lo = bal::SNOW_TEMPERATURE.max(new.min(old));
    let hi = new.max(old);
    if hi <= lo {
        return;
    }
    let g = &mut w.grid;
    for cy in 0..g.chunks_h {
        for cx in 0..g.chunks_w {
            let chunk = cy * g.chunks_w + cx;
            if g.dirty[chunk] != 0 {
                continue;
            }
            let (x0, x1) = (cx * CHUNK, g.width.min((cx + 1) * CHUNK));
            let found = (cy * CHUNK..g.height.min((cy + 1) * CHUNK)).any(|y| {
                g.temp[y * g.width + x0..y * g.width + x1].iter().any(|t| (lo..hi).contains(&(*t as f64)))
            });
            if found {
                g.dirty[chunk] = 1;
            }
        }
    }
    w.snow_version += 1;
}
