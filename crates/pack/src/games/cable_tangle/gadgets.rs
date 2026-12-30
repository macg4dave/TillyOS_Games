//! A lamp, a radio and a fan, which come on when a live cable passes beside
//! them. On or off shows in what they do, and not only in their colours.

use super::pieces::OFF;
use kit::{draw, palette};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const INK: Color = palette::INK;
const LAMP: Color = palette::CORAL;
const RADIO: Color = palette::MULBERRY;
const FAN: Color = Color::from_hex(0x4FA8C8);

/// How a gadget is drawn: its colour when it is on, and washed out when not.
fn paint(colour: Color, on: bool) -> Color {
    if on {
        colour
    } else {
        draw::mix(colour, OFF, 0.62)
    }
}

/// Draws the gadget that is block number `look`, in a square around `at`.
pub fn gadget(look: usize, at: Vec2, on: bool, clock: f32) {
    match look {
        1 => lamp(at, on, clock),
        2 => radio(at, on, clock),
        _ => fan(at, on, clock),
    }
}

/// A line with a dark edge.
fn rod(from: Vec2, to: Vec2, thick: f32, colour: Color) {
    let more = (to - from).normalize_or_zero() * 2.0;
    let (a, b) = (from - more, to + more);
    draw::line(a.x, a.y, b.x, b.y, thick + 6.0, INK);
    draw::line(from.x, from.y, to.x, to.y, thick, colour);
}

/// Something round with a dark edge, and a light patch at its upper left.
fn knob(at: Vec2, size: f32, colour: Color) {
    draw::disc(at.x, at.y, size + 3.0, INK);
    draw::disc(at.x, at.y, size, colour);
    let shine = draw::mix(colour, palette::PAPER, 0.4);
    let spot = at - size * 0.3;
    draw::disc(spot.x, spot.y, size * 0.36, shine);
}

fn foot(at: Vec2, wide: f32, colour: Color) {
    draw::shadow(at + vec2(0.0, 39.0), 78.0, 0.0);
    let base = |grow: f32, colour: Color| {
        let area = Rect::new(
            at.x - wide - grow,
            at.y + 28.0 - grow,
            (wide + grow) * 2.0,
            8.0 + grow * 2.0,
        );
        draw::panel(area, 4.0 + grow, colour);
    };
    base(3.0, INK);
    base(0.0, colour);
}

fn lamp(at: Vec2, on: bool, clock: f32) {
    let colour = paint(LAMP, on);
    let metal = paint(palette::GOLD, on);
    let bulb = at + vec2(13.0, -8.0);
    foot(at, 20.0, colour);
    let (low, elbow, top) = (vec2(-4.0, 28.0), vec2(-20.0, 4.0), vec2(0.0, -22.0));
    rod(at + low, at + elbow, 4.0, metal);
    rod(at + elbow, at + top, 4.0, metal);
    knob(at + elbow, 4.0, metal);
    if on {
        let warm = Color::from_hex(0xFFE9A8);
        let pulse = 46.0 + (clock * 2.0).sin() * 2.0;
        draw::glow(bulb.x, bulb.y + 6.0, pulse, warm.with_alpha(0.85));
    }
    // The shade opens down and to the right.
    let shade = |grow: f32| {
        [
            vec2(-8.0 - grow, -26.0),
            vec2(4.0, -37.0 - grow),
            vec2(35.0 + grow * 1.4, -16.0),
            vec2(2.0 - grow * 0.3, 7.0 + grow * 1.3),
        ]
        .map(|corner| at + corner)
    };
    draw::disc(bulb.x + 3.0, bulb.y + 3.0, 10.5, INK);
    let glass = if on { palette::GOLD } else { palette::PAPER };
    draw::disc(bulb.x + 3.0, bulb.y + 3.0, 7.5, glass);
    draw::shape(&shade(3.0), INK);
    draw::shape(&shade(0.0), colour);
    let light = draw::mix(colour, palette::PAPER, 0.4);
    let (a, b) = (at + vec2(-1.0, -26.0), at + vec2(5.0, -31.0));
    draw::line(a.x, a.y, b.x, b.y, 4.0, light);
    if on {
        for turn in [0.12_f32, 0.55, 0.98, 1.41] {
            let way = Vec2::from_angle(turn + 0.05);
            let (a, b) = (bulb + way * 21.0, bulb + way * 31.0);
            draw::line(a.x, a.y, b.x, b.y, 3.5, palette::GOLD);
        }
    }
}

