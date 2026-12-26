//! Clouds crossing the world and what they drop: rain puts out fires and speeds up the vegetation, and where
//! it is cold the same cloud brings snow. A few dozen in the whole world, in a plain list.

use crate::balance as bal;
use crate::data::*;
use crate::js;
use crate::systems::seasons::by_season;
use crate::world::{Cloud, World};

pub fn run(w: &mut World) {
    move_clouds(w);
    sow_clouds(w);
    if w.tick % bal::RAIN_INTERVAL == 0 {
        precipitate(w);
    }
}

fn sow_clouds(w: &mut World) {
    let (width, height) = (w.grid.width as f64, w.grid.height as f64);
    let cap = 3f64.max(js::round((w.grid.total as f64 / 90000.0) * bal::CLOUDS_PER_90K_TILES));
    if w.clouds.len() as f64 >= cap || !w.rng.chance(bal::NEW_CLOUD_CHANCE) {
        return;
    }
    // It enters by the edge the wind blows from. Born in the middle it would pop up in front of the player.
    let (x, y);
    if w.wind_x.abs() > w.wind_y.abs() {
        x = if w.wind_x > 0.0 { -8.0 } else { width + 8.0 };
        y = w.rng.range(0.0, height);
    } else {
        x = w.rng.range(0.0, width);
        y = if w.wind_y > 0.0 { -8.0 } else { height + 8.0 };
    }
    let rains = w.rng.f() < bal::RAIN_CLOUD_CHANCE * by_season(w.tick, &bal::SEASON_RAIN);

    // The life is computed from the crossing, not drawn: with a fixed number the cloud died of old age near
    // the edge it came from.
    let speed = 0.001f64.max(js::hypot(w.wind_x, w.wind_y));
    let crossing = js::hypot(width, height) + 40.0;
    let life = (crossing / speed) * w.rng.range(1.05, 1.5);
    let [min, max] = bal::CLOUD_RADIUS;
    w.clouds.push(Cloud {
        x,
        y,
        radius: w.rng.range(min as f64, max as f64),
        vx: w.wind_x,
        vy: w.wind_y,
        kind: rains as u8,
        strength: 0.0,
        age: 0.0,
        life,
    });
}

fn move_clouds(w: &mut World) {
    if w.tick % bal::WIND_INTERVAL == 0 {
        // The wind turns. Adding noise to each axis and normalizing kept it stuck near where it was, and the
        // clouds always came in by the same edge.
        let angle = js::atan2(w.wind_y, w.wind_x) + w.rng.range(-bal::WIND_TURN, bal::WIND_TURN);
        w.wind_x = js::cos(angle) * bal::WIND_SPEED;
        w.wind_y = js::sin(angle) * bal::WIND_SPEED;
    }
    let (width, height) = (w.grid.width as f64, w.grid.height as f64);
    w.clouds.retain_mut(|n| {
        n.x += n.vx * 2.0;
        n.y += n.vy * 2.0;
        n.age += 2.0;
        // comes and goes softly, in proportion to its life
        let window = 160f64.max(n.life * 0.08);
        let coming = (n.age / window).min(1.0);
        let going = 0f64.max((n.life - n.age) / window).min(1.0);
        n.strength = coming.min(going);
        let away = n.x < -20.0 || n.y < -20.0 || n.x > width + 20.0 || n.y > height + 20.0;
        !(n.age >= n.life || away)
    });
}

/// Samples a few points under each cloud instead of sweeping the disk: repeated over the ticks it takes to
/// cross, the effect is the same.
fn precipitate(w: &mut World) {
    let World { grid: g, clouds, rng, flames, snow_line, .. } = w;
    let cold = bal::SNOW_TEMPERATURE.max(*snow_line);
    for n in clouds.iter_mut() {
        if n.kind == 0 || n.strength < 0.4 {
            continue;
        }
        for _ in 0..js::round(n.radius * 1.6) as i32 {
            let angle = rng.f() * std::f64::consts::PI * 2.0;
            let d = n.radius * rng.f().sqrt();
            let x = js::round(n.x + js::cos(angle) * d) as i32;
            let y = js::round(n.y + js::sin(angle) * d) as i32;
            if !g.inside(x, y) {
                continue;
            }
            let i = g.idx(x, y);
            if g.is_water(i) {
                continue;
            }
            // the same front that rains on the field snows when it reaches the hills
            if (g.temp[i] as f64) < cold {
                n.kind = 2;
                if !matches!(g.biome[i] as usize, biome::SNOW | biome::ICE | biome::PEAK) && rng.chance(0.02) {
                    g.vegetation[i] = g.vegetation[i].saturating_sub(6);
                    g.mark_dirty_at(i);
                }
                continue;
            }
            n.kind = 1;
            if g.fire[i] > 0 {
                g.fire[i] = 0;
                flames.remove(i);
                g.mark_dirty_at(i);
            }
            let before = g.vegetation[i];
            g.vegetation[i] = before.saturating_add(bal::GRASS_PER_RAIN as u8);
            if g.vegetation[i] >> 4 != before >> 4 {
                g.mark_dirty_at(i);
            }
        }
    }
}
