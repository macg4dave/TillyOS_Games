//! A list of choices for the keyboard and the touchpad.

use crate::input::{Action, clicked, pressed};
use crate::{Align, Kit, Sound, draw, palette};
use macroquad::prelude::*;

const ROW: f32 = 64.0;

/// What the player did in one frame.
#[derive(Clone, Copy, Default)]
struct Press {
    up: bool,
    down: bool,
    confirm: bool,
    click: bool,
    pointer: Vec2,
}

pub struct Menu {
    area: Rect,
    selected: usize,
    /// Ignores presses at first, so mashing jump as a game ends picks nothing.
    ready_at: f64,
    /// The pointer only takes over the selection when it moves.
    pointer: Option<Vec2>,
}

impl Menu {
    /// A menu whose first row starts at the top left of this width.
    pub fn new(x: f32, y: f32, width: f32) -> Menu {
        Menu::opened(x, y, width, get_time())
    }

    fn opened(x: f32, y: f32, width: f32, now: f64) -> Menu {
        Menu {
            area: Rect::new(x, y, width, ROW - 10.0),
            selected: 0,
            pointer: None,
            ready_at: now + 0.4,
        }
    }

    /// Starts on another choice than the first.
    pub fn on(self, selected: usize) -> Menu {
        Menu { selected, ..self }
    }

    /// The same place on the screen, opened again on this choice.
    pub fn again(&self, selected: usize) -> Menu {
        Menu::new(self.area.x, self.area.y, self.area.w).on(selected)
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    fn row(&self, index: usize) -> Rect {
        self.area.offset(vec2(0.0, index as f32 * ROW))
    }

    /// Moves the selection among `count` choices, and returns the one picked.
    fn step(&mut self, count: usize, press: Press, now: f64) -> Option<usize> {
        if press.down {
            self.selected = (self.selected + 1) % count;
        }
        if press.up {
            self.selected = (self.selected + count - 1) % count;
        }

        let under = (0..count).find(|index| self.row(*index).contains(press.pointer));
        let last = self.pointer.replace(press.pointer);
        if last.is_some_and(|last| last != press.pointer) {
            self.selected = under.unwrap_or(self.selected);
        }
        let clicked = under.filter(|_| press.click);
        self.selected = clicked.unwrap_or(self.selected);
        clicked
            .or_else(|| press.confirm.then_some(self.selected))
            .filter(|_| now >= self.ready_at)
    }

    /// Draws the choices and returns the one picked in this frame.
    pub fn show(&mut self, kit: &Kit, choices: &[&str]) -> Option<usize> {
        let before = self.selected;
        let press = Press {
            up: pressed(Action::Up),
            down: pressed(Action::Down),
            confirm: pressed(Action::Confirm),
            click: clicked(),
            pointer: kit.screen.mouse(),
        };
        let picked = self.step(choices.len(), press, get_time());
        if self.selected != before {
            kit.sounds.play(Sound::Select);
        }

        for (index, choice) in choices.iter().enumerate() {
            let row = self.row(index);
            let chosen = index == self.selected;
            let (back, front) = if chosen {
                (palette::PAPER, palette::INK)
            } else {
                (palette::INK, palette::PAPER)
            };
            draw::panel(row, 16.0, back);
            if chosen {
                draw::poly(
                    row.x + 26.0,
                    row.y + row.h / 2.0,
                    3,
                    10.0,
                    0.0,
                    palette::LAVENDER,
                );
            }
            kit.screen
                .text(choice, row.x + 48.0, row.y + 37.0, 30.0, front, Align::Left);
        }

        if picked.is_some() {
            kit.sounds.play(Sound::Select);
        }
        picked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Well after a menu opens.
    const LATER: f64 = 5.0;
    const NOTHING: Press = Press {
        up: false,
        down: false,
        confirm: false,
        click: false,
        pointer: Vec2::ZERO,
    };

    fn menu() -> Menu {
        Menu::opened(100.0, 100.0, 300.0, 0.0)
    }

    fn over(row: usize) -> Vec2 {
        vec2(150.0, 110.0 + row as f32 * ROW)
    }

    #[test]
    fn the_keys_go_round_both_ends() {
        let mut menu = menu();
        let up = Press {
            up: true,
            ..NOTHING
        };
        let down = Press {
            down: true,
            ..NOTHING
        };
        assert_eq!(menu.step(3, up, LATER), None);
        assert_eq!(menu.selected(), 2);
        menu.step(3, down, LATER);
        assert_eq!(menu.selected(), 0);
        menu.step(3, down, LATER);
        assert_eq!(menu.selected(), 1);
    }

    #[test]
    fn mashing_a_button_as_a_menu_opens_picks_nothing() {
        let mut menu = menu().on(1);
        let confirm = Press {
            confirm: true,
            ..NOTHING
        };
        let click = Press {
            click: true,
            pointer: over(0),
            ..NOTHING
        };
        assert_eq!(menu.step(3, confirm, 0.1), None);
        assert_eq!(menu.step(3, confirm, LATER), Some(1));
        assert_eq!(menu.step(3, click, 0.1), None);
        assert_eq!(menu.step(3, click, LATER), Some(0));
    }

    #[test]
    fn a_resting_pointer_leaves_the_selection_alone_but_a_moving_one_takes_it() {
        let mut menu = menu().on(2);
        let mut rest = NOTHING;
        rest.pointer = over(0);
        for _ in 0..3 {
            menu.step(3, rest, LATER);
            assert_eq!(menu.selected(), 2);
        }
        rest.pointer = over(1);
        menu.step(3, rest, LATER);
        assert_eq!(menu.selected(), 1);
    }

    #[test]
    fn a_click_picks_what_is_under_it_and_nothing_beside_the_menu() {
        let mut menu = menu();
        let mut click = Press {
            click: true,
            pointer: over(2),
            ..NOTHING
        };
        assert_eq!(menu.step(3, click, LATER), Some(2));
        // Below the last choice, and between two of them.
        for beside in [over(3), vec2(150.0, 100.0 + ROW - 5.0)] {
            click.pointer = beside;
            assert_eq!(menu.step(3, click, LATER), None);
        }
    }
}
