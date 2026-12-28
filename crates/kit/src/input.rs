//! One set of keys for every game.

use macroquad::input::{KeyCode, MouseButton, is_key_down, is_key_pressed};
use macroquad::input::{is_mouse_button_down, is_mouse_button_pressed};

#[derive(Clone, Copy)]
pub enum Action {
    Up,
    Down,
    Confirm,
    /// Jump, fire, or whatever the game's main button does. Also a click.
    Main,
    Pause,
    Restart,
    Mute,
    FullScreen,
}

impl Action {
    fn keys(self) -> &'static [KeyCode] {
        match self {
            Action::Up => &[KeyCode::Up, KeyCode::W],
            Action::Down => &[KeyCode::Down, KeyCode::S],
            Action::Confirm => &[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space],
            Action::Main => &[KeyCode::Space, KeyCode::Up, KeyCode::W],
            Action::Pause => &[KeyCode::Escape, KeyCode::P],
            Action::Restart => &[KeyCode::R],
            Action::Mute => &[KeyCode::M],
            Action::FullScreen => &[KeyCode::F11, KeyCode::F],
        }
    }

    fn clickable(self) -> bool {
        matches!(self, Action::Main)
    }
}

/// Whether the action started this frame.
pub fn pressed(action: Action) -> bool {
    action.keys().iter().any(|key| is_key_pressed(*key))
        || action.clickable() && is_mouse_button_pressed(MouseButton::Left)
}

/// Whether the action is being held.
pub fn held(action: Action) -> bool {
    action.keys().iter().any(|key| is_key_down(*key))
        || action.clickable() && is_mouse_button_down(MouseButton::Left)
}