fn radio(at: Vec2, on: bool, clock: f32) {
    let colour = paint(RADIO, on);
    let metal = paint(palette::GOLD, on);
    draw::shadow(at + vec2(0.0, 37.0), 84.0, 0.0);
    rod(at + vec2(18.0, -8.0), at + vec2(30.0, -34.0), 2.5, metal);
    knob(at + vec2(30.0, -34.0), 3.0, metal);
    let body = Rect::new(at.x - 34.0, at.y - 10.0, 68.0, 44.0);
    let edge = Rect::new(body.x - 3.0, body.y - 3.0, body.w + 6.0, body.h + 6.0);
    draw::panel(edge, 12.0, INK);
    let low = draw::mix(colour, INK, 0.22);
    draw::shaded(body, 9.0, draw::mix(colour, palette::PAPER, 0.2), low);
    // Its speaker beats.
    let beat = if on {
        (clock * 9.0).sin().max(0.0) * 2.0
    } else {
        0.0
    };
    let speaker = at + vec2(-15.0, 12.0);
    draw::disc(speaker.x, speaker.y, 15.0, INK);
    draw::disc(speaker.x, speaker.y, 10.0 + beat, metal);
    draw::disc(speaker.x, speaker.y, 4.0 + beat, INK);
    let dial = Rect::new(at.x + 6.0, at.y - 1.0, 22.0, 12.0);
    let glass = if on {
        Color::from_hex(0xFFE9A8)
    } else {
        Color::from_hex(0x3D4460)
    };
    draw::panel(dial, 3.0, INK);
    draw_rectangle(dial.x + 2.0, dial.y + 2.0, 18.0, 8.0, glass);
    let needle = if on {
        7.0 + (clock * 1.7).sin() * 6.0
    } else {
        2.0
    };
    draw_rectangle(
        dial.x + 4.0 + needle,
        dial.y + 2.0,
        2.5,
        8.0,
        palette::CORAL,
    );
    for x in [11.0, 23.0] {
        draw::disc(at.x + x, at.y + 22.0, 4.5, INK);
        draw::disc(at.x + x, at.y + 22.0, 2.5, metal);
    }
    if on {
        for i in 0..2_u8 {
            let risen = (clock * 0.55 + f32::from(i) * 0.5).fract();
            let sway = (risen * 7.0 + f32::from(i) * 2.0).sin() * 4.0;
            let x = -20.0 + f32::from(i) * 22.0 + sway;
            note(at + vec2(x, -14.0 - risen * 26.0), (risen * 5.0).min(1.0));
        }
    }
}

/// A note of music.
fn note(at: Vec2, size: f32) {
    for (grow, colour) in [(2.5, INK), (0.0, palette::GOLD)] {
        let stem = at + vec2(4.0, 0.0) * size;
        let top = stem - vec2(0.0, 15.0 * size);
        draw::line(
            stem.x,
            stem.y,
            top.x,
            top.y - grow,
            3.0 + grow * 2.0,
            colour,
        );
        let flag = top + vec2(7.0, 5.0) * size;
        draw::line(top.x, top.y, flag.x, flag.y, 3.0 + grow * 2.0, colour);
        let (wide, tall) = (5.5 * size + grow, 4.5 * size + grow);
        draw::oval(at.x, at.y, wide, tall, -15.0, colour);
    }
}

fn fan(at: Vec2, on: bool, clock: f32) {
    let colour = paint(FAN, on);
    foot(at, 18.0, colour);
    let hub = at + vec2(0.0, -8.0);
    rod(at + vec2(0.0, 28.0), hub, 6.0, colour);
    draw::disc(hub.x, hub.y, 29.0, INK);
    draw::disc(hub.x, hub.y, 25.5, Color::from_hex(0x3D4460));
    // Slow enough that the blades never seem to flicker.
    let turn = if on { clock * 5.0 } else { 0.4 };
    let light = draw::mix(colour, palette::PAPER, if on { 0.55 } else { 0.25 });
    for blade in 0..3_u8 {
        let way = Vec2::from_angle(turn + f32::from(blade) / 3.0 * TAU);
        let middle = hub + way * 13.0;
        draw::oval(
            middle.x,
            middle.y,
            11.0,
            6.5,
            way.to_angle().to_degrees() + 18.0,
            light,
        );
    }
    draw::ring(hub.x, hub.y, 24.0, 3.0, light);
    knob(hub, 4.0, colour);
    if on {
        // The air it moves.
        for (i, y) in (0_u8..).zip([-22.0, -6.0, 10.0]) {
            let along = (clock * 0.9 + f32::from(i) * 0.37).fract();
            let from = hub + vec2(30.0 + along * 8.0, y);
            let long = 12.0 * (along * std::f32::consts::PI).sin();
            draw::line(from.x, from.y, from.x + long, from.y, 4.0, palette::PAPER);
        }
    }
}
