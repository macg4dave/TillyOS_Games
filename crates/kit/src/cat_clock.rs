//! A clock shaped like Dusty, for games against time.

use crate::cast::{Actor, ClockFace};
use crate::draw::{self, Bend};
use crate::palette;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const FUR: Color = Color::from_hex(0x3D2A38);
/// How wide her picture is drawn, and how far the middle of her tummy is above
/// its foot.
const WIDE: f32 = 170.0;
const TUMMY: f32 = 82.0;

pub struct CatClock {
    face: Actor<ClockFace>,
}

impl CatClock {
    pub(crate) fn load() -> CatClock {
        CatClock {
            face: Actor::load(),
        }
    }

    /// Draws it with the dial on her tummy, around `at`. `left` is the share of
    /// the time still to go, and `swing` how far along the tail is in its swing.
    pub fn draw(&self, at: Vec2, left: f32, hurry: bool, swing: f32) {
        tail(at, swing);
        // Her pupils grow when time is short.
        let face = if hurry {
            ClockFace::Hurry
        } else {
            ClockFace::Calm
        };
        let feet = at + vec2(0.0, TUMMY);
        self.face.draw(face, feet, WIDE, Bend::default());
        dial(at, left, hurry);
    }
}

/// The tail hangs behind her and swings, its tip a little late.
fn tail(at: Vec2, swing: f32) {
    let points: Vec<_> = (0..=20_u8)
        .map(|i| {
            let along = f32::from(i) / 20.0;
            let lean = (swing - along * 0.9).sin() * 0.5 * along;
            let way = vec2(lean.sin(), lean.cos());
            let size = 6.0 + (along * PI).sin() * 7.0;
            (at + vec2(0.0, 58.0) + way * along * 92.0, size)
        })
        .collect();
    for (grow, colour) in [(4.0, palette::INK), (0.0, FUR)] {
        let edges = points.windows(2).map(|pair| {
            let (point, size) = pair[1];
            let side = (point - pair[0].0).normalize_or_zero().perp() * (size + grow);
            (point - side, point + side)
        });
        draw::band(&edges.collect::<Vec<_>>(), colour);
        if let Some((tip, size)) = points.last() {
            draw::disc(tip.x, tip.y, size + grow, colour);
        }
    }
}

/// The time left, as a slice that shrinks clockwise.
fn dial(at: Vec2, left: f32, hurry: bool) {
    let colour = if hurry { palette::CORAL } else { palette::GOLD };
    let circle = |size: f32, colour: Color| draw::disc(at.x, at.y, size, colour);
    circle(61.0, palette::INK);
    circle(57.0, palette::PAPER);
    let point = |share: f32, reach: f32| at + Vec2::from_angle((0.75 - share) * TAU) * reach;
    let slices = (left * 48.0).ceil() as u8;
    for i in 0..slices {
        let (from, to) = (f32::from(i) / 48.0, (f32::from(i + 1) / 48.0).min(left));
        draw_triangle(at, point(from, 55.0), point(to, 55.0), colour);
    }
    for i in 0..12_u8 {
        let share = f32::from(i) / 12.0;
        let (a, b) = (point(share, 48.0), point(share, 56.0));
        draw::line(a.x, a.y, b.x, b.y, 3.0, palette::INK);
    }
    let hand = point(left, 50.0);
    draw::line(at.x, at.y, hand.x, hand.y, 5.0, palette::INK);
    circle(30.0, palette::INK);
    circle(27.0, palette::PAPER);
}
