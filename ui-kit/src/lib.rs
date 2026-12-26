//! Behaviour of a game interface on top of egui, with no look of its own: focus by mouse, keyboard and controller at
//! the same time, screens with a way back, widgets, dialogs, notices, key binding, scale, safe area and two languages.
//! The game draws everything through [`Skin`]. Until it does, [`Unstyled`] shows a warning on purpose.
//!
//! What egui already does well stays with egui: layout, text, clipping, scrolling, pointer hits and zoom.

pub mod crawl;
mod export;
mod input;
mod kit;
mod nav;
mod page;
mod skin;
mod texts;

pub use export::{LayoutItem, Pen};
pub use input::{Action, Bindings, Device, Family, Input, PadButton, PadEvent, Prompt, Rebind};
pub use kit::{Cue, Kit, Settings, Toast, ToastKind, dot_px};
pub use page::Page;
pub use skin::{Part, Skin, State, Unstyled};
pub use texts::{Lang, Texts};
