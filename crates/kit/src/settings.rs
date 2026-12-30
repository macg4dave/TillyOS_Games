//! Loudness, full screen, calm motion, the keys and resetting the badges, shown
//! from the launcher and the pause menu.

use crate::input::{self, Action, CHOICES, Keys, Picked, pressed};
use crate::{Kit, Menu, Sound, sounds};

/// What the player did to the chosen row.
#[derive(Clone, Copy)]
enum Touch {
    /// Goes round, so a click is enough.
    Pick,
    Right,
    Left,
}

#[derive(Debug, PartialEq)]
enum Change {
    Nothing,
    Unmute,
    Music(u32),
    Effects(u32),
    FullScreen,
    CalmMotion,
    /// Opens the page of keys.
    Keys,
    /// Asks first.
    ResetBadges,
}

fn moved(level: u32, touch: Touch) -> u32 {
    match touch {
        Touch::Pick => (level + 1) % (sounds::LOUDEST + 1),
        Touch::Right => (level + 1).min(sounds::LOUDEST),
        Touch::Left => level.saturating_sub(1),
    }
}

/// What touching a row changes, with the loudness of music and effects now.
fn change(row: usize, touch: Touch, (music, effects): (u32, u32), muted: bool) -> Change {
    match row {
        // Whoever touches a muted level wants to hear something, as loud as before.
        0 | 1 if muted => Change::Unmute,
        0 => Change::Music(moved(music, touch)),
        1 => Change::Effects(moved(effects, touch)),
        2 if matches!(touch, Touch::Pick) => Change::FullScreen,
        3 if matches!(touch, Touch::Pick) => Change::CalmMotion,
        KEYS if matches!(touch, Touch::Pick) => Change::Keys,
        RESET if matches!(touch, Touch::Pick) => Change::ResetBadges,
        _ => Change::Nothing,
    }
}

/// Whether to play something, so the player hears how loud sounds are now.
fn needs_sample(touch: Touch, change: &Change) -> bool {
    match change {
        // The menu makes a sound for a click already.
        Change::Effects(_) => !matches!(touch, Touch::Pick),
        // But that one was muted.
        Change::Unmute => true,
        _ => false,
    }
}

/// The rows to change the keys, to reset the badges and to go back.
const KEYS: usize = 4;
const RESET: usize = 5;
const BACK: usize = 6;
/// From the top of one row to the next.
const TALL: f32 = 54.0;
/// How wide the page of keys is, and the rows in each of its two columns.
const WIDE: f32 = 560.0;
const ROWS: usize = 7;
/// Left of the page of keys, at least.
const MARGIN: f32 = 70.0;

/// The answers to "Are you sure?". It opens on the first, the safe one.
const SURE: [&str; 2] = ["No, keep them", "Yes, reset them"];

