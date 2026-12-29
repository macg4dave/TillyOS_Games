//! Loudness and full screen, shown from the launcher and the pause menu.

use crate::input::{Action, pressed};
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

pub struct Settings {
    menu: Menu,
}

impl Settings {
    /// Starts at the top left of this width, like a [`Menu`].
    pub fn new(x: f32, y: f32, width: f32) -> Settings {
        Settings {
            menu: Menu::new(x, y, width),
        }
    }

    /// Draws the choices and changes what is picked. Returns whether the
    /// player is done.
    pub fn show(&mut self, kit: &mut Kit) -> bool {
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
        let picked = self.menu.show(kit, &[&music, &effects, screen, "Back"]);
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
            }
            if needs_sample(touch, &change) {
                kit.sounds.play(Sound::Select);
            }
        }
        picked == Some(3) || pressed(Action::Pause)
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
        assert_eq!(change(3, Touch::Pick, levels, false), Change::Nothing);
    }
}
