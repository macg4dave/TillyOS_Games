//! What the balls of wool look like: the wool, and the marks that tell them
//! apart.

use super::board::{Ball, Kind, R, RAINBOW};
use kit::draw::Spinner;
use kit::{draw, palette};
use macroquad::prelude::*;

pub const TWINE: Color = Color::from_hex(0xE9DDF3);
const BLACK: Color = Color::from_hex(0x3A363F);
/// As wide as a ball is drawn: the picture has a little space around it.
pub const BALL: f32 = R * 2.0 + 2.0;

/// A ball in sight.
pub struct Seen {
    pub at: Vec2,
    /// In whole turns.
    pub spin: f32,
    pub ball: Ball,
}

/// Draws the wool of every ball, without its marks.
pub fn draw_wool(wool: &Spinner, balls: &[Seen]) {
    for Seen { at, spin, ball } in balls {
        if ball.colour == RAINBOW {
            wool.draw(*spin, *at, BALL, rainbow(*spin));
            continue;
        }
        let colour = if ball.kind == Kind::Black {
            BLACK
        } else {
            yarn(ball.colour)
        };
        wool.draw(*spin, *at, BALL, colour);
    }
}

/// The wool of a rainbow ball, which goes through every colour in a turn.
pub fn rainbow(turn: f32) -> Color {
    let along = turn.rem_euclid(1.0) * RAINBOW as f32;
    let colour = along as usize;
    let next = yarn((colour + 1) % RAINBOW);
    draw::mix(yarn(colour % RAINBOW), next, along.fract())
}

/// The wool for each colour in the rules, the most different ones first.
pub fn yarn(colour: usize) -> Color {
    if colour == RAINBOW {
        return palette::PAPER;
    }
    palette::yarn([0, 2, 5, 3, 1, 6][colour % 6])
}

/// What tells one ball from another: the label for its colour, and string, a
/// bell, a drop of dye or a second label for what is special about it.
pub fn draw_marks(balls: &[Seen]) {
    for Seen { at, ball, .. } in balls {
        match ball.kind {
            Kind::Black => {
                draw_black_mark(*at);
                continue;
            }
            Kind::Knotted => {
                // The second string goes round the edge.
                for (size, thick, colour) in [(21.0, 7.0, palette::INK), (22.5, 4.0, TWINE)] {
                    draw::ring(at.x, at.y, size, thick, colour);
                }
                draw_string(*at);
            }
            Kind::Tangled => draw_string(*at),
            _ => {}
        }
        draw_badge(*at, ball.colour, 1.0);
    }
    // Last, as they hang over the balls beside them.
    for Seen { at, ball, .. } in balls {
        match ball.kind {
            Kind::Bell => draw_bell(*at + vec2(15.0, 12.0)),
            Kind::Clock => draw_clock(*at + vec2(15.0, 13.0)),
            Kind::Dye => draw_drop(*at + vec2(15.0, 13.0), yarn(ball.colour)),
            Kind::TwoTone => {
                let at = *at + vec2(14.0, 14.0);
                draw::poly(at.x, at.y, 20, 13.0, 0.0, palette::INK);
                draw::poly(at.x, at.y, 20, 11.0, 0.0, yarn(ball.next));
                draw_badge(at, ball.next, 0.6);
            }
            _ => {}
        }
    }
}

/// A pale rim, to show against the dark box, and an arrow, as it can only fall.
fn draw_black_mark(at: Vec2) {
    let Vec2 { x, y } = at;
    draw::ring(x, y, 22.5, 2.5, TWINE);
    draw_rectangle(x - 3.5, y - 11.0, 7.0, 12.0, palette::PAPER);
    let (left, right) = (vec2(x - 10.0, y), vec2(x + 10.0, y));
    draw::shape(&[left, right, vec2(x, y + 12.0)], palette::PAPER);
}

/// A little clock with a dark outline.
fn draw_clock(at: Vec2) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    draw::poly(x, y, 20, 12.5, 0.0, ink);
    draw::poly(x, y, 20, 9.5, 0.0, palette::GOLD);
    draw::line(x, y, x, y - 6.0, 2.5, ink);
    draw::line(x, y, x + 4.5, y + 2.0, 2.5, ink);
}

