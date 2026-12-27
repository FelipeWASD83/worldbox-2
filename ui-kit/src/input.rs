use std::collections::{BTreeMap, HashSet};

use egui::Key;

/// What the player used last. It decides the prompts on screen and whether the focus is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Device {
    #[default]
    Mouse,
    Keyboard,
    Gamepad(Family),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Family {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

/// The verbs of the interface. The game's own actions live in [`Bindings`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    TabPrev,
    TabNext,
}

pub const ACTIONS: [Action; 8] = [
    Action::Up,
    Action::Down,
    Action::Left,
    Action::Right,
    Action::Confirm,
    Action::Back,
    Action::TabPrev,
    Action::TabNext,
];

/// Named by position, as gilrs does: South is A on Xbox, the cross on PlayStation and B on Nintendo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PadButton {
    South,
    East,
    West,
    North,
    Up,
    Down,
    Left,
    Right,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    LeftStick,
    RightStick,
    Start,
    Select,
}

#[derive(Clone, Copy, Debug)]
pub enum PadEvent {
    Button(PadButton, bool),
    /// Left stick, up is positive.
    Stick(f32, f32),
    RightStick(f32, f32),
    Family(Family),
    Lost,
}

const FIRST_REPEAT: f64 = 0.40;
const NEXT_REPEAT: f64 = 0.11;
const STICK_ARM: f32 = 0.5;
const STICK_RELEASE: f32 = 0.3;

fn keys(action: Action) -> &'static [Key] {
    match action {
        Action::Up => &[Key::ArrowUp, Key::W],
        Action::Down => &[Key::ArrowDown, Key::S],
        Action::Left => &[Key::ArrowLeft, Key::A],
        Action::Right => &[Key::ArrowRight, Key::D],
        Action::Confirm => &[Key::Enter, Key::Space],
        Action::Back => &[Key::Escape, Key::Backspace],
        Action::TabPrev => &[Key::Q],
        Action::TabNext => &[Key::E],
    }
}

/// Nothing below a fifth of the way, and from there on it starts at zero.
fn round_dead_zone(x: f32, y: f32) -> [f32; 2] {
    let far = x.hypot(y);
    if far < 0.2 {
        return [0.0; 2];
    }
    let k = ((far - 0.2) / 0.8).min(1.0) / far;
    [x * k, y * k]
}

fn is_for_text(key: Key) -> bool {
    !matches!(key, Key::ArrowUp | Key::ArrowDown | Key::Enter | Key::Escape)
}

fn button(action: Action) -> PadButton {
    match action {
        Action::Up => PadButton::Up,
        Action::Down => PadButton::Down,
        Action::Left => PadButton::Left,
        Action::Right => PadButton::Right,
        Action::Confirm => PadButton::South,
        Action::Back => PadButton::East,
        Action::TabPrev => PadButton::LeftShoulder,
        Action::TabNext => PadButton::RightShoulder,
    }
}

/// What to draw for a button or a key: the skin turns it into its own glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub device: Device,
    pub name: String,
}

#[derive(Default)]
pub struct Input {
    pub device: Device,
    family: Family,
    pressed: HashSet<Action>,
    down: HashSet<Action>,
    held: Option<(Action, f64, bool)>,
    pad_down: HashSet<PadButton>,
    stick: [bool; 4],
    pending: Vec<PadEvent>,
    /// Last key pressed in this frame, for rebinding.
    pub raw_key: Option<Key>,
    pub raw_button: Option<PadButton>,
    pub pointer_moved: bool,
    /// The player is writing: letters, space, backspace and the side arrows belong to the text.
    pub typing: bool,
    /// The player is in the world: keys and buttons belong to the game, but for the ones that go back and change tab.
    pub playing: bool,
    /// Left and right sticks, up is positive, with the dead zone taken out.
    pub sticks: [[f32; 2]; 2],
    pointer: Option<egui::Pos2>,
    /// Where the mouse was when the keys or the controller took over.
    rest: Option<egui::Pos2>,
    /// The mouse has already been used.
    pub(crate) pointed: bool,
    #[cfg(feature = "gamepad")]
    gilrs: Option<gilrs::Gilrs>,
}

