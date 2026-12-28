//! Small particle bursts, drawn in the same pass as everything else.

use macroquad::prelude::*;

/// Enough for several bursts at once; older specks give way to newer ones.
const MOST: usize = 240;
const GRAVITY: f32 = 900.0;

struct Speck {
    at: Vec2,
    speed: Vec2,
    size: f32,
    /// Counts down from 1 to 0.
    life: f32,
    colour: Color,
}

#[derive(Default)]
pub struct Bursts {
    specks: Vec<Speck>,
}

impl Bursts {
    /// Throws `count` specks out from a point, `force` pixels a second at most.
    pub fn throw(&mut self, at: Vec2, count: usize, force: f32, colour: Color) {
        for _ in 0..count {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            self.specks.push(Speck {
                at,
                speed: Vec2::from_angle(angle) * rand::gen_range(0.2, 1.0) * force
                    - vec2(0.0, force * 0.4),
                size: rand::gen_range(3.0, 8.0),
                life: rand::gen_range(0.6, 1.0),
                colour,
            });
        }
        let extra = self.specks.len().saturating_sub(MOST);
        self.specks.drain(..extra);
    }

    /// Moves every speck; `scroll` is how far the world moved to the left.
    pub fn step(&mut self, seconds: f32, scroll: f32) {
        for speck in &mut self.specks {
            speck.speed.y += GRAVITY * seconds;
            speck.at += speck.speed * seconds - vec2(scroll, 0.0);
            speck.life -= seconds * 1.6;
        }
        self.specks.retain(|speck| speck.life > 0.0);
    }

    pub fn clear(&mut self) {
        self.specks.clear();
    }

    pub fn draw(&self) {
        for speck in &self.specks {
            let size = speck.size * speck.life;
            draw_poly(speck.at.x, speck.at.y, 6, size, 0.0, speck.colour);
        }
    }
}
