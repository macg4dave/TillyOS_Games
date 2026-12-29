//! Ruby, who watches from the foot of the screen and cheers.

use crate::cast::{self, Actor};
use crate::{Align, HEIGHT, Screen, draw, palette};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Hops in a cheer, and the seconds and height of each.
const HOPS: f32 = 6.0;
const HOP: f32 = 0.26;
const HIGH: f32 = 12.0;

pub struct Ruby {
    actor: Actor<cast::Ruby>,
    pose: cast::Ruby,
    width: f32,
    cheer: &'static str,
    left: f32,
}

impl Ruby {
    pub fn new(pose: cast::Ruby, width: f32) -> Ruby {
        Ruby {
            actor: Actor::load(),
            pose,
            width,
            cheer: "",
            left: 0.0,
        }
    }

    pub fn cheer(&mut self, text: &'static str) {
        self.cheer = text;
        self.left = cheering(self.left);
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
        let feet = vec2(x, HEIGHT + 14.0 - hop(self.left));
        let still = draw::Bend::default();
        self.actor.draw(self.pose, feet, self.width, still);
        if self.left <= 0.0 {
            return;
        }
        draw::bubble(Rect::new(x - 112.0, 352.0, 224.0, 76.0), Vec2::Y);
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

/// How long to cheer for, with `left` seconds of the last cheer to go. She
/// finishes the hop she is in first.
fn cheering(left: f32) -> f32 {
    HOPS * HOP + left % HOP
}

/// How high she is with `left` seconds of cheering to go.
fn hop(left: f32) -> f32 {
    (left / HOP * PI).sin().abs() * HIGH
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::STEP;

    #[test]
    fn a_cheer_starts_and_ends_on_the_ground_even_when_another_cuts_in() {
        for cut_in in 1..190 {
            let mut left = cheering(0.0);
            let mut last = 0.0;
            for step in 0..600 {
                if step == cut_in {
                    left = cheering(left);
                }
                let now = hop(left);
                assert!((now - last).abs() < 2.0, "from {last} to {now}");
                last = now;
                left = (left - STEP).max(0.0);
            }
            assert_eq!((left, last), (0.0, 0.0));
        }
    }
}
