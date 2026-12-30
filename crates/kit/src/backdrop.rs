//! Painted scenery that fills the screen behind a game, and turns slowly into
//! the next as the game goes on.

use crate::{HEIGHT, Screen, WIDTH, draw};
use macroquad::prelude::*;

/// How far the pictures go past each edge of the screen, for when it shakes.
const EDGE: f32 = 40.0;
/// Seconds for one picture to turn into the next.
const TURNS: f32 = 1.4;

pub struct Backdrop {
    pictures: Vec<Texture2D>,
    now: usize,
    before: usize,
    /// Seconds since it was the picture before.
    since: f32,
}

impl Backdrop {
    /// Loads every picture, and begins with the one numbered `now`.
    pub fn new(pngs: &[&[u8]], now: usize) -> Backdrop {
        Backdrop {
            pictures: draw::pictures(pngs),
            now,
            before: now,
            since: TURNS,
        }
    }

    /// Moves on, towards the picture that it should be `now`.
    pub fn step(&mut self, now: usize, seconds: f32) {
        self.since += seconds;
        if now != self.now {
            (self.before, self.now, self.since) = (self.now, now, 0.0);
        }
    }

    /// Fills the screen. Returns the picture shown, unless it is still turning
    /// into the next.
    pub fn draw(&self, screen: &Screen) -> Option<usize> {
        let whole = |picture: usize, colour: Color| {
            let size = DrawTextureParams {
                dest_size: Some(vec2(WIDTH, HEIGHT) + EDGE * 2.0),
                ..Default::default()
            };
            draw_texture_ex(&self.pictures[picture], -EDGE, -EDGE, colour, size);
        };
        if self.since < TURNS {
            screen.opaque(|| whole(self.before, WHITE));
            whole(self.now, WHITE.with_alpha(self.since / TURNS));
            return None;
        }
        screen.opaque(|| whole(self.now, WHITE));
        Some(self.now)
    }

    /// Draws one part again, over whatever slides out from under it.
    pub fn draw_part(&self, area: Rect) {
        let picture = &self.pictures[self.now];
        let scale = picture.width() / (WIDTH + EDGE * 2.0);
        let source = Rect::new(
            (area.x + EDGE) * scale,
            (area.y + EDGE) * scale,
            area.w * scale,
            area.h * scale,
        );
        let size = DrawTextureParams {
            dest_size: Some(area.size()),
            source: Some(source),
            ..Default::default()
        };
        draw_texture_ex(picture, area.x, area.y, WHITE, size);
    }
}
