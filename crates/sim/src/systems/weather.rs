//! Clouds crossing the world and what they drop: rain puts out fires and speeds up the vegetation, and where
//! it is cold the same cloud brings snow. A few dozen in the whole world, in a plain list.

use crate::balance as bal;
use crate::data::*;
use crate::js;
use crate::rng::Rng;
use crate::systems::seasons::by_season;
use crate::world::{Cloud, World};

pub fn run(w: &mut World) {
    move_clouds(w);
    sow_clouds(w);
    if w.tick % bal::RAIN_INTERVAL == 0 {
        precipitate(w);
    }
}

/// How much bigger than on a medium map the clouds are: a planet gets fronts, not the same crumbs spread thin.
fn cloud_scale(w: &World) -> f64 {
    js::clamp((w.grid.total as f64 / 83000.0).sqrt().sqrt(), 1.0, 2.4)
}

/// How many clouds the sky of this world holds. The share of the ground they cover is the same in every size.
pub fn sky_cap(w: &World) -> usize {
    let k = cloud_scale(w);
    4f64.max(js::round(w.grid.total as f64 / 90000.0 * bal::CLOUDS_PER_90K_TILES / (k * k))) as usize
}

/// A front: a few clouds of one kind, close to each other. `aged` starts them anywhere in their life.
fn new_front(rng: &mut Rng, clouds: &mut Vec<Cloud>, k: f64, (width, height): (f64, f64), wind: (f64, f64), wet: f64, room: usize, aged: bool) {
    // They are born over the whole map and open little by little. When they entered by the edge the wind blows from,
    // a big world had all of its clouds on two borders and none in the middle.
    let (cx, cy) = (rng.range(0.0, width), rng.range(0.0, height));
    let rains = rng.f() < wet;
    let [min, max] = bal::CLOUD_RADIUS.map(|r| r as f64 * k);
    for n in 0..(rng.int_range(1, 5) as usize).min(room) {
        let radius = rng.range(min, max);
        let (angle, far) = (rng.f() * std::f64::consts::PI * 2.0, if n == 0 { 0.0 } else { rng.range(0.7, 1.9) * max });
        let life = rng.range(bal::CLOUD_LIFE[0], bal::CLOUD_LIFE[1]);
        clouds.push(Cloud {
            x: js::clamp(cx + js::cos(angle) * far, 0.0, width),
            y: js::clamp(cy + js::sin(angle) * far * 0.6, 0.0, height),
            radius,
            vx: wind.0,
            vy: wind.1,
            kind: rains as u8,
            strength: 0.0,
            age: if aged { rng.range(0.0, life * 0.8) } else { 0.0 },
            life,
        });
    }
}

/// The sky of a world that was just made or opened: already full, with every cloud at its own age. It draws from numbers
/// of its own, so the clouds never change what comes out of a seed.
pub fn fill_sky(w: &mut World) {
    let mut rng = Rng::from_text(&format!("{}:nuvens:{}", w.seed, w.tick));
    let (cap, k) = (sky_cap(w), cloud_scale(w));
    let size = (w.grid.width as f64, w.grid.height as f64);
    let wet = bal::RAIN_CLOUD_CHANCE * by_season(w.tick, &bal::SEASON_RAIN);
    w.clouds.clear();
    while w.clouds.len() < cap {
        let room = cap - w.clouds.len();
        new_front(&mut rng, &mut w.clouds, k, size, (w.wind_x, w.wind_y), wet, room, true);
    }
}

fn sow_clouds(w: &mut World) {
    let cap = sky_cap(w);
    if w.clouds.len() >= cap || !w.rng.chance(bal::NEW_CLOUD_CHANCE) {
        return;
    }
    let (k, size) = (cloud_scale(w), (w.grid.width as f64, w.grid.height as f64));
    let wet = bal::RAIN_CLOUD_CHANCE * by_season(w.tick, &bal::SEASON_RAIN);
    let room = cap - w.clouds.len();
    new_front(&mut w.rng, &mut w.clouds, k, size, (w.wind_x, w.wind_y), wet, room, false);
}

fn move_clouds(w: &mut World) {
    if w.tick % bal::WIND_INTERVAL == 0 {
        // The wind turns. Adding noise to each axis and normalizing kept it stuck near where it was.
        let angle = js::atan2(w.wind_y, w.wind_x) + w.rng.range(-bal::WIND_TURN, bal::WIND_TURN);
        w.wind_x = js::cos(angle) * bal::WIND_SPEED;
        w.wind_y = js::sin(angle) * bal::WIND_SPEED;
    }
    let (width, height) = (w.grid.width as f64, w.grid.height as f64);
    let wind = (w.wind_x, w.wind_y);
    w.clouds.retain_mut(|n| {
        // it takes a while to follow a new wind
        n.vx += (wind.0 - n.vx) * 0.01;
        n.vy += (wind.1 - n.vy) * 0.01;
        n.x += n.vx * 2.0;
        n.y += n.vy * 2.0;
        n.age += 2.0;
        // comes and goes softly
        let window = bal::CLOUD_FADE;
        let coming = (n.age / window).min(1.0);
        let going = 0f64.max((n.life - n.age) / window).min(1.0);
        n.strength = coming.min(going);
        let far = n.radius + 4.0;
        let away = n.x < -far || n.y < -far || n.x > width + far || n.y > height + far;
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
