//! What the TillyOS games share. A game implements [`Game`]; [`play`] runs it
//! with the same pause menu, scores, mute and full-screen keys as the others.

mod bursts;
pub mod cast;
pub mod draw;
pub mod input;
mod menu;
pub mod palette;
mod points;
pub mod props;
mod ruby;
mod saves;
mod screen;
mod settings;
mod shell;
mod sounds;

pub use bursts::Bursts;
pub use menu::Menu;
pub use points::Points;
pub use ruby::Ruby;
pub use saves::Saves;
pub use screen::{Align, HEIGHT, Screen, WIDTH};
pub use settings::Settings;
pub use shell::{Badge, Demo, End, Exit, Game, GameInfo, Kit, Start, play};
pub use sounds::{Sound, Sounds};

/// Seconds of game time in one simulation step.
pub const STEP: f32 = 1.0 / 120.0;