impl Input {
    pub fn new() -> Self {
        Self {
            #[cfg(feature = "gamepad")]
            gilrs: gilrs::Gilrs::new().ok(),
            ..Self::headless()
        }
    }

    /// Without looking for a real controller: tests and photos.
    pub fn headless() -> Self {
        Self::default()
    }

    /// Controller events of an engine that has its own pads, and of the tests.
    pub fn push(&mut self, event: PadEvent) {
        self.pending.push(event);
    }

    /// True in the frame of the press and again at each repeat while a direction is held.
    pub fn pressed(&self, action: Action) -> bool {
        self.pressed.contains(&action)
    }

    /// A button of the controller held right now.
    pub fn pad(&self, b: PadButton) -> bool {
        self.pad_down.contains(&b)
    }

    pub fn down(&self, action: Action) -> bool {
        self.down.contains(&action)
    }

    pub fn consume(&mut self) {
        self.pressed.clear();
    }

    pub(crate) fn update(&mut self, ctx: &egui::Context) {
        #[cfg(feature = "gamepad")]
        self.pump();
        self.raw_key = None;
        self.raw_button = None;
        let (time, keys_down, key, clicked, pointer, focused) = ctx.input(|i| {
            let key = i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, .. } => Some(*key),
                _ => None,
            });
            (i.time, i.keys_down.clone(), key, i.pointer.any_pressed(), i.pointer.latest_pos(), i.focused)
        });
        // A slow hand walks less than a unit in each frame: whoever holds the mouse is always heard. Only to take the turn from the
        // keys it has to walk a little, counted from where it rested, and not from the last frame.
        let moved = clicked
            || pointer.is_some_and(|p| match self.device {
                Device::Mouse => self.pointer != Some(p),
                _ => self.rest.is_none_or(|rest| rest.distance(p) > 0.5),
            });
        self.pointer = pointer.or(self.pointer);
        self.pointer_moved = moved;
        if moved {
            self.device = Device::Mouse;
            self.pointed = true;
        }
        let mut by_hand = false;
        if let Some(key) = key {
            self.raw_key = Some(key);
            self.device = Device::Keyboard;
            by_hand = true;
        }
        for event in std::mem::take(&mut self.pending) {
            match event {
                PadEvent::Family(family) => self.family = family,
                PadEvent::Lost => {
                    self.pad_down.clear();
                    self.stick = [false; 4];
                    self.sticks = [[0.0; 2]; 2];
                    if matches!(self.device, Device::Gamepad(_)) {
                        self.device = Device::Keyboard;
                    }
                }
                PadEvent::Button(b, true) => {
                    self.pad_down.insert(b);
                    self.raw_button = Some(b);
                    self.device = Device::Gamepad(self.family);
                    by_hand = true;
                }
                PadEvent::Button(b, false) => {
                    self.pad_down.remove(&b);
                }
                PadEvent::RightStick(x, y) => {
                    self.sticks[1] = round_dead_zone(x, y);
                    if self.sticks[1] != [0.0; 2] {
                        self.device = Device::Gamepad(self.family);
                        by_hand = true;
                    }
                }
                PadEvent::Stick(x, y) => {
                    self.sticks[0] = round_dead_zone(x, y);
                    let before = self.stick;
                    for (slot, value) in self.stick.iter_mut().zip([y, -y, -x, x]) {
                        *slot = value > if *slot { STICK_RELEASE } else { STICK_ARM };
                    }
                    if self.stick != before && self.stick.contains(&true) {
                        self.device = Device::Gamepad(self.family);
                        by_hand = true;
                    }
                }
            }
        }
        if by_hand {
            self.rest = self.pointer;
        }
        if !focused {
            self.pad_down.clear();
            self.stick = [false; 4];
            self.sticks = [[0.0; 2]; 2];
        }

        let (typing, playing) = (self.typing, self.playing);
        let ours = |action: Action| !playing || matches!(action, Action::Back | Action::TabPrev | Action::TabNext);
        let keys = |action: Action| {
            let all = if ours(action) { keys(action) } else { &[] };
            all.iter().copied().filter(move |k| (!typing || !is_for_text(*k)) && !(playing && *k == Key::Backspace))
        };
        let before = std::mem::take(&mut self.down);
        self.pressed.clear();
        for (n, action) in ACTIONS.into_iter().enumerate() {
            let stick = n < 4 && self.stick[n] && !playing;
            if stick || ours(action) && self.pad_down.contains(&button(action)) || keys(action).any(|k| keys_down.contains(&k)) {
                self.down.insert(action);
                if !before.contains(&action) {
                    self.pressed.insert(action);
                }
            }
        }
        // A tap shorter than one frame still counts.
        if let Some(key) = self.raw_key {
            self.pressed.extend(ACTIONS.into_iter().filter(|a| keys(*a).any(|k| k == key)));
        }
        if let Some(b) = self.raw_button {
            self.pressed.extend(ACTIONS.into_iter().filter(|a| ours(*a) && button(*a) == b));
        }
        let direction = [Action::Up, Action::Down, Action::Left, Action::Right];
        let newest = direction.into_iter().find(|a| self.pressed.contains(a));
        if let Some(action) = newest {
            self.held = Some((action, time, false));
        }
        if let Some((action, since, repeating)) = self.held {
            if !self.down.contains(&action) {
                self.held = None;
            } else {
                if newest.is_none() && time - since >= if repeating { NEXT_REPEAT } else { FIRST_REPEAT } {
                    self.pressed.insert(action);
                    self.held = Some((action, time, true));
                }
                ctx.request_repaint();
            }
        }
    }

    pub fn prompt(&self, action: Action) -> Prompt {
        match self.device {
            Device::Gamepad(family) => Prompt { device: self.device, name: pad_name(button(action), family).into() },
            Device::Mouse | Device::Keyboard => {
                Prompt { device: Device::Keyboard, name: key_name(keys(action)[0]).into() }
            }
        }
    }

    #[cfg(feature = "gamepad")]
    fn pump(&mut self) {
        use gilrs::{Axis, Button, EventType};
        let Some(gilrs) = &mut self.gilrs else { return };
        while let Some(event) = gilrs.next_event() {
            let pad = gilrs.gamepad(event.id);
            let family = match pad.vendor_id() {
                Some(0x054c) => Family::PlayStation,
                Some(0x057e) => Family::Nintendo,
                _ => Family::Xbox,
            };
            self.pending.push(PadEvent::Family(family));
            let map = |b| {
                Some(match b {
                    Button::South => PadButton::South,
                    Button::East => PadButton::East,
                    Button::West => PadButton::West,
                    Button::North => PadButton::North,
                    Button::DPadUp => PadButton::Up,
                    Button::DPadDown => PadButton::Down,
                    Button::DPadLeft => PadButton::Left,
                    Button::DPadRight => PadButton::Right,
                    Button::LeftTrigger => PadButton::LeftShoulder,
                    Button::RightTrigger => PadButton::RightShoulder,
                    Button::LeftTrigger2 => PadButton::LeftTrigger,
                    Button::RightTrigger2 => PadButton::RightTrigger,
                    Button::LeftThumb => PadButton::LeftStick,
                    Button::RightThumb => PadButton::RightStick,
                    Button::Start => PadButton::Start,
                    Button::Select => PadButton::Select,
                    _ => return None,
                })
            };
            match event.event {
                EventType::ButtonPressed(b, _) => self.pending.extend(map(b).map(|b| PadEvent::Button(b, true))),
                EventType::ButtonReleased(b, _) => self.pending.extend(map(b).map(|b| PadEvent::Button(b, false))),
                EventType::AxisChanged(Axis::LeftStickX | Axis::LeftStickY, ..) => {
                    self.pending.push(PadEvent::Stick(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)));
                }
                EventType::AxisChanged(Axis::RightStickX | Axis::RightStickY, ..) => {
                    self.pending.push(PadEvent::RightStick(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY)));
                }
                EventType::Disconnected => self.pending.push(PadEvent::Lost),
                _ => {}
            }
        }
    }
}

