//! Loudness and full screen, shown from the launcher and the pause menu.

use crate::input::{Action, pressed};
use crate::{Kit, Menu, sounds};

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
        // Picking one goes round, so a click is enough. The keys go both ways.
        let change = |level: u32| {
            if picked.is_some() {
                (level + 1) % (sounds::LOUDEST + 1)
            } else if pressed(Action::Right) {
                (level + 1).min(sounds::LOUDEST)
            } else if pressed(Action::Left) {
                level.saturating_sub(1)
            } else {
                level
            }
        };
        let touched = picked.is_some() || pressed(Action::Left) || pressed(Action::Right);
        match self.menu.selected() {
            // Whoever touches a muted level wants to hear something, as loud as before.
            0 | 1 if touched && kit.sounds.muted() => kit.toggle_mute(),
            0 if change(music) != music => {
                kit.sounds
                    .set_levels(change(music), effects, &mut kit.saves);
            }
            1 if change(effects) != effects => {
                kit.sounds
                    .set_levels(music, change(effects), &mut kit.saves);
            }
            2 if picked.is_some() => kit.toggle_full_screen(),
            _ => {}
        }
        picked == Some(3) || pressed(Action::Pause)
    }
}
