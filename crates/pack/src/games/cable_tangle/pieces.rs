//! What lies on the desk in Cable Tangle, drawn from shapes.

use super::board::{Side, Tile, opposite};
use kit::{draw, palette};
use macroquad::prelude::*;

pub const PLATE: Color = Color::from_hex(0xD9CDE8);
pub const OFF: Color = Color::from_hex(0x8B7FA8);
/// The thread that holds the tiles the player has placed.
const SEAM: Color = Color::from_hex(0x7A4E9E);
pub const CLOTH: Color = Color::from_hex(0xC2476F);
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
    let along = |part: u8| start + (end - start) * f32::from(part) / f32::from(parts);
    let edges: Vec<_> = (0..=parts).map(|part| edges(along(part))).collect();
    draw::band(&edges, colour);
}

/// The dark line around a cable, over the middle `share` of it.
pub fn outline(at: Vec2, size: f32, run: Run, share: f32) {
    let gap = (1.0 - share) / 2.0;
    strip(at, size, run, (gap, 1.0 - gap), size * 0.34, palette::INK);
}

/// Draws the first `share` of a piece of cable, darker along its sides. What
/// is joined or live also has a light stripe.
pub fn run(at: Vec2, size: f32, run: Run, share: f32, colour: Color) {
    let side = draw::mix(colour, palette::INK, 0.28);
    strip(at, size, run, (0.0, share), size * 0.25, side);
    strip(at, size, run, (0.0, share), size * 0.17, colour);
    if colour != OFF {
        strip(at, size, run, (0.0, share), size * 0.06, palette::PAPER);
    }
}

/// A plate lit from above, with its own shadow under it.
pub fn plate(at: Vec2, size: f32, colour: Color) {
    let edge = size - 6.0;
    let round = size * 0.13;
    let area = |shift: f32| Rect::new(at.x - edge / 2.0, at.y - edge / 2.0 + shift, edge, edge);
    draw::panel(
        area(size * 0.035),
        round,
        draw::mix(colour, palette::INK, 0.62),
    );
    let light = draw::mix(colour, WHITE, 0.3);
    draw::shaded(
        area(-1.0),
        round,
        light,
        draw::mix(colour, palette::INK, 0.1),
    );
}

/// Stitches round a square of cloth or a tile.
fn stitches(at: Vec2, size: f32, colour: Color) {
    let (reach, long) = (size * 0.385, size * 0.1);
    for side in 0..4 {
        let (out, along) = (way(side), way(side).perp());
        for nth in [-1.5, -0.5, 0.5, 1.5] {
            let middle = at + out * reach + along * nth * size * 0.18;
            let (a, b) = (middle - along * long / 2.0, middle + along * long / 2.0);
            draw::line(a.x, a.y, b.x, b.y, size * 0.04, colour);
        }
    }
}

/// A patch with a paw print, which removes a tile. Grey once they are used up.
pub fn patch(at: Vec2, size: f32, left: bool) {
    let cloth = if left { CLOTH } else { OFF };
    plate(at, size, cloth);
    stitches(at, size, palette::PAPER);
    let paw = if left { palette::PAPER } else { palette::INK };
    draw::oval(at.x, at.y + size * 0.1, size * 0.15, size * 0.12, 0.0, paw);
    for (x, y) in [(-0.17, -0.03), (-0.06, -0.14), (0.06, -0.14), (0.17, -0.03)] {
        draw::disc(at.x + size * x, at.y + size * y, size * 0.055, paw);
    }
}

/// What keeps a tile where it is.
#[derive(Clone, Copy, PartialEq)]
pub enum Held {
    Loose,
    /// Placed by the player, so a patch removes it.
    Sewn,
    Screwed,
}