pub fn pad_name(b: PadButton, family: Family) -> &'static str {
    use Family::*;
    use PadButton::*;
    match (b, family) {
        (South, Xbox) | (East, Nintendo) => "A",
        (East, Xbox) | (South, Nintendo) => "B",
        (West, Xbox) | (North, Nintendo) => "X",
        (North, Xbox) | (West, Nintendo) => "Y",
        (South, PlayStation) => "Cross",
        (East, PlayStation) => "Circle",
        (West, PlayStation) => "Square",
        (North, PlayStation) => "Triangle",
        (Up, _) => "Up",
        (Down, _) => "Down",
        (Left, _) => "Left",
        (Right, _) => "Right",
        (LeftShoulder, Xbox) => "LB",
        (RightShoulder, Xbox) => "RB",
        (LeftShoulder, PlayStation) => "L1",
        (RightShoulder, PlayStation) => "R1",
        (LeftShoulder, Nintendo) => "L",
        (RightShoulder, Nintendo) => "R",
        (LeftTrigger, Xbox) => "LT",
        (RightTrigger, Xbox) => "RT",
        (LeftTrigger, PlayStation) => "L2",
        (RightTrigger, PlayStation) => "R2",
        (LeftTrigger, Nintendo) => "ZL",
        (RightTrigger, Nintendo) => "ZR",
        (LeftStick, PlayStation) => "L3",
        (RightStick, PlayStation) => "R3",
        (LeftStick, _) => "LS",
        (RightStick, _) => "RS",
        (Start, _) => "Start",
        (Select, _) => "Select",
    }
}

