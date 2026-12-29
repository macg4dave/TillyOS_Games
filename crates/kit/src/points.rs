//! Points, or anything else won, that float up from where it happened.

use crate::{Align, Screen, palette};
use macroquad::color::Color;
use macroquad::math::Vec2;
use macroquad::rand;
use std::fmt::Display;

const MUTED: &[Color] = &[
    Color::from_hex(0xD8D0E6),
    Color::from_hex(0xE2D9C8),
    Color::from_hex(0xC9DDD2),
    Color::from_hex(0xE0CCD6),
    Color::from_hex(0xC8D8E6),
];

const GENTLE: &[Color] = &[
    Color::from_hex(0xF5D97E),
    Color::from_hex(0xF4BE9A),
    Color::from_hex(0xAEE3C8),
    Color::from_hex(0xD5B8F2),
    Color::from_hex(0x9FD8F0),
];

const BRIGHT: &[Color] = &[
    palette::GOLD,
    Color::from_hex(0xFFB347),
    Color::from_hex(0x6EE7D8),
    Color::from_hex(0xB8F060),
    Color::from_hex(0xFF8C94),
];

const VIVID: &[Color] = &[
    Color::from_hex(0xFF7B54),
    Color::from_hex(0xFF5E7E),
    Color::from_hex(0x38E8FF),
    Color::from_hex(0xFFE63B),
    Color::from_hex(0x7CFF6B),
];

const ELECTRIC: &[Color] = &[
    Color::from_hex(0xFF3D9A),
    Color::from_hex(0xFF6A00),
    Color::from_hex(0x00F0FF),
    Color::from_hex(0xFFF033),
    Color::from_hex(0xC84DFF),
];

struct Won {
    at: Vec2,
    text: String,
    size: f32,
    colour: Color,
    /// Tilt in radians, kept small so every popup stays easy to read.
    angle: f32,
    /// How lively the popup's bounce and sway are, from 0 to 1.
    energy: f32,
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
            energy: 0.25,
            left: 1.0,
        });
    }

    /// Adds a score popup whose size, colourfulness and movement grow with
    /// `points`, at a fresh readable tilt each time.
    pub fn add_score(&mut self, at: Vec2, points: u32) {
        let (size, choices, energy) = match points {
            0..200 => (30.0, MUTED, 0.15),
            200..400 => (40.0, GENTLE, 0.35),
            400..800 => (52.0, BRIGHT, 0.55),
            800..1600 => (64.0, VIVID, 0.80),
            _ => (76.0, ELECTRIC, 1.0),
        };
        let colour = choices[rand::gen_range(0, choices.len())];
        let angle = rand::gen_range(-0.22, 0.22);
        self.won.push(Won {
            at,
            text: format!("+{points}"),
            size,
            colour,
            angle,
            energy,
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
            let age = 1.0 - won.left;
            // Damped wave: lively at pop-in, settling smoothly as it rises.
            let fade = won.left;
            let wave = (age * (12.0 + won.energy * 14.0)).sin() * fade;
            let lift = age * (50.0 + won.energy * 32.0);
            let sway = wave * won.energy * 12.0;
            let bounce = 1.0 + (age * 16.0).sin().abs() * fade * won.energy * 0.28;
            let size = won.size * bounce;
            let angle = won.angle + wave * won.energy * 0.10;
            // High-frequency punchy shake for bigger scores, fading quickly after pop-in.
            let shake = ((won.energy - 0.45).max(0.0) * 14.0) * fade * fade;
            let jolt_x = (age * 95.0).sin() * shake;
            let jolt_y = (age * 79.0).cos() * shake;
            // Keep the baseline low enough that tall popups never clip off the top.
            let y = (won.at.y - lift).max(size + 12.0) + jolt_y;
            for (shift, colour) in [(3.0, palette::INK), (0.0, won.colour)] {
                let x = won.at.x + sway + jolt_x + shift;
                screen.text_angled(&won.text, x, y + shift, size, colour, Align::Centre, angle);
            }
        }
    }
}
