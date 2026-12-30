//! One set of keys for every game. The player can change most of them, in the
//! settings. Arrows, Enter and Escape always work, so no choice of keys can lock
//! anyone out of the menus.

use crate::Saves;
use macroquad::input::{KeyCode, MouseButton, is_key_down, is_key_pressed};
use macroquad::input::{is_mouse_button_down, is_mouse_button_pressed};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    /// Turns something to the left, or to the right.
    TurnLeft,
    TurnRight,
    Pause,
    Restart,
    Mute,
    FullScreen,
    /// Held while picking a game, to choose the board it starts on.
    ChooseBoard,
    /// Takes back the last digit typed.
    Erase,
}

impl Action {
    /// Keys that always do this.
    fn fixed(self) -> &'static [KeyCode] {
        match self {
            Action::Up | Action::Main => &[KeyCode::Up],
            Action::Down | Action::Swap => &[KeyCode::Down],
            Action::Left => &[KeyCode::Left],
            Action::Right => &[KeyCode::Right],
            Action::Confirm => &[KeyCode::Enter, KeyCode::KpEnter],
            Action::Pause => &[KeyCode::Escape],
            Action::FullScreen => &[KeyCode::F11],
            Action::ChooseBoard => &[KeyCode::LeftShift, KeyCode::RightShift],
            Action::Erase => &[KeyCode::Backspace, KeyCode::Delete],
            Action::TurnLeft | Action::TurnRight | Action::Restart | Action::Mute => &[],
        }
    }

    /// The actions whose chosen keys do this too.
    fn chosen(self) -> &'static [Action] {
        match self {
            Action::Up => &[Action::Up],
            Action::Down => &[Action::Down],
            Action::Left => &[Action::Left],
            Action::Right => &[Action::Right],
            Action::Confirm => &[Action::Main],
            Action::Main => &[Action::Main, Action::Up],
            Action::Swap => &[Action::Swap, Action::Down],
            Action::TurnLeft => &[Action::TurnLeft],
            Action::TurnRight => &[Action::TurnRight],
            Action::Pause => &[Action::Pause],
            Action::Restart => &[Action::Restart],
            Action::Mute => &[Action::Mute],
            Action::FullScreen => &[Action::FullScreen],
            Action::ChooseBoard | Action::Erase => &[],
        }
    }

    fn any(self, keys: &Keys, is: impl Fn(KeyCode) -> bool) -> bool {
        let chosen = self.chosen().iter().filter_map(|action| keys.key(*action));
        self.fixed().iter().copied().chain(chosen).any(is)
    }

    fn button(self) -> Option<MouseButton> {
        match self {
            Action::Main => Some(MouseButton::Left),
            Action::Swap => Some(MouseButton::Right),
            _ => None,
        }
    }
}

/// An action whose key the player can choose.
pub(crate) struct Choice {
    pub action: Action,
    /// Used for saving, and in what games say about their keys, so it never
    /// changes.
    id: &'static str,
    pub name: &'static str,
    usual: char,
}

const fn choice(action: Action, id: &'static str, name: &'static str, usual: char) -> Choice {
    Choice {
        action,
        id,
        name,
        usual,
    }
}

pub(crate) const CHOICES: [Choice; 12] = [
    choice(Action::Up, "up", "Up", 'W'),
    choice(Action::Left, "left", "Left", 'A'),
    choice(Action::Down, "down", "Down", 'S'),
    choice(Action::Right, "right", "Right", 'D'),
    choice(Action::TurnLeft, "turn-left", "Turn left", 'Q'),
    choice(Action::TurnRight, "turn-right", "Turn right", 'E'),
    choice(Action::Main, "main", "Jump or place", ' '),
    choice(Action::Swap, "swap", "Swap or take back", 'X'),
    choice(Action::Pause, "pause", "Pause", 'P'),
    choice(Action::Restart, "restart", "Start again", 'R'),
    choice(Action::Mute, "mute", "Mute", 'M'),
    choice(Action::FullScreen, "full-screen", "Full screen", 'F'),
];

/// The keys that can be chosen, and the character each is saved as. The rest are
/// spoken for, or not on every keyboard.
const KEYS: [(char, KeyCode); 37] = [
    ('A', KeyCode::A),
    ('B', KeyCode::B),
    ('C', KeyCode::C),
    ('D', KeyCode::D),
    ('E', KeyCode::E),
    ('F', KeyCode::F),
    ('G', KeyCode::G),
    ('H', KeyCode::H),
    ('I', KeyCode::I),
    ('J', KeyCode::J),
    ('K', KeyCode::K),
    ('L', KeyCode::L),
    ('M', KeyCode::M),
    ('N', KeyCode::N),
    ('O', KeyCode::O),
    ('P', KeyCode::P),
    ('Q', KeyCode::Q),
    ('R', KeyCode::R),
    ('S', KeyCode::S),
    ('T', KeyCode::T),
    ('U', KeyCode::U),
    ('V', KeyCode::V),
    ('W', KeyCode::W),
    ('X', KeyCode::X),
    ('Y', KeyCode::Y),
    ('Z', KeyCode::Z),
    (' ', KeyCode::Space),
    ('\t', KeyCode::Tab),
    (',', KeyCode::Comma),
    ('.', KeyCode::Period),
    ('/', KeyCode::Slash),
    (';', KeyCode::Semicolon),
    ('\'', KeyCode::Apostrophe),
    ('[', KeyCode::LeftBracket),
    (']', KeyCode::RightBracket),
    ('-', KeyCode::Minus),
    ('=', KeyCode::Equal),
];

