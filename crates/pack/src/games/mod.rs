//! Every game in the pack. The launcher and command line are built from this.

mod wool_chase;
mod yarn_pop;

use kit::GameInfo;

pub const GAMES: &[GameInfo] = &[wool_chase::INFO, yarn_pop::INFO];
