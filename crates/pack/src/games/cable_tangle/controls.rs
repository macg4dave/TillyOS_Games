//! What the player does with the keys and the pointer in Cable Tangle.

use super::board::{Place, Side};
use super::sim::Input;

/// Seconds an arrow key is held before it repeats, and between repeats.
const HOLD: f32 = 0.28;
const REPEAT: f32 = 0.09;

/// Lets a held arrow key repeat, after a moment.
#[derive(Default)]
pub struct Repeat {
    /// When a held key next counts.
    again: f32,
}

impl Repeat {
    /// Which way to move now, from the arrows just pressed and those held.
    pub fn next(&mut self, now: f32, pressed: Option<Side>, held: Option<Side>) -> Option<Side> {
        if pressed.is_some() {
            self.again = now + HOLD;
            pressed
        } else if now >= self.again {
            self.again = now + REPEAT;
            held
        } else {
            None
        }
    }
}

/// What the player did in one frame, besides the arrows.
#[derive(Clone, Copy, Default)]
pub struct Touch {
    /// The square under the pointer, and whether the pointer has moved.
    pub under: Option<Place>,
    pub moved: bool,
    pub click: bool,
    /// With two fingers.
    pub tap: bool,
    pub confirm: bool,
    /// Quarter turns to the right.
    pub turn: usize,
    pub patch: bool,
}

impl Touch {
    /// Adds this to `waiting`, which a frame without a step has not used yet.
    pub fn add_to(self, waiting: Input, go: Option<Side>) -> Input {
        // A click acts on the square under the pointer, wherever the cursor has
        // gone since, and beside the board it does nothing.
        let touch = (self.click || self.tap) && self.under.is_some();
        let press = self.confirm || self.click && touch;
        let patch = self.patch || self.tap && touch;
        Input {
            point: self.under.filter(|_| self.moved || touch).or(waiting.point),
            go: go.or(waiting.go),
            press: waiting.press || press,
            turn: (waiting.turn + self.turn) % 4,
            patch: waiting.patch || patch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::{LEFT, UP};
    use super::*;

    #[test]
    fn a_held_arrow_waits_and_then_repeats() {
        let mut repeat = Repeat::default();
        let mut moves = Vec::new();
        assert_eq!(repeat.next(1.0, Some(UP), Some(UP)), Some(UP));
        for frame in 1..=60_u8 {
            let time = f32::from(frame) / 60.0;
            if repeat.next(1.0 + time, None, Some(UP)).is_some() {
                moves.push(time);
            }
        }
        assert!((HOLD..HOLD + 0.03).contains(&moves[0]), "{moves:?}");
        assert!((7..=8).contains(&moves.len()), "{moves:?}");
        // Another press counts at once, and letting go stops.
        assert_eq!(repeat.next(2.01, Some(LEFT), Some(LEFT)), Some(LEFT));
        assert_eq!(repeat.next(3.0, None, None), None);
    }

    #[test]
    fn a_click_or_tap_beside_the_board_does_nothing() {
        for (click, tap) in [(true, false), (false, true)] {
            let touch = Touch {
                moved: true,
                click,
                tap,
                ..Touch::default()
            };
            let input = touch.add_to(Input::default(), None);
            assert!(!input.press && !input.patch && input.point.is_none());
            let on_board = Touch {
                under: Some((2, 3)),
                moved: false,
                ..touch
            };
            let input = on_board.add_to(Input::default(), None);
            assert_eq!((input.press, input.patch), (click, tap));
            assert_eq!(input.point, Some((2, 3)));
        }
    }

    #[test]
    fn a_resting_pointer_does_not_hold_the_cursor() {
        let mut touch = Touch {
            under: Some((2, 3)),
            confirm: true,
            ..Touch::default()
        };
        let input = touch.add_to(Input::default(), Some(UP));
        assert_eq!((input.point, input.go, input.press), (None, Some(UP), true));
        touch.moved = true;
        assert_eq!(touch.add_to(input, None).point, Some((2, 3)));
    }

    #[test]
    fn turns_wait_for_the_next_step_and_add_up() {
        let turn = |turn| Touch {
            turn,
            ..Touch::default()
        };
        let waiting = turn(1).add_to(Input::default(), None);
        assert_eq!(turn(1).add_to(waiting, None).turn, 2);
        // Right and then left is no turn at all.
        assert_eq!(turn(3).add_to(waiting, None).turn, 0);
    }

    #[test]
    fn a_press_waits_for_the_next_step() {
        let press = Touch {
            under: Some((2, 3)),
            click: true,
            ..Touch::default()
        };
        let waiting = press.add_to(Input::default(), Some(LEFT));
        let input = Touch::default().add_to(waiting, None);
        assert!(input.press);
        assert_eq!((input.point, input.go), (Some((2, 3)), Some(LEFT)));
    }
}
