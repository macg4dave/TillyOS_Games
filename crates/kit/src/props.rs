//! Things that turn up in more than one game, with the mascots' dark outline.

use crate::{draw, palette};
use macroquad::prelude::*;

const POT: Color = Color::from_hex(0xE9DDF3);
const FUR: Color = Color::from_hex(0x3D2A38);
const EAR: Color = Color::from_hex(0xFB8694);
const EYE: Color = Color::from_hex(0xFAEAEE);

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
    pot(x, y, 25.0, 38.0, palette::INK);
    pot(x, y - 3.0, 21.0, 32.0, POT);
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

/// A tapered pot standing at `y`.
pub fn pot(x: f32, y: f32, half: f32, tall: f32, colour: Color) {
    let foot = half * 0.72;
    let (a, b) = (vec2(x - half, y - tall), vec2(x + half, y - tall));
    let (c, d) = (vec2(x + foot, y), vec2(x - foot, y));
    draw_triangle(a, b, c, colour);
    draw_triangle(a, c, d, colour);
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

/// A clock shaped like a cat, with the dial on her tummy. `left` is the share
/// of the time still to go, and `swing` how far along the tail is in its swing.
pub fn cat_clock(at: Vec2, left: f32, hurry: bool, swing: f32) {
    let ink = palette::INK;
    let circle = |x: f32, y: f32, size: f32, colour: Color| {
        draw_poly(at.x + x, at.y + y, 40, size, 0.0, colour);
    };

    // The tail hangs behind her and swings, its tip a little late.
    let tail = (0..=14_u8).map(|i| {
        let along = f32::from(i) / 14.0;
        let lean = (swing - along * 0.9).sin() * 0.5 * along;
        let way = vec2(lean.sin(), lean.cos());
        let size = 6.0 + (along * std::f32::consts::PI).sin() * 7.0;
        (vec2(0.0, 58.0) + way * along * 92.0, size)
    });
    for (grow, colour) in [(4.0, ink), (0.0, FUR)] {
        for (point, size) in tail.clone() {
            circle(point.x, point.y, size + grow, colour);
        }
    }

    // Ears, then body, then head.
    for side in [-1.0, 1.0] {
        let ear = |grow: f32, colour: Color| {
            let place = |x: f32, y: f32| at + vec2(side * x, y);
            draw_triangle(
                place(8.0 - grow, -128.0 + grow),
                place(52.0 + grow, -112.0 + grow),
                place(42.0 + grow * 0.6, -158.0 - grow * 1.6),
                colour,
            );
        };
        ear(4.0, ink);
        ear(0.0, FUR);
        ear(-8.0, EAR);
    }
    circle(0.0, 0.0, 74.0, ink);
    circle(0.0, 0.0, 70.0, FUR);
    for (grow, colour) in [(4.0, ink), (0.0, FUR)] {
        let (wide, tall) = (54.0 + grow, 42.0 + grow);
        draw_ellipse(at.x, at.y - 100.0, wide, tall, 0.0, colour);
    }

    for side in [-1.0, 1.0] {
        let eye = vec2(at.x + side * 21.0, at.y - 104.0);
        draw_ellipse(eye.x, eye.y, 15.0, 17.0, 0.0, ink);
        draw_ellipse(eye.x, eye.y, 13.0, 15.0, 0.0, EYE);
        draw_ellipse(eye.x, eye.y + 1.0, 9.0, 12.0, 0.0, palette::LAVENDER);
        // Her pupils grow when time is short.
        let pupil = if hurry { 7.0 } else { 4.0 };
        draw_ellipse(eye.x, eye.y + 1.0, pupil, 9.0, 0.0, ink);
        draw_poly(eye.x - 4.0, eye.y - 5.0, 10, 3.0, 0.0, WHITE);
        for (rise, tip) in [(-4.0, -9.0), (0.0, 0.0), (4.0, 9.0)] {
            let root = vec2(at.x + side * 38.0, at.y - 82.0 + rise);
            let end = root + vec2(side * 34.0, tip);
            let thick = vec2(0.0, 1.5);
            draw_triangle(root - thick, root + thick, end, WHITE);
        }
        draw_line(at.x, at.y - 76.0, at.x + side * 7.0, at.y - 80.0, 2.5, EAR);
    }
    draw_poly(at.x, at.y - 84.0, 3, 6.0, 90.0, EAR);

    // The dial: time left as a slice that shrinks clockwise.
    let colour = if hurry { palette::CORAL } else { palette::GOLD };
    circle(0.0, 0.0, 61.0, ink);
    circle(0.0, 0.0, 57.0, palette::PAPER);
    let point = |share: f32, reach: f32| {
        let angle = (0.75 - share) * std::f32::consts::TAU;
        at + Vec2::from_angle(angle) * reach
    };
    let slices = (left * 48.0).ceil() as u8;
    for i in 0..slices {
        let (from, to) = (f32::from(i) / 48.0, (f32::from(i + 1) / 48.0).min(left));
        draw_triangle(at, point(from, 55.0), point(to, 55.0), colour);
    }
    for i in 0..12_u8 {
        let share = f32::from(i) / 12.0;
        let (a, b) = (point(share, 48.0), point(share, 56.0));
        draw_line(a.x, a.y, b.x, b.y, 3.0, ink);
    }
    let hand = point(left, 50.0);
    draw_line(at.x, at.y, hand.x, hand.y, 5.0, ink);
    circle(0.0, 0.0, 30.0, ink);
    circle(0.0, 0.0, 27.0, palette::PAPER);
}
