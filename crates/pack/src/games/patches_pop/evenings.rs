//! What is outside the window behind the wool. It gets later every few boards.

use super::board::{LEFT, LINE_Y, RIGHT, TOP};
use super::levels::BOARDS;
use kit::{HEIGHT, Screen, WIDTH, draw, palette};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// How far the pictures go past each edge of the screen, for when it shakes.
const EDGE: f32 = 40.0;
/// Seconds for one evening to turn into the next.
const TURNS: f32 = 1.4;
/// Seconds between shooting stars, and that one takes.
const SHOOTING: [f32; 2] = [9.0, 0.7];

macro_rules! evening {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../../assets/pictures/evenings/",
            $name,
            ".png"
        ))
    };
}

const PICTURES: [&[u8]; 4] = [
    evening!("sunset"),
    evening!("dusk"),
    evening!("moonlight"),
    evening!("snowfall"),
];

/// Which evening a board is played in.
fn evening_of(board: usize) -> usize {
    board.min(BOARDS - 1) * PICTURES.len() / BOARDS
}

pub struct Evenings {
    pictures: Vec<Texture2D>,
    now: usize,
    before: usize,
    /// Seconds since it was the evening before.
    since: f32,
}

impl Evenings {
    pub fn new(board: usize) -> Evenings {
        let now = evening_of(board);
        Evenings {
            pictures: draw::pictures(&PICTURES),
            now,
            before: now,
            since: TURNS,
        }
    }

    pub fn step(&mut self, board: usize, seconds: f32) {
        self.since += seconds;
        let now = evening_of(board);
        if now != self.now {
            (self.before, self.now, self.since) = (self.now, now, 0.0);
        }
    }

    /// Draws the whole room, and what moves outside.
    pub fn draw(&self, screen: &Screen, clock: f32) {
        let whole = |evening: usize, colour: Color| {
            let size = DrawTextureParams {
                dest_size: Some(vec2(WIDTH, HEIGHT) + EDGE * 2.0),
                ..Default::default()
            };
            draw_texture_ex(&self.pictures[evening], -EDGE, -EDGE, colour, size);
        };
        if self.since < TURNS {
            screen.opaque(|| whole(self.before, WHITE));
            whole(self.now, WHITE.with_alpha(self.since / TURNS));
            return;
        }
        screen.opaque(|| {
            whole(self.now, WHITE);
            match self.now {
                0 => birds(clock),
                1 => twinkle(clock, 260.0),
                2 => {
                    twinkle(clock, 420.0);
                    shooting_star(clock);
                }
                _ => snow(clock),
            }
        });
    }

    /// The top of the window, which wool slides out from under.
    pub fn draw_lid(&self) {
        let picture = &self.pictures[self.now];
        let scale = picture.width() / (WIDTH + EDGE * 2.0);
        let lid = Rect::new(LEFT, -EDGE, RIGHT - LEFT, TOP + EDGE);
        let source = Rect::new((lid.x + EDGE) * scale, 0.0, lid.w * scale, lid.h * scale);
        let size = DrawTextureParams {
            dest_size: Some(lid.size()),
            source: Some(source),
            ..Default::default()
        };
        draw_texture_ex(picture, lid.x, lid.y, WHITE, size);
    }
}

/// A number from 0 to 1 that is always the same for `i`.
fn share(i: u8, by: f32) -> f32 {
    ((f32::from(i) + 1.0) * by).fract()
}

/// Three birds on their way home, far off.
fn birds(clock: f32) {
    let wide = RIGHT - LEFT;
    for i in 0..3_u8 {
        let along = (clock * 0.035 + f32::from(i) * 0.045).fract() * 1.2 - 0.1;
        let x = LEFT + along * wide;
        if !(LEFT + 14.0..RIGHT - 14.0).contains(&x) {
            continue;
        }
        let y = 300.0 + f32::from(i * 2 % 3) * 13.0 + (clock * 0.8 + f32::from(i)).sin() * 7.0;
        let flap = (clock * 7.0 + f32::from(i) * 1.7).sin() * 5.0;
        let dark = Color::from_hex(0x3A2450);
        draw_line(x - 9.0, y - 3.0 - flap, x, y, 2.5, dark);
        draw_line(x + 9.0, y - 3.0 - flap, x, y, 2.5, dark);
    }
}