/// Whether to reset the badges, once the player has answered.
fn answer(picked: Option<usize>, pause: bool) -> Option<bool> {
    match picked {
        Some(row) => Some(row == 1),
        None => pause.then_some(false),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Choices,
    /// Whether the player is sure about the badges.
    Asking,
    /// The keys, and the action that waits for a new one.
    Keys(Option<Action>),
}

pub struct Settings {
    menu: Menu,
    page: Page,
    /// Where the settings themselves are.
    corner: (f32, f32),
    width: f32,
}

impl Settings {
    /// Starts at the top left of this width, like a [`Menu`].
    pub fn new(x: f32, y: f32, width: f32) -> Settings {
        Settings {
            menu: Menu::new(x, y, width).tight(TALL),
            page: Page::Choices,
            corner: (x, y),
            width,
        }
    }

    /// What to write above the choices: a title and a line below it.
    pub fn heading(&self) -> [&'static str; 2] {
        match self.page {
            Page::Choices => ["Settings", "Left and Right change them"],
            Page::Asking => ["Are you sure?", "Every badge will be lost"],
            Page::Keys(None) => ["Keys", "Pick one to change it"],
            Page::Keys(Some(_)) => ["Keys", "Press a key, or Escape to stop"],
        }
    }

    /// How wide the page is now.
    pub(crate) fn width(&self) -> f32 {
        match self.page {
            Page::Keys(_) => WIDE,
            _ => self.width,
        }
    }

    /// Opens another page, or goes back to the row of the settings it was
    /// opened from.
    fn open(&mut self, page: Page) {
        let ((x, y), width) = (self.corner, self.width);
        let settings = Menu::new(x, y, width).tight(TALL);
        self.menu = match (page, self.page) {
            (Page::Keys(_), _) => {
                let left = (x + width / 2.0 - WIDE / 2.0).max(MARGIN);
                Menu::new(left, y, WIDE).tight(TALL).folded(ROWS)
            }
            (Page::Asking, _) => settings,
            (Page::Choices, Page::Asking) => settings.on(RESET),
            (Page::Choices, _) => settings.on(KEYS),
        };
        self.page = page;
    }

    /// The page of keys. The arrows, Enter and Escape are not on it, as they
    /// always work.
    fn show_keys(&mut self, kit: &mut Kit, waiting: Option<Action>) {
        let mut keys = input::keys();
        let mut names: Vec<String> = CHOICES
            .iter()
            .map(|choice| {
                if waiting == Some(choice.action) {
                    format!("{}: ...", choice.name)
                } else {
                    format!("{}: {}", choice.name, keys.name(choice.action))
                }
            })
            .collect();
        names.extend(["Usual keys".to_owned(), "Back".to_owned()]);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Some(action) = waiting {
            // The menu hears no keys now, and is only drawn.
            self.menu.show(kit, &names);
            let Some(picked) = input::picked() else {
                return;
            };
            if let Picked::Key(key) = picked {
                keys.choose(action, key);
                kit.set_keys(keys);
            }
            kit.sounds.play(Sound::Select);
            self.page = Page::Keys(None);
            self.menu = self.menu.again(self.menu.selected());
            return;
        }
        match self.menu.show(kit, &names) {
            Some(row) if row < CHOICES.len() => {
                self.page = Page::Keys(Some(CHOICES[row].action));
                input::start_picking();
            }
            Some(row) if row == CHOICES.len() => kit.set_keys(Keys::USUAL),
            Some(_) => self.open(Page::Choices),
            None if pressed(Action::Pause) => self.open(Page::Choices),
            None => {}
        }
    }

    /// Draws the choices and changes what is picked. Returns whether the
    /// player is done.
    pub fn show(&mut self, kit: &mut Kit) -> bool {
        if let Page::Keys(waiting) = self.page {
            self.show_keys(kit, waiting);
            return false;
        }
        if self.page == Page::Asking {
            if let Some(sure) = answer(self.menu.show(kit, &SURE), pressed(Action::Pause)) {
                if sure {
                    kit.reset_badges();
                }
                self.open(Page::Choices);
            }
            return false;
        }
        let level = |name: &str, level: u32| match level {
            _ if kit.sounds.muted() => format!("{name}: muted"),
            0 => format!("{name}: off"),
            level => format!("{name}: {level} of {}", sounds::LOUDEST),
        };
        let music = level("Music", kit.sounds.music_level());
        let effects = level("Sounds", kit.sounds.effects_level());
        let screen = if kit.full_screen() {
            "Full screen: on"
        } else {
            "Full screen: off"
        };
        let calm = if kit.calm() {
            "Calm motion: on"
        } else {
            "Calm motion: off"
        };
        let picked = self.menu.show(
            kit,
            &[
                &music,
                &effects,
                screen,
                calm,
                "Keys",
                "Reset badges",
                "Back",
            ],
        );
        let (music, effects) = (kit.sounds.music_level(), kit.sounds.effects_level());
        let touch = if picked.is_some() {
            Some(Touch::Pick)
        } else if pressed(Action::Right) {
            Some(Touch::Right)
        } else {
            pressed(Action::Left).then_some(Touch::Left)
        };
        if let Some(touch) = touch {
            let (row, muted) = (self.menu.selected(), kit.sounds.muted());
            let change = change(row, touch, (music, effects), muted);
            match change {
                Change::Nothing => {}
                Change::Unmute => kit.toggle_mute(),
                Change::Music(music) => kit.sounds.set_levels(music, effects, &mut kit.saves),
                Change::Effects(effects) => kit.sounds.set_levels(music, effects, &mut kit.saves),
                Change::FullScreen => kit.toggle_full_screen(),
                Change::CalmMotion => kit.toggle_calm(),
                Change::Keys => self.open(Page::Keys(None)),
                Change::ResetBadges => self.open(Page::Asking),
            }
            if needs_sample(touch, &change) {
                kit.sounds.play(Sound::Select);
            }
        }
        picked == Some(BACK) || pressed(Action::Pause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_stop_at_both_ends_and_a_click_goes_round() {
        let top = sounds::LOUDEST;
        assert_eq!(moved(top, Touch::Right), top);
        assert_eq!(moved(0, Touch::Left), 0);
        assert_eq!((moved(2, Touch::Right), moved(2, Touch::Left)), (3, 1));
        assert_eq!((moved(2, Touch::Pick), moved(top, Touch::Pick)), (3, 0));
    }

    #[test]
    fn touching_a_muted_level_brings_the_sound_back_as_it_was() {
        for touch in [Touch::Pick, Touch::Right, Touch::Left] {
            for row in [0, 1] {
                assert_eq!(change(row, touch, (3, 5), true), Change::Unmute);
            }
        }
    }

    #[test]
    fn a_key_that_changes_how_loud_sounds_are_lets_you_hear_it() {
        for touch in [Touch::Left, Touch::Right] {
            assert!(needs_sample(touch, &Change::Effects(2)));
            assert!(needs_sample(touch, &Change::Unmute));
            assert!(!needs_sample(touch, &Change::Music(2)));
            assert!(!needs_sample(touch, &Change::Nothing));
        }
        assert!(!needs_sample(Touch::Pick, &Change::Effects(2)));
        assert!(needs_sample(Touch::Pick, &Change::Unmute));
    }

    #[test]
    fn each_row_changes_only_what_it_names() {
        let levels = (3, 1);
        assert_eq!(change(0, Touch::Left, levels, false), Change::Music(2));
        assert_eq!(change(1, Touch::Right, levels, false), Change::Effects(2));
        // Left and Right do nothing to a switch, and "Back" changes nothing.
        assert_eq!(change(2, Touch::Pick, levels, true), Change::FullScreen);
        assert_eq!(change(2, Touch::Left, levels, false), Change::Nothing);
        assert_eq!(change(3, Touch::Pick, levels, false), Change::CalmMotion);
        assert_eq!(change(3, Touch::Right, levels, false), Change::Nothing);
        assert_eq!(change(KEYS, Touch::Pick, levels, false), Change::Keys);
        assert_eq!(change(KEYS, Touch::Left, levels, false), Change::Nothing);
        assert_eq!(
            change(RESET, Touch::Pick, levels, false),
            Change::ResetBadges
        );
        assert_eq!(change(RESET, Touch::Left, levels, false), Change::Nothing);
        assert_eq!(change(BACK, Touch::Pick, levels, false), Change::Nothing);
    }

    #[test]
    fn the_page_of_keys_fills_both_columns() {
        // The last two are the usual keys, and back.
        assert_eq!(CHOICES.len() + 2, ROWS * 2);
    }

    #[test]
    fn only_a_clear_yes_resets_the_badges() {
        assert_eq!(SURE[1], "Yes, reset them");
        assert_eq!(answer(Some(1), false), Some(true));
        assert_eq!(answer(Some(0), false), Some(false));
        // The key that leaves a menu means no, and until then nothing happens.
        assert_eq!(answer(None, true), Some(false));
        assert_eq!(answer(None, false), None);
    }
}
