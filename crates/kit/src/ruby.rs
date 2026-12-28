//! Ruby, who watches from the foot of the screen and cheers.

use crate::{Align, HEIGHT, Screen, draw, palette};
use macroquad::prelude::*;

/// Seconds a cheer lasts.
const CHEER: f32 = 1.6;

pub struct Ruby {
    picture: Texture2D,
    cheer: &'static str,
    left: f32,
}

impl Ruby {
    pub fn load() -> Ruby {
        Ruby {
            picture: draw::picture(include_bytes!("../../../assets/pictures/ruby-treats.png")),
            cheer: "",
            left: 0.0,
        }
    }

    pub fn cheer(&mut self, text: &'static str) {
        self.cheer = text;
        self.left = CHEER;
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
        draw::standing(&self.picture, feet, 230.0, draw::Pose::default());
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
        screen.text(self.cheer, x, 404.0, 42.0, palette::INK, Align::Centre);
    }
}
