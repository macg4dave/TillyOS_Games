//! A list of choices for the keyboard and the touchpad.

use crate::input::{Action, clicked, pressed};
use crate::{Align, Kit, Sound, draw, palette};
use macroquad::prelude::*;

const ROW: f32 = 64.0;
/// Between two columns.
const GAP: f32 = 12.0;

/// What the player did in one frame.
#[derive(Clone, Copy, Default)]
struct Press {
    up: bool,
    down: bool,
    /// To the other column.
    across: bool,
    confirm: bool,
    click: bool,
    pointer: Vec2,
}

pub struct Menu {
    area: Rect,
    /// From the top of one row to the next.
    tall: f32,
    /// How many rows go below each other before the second column begins.
    rows: usize,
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
            tall: ROW,
            rows: usize::MAX,
            selected: 0,
            pointer: None,
            ready_at: now + 0.4,
        }
    }

    /// Starts on another choice than the first.
    pub fn on(self, selected: usize) -> Menu {
        Menu { selected, ..self }
    }

    /// Closer together, with this much from the top of one row to the next.
    pub fn tight(mut self, tall: f32) -> Menu {
        self.tall = tall;
        self.area.h = tall - 8.0;
        self
    }

    /// In two columns that share the width, each of so many `rows`.
    pub fn folded(mut self, rows: usize) -> Menu {
        self.rows = rows;
        self.area.w = (self.area.w - GAP) / 2.0;
        self
    }

    /// The same place on the screen, opened again on this choice.
    pub fn again(&self, selected: usize) -> Menu {
        Menu {
            area: self.area,
            tall: self.tall,
            rows: self.rows,
            ..Menu::new(0.0, 0.0, 0.0).on(selected)
        }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    fn row(&self, index: usize) -> Rect {
        let (column, row) = (index / self.rows, index % self.rows);
        let across = column as f32 * (self.area.w + GAP);
        self.area.offset(vec2(across, row as f32 * self.tall))
    }

    /// Moves the selection among `count` choices, and returns the one picked.
    fn step(&mut self, count: usize, press: Press, now: f64) -> Option<usize> {
        if press.down {
            self.selected = (self.selected + 1) % count;
        }
        if press.up {
            self.selected = (self.selected + count - 1) % count;
        }
        if press.across && self.rows < count {
            let other = (self.selected + self.rows) % (self.rows * 2);
            self.selected = other.min(count - 1);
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
            across: pressed(Action::Left) || pressed(Action::Right),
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
            // Smaller in low rows, and small enough to fit.
            let size = 30.0_f32.min(row.h * 0.55);
            let wide = kit.screen.text_width(choice, size);
            let size = size * ((row.w - 58.0) / wide).min(1.0);
            let y = row.y + row.h / 2.0 + size / 3.0;
            kit.screen
                .text(choice, row.x + 48.0, y, size, front, Align::Left);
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
        across: false,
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
    fn a_folded_menu_goes_across_and_finds_the_pointer_in_both_columns() {
        let mut menu = Menu::opened(100.0, 100.0, 312.0, 0.0).tight(50.0).folded(3);
        let across = Press {
            across: true,
            ..NOTHING
        };
        menu.step(6, across, LATER);
        assert_eq!(menu.selected(), 3);
        menu.step(6, across, LATER);
        assert_eq!(menu.selected(), 0);
        let click = Press {
            click: true,
            pointer: vec2(300.0, 160.0),
            ..NOTHING
        };
        assert_eq!(menu.step(6, click, LATER), Some(4));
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
