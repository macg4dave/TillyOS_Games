//! Settings and best scores, as `name value` lines in one small file.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::PathBuf;
use std::{env, fs, io};

type Values = BTreeMap<String, u32>;

#[derive(Default)]
pub struct Saves {
    /// `None` keeps everything in memory.
    path: Option<PathBuf>,
    values: Values,
    /// What has changed but is not in the file yet.
    unsaved: Values,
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
        let mut saves = Saves {
            path: Some(path),
            ..Saves::default()
        };
        if let Err(error) = saves.refresh() {
            eprintln!("tillyos-games: could not read the saves: {error}");
        }
        saves
    }

    /// Takes in what another copy of the program has saved since. Fails if there
    /// is a file that cannot be read, which must then be left alone.
    fn refresh(&mut self) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let file = match fs::read(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            file => file?,
        };
        self.values = String::from_utf8_lossy(&file)
            .lines()
            .filter_map(|line| {
                let (name, value) = line.split_once(' ')?;
                Some((name.to_owned(), value.trim().parse().ok()?))
            })
            .collect();
        self.values.extend(self.unsaved.clone());
        Ok(())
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

    pub(crate) fn has_badge(&self, game: &str, badge: &str) -> bool {
        self.flag(&badge_name(game, badge), false)
    }

    pub(crate) fn give_badge(&mut self, game: &str, badge: &str) {
        self.set_flag(&badge_name(game, badge), true);
    }

    /// Takes every badge away, also those another copy of the program gave.
    pub(crate) fn forget_badges(&mut self) {
        // If the file cannot be read now, saving will say so.
        let _ = self.refresh();
        let badges: Vec<String> = self
            .values
            .keys()
            .filter(|name| name.starts_with(BADGE))
            .cloned()
            .collect();
        let none: Vec<(&str, u32)> = badges.iter().map(|name| (name.as_str(), 0)).collect();
        self.set_all(&none);
    }

    /// The best score of a game, or of one way to play it.
    pub fn best(&self, game: &str) -> u32 {
        self.number(&format!("best.{game}")).unwrap_or(0)
    }

    /// Records a finished game. Returns whether it is a new best.
    pub fn finish(&mut self, game: &str, score: u32) -> bool {
        let better = self.still(|saves| score > saves.best(game));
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
        let further = |saves: &Saves| saves.progress(game).unwrap_or((0, 0)) < reached;
        if reached.0 > 0 && self.still(further) {
            self.set_all(&[
                (&format!("carried.{game}"), reached.1),
                (&format!("board.{game}"), reached.0 as u32),
            ]);
        }
    }

    /// After a win, there is nothing to carry on from.
    pub(crate) fn forget_progress(&mut self, game: &str) {
        self.set(&format!("board.{game}"), 0);
    }

    /// Whether something holds, also with what another copy of the program may
    /// have saved. Only then is the file read, as games ask this every frame.
    fn still(&mut self, holds: impl Fn(&Saves) -> bool) -> bool {
        // If the file cannot be read now, saving will say so.
        holds(self) && (self.refresh().is_err() || holds(self))
    }

    fn set(&mut self, name: &str, value: u32) {
        self.set_all(&[(name, value)]);
    }

    /// Saves these together, so a crash can never leave only some of them.
    pub(crate) fn set_all(&mut self, changes: &[(&str, u32)]) {
        let new = |(name, value): &&(&str, u32)| self.number(name) != Some(*value);
        let new: Vec<_> = changes.iter().filter(new).collect();
        if new.is_empty() {
            return;
        }
        for (name, value) in new {
            self.values.insert((*name).to_owned(), *value);
            self.unsaved.insert((*name).to_owned(), *value);
        }
        match self.write() {
            Ok(()) => self.unsaved.clear(),
            Err(error) => eprintln!("tillyos-games: could not save: {error}"),
        }
    }

    /// Replaces the file in one move, once the new one is safely on the disk, so
    /// neither a crash nor a flat battery can leave half of it.
    fn write(&mut self) -> io::Result<()> {
        self.refresh()?;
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
        let mut file = fs::File::create(&draft)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(draft, path)
    }
}

/// What the name of every saved badge begins with.
const BADGE: &str = "badge.";

