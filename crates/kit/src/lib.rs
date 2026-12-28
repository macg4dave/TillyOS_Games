//! What the TillyOS games share. A game implements [`Game`]; [`play`] runs it
//! with the same pause menu, scores, mute and full-screen keys as the others.

mod bursts;
pub mod draw;
pub mod input;
mod menu;
pub mod palette;
mod saves;
mod screen;
mod shell;
mod sounds;

pub use bursts::Bursts;
pub use menu::Menu;
pub use saves::Saves;
pub use screen::{Align, HEIGHT, Screen, WIDTH};
pub use shell::{Demo, End, Exit, Game, GameInfo, Kit, play};
pub use sounds::{Sound, Sounds};

/// Seconds of game time in one simulation step.
pub const STEP: f32 = 1.0 / 120.0;
