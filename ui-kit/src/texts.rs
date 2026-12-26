use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Pt,
    En,
}

/// Every sentence of the game in both languages, one per line: `key<TAB>português<TAB>english`.
#[derive(Clone, Debug, Default)]
pub struct Texts {
    pub lang: Lang,
    table: BTreeMap<String, [String; 2]>,
}

impl Texts {
    pub fn parse(source: &str) -> Self {
        let mut table = BTreeMap::new();
        for line in source.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
            let mut parts = line.split('\t').filter(|p| !p.is_empty()).map(|p| p.trim().to_owned());
            let key = parts.next().unwrap_or_default();
            table.insert(key, [parts.next().unwrap_or_default(), parts.next().unwrap_or_default()]);
        }
        Self { lang: Lang::Pt, table }
    }

    /// A missing key comes back between marks, to be seen in the photo and caught by [`Texts::missing`].
    pub fn get(&self, key: &str) -> String {
        match self.table.get(key).map(|t| &t[self.lang as usize]) {
            Some(text) if !text.is_empty() => text.clone(),
            _ => format!("?{key}?"),
        }
    }

    /// `{0}`, `{1}`... replaced by the arguments.
    pub fn fill(&self, key: &str, args: &[&str]) -> String {
        args.iter().enumerate().fold(self.get(key), |text, (i, arg)| text.replace(&format!("{{{i}}}"), arg))
    }

    pub fn missing(&self) -> Vec<String> {
        self.table.iter().filter(|(_, t)| t.iter().any(String::is_empty)).map(|(k, _)| k.clone()).collect()
    }
}