/// The key chosen for each of `CHOICES`. No two are the same.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Keys([char; CHOICES.len()]);

impl Keys {
    pub const USUAL: Keys = {
        let mut keys = [' '; CHOICES.len()];
        let mut at = 0;
        while at < keys.len() {
            keys[at] = CHOICES[at].usual;
            at += 1;
        }
        Keys(keys)
    };

    fn place(action: Action) -> Option<usize> {
        CHOICES.iter().position(|choice| choice.action == action)
    }

    fn key(&self, action: Action) -> Option<KeyCode> {
        let chosen = self.0[Keys::place(action)?];
        let mut keys = KEYS.iter();
        keys.find(|(it, _)| *it == chosen).map(|(_, key)| *key)
    }

    /// What is printed on the key for an action.
    pub fn name(&self, action: Action) -> String {
        match Keys::place(action).map(|place| self.0[place]) {
            Some(' ') => "Space".to_owned(),
            Some('\t') => "Tab".to_owned(),
            Some(key) => key.to_string(),
            None => String::new(),
        }
    }

    /// Chooses a key. If it did something else, that gets the old key instead,
    /// so nothing is ever left without one.
    pub fn choose(&mut self, action: Action, key: char) {
        let Some(place) = Keys::place(action) else {
            return;
        };
        if let Some(other) = self.0.iter().position(|it| *it == key) {
            self.0[other] = self.0[place];
        }
        self.0[place] = key;
    }

    /// The keys saved. If they make no sense together, the usual ones.
    pub fn load(saves: &Saves) -> Keys {
        let mut keys = Keys::USUAL;
        for (key, choice) in keys.0.iter_mut().zip(&CHOICES) {
            let saved = saves.number(&format!("key.{}", choice.id));
            *key = saved.and_then(char::from_u32).unwrap_or(*key);
        }
        let known = |key: &char| KEYS.iter().any(|(it, _)| it == key);
        let once = |key: &char| keys.0.iter().filter(|it| *it == key).count() == 1;
        if keys.0.iter().all(|key| known(key) && once(key)) {
            keys
        } else {
            Keys::USUAL
        }
    }

    pub fn save(&self, saves: &mut Saves) {
        let names = CHOICES.map(|choice| format!("key.{}", choice.id));
        let pairs = names.iter().zip(self.0);
        let pairs: Vec<_> = pairs
            .map(|(name, key)| (name.as_str(), key as u32))
            .collect();
        saves.set_all(&pairs);
    }

    /// Puts the names of the keys into a line, for every `{id}` in it.
    fn fill(&self, line: &str) -> String {
        CHOICES.iter().fold(line.to_owned(), |line, choice| {
            line.replace(&format!("{{{}}}", choice.id), &self.name(choice.action))
        })
    }
}

static CHOSEN: Mutex<Keys> = Mutex::new(Keys::USUAL);

