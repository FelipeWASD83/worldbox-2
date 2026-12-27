//! Trade between villages.
//!
//! Whoever has a market pulls the trade: sets up the caravan, pays and brings back. Whoever sells needs only
//! a surplus and to be within reach: asking for a market on both sides kept the trade on paper.

use crate::balance as bal;
use crate::data::*;
use crate::events::Event;
use crate::systems::civilization::has_market;
use crate::world::{Village, World};

/// The price of one unit now, in gold.
pub fn price_of(w: &World, m: usize) -> f64 {
    MATERIAL_VALUE[m] * w.prices[m] as f64
}

fn nudge_price(w: &mut World, m: usize, times: f64) {
    w.prices[m] = bal::PRICE_MAX.min(bal::PRICE_MIN.max(w.prices[m] as f64 * times)) as f32;
}

fn has_bank(v: &Village) -> bool {
    v.buildings[building::BANK] > 0
}

pub fn run(w: &mut World) {
    let sellers: Vec<usize> = w.villages.iter().filter(|v| v.active).map(|v| v.id).collect();
    // the prices move even in a world without a market: a famine makes food dear with or without caravans
    adjust_prices(w, &sellers);
    pay_interest(w, &sellers);

    let traders: Vec<usize> = sellers.iter().copied().filter(|v| has_market(&w.villages[*v])).collect();
    // First each market drains its surplus out of the map: without this source nobody would have gold for the
    // first purchase.
    for &v in &traders {
        sell_abroad(w, v);
    }
    for &buyer in &traders {
        let Some(m) = what_to_buy(&w.villages[buyer]) else { continue };
        let Some(seller) = find_seller(w, buyer, m, &sellers) else { continue };
        deal(w, buyer, seller, m);
    }
}

/// Each price walks toward what the world asks: villages below the comfortable minimum against villages with a
/// lot to spare. Only a fraction of the way, or there would be no trend to read.
fn adjust_prices(w: &mut World, villages: &[usize]) {
    for m in (0..MATERIAL_COUNT).filter(|m| *m != material::GOLD) {
        let mut demand = 0;
        let mut supply = 0;
        for &v in villages {
            let v = &w.villages[v];
            let spare = v.stock[m] - need(v, m);
            if spare < 0.0 && need(v, m) > 0.0 {
                demand += 1;
            } else if spare >= bal::TRADE_LOT {
                supply += 1;
            }
        }
        let target = ((demand + 1) as f64 / (supply + 1) as f64).sqrt();
        let target = bal::PRICE_MAX.min(bal::PRICE_MIN.max(target));
        let now = w.prices[m] as f64;
        w.prices[m] = (now + (target - now) * bal::PRICE_TIDE) as f32;
    }
}

/// The bank yields: on the gold of the village that has one, and on the treasury of its realm.
fn pay_interest(w: &mut World, villages: &[usize]) {
    let mut realms: Vec<i32> = Vec::new();
    for &v in villages {
        let v = &mut w.villages[v];
        if !has_bank(v) {
            continue;
        }
        if !realms.contains(&v.realm) {
            realms.push(v.realm);
        }
        v.stock[material::GOLD] = v.gold_cap.min(v.stock[material::GOLD] * (1.0 + bal::BANK_INTEREST));
    }
    for r in realms {
        if let Some(r) = usize::try_from(r).ok().and_then(|r| w.realms.get_mut(r)).filter(|r| r.active) {
            r.treasury *= 1.0 + bal::TREASURY_INTEREST;
        }
    }
}

fn sell_abroad(w: &mut World, village: usize) {
    for m in (0..MATERIAL_COUNT).filter(|m| *m != material::GOLD) {
        let price = price_of(w, m);
        let v = &mut w.villages[village];
        let spare = v.stock[m] - need(v, m) * bal::EXPORT_SLACK;
        if spare < bal::TRADE_LOT {
            continue;
        }
        let lot = spare.min(bal::TRADE_LOT * 2.0);
        v.stock[m] -= lot;
        v.stock[material::GOLD] = v.gold_cap.min(v.stock[material::GOLD] + lot * price * bal::EXPORT_PRICE);
        // goods leaving in heaps bring their price down
        nudge_price(w, m, bal::PRICE_DOWN_PER_EXPORT);
    }
}

