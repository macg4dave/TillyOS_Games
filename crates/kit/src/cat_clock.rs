//! A clock shaped like a cat, for games against time.

use crate::palette;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const FUR: Color = Color::from_hex(0x3D2A38);
const EAR: Color = Color::from_hex(0xFB8694);
const EYE: Color = Color::from_hex(0xFAEAEE);
/// An outline this much bigger, then the fur on top.
const FURRY: [(f32, Color); 2] = [(4.0, palette::INK), (0.0, FUR)];

/// Draws it with the dial on her tummy, around `at`. `left` is the share of the
/// time still to go, and `swing` how far along the tail is in its swing.
pub fn cat_clock(at: Vec2, left: f32, hurry: bool, swing: f32) {
    tail(at, swing);
    for side in [-1.0, 1.0] {
        ear(at, side);
    }
    circle(at, 74.0, palette::INK);
    circle(at, 70.0, FUR);
    for (grow, colour) in FURRY {
        let (wide, tall) = (54.0 + grow, 42.0 + grow);
        draw_ellipse(at.x, at.y - 100.0, wide, tall, 0.0, colour);
    }
    for side in [-1.0, 1.0] {
        half_face(at, side, hurry);
    }
    draw_poly(at.x, at.y - 84.0, 3, 6.0, 90.0, EAR);
    dial(at, left, hurry);
}

fn circle(at: Vec2, size: f32, colour: Color) {
    draw_poly(at.x, at.y, 40, size, 0.0, colour);
}

/// The tail hangs behind her and swings, its tip a little late.
fn tail(at: Vec2, swing: f32) {
    let points = (0..=14_u8).map(|i| {
        let along = f32::from(i) / 14.0;
        let lean = (swing - along * 0.9).sin() * 0.5 * along;
        let way = vec2(lean.sin(), lean.cos());
        let size = 6.0 + (along * PI).sin() * 7.0;
        (at + vec2(0.0, 58.0) + way * along * 92.0, size)
    });
    for (grow, colour) in FURRY {
        for (point, size) in points.clone() {
            circle(point, size + grow, colour);
        }
    }
}

fn ear(at: Vec2, side: f32) {
    let place = |x: f32, y: f32| at + vec2(side * x, y);
    for (grow, colour) in FURRY.into_iter().chain([(-8.0, EAR)]) {
        draw_triangle(
            place(8.0 - grow, -128.0 + grow),
            place(52.0 + grow, -112.0 + grow),
            place(42.0 + grow * 0.6, -158.0 - grow * 1.6),
            colour,
        );
    }
}

/// An eye, whiskers and half a smile.
fn half_face(at: Vec2, side: f32, hurry: bool) {
    let eye = at + vec2(side * 21.0, -104.0);
    let oval = |down: f32, wide: f32, tall: f32, colour: Color| {
        draw_ellipse(eye.x, eye.y + down, wide, tall, 0.0, colour);
    };
    oval(0.0, 15.0, 17.0, palette::INK);
    oval(0.0, 13.0, 15.0, EYE);
    oval(1.0, 9.0, 12.0, palette::LAVENDER);
    // Her pupils grow when time is short.
    oval(1.0, if hurry { 7.0 } else { 4.0 }, 9.0, palette::INK);
    draw_poly(eye.x - 4.0, eye.y - 5.0, 10, 3.0, 0.0, WHITE);
    for (rise, tip) in [(-4.0, -9.0), (0.0, 0.0), (4.0, 9.0)] {
        let root = at + vec2(side * 38.0, -82.0 + rise);
        let end = root + vec2(side * 34.0, tip);
        let thick = vec2(0.0, 1.5);
        draw_triangle(root - thick, root + thick, end, WHITE);
    }
    draw_line(at.x, at.y - 76.0, at.x + side * 7.0, at.y - 80.0, 2.5, EAR);
}

/// The time left, as a slice that shrinks clockwise.
fn dial(at: Vec2, left: f32, hurry: bool) {
    let colour = if hurry { palette::CORAL } else { palette::GOLD };
    circle(at, 61.0, palette::INK);
    circle(at, 57.0, palette::PAPER);
    let point = |share: f32, reach: f32| at + Vec2::from_angle((0.75 - share) * TAU) * reach;
    let slices = (left * 48.0).ceil() as u8;
    for i in 0..slices {
        let (from, to) = (f32::from(i) / 48.0, (f32::from(i + 1) / 48.0).min(left));
        draw_triangle(at, point(from, 55.0), point(to, 55.0), colour);
    }
    for i in 0..12_u8 {
        let share = f32::from(i) / 12.0;
        let (a, b) = (point(share, 48.0), point(share, 56.0));
        draw_line(a.x, a.y, b.x, b.y, 3.0, palette::INK);
    }
    let hand = point(left, 50.0);
    draw_line(at.x, at.y, hand.x, hand.y, 5.0, palette::INK);
    circle(at, 30.0, palette::INK);
    circle(at, 27.0, palette::PAPER);
}
