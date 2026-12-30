//! What moves along the far wall of each room, on top of its painting. Each
//! room's function draws one span from its left edge, where the artist left
//! places for it. All of it goes by `clock`, in seconds of play.

use kit::{HEIGHT, WIDTH, draw, palette};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// How far something hanging leans, in radians. No two swing together.
pub fn swing(clock: f32, place: f32) -> f32 {
    (clock * 1.1 + place.round() * 2.4).sin() * 0.045
}

/// Specks of dust that drift about in the light, between the wall and Dusty.
pub fn dust(start: f32, clock: f32, colour: Color) {
    const SPECKS: u8 = 14;
    for i in 0..SPECKS {
        let i = f32::from(i);
        let near = 0.3 + (i * 0.37).fract() * 0.4;
        let across = i * 197.0 + clock * 9.0 - start * near;
        let x = across.rem_euclid(WIDTH + 40.0) - 20.0;
        let y = 110.0 + (i * 83.0) % (HEIGHT - 320.0) + (clock * 0.5 + i).sin() * 22.0;
        let glint = 0.3 + 0.2 * (clock * 1.3 + i * 1.7).sin();
        draw_poly(x, y, 8, 1.5 + near * 3.0, 0.0, colour.with_alpha(glint));
    }
}

/// The pendulum of the wall clock.
pub fn study(x: f32, clock: f32) {
    let brass = Color::from_hex(0xE0B25E);
    let top = vec2(x + 522.0, 234.0);
    let bob = top + Vec2::from_angle(PI / 2.0 + (clock * PI).sin() * 0.14) * 98.0;
    draw::line(top.x, top.y, bob.x, bob.y, 4.0, brass);
    draw::disc(bob.x, bob.y, 14.0, brass);
    draw::disc(bob.x - 3.0, bob.y - 4.0, 6.0, Color::from_hex(0xFBE3A8));
}

/// Steam from the kettle.
pub fn kitchen(x: f32, clock: f32) {
    for i in 0..4_u8 {
        let risen = (clock * 0.45 + f32::from(i) / 4.0).fract();
        let sway = (risen * 5.0 + f32::from(i)).sin() * 9.0;
        let thin = (risen * PI).sin() * 0.42;
        draw::disc(
            x + 604.0 + risen * 20.0 + sway,
            408.0 - risen * 100.0,
            6.0 + risen * 15.0,
            palette::PAPER.with_alpha(thin),
        );
    }
}

/// Fairy lights that take turns to glow.
pub fn bedroom(x: f32, clock: f32) {
    const LIGHTS: u8 = 20;
    let place = |i: u8| {
        let part = f32::from(i) / 5.0;
        let sag = (part.fract() * PI).sin() * 40.0;
        vec2(x + f32::from(i) * 60.0, 22.0 + sag)
    };
    let wire = Color::from_hex(0x8C4F70);
    for i in 0..LIGHTS {
        let (at, next) = (place(i), place(i + 1));
        draw::line(at.x, at.y, next.x, next.y, 3.0, wire);
    }
    for i in 0..LIGHTS {
        let at = place(i) + vec2(0.0, 8.0);
        let glow = 0.5 + 0.5 * (clock * 2.2 + f32::from(i % 3) * TAU / 3.0).sin();
        let warm = Color::from_hex(0xFFE9A8);
        draw::glow(at.x, at.y, 30.0, warm.with_alpha(glow * 0.7));
        let lamp = draw::mix(Color::from_hex(0xE8A878), warm, glow);
        draw::disc(at.x, at.y, 7.0 + glow, lamp);
    }
}

/// Blinking machines, scrolling code and a wandering line.
pub fn workshop(x: f32, clock: f32) {
    for shelf in 0..7_u8 {
        let y = 160.0 + f32::from(shelf) * 66.0;
        for light in 0..4_u8 {
            let beat = clock * (1.3 + f32::from(light) * 0.4) + f32::from(shelf) * 0.7;
            if beat.fract() < 0.6 {
                let shades = [0x8BE0A4, 0xF2C46D];
                let shade = Color::from_hex(shades[usize::from(light % 2)]);
                let x = x + 98.0 + f32::from(light) * 20.0;
                draw::disc(x, y, 5.0, shade);
            }
        }
    }
    for line in 0..7_u8 {
        let number = f32::from(line) + (clock * 1.5).floor();
        let indent = (number * 13.0) % 3.0 * 14.0;
        let long = 46.0 + (number * 37.0) % 100.0;
        let shades = [0x8BE0A4, 0xC7A6F0, 0xF2C46D, 0x7FD3E8];
        let shade = Color::from_hex(shades[number as usize % shades.len()]);
        let y = 341.0 + f32::from(line) * 16.0;
        draw_rectangle(x + 414.0 + indent, y, long, 7.0, shade);
    }
    let height = |i: f32| 394.0 + ((i * 0.7 + clock * 2.0).sin() + (i * 0.33).cos()) * 22.0;
    let line = (0..=16_u8).map(|i| {
        let at = vec2(x + 649.0 + f32::from(i) * 12.0, height(f32::from(i)));
        (at - vec2(0.0, 2.5), at + vec2(0.0, 2.5))
    });
    draw::band(&line.collect::<Vec<_>>(), Color::from_hex(0x7FD3E8));
}

/// A butterfly that has found the flowers.
pub fn plant_room(x: f32, clock: f32) {
    let at = vec2(
        x + 880.0 + (clock * 0.37).sin() * 190.0,
        110.0 + (clock * 0.9).sin() * 30.0 + (clock * 0.31).cos() * 24.0,
    );
    // Its wings close and open.
    let open = 0.25 + 0.75 * (clock * 11.0).sin().abs();
    for side in [-1.0, 1.0] {
        let wing = |dx: f32, dy: f32, wide: f32, tall: f32, colour: u32| {
            let x = at.x + side * dx * open;
            draw::oval(
                x,
                at.y + dy,
                wide * open,
                tall,
                0.0,
                Color::from_hex(colour),
            );
        };
        wing(10.0, -5.0, 10.0, 11.0, 0xF6B48A);
        wing(8.0, 8.0, 7.0, 8.0, 0xF6C4D2);
    }
    draw::oval(at.x, at.y, 2.5, 10.0, 0.0, Color::from_hex(0x7A5069));
}

/// The old lantern flickers.
pub fn attic(x: f32, clock: f32) {
    let flicker = (clock * 7.0).sin() * 0.4 + (clock * 12.7).sin() * 0.3;
    let warm = Color::from_hex(0xFFE0A0);
    draw::glow(x + 732.0, 206.0, 70.0 + flicker * 5.0, warm.with_alpha(0.6));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_do_not_swing_together_and_nothing_jumps() {
        assert!((swing(1.0, 3.0) - swing(1.0, 4.0)).abs() > 0.01);
        // Rounding of where it hangs must not matter.
        assert_eq!(swing(1.0, 3.0001), swing(1.0, 2.9999));
        let mut last = swing(0.0, 0.0);
        for frame in 1..3600 {
            let now = swing(frame as f32 / 60.0, 0.0);
            assert!((now - last).abs() < 0.002);
            last = now;
        }
    }
}
