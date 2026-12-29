//! Settings and best scores, as `name value` lines in one small file.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::{env, fs, io};

#[derive(Default)]
pub struct Saves {
    /// `None` keeps everything in memory.
    path: Option<PathBuf>,
    values: BTreeMap<String, u32>,
}

impl Saves {
    /// Opens the player's file. A missing file means a fresh start, and only the
    /// damaged lines of a damaged one are lost.
    pub fn open() -> Saves {
        let data = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| env::home_dir().map(|home| home.join(".local/share")));
        match data {
            Some(data) => Saves::at(data.join("tillyos-games/saves")),
            None => Saves::default(),
        }
    }

    fn at(path: PathBuf) -> Saves {
        let values = String::from_utf8_lossy(&fs::read(&path).unwrap_or_default())
            .lines()
            .filter_map(|line| {
                let (name, value) = line.split_once(' ')?;
                Some((name.to_owned(), value.trim().parse().ok()?))
            })
            .collect();
        Saves {
            path: Some(path),
            values,
        }
    }

    /// Stops writing to the player's file, for demos.
    pub(crate) fn detach(&mut self) {
        self.path = None;
    }

    pub(crate) fn number(&self, name: &str) -> Option<u32> {
        self.values.get(name).copied()
    }

    pub fn flag(&self, name: &str, default: bool) -> bool {
        self.number(name).map_or(default, |value| value != 0)
    }

    pub fn set_flag(&mut self, name: &str, on: bool) {
        self.set(name, u32::from(on));
    }

    /// The best score of a game, or of one way to play it.
    pub fn best(&self, game: &str) -> u32 {
        self.number(&format!("best.{game}")).unwrap_or(0)
    }

    /// Records a finished game. Returns whether it is a new best.
    pub fn finish(&mut self, game: &str, score: u32) -> bool {
        let better = score > self.best(game);
        if better {
            self.set(&format!("best.{game}"), score);
        }
        better
    }

    /// The furthest board reached, counted from 0, and the score on arrival.
    pub(crate) fn progress(&self, game: &str) -> Option<(usize, u32)> {
        let board = self.number(&format!("board.{game}"))?;
        let score = self.number(&format!("carried.{game}")).unwrap_or(0);
        (board > 0).then_some((board as usize, score))
    }

    /// Keeps a board to carry on from, unless a further one is kept already.
    pub(crate) fn reach(&mut self, game: &str, reached: (usize, u32)) {
        if self.progress(game).unwrap_or((0, 0)) < reached && reached.0 > 0 {
            self.set(&format!("carried.{game}"), reached.1);
            self.set(&format!("board.{game}"), reached.0 as u32);
        }
    }

    /// After a win, there is nothing to carry on from.
    pub(crate) fn forget_progress(&mut self, game: &str) {
        self.set(&format!("board.{game}"), 0);
    }

    /// Starts the best score of a daily challenge afresh on another day.
    pub(crate) fn begin_day(&mut self, game: &str, day: u32) {
        let name = format!("day.{game}");
        if self.number(&name) != Some(day) {
            self.set(&name, day);
            self.set(&format!("best.{game}"), 0);
        }
    }

    pub(crate) fn set(&mut self, name: &str, value: u32) {
        if self.number(name) == Some(value) {
            return;
        }
        self.values.insert(name.to_owned(), value);
        if let Err(error) = self.write() {
            eprintln!("tillyos-games: could not save: {error}");
        }
    }

    /// Replaces the file in one move, so a crash cannot leave half of it.
    fn write(&self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let text: String = self
            .values
            .iter()
            .map(|(name, value)| format!("{name} {value}\n"))
            .collect();
        let draft = path.with_extension("part");
        fs::write(&draft, text)?;
        fs::rename(draft, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_best_score_and_survives_damage() {
        let folder = env::temp_dir().join(format!("tillyos-games-test-{}", std::process::id()));
        let path = folder.join("saves");

        let mut saves = Saves::at(path.clone());
        assert!(saves.finish("chase", 40));
        assert!(!saves.finish("chase", 30));
        saves.set_flag("muted", true);

        let saves = Saves::at(path.clone());
        assert_eq!(saves.best("chase"), 40);
        assert!(saves.flag("muted", false));

        fs::write(
            &path,
            b"nonsense\nbest.chase \xFF\nbest.pop lots\nbest.other 7\n",
        )
        .unwrap();
        let saves = Saves::at(path);
        assert_eq!((saves.best("chase"), saves.best("other")), (0, 7));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn carries_on_from_the_furthest_board_until_a_win() {
        let mut saves = Saves::default();
        saves.reach("pop", (0, 900));
        assert_eq!(saves.progress("pop"), None);
        saves.reach("pop", (4, 2000));
        saves.reach("pop", (1, 9000));
        assert_eq!(saves.progress("pop"), Some((4, 2000)));
        saves.reach("pop", (4, 2500));
        assert_eq!(saves.progress("pop"), Some((4, 2500)));
        assert_eq!(saves.progress("pop.relaxed"), None);
        saves.forget_progress("pop");
        assert_eq!(saves.progress("pop"), None);
    }

    #[test]
    fn a_new_day_forgets_only_the_daily_best() {
        let mut saves = Saves::default();
        saves.finish("pop", 500);
        saves.begin_day("pop.daily", 10);
        saves.finish("pop.daily", 300);
        saves.begin_day("pop.daily", 10);
        assert_eq!(saves.best("pop.daily"), 300);
        saves.begin_day("pop.daily", 11);
        assert_eq!((saves.best("pop.daily"), saves.best("pop")), (0, 500));
    }
}
