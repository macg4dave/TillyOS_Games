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
    /// From a board the player chose, counted from 0. It keeps no progress and
    /// gives no badges, as the boards before it were skipped.
    Chosen(usize),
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
            Mode::Chosen(_) => format!("{game}.chosen"),
        }
    }

    /// Whether a board reached can be carried on from another time.
    pub fn keeps_progress(self) -> bool {
        matches!(self, Mode::Normal | Mode::Relaxed)
    }

    pub fn gives_badges(self) -> bool {
        matches!(self, Mode::Normal | Mode::Daily)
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
        let (board, score) = reached.unwrap_or((self.first_board(), 0));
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

    /// Where a new game begins, also when starting again.
    fn first_board(self) -> usize {
        match self {
            Mode::Chosen(board) => board,
            _ => 0,
        }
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
    fn a_chosen_board_starts_there_and_leaves_progress_and_badges_alone() {
        let mode = Mode::Chosen(11);
        assert_eq!(mode.first_board(), 11);
        assert!(!mode.keeps_progress() && !mode.gives_badges());
        assert_eq!(Mode::Normal.first_board(), 0);
    }

    #[test]
    fn names_in_the_saves_never_change() {
        assert_eq!(Mode::Normal.name("wool-chase"), "wool-chase");
        assert_eq!(Mode::Relaxed.name("wool-chase"), "wool-chase.relaxed");
        assert_eq!(Mode::Daily.name("wool-chase"), "wool-chase.daily");
        assert_eq!(Mode::Chosen(3).name("wool-chase"), "wool-chase.chosen");
    }
}
