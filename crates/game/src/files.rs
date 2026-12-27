//! Saved worlds and choices of the player. The folder is the one the first versions already used, so that a world
//! saved there still opens here.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use game_ui_kit::{Bindings, Lang, PadButton};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub name: String,
    pub path: PathBuf,
    pub bytes: u64,
    pub when: SystemTime,
}

/// The world left when the game was closed. It never takes the place of a world saved by the player.
const LEFT: &str = "continuar.wb2";

#[derive(Clone, Debug)]
pub struct Files {
    /// None in the tests and in the photos: nothing is written.
    pub home: Option<PathBuf>,
}

/// A name that can be a file on Windows.
pub fn clean_name(name: &str) -> String {
    let ok: String = name.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).collect();
    let ok = ok.split_whitespace().collect::<Vec<_>>().join(" ");
    let ok = ok.trim_end_matches('.').trim();
    let ok: String = ok.chars().take(40).collect();
    let stem = ok.split('.').next().unwrap_or("").to_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str()) || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit());
    if ok.is_empty() { "mundo".into() } else if reserved { format!("{ok} mundo") } else { ok }
}

impl Files {
    pub fn worlds(&self) -> Option<PathBuf> {
        self.home.as_ref().map(|h| h.join("mundos"))
    }

    pub fn left(&self) -> Option<PathBuf> {
        self.home.as_ref().map(|h| h.join(LEFT))
    }

    pub fn path_of(&self, name: &str) -> Option<PathBuf> {
        self.worlds().map(|w| w.join(format!("{}.wb2", clean_name(name))))
    }

    /// The most recent first.
    pub fn list(&self) -> Vec<Saved> {
        let Some(dir) = self.worlds().and_then(|w| std::fs::read_dir(w).ok()) else { return vec![] };
        let mut all: Vec<Saved> = dir
            .filter_map(|e| {
                let path = e.ok()?.path();
                let meta = path.metadata().ok()?;
                let name = path.file_stem()?.to_string_lossy().into_owned();
                (path.extension()? == "wb2" && meta.is_file()).then(|| Saved { name, path, bytes: meta.len(), when: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH) })
            })
            .collect();
        all.sort_by(|a, b| b.when.cmp(&a.when).then_with(|| a.name.cmp(&b.name)));
        all
    }

    /// The world left goes to the saved ones, with a name nobody uses.
    pub fn shelve(&self, name: &str) -> Option<String> {
        let from = self.left().filter(|p| p.is_file())?;
        let name = clean_name(name);
        let (free, to) = (1..100).map(|n| if n == 1 { name.clone() } else { format!("{name} {n}") }).find_map(|n| self.path_of(&n).filter(|p| !p.exists()).map(|p| (n, p)))?;
        std::fs::create_dir_all(to.parent()?).ok()?;
        std::fs::rename(from, to).ok().map(|()| free)
    }

    pub fn read(&self) -> Choices {
        let text = self.home.as_ref().and_then(|h| std::fs::read_to_string(h.join("opcoes.json")).ok());
        let mut c: Choices = text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        c.mend();
        c
    }

    pub fn write(&self, c: &Choices) {
        let Some(home) = &self.home else { return };
        if let Ok(text) = serde_json::to_string_pretty(c) {
            // Losing a choice is not worth stopping the game.
            let _ = crate::worker::write_whole(&home.join("opcoes.json"), &text);
        }
    }
}

pub fn exists(p: Option<&Path>) -> bool {
    p.is_some_and(Path::is_file)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Hud {
    #[default]
    Full,
    Minimal,
    None,
}

pub const LIMITS: [f64; 6] = [60.0, 120.0, 144.0, 240.0, f64::INFINITY, 0.0];

/// What the world on the bucket of the menu is.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Left {
    pub name: String,
    pub year: i64,
    /// The player already saved it, just like this, under a name.
    pub kept: bool,
    pub saved: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Choices {
    pub english: bool,
    pub fullscreen: bool,
    /// Index of `LIMITS`; the last one follows the screen.
    pub limit: usize,
    /// Times the usual size of the interface.
    pub scale: f32,
    pub hud: Hud,
    pub master: f32,
    pub effects: f32,
    pub ambient: f32,
    pub music: f32,
    pub shadows: bool,
    pub bloom: bool,
    pub clouds: bool,
    /// Day and night over the world.
    pub day: bool,
    pub shake: bool,
    pub calm: bool,
    pub numbers: bool,
    pub names: bool,
    pub borders: bool,
    pub notices: bool,
    pub keys: Vec<(String, String)>,
    pub buttons: Vec<(String, String)>,
    pub left: Option<Left>,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            english: false,
            fullscreen: true,
            limit: LIMITS.len() - 1,
            scale: 1.0,
            hud: Hud::Full,
            master: 0.8,
            effects: 0.8,
            ambient: 0.6,
            music: 0.6,
            shadows: true,
            bloom: true,
            clouds: true,
            day: true,
            shake: true,
            calm: false,
            numbers: false,
            names: true,
            borders: true,
            notices: true,
            keys: vec![],
            buttons: vec![],
            left: None,
        }
    }
}