pub(crate) fn keys() -> Keys {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn set_keys(keys: Keys) {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = keys;
}

/// A line about the controls, with the keys the player has chosen.
pub(crate) fn with_keys(line: &str) -> String {
    keys().fill(line)
}

/// While the player picks a new key, keys do nothing else.
static PICKING: AtomicBool = AtomicBool::new(false);

pub(crate) fn start_picking() {
    PICKING.store(true, Ordering::Relaxed);
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Picked {
    Key(char),
    /// Escape or a click: leave it as it was.
    Nothing,
}

/// The new key, once the player has pressed one that can be chosen.
pub(crate) fn picked() -> Option<Picked> {
    if IGNORED.load(Ordering::Relaxed) {
        return None;
    }
    let key = KEYS.iter().find(|(_, key)| is_key_pressed(*key));
    let stop = is_key_pressed(KeyCode::Escape) || is_mouse_button_pressed(MouseButton::Left);
    let picked = if stop {
        Some(Picked::Nothing)
    } else {
        key.map(|(key, _)| Picked::Key(*key))
    };
    if picked.is_some() {
        PICKING.store(false, Ordering::Relaxed);
    }
    picked
}

static IGNORED: AtomicBool = AtomicBool::new(false);

/// From now on no key or button does anything, for demos.
pub(crate) fn ignore_player() {
    IGNORED.store(true, Ordering::Relaxed);
}

fn listening() -> bool {
    !IGNORED.load(Ordering::Relaxed) && !PICKING.load(Ordering::Relaxed)
}

/// Whether the action started this frame.
pub fn pressed(action: Action) -> bool {
    listening()
        && (action.any(&keys(), is_key_pressed)
            || action.button().is_some_and(is_mouse_button_pressed))
}

/// Whether the action is being held.
pub fn held(action: Action) -> bool {
    listening()
        && (action.any(&keys(), is_key_down) || action.button().is_some_and(is_mouse_button_down))
}

/// Whether a click or tap started this frame.
pub(crate) fn clicked() -> bool {
    listening() && is_mouse_button_pressed(MouseButton::Left)
}

/// Each digit's key above the letters and on the number pad. Keys rather than
/// typed characters, so that a Shift still held down does not matter.
const DIGITS: [[KeyCode; 2]; 10] = [
    [KeyCode::Key0, KeyCode::Kp0],
    [KeyCode::Key1, KeyCode::Kp1],
    [KeyCode::Key2, KeyCode::Kp2],
    [KeyCode::Key3, KeyCode::Kp3],
    [KeyCode::Key4, KeyCode::Kp4],
    [KeyCode::Key5, KeyCode::Kp5],
    [KeyCode::Key6, KeyCode::Kp6],
    [KeyCode::Key7, KeyCode::Kp7],
    [KeyCode::Key8, KeyCode::Kp8],
    [KeyCode::Key9, KeyCode::Kp9],
];

/// The digit typed this frame.
pub fn digit() -> Option<usize> {
    let typed = |keys: &[KeyCode; 2]| keys.iter().any(|key| is_key_pressed(*key));
    listening().then(|| DIGITS.iter().position(typed)).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usual_keys_are_all_different_and_can_be_chosen() {
        assert_eq!(Keys::load(&Saves::default()), Keys::USUAL);
        for choice in &CHOICES {
            assert!(Keys::USUAL.key(choice.action).is_some(), "{}", choice.name);
        }
        let mut keys = Keys::USUAL.0.to_vec();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), CHOICES.len());
    }

    #[test]
    fn choosing_a_key_that_is_taken_trades_the_two() {
        let mut keys = Keys::USUAL;
        keys.choose(Action::TurnLeft, 'W');
        assert_eq!(keys.name(Action::TurnLeft), "W");
        assert_eq!(keys.name(Action::Up), "Q");
        keys.choose(Action::Up, 'Q');
        assert_eq!(keys.name(Action::Up), "Q");
        keys.choose(Action::Main, '\t');
        assert_eq!(keys.name(Action::Main), "Tab");
    }

    #[test]
    fn a_new_key_replaces_the_old_one_but_arrows_and_escape_always_work() {
        let mut keys = Keys::USUAL;
        keys.choose(Action::Up, 'I');
        keys.choose(Action::Pause, 'O');
        let does = |action: Action, key| action.any(&keys, |it| it == key);
        assert!(does(Action::Up, KeyCode::I) && does(Action::Up, KeyCode::Up));
        assert!(!does(Action::Up, KeyCode::W));
        // Up still jumps too, wherever it is now.
        assert!(does(Action::Main, KeyCode::I) && !does(Action::Main, KeyCode::W));
        assert!(does(Action::Pause, KeyCode::Escape) && does(Action::Confirm, KeyCode::Enter));
    }

    #[test]
    fn chosen_keys_are_kept_and_nonsense_brings_back_the_usual_ones() {
        let mut saves = Saves::default();
        let mut keys = Keys::USUAL;
        keys.choose(Action::Main, 'J');
        keys.choose(Action::Mute, '\'');
        keys.save(&mut saves);
        assert_eq!(Keys::load(&saves), keys);
        for bad in ['5', 'Q', '\u{7}'] {
            saves.set_all(&[("key.up", bad as u32)]);
            assert_eq!(Keys::load(&saves), Keys::USUAL);
        }
    }

    #[test]
    fn what_a_game_says_about_its_keys_follows_the_choice() {
        let mut keys = Keys::USUAL;
        let line = "{up}{left}{down}{right}, {main} or {turn-left}";
        assert_eq!(keys.fill(line), "WASD, Space or Q");
        keys.choose(Action::Main, 'K');
        assert_eq!(keys.fill(line), "WASD, K or Q");
    }

    #[test]
    fn names_of_keys_in_the_saves_never_change() {
        let ids = CHOICES.map(|choice| choice.id);
        let saved = [
            "up",
            "left",
            "down",
            "right",
            "turn-left",
            "turn-right",
            "main",
            "swap",
            "pause",
            "restart",
            "mute",
            "full-screen",
        ];
        assert!(saved.iter().all(|id| ids.contains(id)));
    }

    #[test]
    fn a_demo_hears_no_key_button_or_click() {
        ignore_player();
        // Asking the window would fail here, as a test has none.
        for action in [Action::Main, Action::Swap, Action::Confirm, Action::Pause] {
            assert!(!pressed(action) && !held(action));
        }
        assert!(!clicked());
        assert_eq!(digit(), None);
        assert_eq!(picked(), None);
    }
}