/// A few stars that glint in turn, no lower than `low`.
fn twinkle(clock: f32, low: f32) {
    for i in 0..9_u8 {
        let bright = (clock * (0.7 + share(i, 0.37)) + f32::from(i) * 2.1).sin();
        if bright > 0.0 {
            let x = LEFT + 24.0 + share(i, 0.618) * (RIGHT - LEFT - 48.0);
            let y = TOP + 20.0 + share(i, 0.473) * (low - 20.0);
            let (long, thin) = (6.5 * bright, 1.3 * bright);
            let colour = Color::from_hex(0xFFF3D6);
            draw_ellipse(x, y, long, thin, 0.0, colour);
            draw_ellipse(x, y, thin, long, 0.0, colour);
        }
    }
}

fn shooting_star(clock: f32) {
    let [apart, lasts] = SHOOTING;
    let age = clock % apart;
    if age > lasts || clock < apart {
        return;
    }
    let turn = ((clock / apart) as u32 % 200) as u8;
    let from = vec2(LEFT + 60.0 + share(turn, 0.618) * 300.0, TOP + 40.0);
    let way = vec2(260.0, 120.0);
    let head = from + way * (age / lasts);
    let tail = from + way * (age / lasts - 0.25).max(0.0);
    let side = way.normalize().perp() * 2.2;
    draw_triangle(head + side, head - side, tail, Color::from_hex(0xDDE4FF));
    draw_circle(head.x, head.y, 2.6, palette::PAPER);
}

fn snow(clock: f32) {
    let tall = 672.0 - TOP;
    for i in 0..44_u8 {
        let size = 1.6 + share(i, 0.37) * 2.4;
        // The larger ones are nearer, so they seem to fall faster.
        let fall = share(i, 0.754) + clock * size * 0.018;
        let sway = (clock * 0.7 + f32::from(i)).sin() * 9.0;
        let x = LEFT + 12.0 + share(i, 0.618) * (RIGHT - LEFT - 24.0) + sway;
        let y = TOP + fall.fract() * tall;
        let far = draw::mix(Color::from_hex(0x7F94C0), palette::PAPER, size / 5.0);
        let x = x.clamp(LEFT + size, RIGHT - size);
        draw_poly(x, y, 8, size, 0.0, far);
    }
}

/// The line the wool must not cross, as a row of stitches. It wobbles when
/// the wool comes near.
pub fn draw_line_of_stitches(danger: bool, clock: f32) {
    for i in 0..22_u8 {
        let x = LEFT + 8.0 + f32::from(i) * 29.5;
        let (lift, thick, colour) = if danger {
            let wave = (clock * 9.0 + f32::from(i) * 0.9).sin();
            (wave * 5.0, 7.0, palette::GOLD)
        } else {
            (0.0, 4.0, Color::from_hex(0xFF9C86))
        };
        let y = LINE_Y + lift - thick / 2.0;
        draw_rectangle(x - 1.5, y - 1.5, 19.0, thick + 3.0, palette::INK);
        draw_rectangle(x, y, 16.0, thick, colour);
    }
}

/// A firefly, which fades in and out beside the window frame.
pub fn draw_firefly(at: Vec2, clock: f32) {
    let near = ((at.x - LEFT).min(RIGHT - at.x) / 30.0).clamp(0.0, 1.0);
    if near <= 0.0 {
        return;
    }
    let pulse = 0.85 + (clock * TAU * 1.1).sin() * 0.15;
    let Vec2 { x, y } = at;
    draw::glow(
        x,
        y,
        46.0 * pulse * near,
        Color::from_hex(0xF4FF9A).with_alpha(0.8),
    );
    let flap = (clock * 60.0).sin() * 14.0;
    for (side, turn) in [(-1.0, 32.0 + flap), (1.0, -32.0 - flap)] {
        let wing = Color::from_hex(0xDCEBFF);
        draw::oval(
            x + side * 8.0 * near,
            y - 9.0 * near,
            5.0 * near,
            10.0 * near,
            -turn,
            wing,
        );
    }
    draw::oval(x, y - 3.0, 6.5 * near, 9.0 * near, 0.0, palette::INK);
    draw::oval(
        x,
        y + 4.0 * near,
        7.0 * near,
        8.0 * near,
        0.0,
        palette::GOLD,
    );
    draw::disc(x, y + 4.0 * near, 4.0 * near, Color::from_hex(0xFFFBD8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_later_every_eight_boards_and_stays_night_once_won() {
        let evenings = [0, 7, 8, 15, 16, 23, 24, 31, BOARDS].map(evening_of);
        assert_eq!(evenings, [0, 0, 1, 1, 2, 2, 3, 3, 3]);
    }
}
