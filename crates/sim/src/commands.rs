//! The orders the player gives to the civilizations.
//!
//! The powers act on the world from outside; these talk to whoever is on the map. Nothing is done by force: an
//! order changes what the village wants and the simulation decides whether it works. Each one answers with a
//! `Reply` for the interface to put into words.

use crate::data::*;
use crate::events::Motive;
use crate::js;
use crate::systems::civilization::colonize_from;
use crate::systems::culture::try_rebel;
use crate::systems::knowledge::{learn, next_discovery};
use crate::world::World;

/// Values of `Village::focus`, positions in `FOCUSES`.
pub mod focus {
    pub const BALANCE: usize = 0;
    pub const FOOD: usize = 1;
    pub const ARMY: usize = 2;
    pub const WORKS: usize = 3;
}

pub const FOCUSES: [&str; 4] = ["equilibrio", "comida", "exercito", "obras"];

/// (id, rate). Few and named: what matters is choosing between rich people and a full treasury.
pub const TAXES: [(&str, f64); 5] =
    [("nenhum", 0.0), ("leve", 0.03), ("normal", 0.08), ("pesado", 0.18), ("brutal", 0.32)];

/// What to tell the player. The names in the text are those of whom the order was about.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Reply {
    TaxNone { village: usize },
    TaxSet { village: usize, percent: i32 },
    TaxHarsh { village: usize, percent: i32 },
    ColonyTooFew,
    ColonyNoSupplies,
    ColonyLeft,
    ColonyNoPlace,
    AidOtherRealm,
    AidSent,
    AidNothing,
    KnowsEverything { realm: usize },
    Discovered { realm: usize, tech: usize },
    RevoltNoRealm,
    RevoltOnlyVillage { realm: usize },
    RevoltCapital,
    RevoltNobody,
    /// `realm` is the one it left.
    RevoltRose { village: usize, realm: usize },
    RevoltFailed,
    AlreadyKnow,
    /// `realm` is the one now known.
    Revealed { realm: usize },
    HatredUnknown,
    HatredSown,
    AlreadyAtWar,
    WarDeclared,
    NotAtWar,
    PeaceSigned,
    AlreadyAllied,
    AllyAfterPeace,
    AllianceSigned,
    NotAllied,
    AllianceBroken,
}

impl Reply {
    /// Key of the text: `reply.<id>`.
    pub fn id(&self) -> &'static str {
        match self {
            Reply::TaxNone { .. } => "tax_none",
            Reply::TaxSet { .. } => "tax_set",
            Reply::TaxHarsh { .. } => "tax_harsh",
            Reply::ColonyTooFew => "colony_too_few",
            Reply::ColonyNoSupplies => "colony_no_supplies",
            Reply::ColonyLeft => "colony_left",
            Reply::ColonyNoPlace => "colony_no_place",
            Reply::AidOtherRealm => "aid_other_realm",
            Reply::AidSent => "aid_sent",
            Reply::AidNothing => "aid_nothing",
            Reply::KnowsEverything { .. } => "knows_everything",
            Reply::Discovered { .. } => "discovered",
            Reply::RevoltNoRealm => "revolt_no_realm",
            Reply::RevoltOnlyVillage { .. } => "revolt_only_village",
            Reply::RevoltCapital => "revolt_capital",
            Reply::RevoltNobody => "revolt_nobody",
            Reply::RevoltRose { .. } => "revolt_rose",
            Reply::RevoltFailed => "revolt_failed",
            Reply::AlreadyKnow => "already_know",
            Reply::Revealed { .. } => "revealed",
            Reply::HatredUnknown => "hatred_unknown",
            Reply::HatredSown => "hatred_sown",
            Reply::AlreadyAtWar => "already_at_war",
            Reply::WarDeclared => "war_declared",
            Reply::NotAtWar => "not_at_war",
            Reply::PeaceSigned => "peace_signed",
            Reply::AlreadyAllied => "already_allied",
            Reply::AllyAfterPeace => "ally_after_peace",
            Reply::AllianceSigned => "alliance_signed",
            Reply::NotAllied => "not_allied",
            Reply::AllianceBroken => "alliance_broken",
        }
    }
}

// ------------------------------------------------------------------------------ to a village

pub fn set_focus(w: &mut World, village: usize, focus: usize) {
    w.villages[village].focus = focus;
}

pub fn set_tax(w: &mut World, village: usize, rate: f64) -> Reply {
    w.villages[village].tax = rate;
    let percent = js::round(rate * 100.0) as i32;
    if rate == 0.0 {
        Reply::TaxNone { village }
    } else if rate >= 0.3 {
        Reply::TaxHarsh { village, percent }
    } else {
        Reply::TaxSet { village, percent }
    }
}

