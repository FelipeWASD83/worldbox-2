//! The diplomatic fog: who knows that whom exists, and how the news travels.
//!
//! The knowledge walks inside a person. Someone sees a foreigner, or steps on ground with an owner, and keeps
//! the news. While they carry it, it is the only copy in the world: if they die on the way it dies with them.
//! Only when they get home alive do the two realms begin to exist for each other. Geography decides politics.

use crate::balance as bal;
use crate::data::*;
use crate::world::World;

/// How many slices the pool is split into between one run and the next.
const SLICES: i64 = 6;

pub fn run(w: &mut World) {
    let mut i = (w.tick / bal::CONTACT_INTERVAL % SLICES) as usize;
    let limit = w.creatures.limit();
    while i < limit {
        visit(w, i);
        i += SLICES as usize;
    }
}

fn visit(w: &mut World, i: usize) {
    let c = &w.creatures;
    let mine = c.realm[i] as i32;
    if c.alive[i] == 0 || SP_CIVILIZED[c.species[i] as usize] == 0 || w.active_realm(mine).is_none() {
        return;
    }
    let news = c.news[i];
    if news >= 0 {
        if w.active_realm(news as i32).is_none() {
            w.creatures.news[i] = -1; // that realm ended while the news was on its way
        } else if got_home(w, i) {
            w.introduce(mine, news as i32, i as i32);
            w.creatures.news[i] = -1;
        }
        return;
    }
    let seen = whom_they_saw(w, i, mine);
    if seen >= 0 && !w.knows(mine, seen) {
        w.creatures.news[i] = seen as i16;
    }
}

/// Near enough to the plaza to tell? The plaza and not the territory: that is where the rulers are.
fn got_home(w: &World, i: usize) -> bool {
    let c = &w.creatures;
    let Some(v) = w.active_village(c.village[i] as i32) else { return false };
    let dx = v.x as f64 - c.x[i] as f64;
    let dy = v.y as f64 - c.y[i] as f64;
    dx * dx + dy * dy <= bal::REPORT_DISTANCE * bal::REPORT_DISTANCE
}

/// The foreign realm this person just learned of, or -1. The ground under the feet first (it costs one read),
/// then anyone in sight.
fn whom_they_saw(w: &World, i: usize, mine: i32) -> i32 {
    let (c, g) = (&w.creatures, &w.grid);
    let (x, y) = c.tile(i);
    if g.inside(x, y) {
        let owner = g.territory[g.idx(x, y)] as i32;
        if owner != mine && w.active_realm(owner).is_some() {
            return owner;
        }
    }
    let sight = SP_SIGHT[c.species[i] as usize] as f64;
    let other = w.spatial.nearest(c, i, sight, |id| {
        let theirs = c.realm[id] as i32;
        SP_CIVILIZED[c.species[id] as usize] != 0 && theirs >= 0 && theirs != mine && !w.knows(mine, theirs)
    });
    other.map_or(-1, |o| c.realm[o] as i32)
}
