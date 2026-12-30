//! Small particle bursts, drawn in the same pass as everything else.

use crate::draw;
use macroquad::prelude::*;

/// Enough for several bursts at once; older specks give way to newer ones.
const MOST: usize = 240;
const GRAVITY: f32 = 900.0;

enum Look {
    /// A crumb of something, which falls.
    Fleck,
    /// Dust, which drifts and thins out.
    Puff,
    /// A ring that spreads and thins out.
    Ring,
}

struct Speck {
    look: Look,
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
    fn add(&mut self, new: impl Iterator<Item = Speck>) {
        self.specks.extend(new);
        let extra = self.specks.len().saturating_sub(MOST);
        self.specks.drain(..extra);
    }

    /// Throws `count` specks out from a point, `force` pixels a second at most.
    pub fn throw(&mut self, at: Vec2, count: usize, force: f32, colour: Color) {
        self.add((0..count).map(|_| {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            Speck {
                look: Look::Fleck,
                at,
                speed: Vec2::from_angle(angle) * rand::gen_range(0.2, 1.0) * force
                    - vec2(0.0, force * 0.4),
                size: rand::gen_range(3.0, 8.0),
                life: rand::gen_range(0.6, 1.0),
                colour,
            }
        }));
    }

    /// Kicks up `count` puffs of dust from the ground, to both sides.
    pub fn puff(&mut self, at: Vec2, count: usize, force: f32, colour: Color) {
        self.add((0..count).map(|i| {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let away = side * rand::gen_range(0.3, 1.0);
            Speck {
                look: Look::Puff,
                at: at + vec2(away * 26.0, -4.0),
                speed: vec2(away, -rand::gen_range(0.05, 0.35)) * force,
                size: rand::gen_range(6.0, 13.0),
                life: rand::gen_range(0.6, 0.9),
                colour,
            }
        }));
    }

    /// A ring that spreads to `reach` pixels from a point.
    pub fn ring(&mut self, at: Vec2, reach: f32, colour: Color) {
        self.add(std::iter::once(Speck {
            look: Look::Ring,
            at,
            speed: Vec2::ZERO,
            size: reach,
            life: 0.6,
            colour,
        }));
    }

    /// Moves every speck; `scroll` is how far the world moved to the left.
    pub fn step(&mut self, seconds: f32, scroll: f32) {
        for speck in &mut self.specks {
            if let Look::Fleck = speck.look {
                speck.speed.y += GRAVITY * seconds;
            }
            speck.at += speck.speed * seconds - vec2(scroll, 0.0);
            speck.life -= seconds * 1.6;
        }
        self.specks.retain(|speck| speck.life > 0.0);
    }

    pub fn clear(&mut self) {
        self.specks.clear();
    }

    pub fn draw(&self) {
        for Speck {
            look,
            at,
            size,
            life,
            colour,
            ..
        } in &self.specks
        {
            match look {
                Look::Fleck => draw_poly(at.x, at.y, 6, size * life, 0.0, *colour),
                Look::Puff => draw_poly(at.x, at.y, 14, size * life, 0.0, *colour),
                Look::Ring => {
                    let left = life / 0.6;
                    let reach = size * (1.0 - left * left);
                    draw::ring(at.x, at.y, reach, 7.0 * left, *colour);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_run_never_fills_up_with_specks_and_they_all_go() {
        let mut bursts = Bursts::default();
        for _ in 0..200 {
            bursts.throw(Vec2::ZERO, 7, 200.0, WHITE);
            bursts.puff(Vec2::ZERO, 5, 90.0, WHITE);
            bursts.ring(Vec2::ZERO, 40.0, WHITE);
            assert!(bursts.specks.len() <= MOST);
        }
        for _ in 0..90 {
            bursts.step(1.0 / 60.0, 5.0);
        }
        assert!(bursts.specks.is_empty());
    }
}
