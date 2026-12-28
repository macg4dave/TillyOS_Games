//! Every game in the pack. The launcher and command line are built from this.

mod cable_tangle;
mod patches_pop;
mod wool_chase;

use kit::GameInfo;

pub const GAMES: &[GameInfo] = &[wool_chase::INFO, patches_pop::INFO, cable_tangle::INFO];
