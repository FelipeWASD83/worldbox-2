//! Sentences made in the thread of the simulation, which does not know the language. The screen turns them into
//! text when it draws them.

use game_ui_kit::{Lang, Texts};

#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    /// A name, equal in every language.
    Raw(String),
    Key(String),
    Num(f64, u8),
    /// A sentence with holes such as `{realm}`.
    Fill(String, Vec<(&'static str, Word)>),
    /// Separated by commas.
    List(Vec<Word>),
    /// One after the other, with a space.
    Join(Vec<Word>),
}

pub fn raw(s: impl Into<String>) -> Word {
    Word::Raw(s.into())
}

pub fn key(s: impl Into<String>) -> Word {
    Word::Key(s.into())
}

pub fn num(n: impl Into<f64>) -> Word {
    Word::Num(n.into(), 0)
}

pub fn fill(k: impl Into<String>, holes: Vec<(&'static str, Word)>) -> Word {
    Word::Fill(k.into(), holes)
}

/// 1.284 in Portuguese and 1,284 in English.
pub fn number(lang: Lang, n: f64, places: u8) -> String {
    let text = format!("{:.*}", places as usize, n.abs());
    let (whole, rest) = text.split_once('.').unwrap_or((&text, ""));
    let (group, point) = if lang == Lang::Pt { ('.', ',') } else { (',', '.') };
    let mut out = String::new();
    if n < 0.0 && text.bytes().any(|b| (b'1'..=b'9').contains(&b)) {
        out.push('-');
    }
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(group);
        }
        out.push(c);
    }
    if !rest.is_empty() {
        out.push(point);
        out.push_str(rest);
    }
    out
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

impl Word {
    pub fn say(&self, t: &Texts) -> String {
        let all = |list: &[Word], between: &str| list.iter().map(|w| w.say(t)).collect::<Vec<_>>().join(between);
        match self {
            Word::Raw(s) => s.clone(),
            Word::Key(k) => t.get(k),
            Word::Num(n, places) => number(t.lang, *n, *places),
            Word::Fill(k, holes) => holes.iter().fold(t.get(k), |s, (name, w)| s.replace(&format!("{{{name}}}"), &w.say(t))),
            Word::List(list) => all(list, ", "),
            Word::Join(list) => all(list, " "),
        }
    }

    /// The same, starting with a capital letter.
    pub fn start(&self, t: &Texts) -> String {
        capital(&self.say(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(number(Lang::Pt, 1284.0, 0), "1.284");
        assert_eq!(number(Lang::En, 1_234_567.0, 0), "1,234,567");
        assert_eq!(number(Lang::Pt, 0.352, 2), "0,35");
        assert_eq!(number(Lang::Pt, -0.2, 0), "0");
        assert_eq!(number(Lang::Pt, -12.0, 0), "-12");
    }

    #[test]
    fn holes_are_filled_in_the_language() {
        let mut t = Texts::parse("war\t{a} atacou {b}\t{a} attacked {b}\nx.elf\telfo\telf");
        let w = fill("war", vec![("a", raw("Kar")), ("b", key("x.elf"))]);
        assert_eq!(w.say(&t), "Kar atacou elfo");
        t.lang = Lang::En;
        assert_eq!(w.start(&t), "Kar attacked elf");
    }
}
