//! What the TillyOS games share. A game implements [`Game`]; [`play`] runs it
//! with the same pause menu, scores, mute and full-screen keys as the others.

mod backdrop;
mod bursts;
pub mod cast;
mod cat_clock;
mod demo;
pub mod draw;
pub mod input;
mod menu;
mod mode;
mod pace;
mod pages;
pub mod palette;
mod points;
pub mod props;
pub mod puppet;
mod ruby;
mod saves;
mod screen;
mod settings;
mod shell;
mod sounds;

pub use backdrop::Backdrop;
pub use bursts::Bursts;
pub use cat_clock::CatClock;
pub use demo::Demo;
pub use menu::Menu;
pub use points::Points;
pub use ruby::Ruby;
pub use saves::Saves;
pub use screen::{Align, HEIGHT, Screen, WIDTH};
pub use settings::Settings;
pub use shell::{Badge, End, Exit, Game, GameInfo, Kit, Start, play};
pub use sounds::{Ground, Sound, Sounds};

/// Seconds of game time in one simulation step.
pub const STEP: f32 = 1.0 / 120.0;
