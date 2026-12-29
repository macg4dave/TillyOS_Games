//! What lies on the desk in Cable Tangle, drawn from shapes.

use super::board::{Side, Tile, opposite};
use kit::{draw, palette};
use macroquad::prelude::*;

pub const PLATE: Color = Color::from_hex(0xD9CDE8);
pub const OFF: Color = Color::from_hex(0x8B7FA8);
const DARK_SCREEN: Color = Color::from_hex(0x3D4460);

/// The sides a piece of cable joins. With one missing, it ends in the middle.
type Run = (Option<Side>, Option<Side>);

fn way(side: Side) -> Vec2 {
    [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][side % 4]
}

/// The point `along` a piece of cable, from 0 to 1.
pub fn along_run(at: Vec2, size: f32, (from, to): Run, along: f32) -> Vec2 {
    let edge = |side: Option<Side>| side.map_or(Vec2::ZERO, way) * size / 2.0;
    match (from, to) {
        (Some(from), Some(to)) if to != opposite(from) => {
            // A quarter turn around the corner between the two sides.
            let turn = along * std::f32::consts::FRAC_PI_2;
            let corner = edge(Some(from)) + edge(Some(to));
            at + corner - edge(Some(to)) * turn.cos() - edge(Some(from)) * turn.sin()
        }
        _ => at + edge(from).lerp(edge(to), along),
    }
}

/// Draws a piece of cable between two points along it.
fn strip(at: Vec2, size: f32, run: Run, (start, end): (f32, f32), wide: f32, colour: Color) {
    let bend = match run {
        (Some(from), Some(to)) if to != opposite(from) => {
            Some(at + (way(from) + way(to)) * size / 2.0)
        }
        _ => None,
    };
    let across = (along_run(at, size, run, 1.0) - along_run(at, size, run, 0.0)).perp();
    // Both edges of the cable, cut off square so that tiles meet exactly.
    let edges = |along: f32| {
        let point = along_run(at, size, run, along);
        let side = bend.map_or(across, |corner| point - corner);
        let side = side.normalize_or_zero() * wide / 2.0;
        (point - side, point + side)
    };
    let parts = if bend.is_some() { 10_u8 } else { 1 };
    let mut last = edges(start);
    for part in 1..=parts {
        let next = edges(start + (end - start) * f32::from(part) / f32::from(parts));
        draw_triangle(last.0, last.1, next.0, colour);
        draw_triangle(last.1, next.0, next.1, colour);
        last = next;
    }
}

/// The dark line around a cable, over the middle `share` of it.
pub fn outline(at: Vec2, size: f32, run: Run, share: f32) {
    let gap = (1.0 - share) / 2.0;
    strip(at, size, run, (gap, 1.0 - gap), size * 0.34, palette::INK);
}

/// Draws the first `share` of a piece of cable.
pub fn run(at: Vec2, size: f32, run: Run, share: f32, colour: Color) {
    strip(at, size, run, (0.0, share), size * 0.23, colour);
    if colour != OFF {
        strip(at, size, run, (0.0, share), size * 0.06, palette::PAPER);
    }
}

pub fn tile(at: Vec2, size: f32, tile: Tile, plate: Color) {
    let edge = size - 4.0;
    let corner = at - edge / 2.0;
    draw::panel(
        Rect::new(corner.x, corner.y, edge, edge),
        size * 0.12,
        plate,
    );
    if tile.fixed {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let screw = at + vec2(x, y) * size * 0.37;
            draw_poly(screw.x, screw.y, 12, size * 0.065, 0.0, palette::INK);
            let slot = vec2(size * 0.04, size * 0.04);
            let (a, b) = (screw - slot, screw + slot);
            draw_line(a.x, a.y, b.x, b.y, 2.0, plate);
        }
    }
    // Upright first, so that the level cable goes over it at a crossing.
    let mut runs: Vec<_> = tile.runs().collect();
    runs.reverse();
    for (from, to) in runs {
        outline(at, size, (Some(from), Some(to)), 1.0);
        run(at, size, (Some(from), Some(to)), 1.0, OFF);
    }
}

pub fn spark(at: Vec2, size: f32, colour: Color) {
    for i in 0..4_u8 {
        let way = Vec2::from_angle(f32::from(i) * std::f32::consts::FRAC_PI_2);
        let side = way.perp() * size * 0.34;
        draw_triangle(at + way * size, at + side, at - side, colour);
    }
    draw_poly(at.x, at.y, 8, size * 0.5, 0.0, colour);
}

