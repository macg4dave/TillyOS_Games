//! Things that turn up in more than one game, with the mascots' dark outline.

use crate::{draw, palette};
use macroquad::prelude::*;

const POT: Color = Color::from_hex(0xE9DDF3);

/// A leafy plant in a pot, standing at `x` and `y`.
pub fn plant(x: f32, y: f32) {
    for (dx, dy) in [
        (-30.0, -56.0),
        (30.0, -58.0),
        (-16.0, -84.0),
        (17.0, -82.0),
        (0.0, -70.0),
    ] {
        leaf(vec2(x, y - 32.0), vec2(x + dx, y + dy), 13.0);
    }
    pot(x, y, 25.0, 38.0, POT);
    draw_rectangle(x - 20.0, y - 30.0, 40.0, 7.0, palette::LAVENDER);
}

/// A mug with a heart on it.
pub fn mug(x: f32, y: f32) {
    draw_circle_lines(x + 20.0, y - 24.0, 15.0, 8.0, palette::INK);
    draw_rectangle(x - 24.0, y - 48.0, 44.0, 48.0, palette::INK);
    draw_rectangle(x - 20.0, y - 44.0, 36.0, 40.0, palette::TEAL);
    draw::heart(x - 2.0, y - 24.0, 11.0, palette::PAPER);
}

/// Three books in a pile.
pub fn books(x: f32, y: f32) {
    let books = [
        (84.0, palette::LAVENDER),
        (70.0, palette::CORAL),
        (78.0, palette::TEAL),
    ];
    for (i, (width, colour)) in books.into_iter().enumerate() {
        let top = y - 18.0 * (i + 1) as f32;
        draw_rectangle(x - width / 2.0, top, width, 18.0, palette::INK);
        draw_rectangle(x - width / 2.0 + 3.0, top + 3.0, width - 6.0, 13.0, colour);
        draw_rectangle(x + width / 2.0 - 14.0, top + 5.0, 11.0, 9.0, palette::PAPER);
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
        draw_triangle(a, b, c, colour);
        draw_triangle(a, c, d, colour);
    }
}

pub fn leaf(stem: Vec2, tip: Vec2, half: f32) {
    let middle = stem.lerp(tip, 0.6);
    let side = (tip - stem).normalize_or_zero().perp();
    for (grow, colour) in [(4.0, palette::INK), (0.0, palette::LEAF)] {
        let end = tip + (tip - stem).normalize_or_zero() * grow;
        let (left, right) = (middle + side * (half + grow), middle - side * (half + grow));
        draw_triangle(stem, left, right, colour);
        draw_triangle(end, left, right, colour);
    }
}
