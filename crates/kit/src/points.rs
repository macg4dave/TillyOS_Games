//! Points, or anything else won, that float up from where it happened.

use crate::{Align, Screen, palette};
use macroquad::math::Vec2;
use std::fmt::Display;

struct Won {
    at: Vec2,
    text: String,
    /// Counts down from 1 to 0.
    left: f32,
}

#[derive(Default)]
pub struct Points {
    won: Vec<Won>,
}

impl Points {
    pub fn add(&mut self, at: Vec2, won: impl Display) {
        let text = format!("+{won}");
        self.won.push(Won {
            at,
            text,
            left: 1.0,
        });
    }

    pub fn step(&mut self, seconds: f32) {
        self.won.retain_mut(|won| {
            won.left -= seconds;
            won.left > 0.0
        });
    }

    pub fn draw(&self, screen: &Screen) {
        for won in &self.won {
            let y = won.at.y - (1.0 - won.left) * 50.0;
            for (shift, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
                let x = won.at.x + shift;
                screen.text(&won.text, x, y + shift, 44.0, colour, Align::Centre);
            }
        }
    }
}
