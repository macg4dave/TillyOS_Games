//! Ruby, who watches from the foot of the screen and cheers.

use crate::{Align, HEIGHT, Screen, draw, palette};
use macroquad::prelude::*;

/// Seconds a cheer lasts.
const CHEER: f32 = 1.6;

pub struct Ruby {
    picture: Texture2D,
    width: f32,
    cheer: &'static str,
    left: f32,
}

impl Ruby {
    pub fn load() -> Ruby {
        Self::with_picture(
            draw::picture(include_bytes!("../../../assets/pictures/ruby-treats.png")),
            230.0,
        )
    }

    pub fn with_picture(picture: Texture2D, width: f32) -> Ruby {
        Ruby {
            picture,
            width,
            cheer: "",
            left: 0.0,
        }
    }

    pub fn cheer(&mut self, text: &'static str) {
        self.cheer = text;
        self.left = CHEER;
    }

    /// Picks a random line, avoiding the one just shown when there is a choice.
    pub fn cheer_from(&mut self, lines: &[&'static str]) {
        if lines.is_empty() {
            return;
        }
        let mut pick = lines[rand::gen_range(0, lines.len())];
        if lines.len() > 1 && pick == self.cheer {
            let index = rand::gen_range(0, lines.len() - 1);
            pick = lines[index + usize::from(lines[index] == self.cheer)];
        }
        self.cheer(pick);
    }

    pub fn step(&mut self, seconds: f32) {
        self.left = (self.left - seconds).max(0.0);
    }

    pub fn draw(&self, screen: &Screen, x: f32) {
        let hop = if self.left > 0.0 {
            (self.left * 12.0).sin().abs() * 12.0
        } else {
            0.0
        };
        let feet = vec2(x, HEIGHT + 14.0 - hop);
        draw::standing(&self.picture, feet, self.width, draw::Pose::default());
        if self.left <= 0.0 {
            return;
        }
        for (grow, colour) in [(5.0, palette::INK), (0.0, palette::PAPER)] {
            let bubble = Rect::new(
                x - 112.0 - grow,
                352.0 - grow,
                224.0 + grow * 2.0,
                76.0 + grow * 2.0,
            );
            draw::panel(bubble, 24.0 + grow, colour);
            let low = 426.0;
            draw_triangle(
                vec2(x - 14.0 - grow, low),
                vec2(x + 14.0 + grow, low),
                vec2(x, low + 22.0 + grow * 1.6),
                colour,
            );
        }
        let width = screen.text_width(self.cheer, 42.0);
        let size = if width > 196.0 {
            (42.0 * 196.0 / width).max(20.0)
        } else {
            42.0
        };
        let y = 390.0 + size / 3.0;
        screen.text(self.cheer, x, y, size, palette::INK, Align::Centre);
    }
}