fn badge_name(game: &str, badge: &str) -> String {
    format!("{BADGE}{game}.{badge}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test, and a file to save to in it.
    fn place(test: &str) -> (PathBuf, PathBuf) {
        let name = format!("tillyos-games-test-{}-{test}", std::process::id());
        let folder = env::temp_dir().join(name);
        let path = folder.join("saves");
        (folder, path)
    }

    #[test]
    fn two_copies_of_the_program_keep_what_each_other_saves() {
        let (folder, path) = place("two");
        let mut one = Saves::at(path.clone());
        let mut other = Saves::at(path.clone());
        one.finish("chase", 500);
        one.reach("pop", (6, 900));
        one.finish("pop.relaxed", 300);
        // The other has not seen any of that.
        assert!(!other.finish("chase", 400));
        other.reach("pop", (2, 5000));
        other.set_flag("muted", true);

        let saves = Saves::at(path);
        assert_eq!((saves.best("chase"), saves.best("pop.relaxed")), (500, 300));
        assert_eq!(saves.progress("pop"), Some((6, 900)));
        assert!(saves.flag("muted", false));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_setting_changed_in_one_copy_keeps_a_score_from_the_other() {
        let (folder, path) = place("setting");
        let mut one = Saves::at(path.clone());
        let mut other = Saves::at(path.clone());
        one.finish("chase", 500);
        other.set_flag("muted", true);
        assert_eq!(Saves::at(path).best("chase"), 500);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_alone() {
        let (folder, path) = place("unreadable");
        // Nobody can read a folder as a file, whatever their permissions.
        let inside = path.join("precious");
        fs::create_dir_all(&inside).unwrap();
        let mut saves = Saves::at(path.clone());
        assert!(saves.finish("chase", 500));
        assert!(inside.exists() && !path.with_extension("part").exists());
        // The score still counts, and is saved once the file can be read.
        assert_eq!(saves.best("chase"), 500);
        fs::remove_dir_all(&path).unwrap();
        fs::write(&path, "best.pop 40\n").unwrap();
        saves.set_flag("muted", true);
        let saves = Saves::at(path);
        assert_eq!((saves.best("chase"), saves.best("pop")), (500, 40));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_demo_leaves_the_file_alone() {
        let (folder, path) = place("demo");
        let mut saves = Saves::at(path.clone());
        saves.finish("chase", 40);
        saves.detach();
        saves.finish("chase", 900);
        assert_eq!(Saves::at(path).best("chase"), 40);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_belongs_together_is_saved_together() {
        let (folder, path) = place("together");
        // In the way of the draft, so nothing can be saved.
        let draft = path.with_extension("part");
        fs::create_dir_all(&draft).unwrap();
        let mut saves = Saves::at(path.clone());
        saves.finish("pop.relaxed", 300);
        saves.reach("pop", (3, 900));
        assert!(!path.exists());
        // The next thing saved brings all of it along.
        fs::remove_dir(&draft).unwrap();
        saves.give_badge("pop", "win");
        let saves = Saves::at(path);
        assert_eq!(saves.best("pop.relaxed"), 300);
        assert_eq!(saves.progress("pop"), Some((3, 900)));
        assert!(saves.has_badge("pop", "win") && !saves.has_badge("pop", "shot"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn badges_are_never_saved_under_another_name() {
        assert_eq!(badge_name("wool-chase", "far"), "badge.wool-chase.far");
    }

    #[test]
    fn keeps_the_best_score_and_survives_damage() {
        let (folder, path) = place("damage");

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
    fn resetting_the_badges_takes_all_of_them_and_nothing_else() {
        let (folder, path) = place("badges");
        let mut one = Saves::at(path.clone());
        let mut other = Saves::at(path.clone());
        one.finish("chase", 500);
        one.reach("pop", (3, 900));
        one.set_flag("muted", true);
        one.give_badge("chase", "far");
        // One that this copy of the program has not seen.
        other.give_badge("pop", "win");
        one.forget_badges();
        for saves in [one, Saves::at(path)] {
            assert!(!saves.has_badge("chase", "far") && !saves.has_badge("pop", "win"));
            assert_eq!(
                (saves.best("chase"), saves.progress("pop")),
                (500, Some((3, 900)))
            );
            assert!(saves.flag("muted", false));
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