pub fn tile(at: Vec2, size: f32, tile: Tile, held: Held, colour: Color) {
    plate(at, size, colour);
    if held == Held::Sewn {
        stitches(at, size, SEAM);
    }
    if held == Held::Screwed {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let screw = at + vec2(x, y) * size * 0.37;
            draw::poly(screw.x, screw.y, 12, size * 0.065, 0.0, palette::INK);
            let slot = vec2(size * 0.04, size * 0.04);
            let (a, b) = (screw - slot, screw + slot);
            draw::line(a.x, a.y, b.x, b.y, 2.0, colour);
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

/// The plug at the end of a cable that stops short, pointing `way`.
pub fn plug(at: Vec2, side: Side, colour: Color) {
    let way = way(side);
    let across = way.perp();
    let block = |from: f32, to: f32, half: f32, colour: Color| {
        let (a, b) = (at + way * from, at + way * to);
        let side = across * half;
        draw::shape(&[a - side, b - side, b + side, a + side], colour);
    };
    for shift in [-6.0, 6.0] {
        let (a, b) = (at + across * shift, at + across * shift + way * 14.0);
        draw::line(a.x, a.y, b.x, b.y, 8.0, palette::INK);
        draw::line(a.x, a.y, b.x, b.y, 3.5, palette::PAPER);
    }
    block(-13.0, 5.0, 16.0, palette::INK);
    block(-10.0, 2.0, 13.0, draw::mix(colour, palette::PAPER, 0.35));
}

/// The thin lead from a cable to the gadget beside it.
pub fn lead(from: Vec2, to: Vec2, colour: Color) {
    draw::line(from.x, from.y, to.x, to.y, 12.0, palette::INK);
    draw::line(from.x, from.y, to.x, to.y, 5.0, colour);
    draw::disc(from.x, from.y, 10.0, palette::INK);
    draw::disc(from.x, from.y, 6.5, colour);
}

pub fn spark(at: Vec2, size: f32, colour: Color) {
    for i in 0..4_u8 {
        let way = Vec2::from_angle(f32::from(i) * std::f32::consts::FRAC_PI_2);
        let side = way.perp() * size * 0.34;
        draw::shape(&[at + way * size, at + side, at - side], colour);
    }
    draw::poly(at.x, at.y, 8, size * 0.5, 0.0, colour);
}

/// A wall socket with three holes and a switch.
pub fn socket(at: Vec2, on: bool) {
    let ink = palette::INK;
    draw::panel(Rect::new(at.x - 33.0, at.y - 33.0, 66.0, 66.0), 12.0, ink);
    draw::shaded(
        Rect::new(at.x - 29.0, at.y - 29.0, 58.0, 58.0),
        9.0,
        WHITE,
        Color::from_hex(0xD9CDE8),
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
pub fn pc(at: Vec2, lit: bool, clock: f32) {
    let ink = palette::INK;
    let case = Color::from_hex(0xB9A8D0);
    if lit {
        let beat = 62.0 + (clock * 4.0).sin() * 4.0;
        draw::glow(at.x, at.y - 4.0, beat, palette::GOLD.with_alpha(0.7));
    }
    draw_rectangle(at.x - 9.0, at.y + 16.0, 18.0, 14.0, ink);
    draw::panel(Rect::new(at.x - 24.0, at.y + 24.0, 48.0, 13.0), 6.0, ink);
    draw::panel(Rect::new(at.x - 20.0, at.y + 27.0, 40.0, 6.0), 3.0, case);
    draw::panel(Rect::new(at.x - 38.0, at.y - 35.0, 76.0, 56.0), 10.0, ink);
    draw::shaded(
        Rect::new(at.x - 35.0, at.y - 32.0, 70.0, 50.0),
        7.0,
        palette::PAPER,
        case,
    );
    let (top, low, face) = if lit {
        (Color::from_hex(0xA77BD6), palette::LAVENDER, palette::PAPER)
    } else {
        (Color::from_hex(0x4A5272), DARK_SCREEN, OFF)
    };
    draw::panel(Rect::new(at.x - 30.0, at.y - 27.0, 60.0, 40.0), 5.0, ink);
    draw::shaded(
        Rect::new(at.x - 28.0, at.y - 25.0, 56.0, 36.0),
        4.0,
        top,
        low,
    );
    if lit {
        draw::heart(at.x, at.y - 8.0, 13.0 + (clock * 6.0).sin(), palette::GOLD);
        return;
    }
    for side in [-1.0, 1.0] {
        let eye = at + vec2(side * 12.0, -9.0);
        draw::line(eye.x - 6.0, eye.y, eye.x + 6.0, eye.y, 3.0, face);
    }
    draw::line(at.x - 4.0, at.y + 2.0, at.x + 4.0, at.y + 2.0, 3.0, face);
}

/// A glass fuse with its wire whole, or blown apart.
pub fn fuse(at: Vec2, whole: bool) {
    let glass = if whole { palette::PAPER } else { DARK_SCREEN };
    draw_rectangle(at.x - 16.0, at.y - 9.0, 32.0, 18.0, glass);
    for x in [-23.0, 14.0] {
        draw_rectangle(at.x + x, at.y - 11.0, 9.0, 22.0, OFF);
    }
    if whole {
        draw::line(at.x - 14.0, at.y, at.x + 14.0, at.y, 4.0, palette::CORAL);
    } else {
        draw::line(at.x - 14.0, at.y, at.x - 6.0, at.y + 5.0, 3.0, OFF);
        draw::line(at.x + 14.0, at.y, at.x + 6.0, at.y - 5.0, 3.0, OFF);
    }
}

/// A fish treat, about 50 pixels long at full `size`.
pub fn fish(at: Vec2, size: f32) {
    for (grow, colour) in [(3.0, palette::INK), (0.0, palette::GOLD)] {
        let tail = at + vec2(14.0 * size, 0.0);
        let (long, tall) = (15.0 * size + grow * 1.6, 13.0 * size + grow);
        let root = tail - vec2(6.0 * size + grow, 0.0);
        let ends = [root, tail + vec2(long, -tall), tail + vec2(long, tall)];
        draw::shape(&ends, colour);
        let (long, tall) = (20.0 * size + grow, 13.0 * size + grow);
        draw::oval(at.x - 5.0 * size, at.y, long, tall, 0.0, colour);
    }
    let shine = Color::from_hex(0xFFF0C4);
    draw::oval(
        at.x - 7.0 * size,
        at.y - 6.0 * size,
        9.0 * size,
        3.0 * size,
        -8.0,
        shine,
    );
    let fin = at + vec2(-1.0, 1.0) * size;
    let fin = [
        fin,
        fin + vec2(8.0, -5.0) * size,
        fin + vec2(8.0, 6.0) * size,
    ];
    draw::shape(&fin, Color::from_hex(0xE0A040));
    draw::poly(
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
        draw::poly(at.x + x * size, at.y + y * size, 28, radius, 0.0, colour);
    };
    for side in [-1.0, 1.0] {
        let foot = at + vec2(side * 15.0, 25.0) * size;
        draw::line(at.x, at.y, foot.x, foot.y, 7.0 * size, ink);
        circle(side * 14.0, -18.0, 8.0 * size + 3.0, ink);
        circle(side * 14.0, -18.0, 8.0 * size, palette::CORAL);
    }
    circle(0.0, 2.0, 21.0 * size + 3.0, ink);
    circle(0.0, 2.0, 21.0 * size, palette::CORAL);
    circle(0.0, 2.0, 15.0 * size, palette::PAPER);
    let middle = at + vec2(0.0, 2.0) * size;
    for hand in [vec2(0.0, -11.0), vec2(8.0, 0.0)] {
        let tip = middle + hand * size;
        draw::line(middle.x, middle.y, tip.x, tip.y, 3.5 * size, ink);
    }
}