/// The material the village misses the most and would pay for.
fn what_to_buy(v: &Village) -> Option<usize> {
    if v.stock[material::GOLD] < 6.0 {
        return None;
    }
    let mut worst = None;
    let mut least = f64::INFINITY;
    for m in (0..MATERIAL_COUNT).filter(|m| *m != material::GOLD) {
        let spare = v.stock[m] - need(v, m);
        if spare < 0.0 && spare < least {
            least = spare;
            worst = Some(m);
        }
    }
    worst
}

/// How much of that material the village takes as the comfortable minimum.
fn need(v: &Village, m: usize) -> f64 {
    let people = v.population.max(1) as f64;
    match m {
        material::FOOD => people * 10.0 + 40.0,
        material::WOOD => people * 5.0 + 30.0,
        material::STONE => people * 3.0 + 20.0,
        material::IRON => people * 2.0 + 14.0,
        material::COAL => people * 1.5 + 10.0,
        _ => 0.0,
    }
}

/// The nearest friendly village with a surplus of what is wanted.
fn find_seller(w: &World, buyer: usize, m: usize, candidates: &[usize]) -> Option<usize> {
    let b = &w.villages[buyer];
    let mut best = None;
    let mut best_d = bal::TRADE_RANGE * bal::TRADE_RANGE;
    for &id in candidates {
        let v = &w.villages[id];
        if id == buyer || !can_trade(w, b, v) || v.stock[m] - need(v, m) * SELLER_KEEPS < bal::TRADE_LOT {
            continue;
        }
        let (dx, dy) = ((v.x - b.x) as f64, (v.y - b.y) as f64);
        let d = dx * dx + dy * dy;
        if d < best_d {
            best_d = d;
            best = Some(id);
        }
    }
    best
}

/// How much of its comfortable minimum a village keeps when somebody is paying.
const SELLER_KEEPS: f64 = 0.7;

/// Same realm, or two realms that know and tolerate each other.
fn can_trade(w: &World, a: &Village, b: &Village) -> bool {
    a.realm == b.realm
        || w.knows(a.realm, b.realm)
            && !w.at_war(a.realm, b.realm)
            && (w.allied(a.realm, b.realm) || w.relation(a.realm, b.realm) >= bal::TRADE_RELATION)
}

fn deal(w: &mut World, buyer: usize, seller: usize, m: usize) {
    let lot = bal::TRADE_LOT;
    // whoever has a bank buys on credit, and the seller takes less for it
    let margin = if has_bank(&w.villages[buyer]) { bal::BANK_MARGIN } else { bal::TRADE_MARGIN };
    let price = lot * price_of(w, m) * margin;
    if w.villages[buyer].stock[material::GOLD] < price {
        return;
    }
    w.villages[buyer].stock[material::GOLD] -= price;
    let v = &mut w.villages[seller];
    v.stock[material::GOLD] = v.gold_cap.min(v.stock[material::GOLD] + price);
    // each deal is demand that came true: the next one is a bit dearer
    nudge_price(w, m, bal::PRICE_UP_PER_DEAL);
    let v = &mut w.villages[seller];
    v.stock[m] -= lot;
    v.morale = 100f64.min(v.morale + 0.3);
    let theirs = v.realm;
    let v = &mut w.villages[buyer];
    v.stock[m] = v.stock_cap.min(v.stock[m] + lot);
    v.morale = 100f64.min(v.morale + 0.3);
    let mine = v.realm;
    if mine != theirs {
        w.change_relation(mine, theirs, bal::FRIENDSHIP_PER_DEAL);
    }
    w.emit(Event::Trade { from: seller, to: buyer, material: m, amount: lot, price });
}
