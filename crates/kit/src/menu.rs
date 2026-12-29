//! A list of choices for the keyboard and the touchpad.

use crate::input::{Action, pressed};
use crate::{Align, Kit, Sound, draw, palette};
use macroquad::prelude::*;

const ROW: f32 = 64.0;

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
        Menu {
            area: Rect::new(x, y, width, ROW - 10.0),
            selected: 0,
            pointer: None,
            ready_at: get_time() + 0.4,
        }
    }

    /// Starts on another choice than the first.
    pub fn on(self, selected: usize) -> Menu {
        Menu { selected, ..self }
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    fn row(&self, index: usize) -> Rect {
        self.area.offset(vec2(0.0, index as f32 * ROW))
    }

    /// Draws the choices and returns the one picked in this frame.
    pub fn show(&mut self, kit: &Kit, choices: &[&str]) -> Option<usize> {
        let before = self.selected;
        let count = choices.len();
        if pressed(Action::Down) {
            self.selected = (self.selected + 1) % count;
        }
        if pressed(Action::Up) {
            self.selected = (self.selected + count - 1) % count;
        }

        let pointer = kit.screen.mouse();
        let under = (0..count).find(|index| self.row(*index).contains(pointer));
        let last = self.pointer.replace(pointer);
        if last.is_some_and(|last| last != pointer) {
            self.selected = under.unwrap_or(self.selected);
        }
        let clicked = under.filter(|_| is_mouse_button_pressed(MouseButton::Left));
        self.selected = clicked.unwrap_or(self.selected);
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
                draw_poly(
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

        let picked = clicked
            .or_else(|| pressed(Action::Confirm).then_some(self.selected))
            .filter(|_| get_time() >= self.ready_at);
        if picked.is_some() {
            kit.sounds.play(Sound::Select);
        }
        picked
    }
}