impl Choices {
    fn mend(&mut self) {
        self.limit = self.limit.min(LIMITS.len() - 1);
        self.scale = if self.scale.is_finite() { self.scale.clamp(0.5, 2.5) } else { 1.0 };
        for v in [&mut self.master, &mut self.effects, &mut self.ambient, &mut self.music] {
            *v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.6 };
        }
    }

    pub fn lang(&self) -> Lang {
        if self.english { Lang::En } else { Lang::Pt }
    }

    pub fn bindings(&self) -> Bindings {
        let mut b = usual_bindings();
        for (action, key) in &self.keys {
            if let Some(k) = egui::Key::from_name(key).filter(|_| b.keys.contains_key(action)) {
                b.keys.insert(action.clone(), k);
            }
        }
        for (action, name) in &self.buttons {
            if let Some(k) = PADS.iter().find(|p| format!("{p:?}") == *name).filter(|_| b.buttons.contains_key(action)) {
                b.buttons.insert(action.clone(), *k);
            }
        }
        b
    }

    pub fn keep_bindings(&mut self, b: &Bindings) {
        self.keys = b.keys.iter().map(|(a, k)| (a.clone(), k.name().to_owned())).collect();
        self.buttons = b.buttons.iter().map(|(a, k)| (a.clone(), format!("{k:?}"))).collect();
    }
}

const PADS: [PadButton; 16] = [
    PadButton::South,
    PadButton::East,
    PadButton::West,
    PadButton::North,
    PadButton::Up,
    PadButton::Down,
    PadButton::Left,
    PadButton::Right,
    PadButton::LeftShoulder,
    PadButton::RightShoulder,
    PadButton::LeftTrigger,
    PadButton::RightTrigger,
    PadButton::LeftStick,
    PadButton::RightStick,
    PadButton::Start,
    PadButton::Select,
];

/// Action, key, button. In the order of the list of the options.
pub const ACTIONS: [(&str, egui::Key, Option<PadButton>); 22] = {
    use egui::Key::*;
    [
        ("use", Enter, Some(PadButton::South)),
        ("tools", Tab, Some(PadButton::West)),
        ("sheet", I, Some(PadButton::North)),
        ("follow", F, Some(PadButton::RightStick)),
        ("pause_time", Space, Some(PadButton::LeftStick)),
        ("slower", Comma, Some(PadButton::Left)),
        ("faster", Period, Some(PadButton::Right)),
        ("speed_1", Num1, None),
        ("speed_2", Num2, None),
        ("speed_3", Num3, None),
        ("speed_4", Num4, None),
        ("speed_5", Num5, None),
        ("undo", Z, None),
        ("last_tool", Q, None),
        ("brush_less", OpenBracket, Some(PadButton::Down)),
        ("brush_more", CloseBracket, Some(PadButton::Up)),
        ("zoom_in", Equals, Some(PadButton::RightTrigger)),
        ("zoom_out", Minus, Some(PadButton::LeftTrigger)),
        ("up", W, None),
        ("down", S, None),
        ("left", A, None),
        ("right", D, None),
    ]
};

pub fn usual_bindings() -> Bindings {
    let mut b = Bindings::default();
    for (name, key, button) in ACTIONS {
        b.keys.insert(name.into(), key);
        if let Some(p) = button {
            b.buttons.insert(name.into(), p);
        }
    }
    b.keys.insert("hud".into(), egui::Key::F1);
    b.buttons.insert("hud".into(), PadButton::Select);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_files() {
        assert_eq!(clean_name("  Terra: do/Norte?  "), "Terra do Norte");
        assert_eq!(clean_name("..."), "mundo");
        assert_eq!(clean_name("com1"), "com1 mundo");
        assert_eq!(clean_name(&"a".repeat(90)).len(), 40);
    }

    #[test]
    fn choices_survive_a_broken_file() {
        let c: Choices = serde_json::from_str(r#"{"master": 7.0, "limit": 99, "unknown": 1}"#).unwrap();
        let mut c = c;
        c.mend();
        assert_eq!((c.master, c.limit, c.shadows), (1.0, LIMITS.len() - 1, true));
    }

    #[test]
    fn keys_are_kept() {
        let mut b = usual_bindings();
        b.set_key("sheet", egui::Key::J);
        let mut c = Choices::default();
        c.keep_bindings(&b);
        let c: Choices = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(c.bindings().keys["sheet"], egui::Key::J);
        assert_eq!(c.bindings().buttons["use"], PadButton::South);
    }

    #[test]
    fn saves_are_listed_newest_first() {
        let home = std::env::temp_dir().join(format!("wb2-files-{}", std::process::id()));
        let f = Files { home: Some(home.clone()) };
        assert!(f.list().is_empty());
        crate::worker::write_whole(&f.path_of("Um").unwrap(), "{}").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        crate::worker::write_whole(&f.path_of("Dois").unwrap(), "{}").unwrap();
        let names: Vec<_> = f.list().into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["Dois", "Um"]);
        std::fs::remove_dir_all(home).unwrap();
    }
}
