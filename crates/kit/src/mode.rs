//! The ways to play a game.

use crate::shell::Game;
use crate::{GameInfo, Kit, Start};

/// The ways to play a game. Each has its own best score.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Normal,
    /// No rush: see [`GameInfo::relaxed`].
    Relaxed,
    /// The same start for everyone until midnight, Greenwich time.
    Daily,
}

impl Mode {
    pub fn relaxed(on: bool) -> Mode {
        if on { Mode::Relaxed } else { Mode::Normal }
    }

    /// What its scores and progress are saved under.
    pub fn name(self, game: &str) -> String {
        match self {
            Mode::Normal => game.to_owned(),
            Mode::Relaxed => format!("{game}.relaxed"),
            Mode::Daily => format!("{game}.daily"),
        }
    }

    /// Whether a board reached can be carried on from another time.
    pub fn keeps_progress(self) -> bool {
        self != Mode::Daily
    }

    pub fn gives_badges(self) -> bool {
        self != Mode::Relaxed
    }

    /// Starts a new game, or one from the board `reached`.
    pub fn start(
        self,
        kit: &mut Kit,
        info: &GameInfo,
        reached: Option<(usize, u32)>,
    ) -> Box<dyn Game> {
        let now = macroquad::miniquad::date::now();
        let today = (now / 86_400.0) as u32;
        kit.playing = self.name(info.id);
        if self == Mode::Daily {
            kit.saves.begin_day(&kit.playing, today);
        }
        kit.bursts.clear();
        let (board, score) = reached.unwrap_or((0, 0));
        (info.start)(Start {
            seed: if self == Mode::Daily {
                u64::from(today)
            } else {
                now as u64
            },
            board,
            score,
            relaxed: self == Mode::Relaxed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_daily_game_keeps_no_progress_and_a_relaxed_one_gives_no_badges() {
        let rules = |mode: Mode| (mode.keeps_progress(), mode.gives_badges());
        assert_eq!(rules(Mode::Normal), (true, true));
        assert_eq!(rules(Mode::Relaxed), (true, false));
        assert_eq!(rules(Mode::Daily), (false, true));
    }

    #[test]
    fn names_in_the_saves_never_change() {
        assert_eq!(Mode::Normal.name("wool-chase"), "wool-chase");
        assert_eq!(Mode::Relaxed.name("wool-chase"), "wool-chase.relaxed");
        assert_eq!(Mode::Daily.name("wool-chase"), "wool-chase.daily");
    }
}
