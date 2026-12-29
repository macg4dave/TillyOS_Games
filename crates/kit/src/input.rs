//! One set of keys for every game.

use macroquad::input::{KeyCode, MouseButton, is_key_down, is_key_pressed};
use macroquad::input::{is_mouse_button_down, is_mouse_button_pressed};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    /// Jump, fire, or whatever the game's main button does. Also a click.
    Main,
    /// Changes over to something else. Also a two-finger tap.
    Swap,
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
            Action::Left => &[KeyCode::Left, KeyCode::A],
            Action::Right => &[KeyCode::Right, KeyCode::D],
            Action::Confirm => &[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space],
            Action::Main => &[KeyCode::Space, KeyCode::Up, KeyCode::W],
            Action::Swap => &[KeyCode::Down, KeyCode::S, KeyCode::X],
            Action::Pause => &[KeyCode::Escape, KeyCode::P],
            Action::Restart => &[KeyCode::R],
            Action::Mute => &[KeyCode::M],
            Action::FullScreen => &[KeyCode::F11, KeyCode::F],
        }
    }

    fn button(self) -> Option<MouseButton> {
        match self {
            Action::Main => Some(MouseButton::Left),
            Action::Swap => Some(MouseButton::Right),
            _ => None,
        }
    }
}

static IGNORED: AtomicBool = AtomicBool::new(false);

/// From now on no key or button does anything, for demos.
pub(crate) fn ignore_player() {
    IGNORED.store(true, Ordering::Relaxed);
}

fn listening() -> bool {
    !IGNORED.load(Ordering::Relaxed)
}

/// Whether the action started this frame.
pub fn pressed(action: Action) -> bool {
    listening()
        && (action.keys().iter().any(|key| is_key_pressed(*key))
            || action.button().is_some_and(is_mouse_button_pressed))
}

/// Whether the action is being held.
pub fn held(action: Action) -> bool {
    listening()
        && (action.keys().iter().any(|key| is_key_down(*key))
            || action.button().is_some_and(is_mouse_button_down))
}

/// Whether a click or tap started this frame.
pub(crate) fn clicked() -> bool {
    listening() && is_mouse_button_pressed(MouseButton::Left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_demo_hears_no_key_button_or_click() {
        ignore_player();
        // Asking the window would fail here, as a test has none.
        for action in [Action::Main, Action::Swap, Action::Confirm, Action::Pause] {
            assert!(!pressed(action) && !held(action));
        }
        assert!(!clicked());
    }
}