/// A wall socket with three holes and a switch.
pub fn socket(at: Vec2, on: bool) {
    let ink = palette::INK;
    draw::panel(Rect::new(at.x - 33.0, at.y - 33.0, 66.0, 66.0), 12.0, ink);
    draw::panel(
        Rect::new(at.x - 29.0, at.y - 29.0, 58.0, 58.0),
        9.0,
        palette::PAPER,
    );
    draw_rectangle(at.x - 14.0, at.y - 21.0, 7.0, 15.0, ink);
    for x in [-22.0, -6.0] {
        draw_rectangle(at.x + x, at.y + 5.0, 13.0, 7.0, ink);
    }
    // The switch rocks down when it is on, and shows a mark.
    draw_rectangle(at.x + 10.0, at.y - 19.0, 15.0, 36.0, ink);
    let (y, colour) = if on {
        (at.y - 1.0, palette::GOLD)
    } else {
        (at.y - 17.0, palette::CORAL)
    };
    draw_rectangle(at.x + 12.0, y, 11.0, 16.0, colour);
}

/// Ruby's PC: asleep until the power reaches it.
pub fn pc(at: Vec2, lit: bool) {
    let ink = palette::INK;
    draw_rectangle(at.x - 7.0, at.y + 12.0, 14.0, 12.0, ink);
    draw::panel(Rect::new(at.x - 19.0, at.y + 20.0, 38.0, 8.0), 4.0, ink);
    draw::panel(Rect::new(at.x - 31.0, at.y - 28.0, 62.0, 44.0), 8.0, ink);
    let (screen, face) = if lit {
        (palette::LAVENDER, palette::PAPER)
    } else {
        (DARK_SCREEN, OFF)
    };
    draw_rectangle(at.x - 26.0, at.y - 23.0, 52.0, 34.0, screen);
    if lit {
        draw::heart(at.x, at.y - 7.0, 13.0, palette::GOLD);
        return;
    }
    for side in [-1.0, 1.0] {
        let eye = at + vec2(side * 11.0, -8.0);
        draw_line(eye.x - 6.0, eye.y, eye.x + 6.0, eye.y, 3.0, face);
    }
    draw_line(at.x - 4.0, at.y + 2.0, at.x + 4.0, at.y + 2.0, 3.0, face);
}

/// A glass fuse with its wire whole, or blown apart.
pub fn fuse(at: Vec2, whole: bool) {
    let glass = if whole { palette::PAPER } else { DARK_SCREEN };
    draw_rectangle(at.x - 16.0, at.y - 9.0, 32.0, 18.0, glass);
    for x in [-23.0, 14.0] {
        draw_rectangle(at.x + x, at.y - 11.0, 9.0, 22.0, OFF);
    }
    if whole {
        draw_line(at.x - 14.0, at.y, at.x + 14.0, at.y, 4.0, palette::CORAL);
    } else {
        draw_line(at.x - 14.0, at.y, at.x - 6.0, at.y + 5.0, 3.0, OFF);
        draw_line(at.x + 14.0, at.y, at.x + 6.0, at.y - 5.0, 3.0, OFF);
    }
}

/// A fish treat, about 50 pixels long at full `size`.
pub fn fish(at: Vec2, size: f32) {
    for (grow, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
        let tail = at + vec2(14.0 * size, 0.0);
        let (long, tall) = (15.0 * size + grow * 1.6, 13.0 * size + grow);
        draw_triangle(
            tail - vec2(6.0 * size + grow, 0.0),
            tail + vec2(long, -tall),
            tail + vec2(long, tall),
            colour,
        );
        let (long, tall) = (20.0 * size + grow, 13.0 * size + grow);
        draw_ellipse(at.x - 5.0 * size, at.y, long, tall, 0.0, colour);
    }
    draw_poly(
        at.x - 15.0 * size,
        at.y - 3.0 * size,
        10,
        2.8 * size,
        0.0,
        palette::INK,
    );
}

/// An alarm clock with two bells, about 50 pixels tall at full `size`.
pub fn alarm(at: Vec2, size: f32) {
    let ink = palette::INK;
    let circle = |x: f32, y: f32, radius: f32, colour: Color| {
        draw_poly(at.x + x * size, at.y + y * size, 28, radius, 0.0, colour);
    };
    for side in [-1.0, 1.0] {
        let foot = at + vec2(side * 15.0, 25.0) * size;
        draw_line(at.x, at.y, foot.x, foot.y, 7.0 * size, ink);
        circle(side * 14.0, -18.0, 8.0 * size + 3.0, ink);
        circle(side * 14.0, -18.0, 8.0 * size, palette::CORAL);
    }
    circle(0.0, 2.0, 21.0 * size + 3.0, ink);
    circle(0.0, 2.0, 21.0 * size, palette::CORAL);
    circle(0.0, 2.0, 15.0 * size, palette::PAPER);
    let middle = at + vec2(0.0, 2.0) * size;
    for hand in [vec2(0.0, -11.0), vec2(8.0, 0.0)] {
        let tip = middle + hand * size;
        draw_line(middle.x, middle.y, tip.x, tip.y, 3.5 * size, ink);
    }
}