/// Sends settlers now, without waiting for the draw of the system.
pub fn order_colonize(w: &mut World, village: usize) -> Reply {
    let v = &w.villages[village];
    if v.population < 6 {
        return Reply::ColonyTooFew;
    }
    if v.stock[material::FOOD] < 60.0 || v.stock[material::WOOD] < 30.0 {
        return Reply::ColonyNoSupplies;
    }
    let count = |w: &World| w.villages.iter().filter(|v| v.active).count();
    let before = count(w);
    colonize_from(w, village);
    if count(w) > before { Reply::ColonyLeft } else { Reply::ColonyNoPlace }
}

/// Moves half of the stock to another village of the same realm.
pub fn order_aid(w: &mut World, from: usize, to: usize) -> Reply {
    if w.villages[from].realm != w.villages[to].realm {
        return Reply::AidOtherRealm;
    }
    let mut any = false;
    for m in 0..MATERIAL_COUNT {
        let half = w.villages[from].stock[m] / 2.0;
        if half < 5.0 {
            continue;
        }
        w.villages[from].stock[m] -= half;
        let v = &mut w.villages[to];
        v.stock[m] = v.cap_of(m).min(v.stock[m] + half);
        any = true;
    }
    if any { Reply::AidSent } else { Reply::AidNothing }
}

/// Orders the village to rise against its own realm, now.
pub fn order_rebellion(w: &mut World, village: usize) -> Reply {
    let v = &w.villages[village];
    let Some(r) = w.active_realm(v.realm) else { return Reply::RevoltNoRealm };
    let realm = r.id;
    if r.villages.len() < 2 {
        return Reply::RevoltOnlyVillage { realm };
    }
    if r.capital == village as i32 {
        return Reply::RevoltCapital;
    }
    if v.population < 2 {
        return Reply::RevoltNobody;
    }
    if try_rebel(w, village, true) { Reply::RevoltRose { village, realm } } else { Reply::RevoltFailed }
}

// ------------------------------------------------------------------------------ to a realm

/// Teaches the realm the next thing it was about to discover: the player hurries, does not divert.
pub fn order_research(w: &mut World, realm: usize) -> Reply {
    let Some(tech) = next_discovery(&w.realms[realm]) else { return Reply::KnowsEverything { realm } };
    learn(w, realm, tech);
    Reply::Discovered { realm, tech }
}

/// Realms this one may have relations with now: the active ones it knows.
pub fn diplomatic_neighbors(w: &World, realm: usize) -> impl Iterator<Item = usize> + '_ {
    others(w, realm).filter(move |r| w.knows(realm as i32, *r as i32))
}

/// Realms on the map this one does not know exist.
pub fn strangers(w: &World, realm: usize) -> impl Iterator<Item = usize> + '_ {
    others(w, realm).filter(move |r| !w.knows(realm as i32, *r as i32))
}

fn others(w: &World, realm: usize) -> impl Iterator<Item = usize> + '_ {
    w.realms.iter().filter(move |r| r.active && r.id != realm).map(|r| r.id)
}

/// Introduces two realms by decree.
pub fn order_reveal(w: &mut World, a: usize, b: usize) -> Reply {
    if w.knows(a as i32, b as i32) {
        return Reply::AlreadyKnow;
    }
    w.introduce(a as i32, b as i32, -1);
    Reply::Revealed { realm: b }
}

/// Plants hatred: brings the relation down and leaves a grudge on both sides.
pub fn order_hatred(w: &mut World, a: usize, b: usize) -> Reply {
    let (a, b) = (a as i32, b as i32);
    if !w.knows(a, b) {
        return Reply::HatredUnknown;
    }
    w.change_relation(a, b, -55.0);
    w.add_grudge(a, b, 35.0);
    w.add_grudge(b, a, 35.0);
    Reply::HatredSown
}

pub fn order_war(w: &mut World, a: usize, b: usize) -> Reply {
    if w.at_war(a as i32, b as i32) {
        return Reply::AlreadyAtWar;
    }
    w.declare_war(a as i32, b as i32, Motive::WillOfAGod);
    Reply::WarDeclared
}

pub fn order_peace(w: &mut World, a: usize, b: usize) -> Reply {
    if !w.at_war(a as i32, b as i32) {
        return Reply::NotAtWar;
    }
    w.make_peace(a as i32, b as i32);
    Reply::PeaceSigned
}

pub fn order_alliance(w: &mut World, a: usize, b: usize) -> Reply {
    let (a, b) = (a as i32, b as i32);
    if w.allied(a, b) {
        return Reply::AlreadyAllied;
    }
    if w.at_war(a, b) {
        return Reply::AllyAfterPeace;
    }
    w.sign_alliance(a, b);
    Reply::AllianceSigned
}

pub fn order_break(w: &mut World, a: usize, b: usize) -> Reply {
    if !w.allied(a as i32, b as i32) {
        return Reply::NotAllied;
    }
    w.break_alliance(a as i32, b as i32);
    Reply::AllianceBroken
}