/// A drop of dye with a dark outline.
fn draw_drop(at: Vec2, dye: Color) {
    let Vec2 { x, y } = at;
    for (grow, colour) in [(3.0, palette::INK), (0.0, dye)] {
        let side = 7.0 + grow;
        draw::poly(x, y + 2.0, 16, 7.5 + grow, 0.0, colour);
        let tip = vec2(x, y - 13.0 - grow * 1.6);
        draw::shape(&[tip, vec2(x - side, y), vec2(x + side, y)], colour);
    }
    draw::poly(x - 2.5, y + 2.0, 8, 2.0, 0.0, palette::PAPER);
}

/// String tied around a ball like a parcel.
fn draw_string(at: Vec2) {
    for (thick, colour) in [(7.0, palette::INK), (4.0, TWINE)] {
        for turn in 0..4_u8 {
            let out = Vec2::from_angle(f32::from(turn) * std::f32::consts::FRAC_PI_2 + 0.35);
            let (middle, along) = (at + out * 11.0, out.perp() * 22.0);
            let (a, b) = (middle - along, middle + along);
            draw::line(a.x, a.y, b.x, b.y, thick, colour);
        }
    }
}

/// A little gold bell with a dark outline.
fn draw_bell(at: Vec2) {
    let Vec2 { x, y } = at;
    for (grow, colour) in [(2.5, palette::INK), (0.0, palette::GOLD)] {
        draw::poly(x, y + 9.0, 10, 3.5 + grow, 0.0, colour);
        draw::poly(x, y - 3.0, 16, 7.5 + grow, 0.0, colour);
        let (top, low) = (7.5 + grow, 11.0 + grow);
        let (a, b) = (vec2(x - top, y - 3.0), vec2(x + top, y - 3.0));
        let (c, d) = (vec2(x + low, y + 7.0 + grow), vec2(x - low, y + 7.0 + grow));
        draw::shape(&[a, b, c, d], colour);
    }
    draw_rectangle(x - 9.0, y + 3.0, 18.0, 1.5, palette::INK);
}

/// A label with a shape for each colour, to tell the wool apart without it.
pub fn draw_badge(at: Vec2, colour: usize, scale: f32) {
    let Vec2 { x, y } = at;
    let ink = palette::INK;
    let dot = |dx: f32, dy: f32, size: f32, colour: Color| {
        draw::poly(
            x + dx * scale,
            y + dy * scale,
            20,
            size * scale,
            0.0,
            colour,
        );
    };
    dot(0.0, 0.0, 14.0, ink);
    dot(0.0, 0.0, 12.0, palette::PAPER);
    match colour {
        // A star on every colour, as it goes with them all.
        RAINBOW => {
            for i in 0..RAINBOW {
                let side = |at: usize| Vec2::from_angle((at as f32 * 60.0).to_radians());
                let wedge = [
                    at,
                    at + side(i) * 12.0 * scale,
                    at + side(i + 1) * 12.0 * scale,
                ];
                draw::shape(&wedge, yarn(i));
            }
            let up = -std::f32::consts::FRAC_PI_2;
            draw::star(x, y, 11.0 * scale, up, ink);
            draw::star(x, y, 7.0 * scale, up, palette::PAPER);
        }
        0 => draw::heart(x, y - scale, 8.0 * scale, ink),
        1 => {
            for i in 0..5_u8 {
                let way = Vec2::from_angle((f32::from(i) * 72.0 - 90.0).to_radians()) * scale;
                let side = way.perp() * 4.0;
                draw::shape(&[at + way * 10.0, at + side, at - side], ink);
            }
        }
        2 => {
            dot(-1.0, 0.0, 9.0, ink);
            dot(3.5, -2.0, 7.5, palette::PAPER);
        }
        3 => draw::poly(x, y + 1.5 * scale, 3, 10.0 * scale, -90.0, ink),
        4 => {
            let half = 6.5 * scale;
            draw_rectangle(x - half, y - half, half * 2.0, half * 2.0, ink);
        }
        _ => {
            draw::oval(x, y + 3.5 * scale, 5.5 * scale, 4.5 * scale, 0.0, ink);
            for (dx, dy) in [(-7.0, -1.0), (-2.7, -5.5), (2.7, -5.5), (7.0, -1.0)] {
                dot(dx, dy, 2.4, ink);
            }
        }
    }
}