pub fn key_name(key: Key) -> &'static str {
    match key {
        Key::Escape => "Esc",
        _ => key.symbol_or_name(),
    }
}

/// Keys and buttons of the actions of the game, which the player can change.
#[derive(Clone, Debug, Default)]
pub struct Bindings {
    pub keys: BTreeMap<String, Key>,
    pub buttons: BTreeMap<String, PadButton>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rebind {
    Done,
    /// The key was in use by this other action, which got the old one.
    Swapped(String),
}

fn assign<T: Copy + PartialEq>(map: &mut BTreeMap<String, T>, action: &str, new: T) -> Rebind {
    let old = map.get(action).copied();
    let other = map.iter().find(|(name, v)| **v == new && *name != action).map(|(name, _)| name.clone());
    map.insert(action.to_owned(), new);
    match (other, old) {
        (Some(other), Some(old)) => {
            map.insert(other.clone(), old);
            Rebind::Swapped(other)
        }
        (Some(other), None) => {
            map.remove(&other);
            Rebind::Swapped(other)
        }
        _ => Rebind::Done,
    }
}

impl Bindings {
    pub fn set_key(&mut self, action: &str, key: Key) -> Rebind {
        assign(&mut self.keys, action, key)
    }

    pub fn set_button(&mut self, action: &str, b: PadButton) -> Rebind {
        assign(&mut self.buttons, action, b)
    }

    pub fn prompt(&self, action: &str, device: Device) -> Prompt {
        let name = match device {
            Device::Gamepad(family) => self.buttons.get(action).map(|b| pad_name(*b, family)),
            _ => self.keys.get(action).map(|k| key_name(*k)),
        };
        Prompt { device, name: name.unwrap_or("-").to_owned() }
    }
}
