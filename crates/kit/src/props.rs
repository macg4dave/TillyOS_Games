//! Things that turn up in more than one game, with the mascots' dark outline.

use crate::cast::{Actor, Prop};
use crate::draw::{self, Bend};
use crate::palette;
use macroquad::prelude::*;

/// The pictures of plants, mugs and books.
pub struct Props(Actor<Prop>);

impl Props {
    pub fn load() -> Props {
        Props(Actor::load())
    }

    /// Draws one standing at `x` and `y`, leaning by `tilt` radians.
    pub fn draw(&self, prop: Prop, x: f32, y: f32, tilt: f32) {
        let (wide, right) = match prop {
            Prop::Plant => (100.0, 0.0),
            // Its handle sticks out to the right.
            Prop::Mug => (80.0, 5.0),
            Prop::Books => (96.0, 0.0),
        };
        // The pictures have a little space below.
        let feet = vec2(x + right, y + 2.0);
        let bend = Bend {
            tilt,
            ..Bend::default()
        };
        self.0.draw(prop, feet, wide, bend);
    }
}

/// A tapered pot standing at `y`, `half` as wide on each side at the top.
pub fn pot(x: f32, y: f32, half: f32, tall: f32, colour: Color) {
    for (half, tall, y, colour) in [
        (half, tall, y, palette::INK),
        (half - 4.0, tall - 6.0, y - 3.0, colour),
    ] {
        let foot = half * 0.72;
        let (a, b) = (vec2(x - half, y - tall), vec2(x + half, y - tall));
        let (c, d) = (vec2(x + foot, y), vec2(x - foot, y));
        draw::shape(&[a, b, c, d], colour);
    }
}

pub fn leaf(stem: Vec2, tip: Vec2, half: f32) {
    let middle = stem.lerp(tip, 0.6);
    let side = (tip - stem).normalize_or_zero().perp();
    for (grow, colour) in [(4.0, palette::INK), (0.0, palette::LEAF)] {
        let end = tip + (tip - stem).normalize_or_zero() * grow;
        let (left, right) = (middle + side * (half + grow), middle - side * (half + grow));
        draw::shape(&[stem, left, end, right], colour);
    }
}
