//! Points, or anything else won, that float up from where it happened.

use crate::{Align, Screen, palette};
use macroquad::color::Color;
use macroquad::math::Vec2;
use macroquad::rand;
use std::fmt::Display;

struct Won {
    at: Vec2,
    text: String,
    size: f32,
    colour: Color,
    /// Tilt in radians, kept small so every popup stays easy to read.
    angle: f32,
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
            size: 44.0,
            colour: palette::GOLD,
            angle: 0.0,
            left: 1.0,
        });
    }

    /// Adds a score popup whose size and colour grow with `points`, at a fresh
    /// readable tilt each time.
    pub fn add_score(&mut self, at: Vec2, points: u32) {
        let (size, colour) = match points {
            0..60 => (30.0, Color::from_hex(0xD8D0E6)),
            60..150 => (40.0, Color::from_hex(0xF5D97E)),
            150..300 => (52.0, palette::GOLD),
            300..600 => (64.0, Color::from_hex(0xFF7B54)),
            _ => (76.0, Color::from_hex(0xFF4D8D)),
        };
        let angle = rand::gen_range(-0.22, 0.22);
        self.won.push(Won {
            at,
            text: format!("+{points}"),
            size,
            colour,
            angle,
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
            for (shift, colour) in [(3.0, palette::INK), (0.0, won.colour)] {
                let x = won.at.x + shift;
                screen.text_angled(
                    &won.text,
                    x,
                    y + shift,
                    won.size,
                    colour,
                    Align::Centre,
                    won.angle,
                );
            }
        }
    }
}
