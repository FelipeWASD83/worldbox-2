//! `lab <command> --name value --flag`

use std::str::FromStr;

pub struct Args {
    pub command: String,
    rest: Vec<String>,
}

impl Args {
    pub fn from_env() -> Self {
        let mut all = std::env::args().skip(1);
        Args { command: all.next().unwrap_or_default(), rest: all.collect() }
    }

    pub fn flag(&self, name: &str) -> bool {
        self.rest.iter().any(|a| a.strip_prefix("--") == Some(name))
    }

    pub fn text(&self, name: &str, fallback: &str) -> String {
        let at = self.rest.iter().position(|a| a.strip_prefix("--") == Some(name));
        at.and_then(|i| self.rest.get(i + 1)).map_or(fallback, |s| s).to_owned()
    }

    pub fn number<T: FromStr>(&self, name: &str, fallback: T) -> T {
        self.text(name, "").parse().unwrap_or(fallback)
    }
}
