//! The line where the answer is typed. The text comes ready from the keyboard, so accents and dead keys just work.

use egui::{Event, Key};

pub const LONGEST: usize = 48;

#[derive(Clone, Debug, Default)]
pub struct Field {
    pub text: String,
    /// In letters, not bytes.
    pub caret: usize,
    /// Seconds since the last change: the caret stays lit while the player writes.
    pub idle: f32,
}

impl Field {
    pub fn clear(&mut self) {
        *self = Field::default();
    }

    fn at(&self, letter: usize) -> usize {
        self.text.char_indices().nth(letter).map_or(self.text.len(), |c| c.0)
    }

    pub fn insert(&mut self, more: &str) -> bool {
        let mut any = false;
        for c in more.chars().filter(|c| !c.is_control()) {
            if self.text.chars().count() >= LONGEST {
                break;
            }
            let at = self.at(self.caret);
            self.text.insert(at, c);
            self.caret += 1;
            any = true;
        }
        any
    }

    pub fn delete(&mut self) -> bool {
        if self.caret == 0 {
            return false;
        }
        self.caret -= 1;
        let at = self.at(self.caret);
        self.text.remove(at);
        true
    }

    fn word_start(&self) -> usize {
        let before: Vec<char> = self.text.chars().take(self.caret).collect();
        let mut n = before.len();
        while n > 0 && before[n - 1] == ' ' {
            n -= 1;
        }
        while n > 0 && before[n - 1] != ' ' {
            n -= 1;
        }
        n
    }

    /// True when the text changed.
    pub fn read(&mut self, events: &[Event], dt: f32) -> bool {
        self.idle += dt;
        let (mut changed, mut moved) = (false, false);
        for e in events {
            match e {
                Event::Text(t) | Event::Paste(t) | Event::Ime(egui::ImeEvent::Commit(t)) => changed |= self.insert(t),
                Event::Key { key, pressed: true, modifiers, .. } => {
                    let end = self.text.chars().count();
                    match key {
                        Key::Backspace if modifiers.ctrl => {
                            let to = self.word_start();
                            while self.caret > to {
                                changed |= self.delete();
                            }
                        }
                        Key::Backspace => changed |= self.delete(),
                        Key::Delete if self.caret < end => {
                            self.caret += 1;
                            changed |= self.delete();
                        }
                        Key::ArrowLeft => self.caret = if modifiers.ctrl { self.word_start() } else { self.caret.saturating_sub(1) },
                        Key::ArrowRight => self.caret = (self.caret + 1).min(end),
                        Key::Home => self.caret = 0,
                        Key::End => self.caret = end,
                        _ => continue,
                    }
                    moved = true;
                }
                _ => {}
            }
        }
        if changed || moved {
            self.idle = 0.0;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: Key, ctrl: bool) -> Event {
        let modifiers = if ctrl { egui::Modifiers::CTRL } else { egui::Modifiers::NONE };
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }

    #[test]
    fn writes_and_corrects() {
        let mut f = Field::default();
        f.read(&[Event::Text("maçã ".into()), Event::Text("vêrde".into())], 0.0);
        assert_eq!((f.text.as_str(), f.caret), ("maçã vêrde", 10));
        f.read(&[key(Key::ArrowLeft, false), key(Key::Backspace, false)], 0.0);
        assert_eq!(f.text, "maçã vêre");
        f.read(&[key(Key::End, false), key(Key::Backspace, true)], 0.0);
        assert_eq!(f.text, "maçã ");
        f.read(&[key(Key::Home, false), key(Key::Delete, false), Event::Text("n\r".into())], 0.0);
        assert_eq!((f.text.as_str(), f.caret), ("naçã ", 1));
        assert!(!f.read(&[Event::Text("\u{1b}".into())], 0.0));
        f.insert(&"a".repeat(90));
        assert_eq!(f.text.chars().count(), LONGEST);
    }
}
