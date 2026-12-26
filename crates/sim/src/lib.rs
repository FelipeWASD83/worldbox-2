//! The simulation of WorldBox 2. See `API.md` for how to use it from the game.

pub mod balance;
pub mod commands;
pub mod creatures;
pub mod data;
pub mod events;
pub mod generation;
pub mod grid;
pub mod js;
pub mod noise;
pub mod ordered;
pub mod parity;
pub mod powers;
pub mod rivers;
pub mod rng;
pub mod save;
pub mod spatial;
pub mod systems;
mod trig;
pub mod world;

pub use events::{Cause, Event, EventKind, Motive, Origin};
pub use grid::Grid;
pub use world::{MAP_SIZES, MapSize, World};
