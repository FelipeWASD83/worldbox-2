//! Procedural names. Each people has its own syllables, so a dwarven realm does not sound elvish.

use super::{SPECIES, species};
use crate::rng::Rng;

struct Syllables {
    start: &'static [&'static str],
    middle: &'static [&'static str],
    end: &'static [&'static str],
    realm_titles: &'static [&'static str],
}

static HUMAN: Syllables = Syllables {
    start: &["Bel", "Cor", "Val", "Mar", "Ald", "Ser", "Ost", "Ven", "Bran", "Tor", "Ram", "Gal"],
    middle: &["a", "e", "i", "o", "an", "en", "or", "ar", "ir"],
    end: &["dor", "gard", "ne", "via", "stad", "mar", "lia", "ton", "ria", "burgo"],
    realm_titles: &["Reino de", "Coroa de", "Ducado de", "Domínio de"],
};
static ELF: Syllables = Syllables {
    start: &["Ael", "Lai", "Sil", "Thae", "Yl", "Nae", "Vae", "Eli", "Fae", "Cae"],
    middle: &["la", "ri", "the", "na", "lu", "sha", "wen", "ea"],
    end: &["riel", "thil", "wen", "dor", "las", "mir", "anor", "liel"],
    realm_titles: &["Bosque de", "Reino de", "Canto de", "Refúgio de"],
};
static DWARF: Syllables = Syllables {
    start: &["Kaz", "Dur", "Grim", "Bar", "Thor", "Nor", "Brod", "Ur", "Kald", "Gron"],
    middle: &["a", "u", "ok", "ar", "un", "ad"],
    end: &["dum", "grim", "heim", "stad", "rok", "bard", "delve", "forja"],
    realm_titles: &["Clã", "Fortaleza de", "Salões de", "Forja de"],
};
static ORC: Syllables = Syllables {
    start: &["Gor", "Uzg", "Mor", "Kra", "Zug", "Nak", "Brak", "Dro", "Sha", "Wur"],
    middle: &["ag", "uk", "or", "zh", "ar", "ug"],
    end: &["nak", "grod", "thar", "zul", "gash", "mor", "krul", "dun"],
    realm_titles: &["Horda", "Bando de", "Tribo", "Império de"],
};

/// A mixed people speaks the language of its first parent.
fn syllables(of: usize) -> &'static Syllables {
    let root = SPECIES[of].hybrid.map_or(of, |(first, _)| first);
    match root {
        species::ELF => &ELF,
        species::DWARF => &DWARF,
        species::ORC => &ORC,
        _ => &HUMAN,
    }
}

pub fn village(rng: &mut Rng, of: usize) -> String {
    let s = syllables(of);
    if rng.chance(0.45) {
        [*rng.pick(s.start), *rng.pick(s.end)].concat()
    } else {
        [*rng.pick(s.start), *rng.pick(s.middle), *rng.pick(s.end)].concat()
    }
}

/// Sounds like a collective surname, not like a realm.
pub fn clan(rng: &mut Rng, of: usize) -> String {
    let s = syllables(of);
    let root = [*rng.pick(s.start), *rng.pick(s.end)].concat();
    format!("{} {root}", rng.pick(&["Casa", "Clã", "Gente de", "Filhos de"]))
}

pub fn realm(rng: &mut Rng, of: usize) -> String {
    let title = *rng.pick(syllables(of).realm_titles);
    format!("{title} {}", village(rng, of))
}

/// The name of a creature comes from the world seed and its index in the pool: nothing is stored, and the
/// same person keeps the same name after a save is loaded.
pub fn creature(seed: &str, index: usize, of: usize) -> String {
    person(&mut Rng::from_text(&format!("{seed}:{index}")), of)
}

pub fn person(rng: &mut Rng, of: usize) -> String {
    let s = syllables(of);
    let (a, b, c) = (*rng.pick(s.start), *rng.pick(s.middle), *rng.pick(s.end));
    [a, b, &c[..c.len().min(3)]].concat()
}
