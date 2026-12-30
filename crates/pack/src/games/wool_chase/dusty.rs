//! How Dusty looks as she runs, jumps and lands.

use super::sim::{DUSTY_X, Sim};
use kit::cast::{Actor, Dusty};
use kit::draw::{self, Bend};
use kit::palette;
use macroquad::prelude::*;

/// How wide her poses are drawn, and how far her paws reach below where the
/// rules have her, so that she stands on things.
const WIDE: f32 = 196.0;
const PAWS: f32 = 11.5;
/// How far she runs in one pose of her stride.
const POSE: f32 = 48.0;
/// Going up or down slower than this, she is at the top of a jump.
const FLOATS: f32 = 220.0;
/// Seconds a squash or stretch takes to settle.
const SETTLES: f32 = 0.18;

/// The squash and stretch of her landings and jumps.
pub struct Spring {
    /// Seconds since the last of each.
    landed: f32,
    jumped: f32,
}

impl Spring {
    pub fn new() -> Spring {
        Spring {
            landed: SETTLES,
            jumped: SETTLES,
        }
    }

    pub fn land(&mut self) {
        self.landed = 0.0;
    }

    pub fn jump(&mut self) {
        self.jumped = 0.0;
    }

    pub fn step(&mut self, seconds: f32) {
        self.landed += seconds;
        self.jumped += seconds;
    }

    fn squash(&self) -> f32 {
        let settle = |since: f32, amount: f32| amount * (1.0 - since / SETTLES).max(0.0);
        1.0 + settle(self.landed, 0.14) - settle(self.jumped, 0.12)
    }
}

fn pose(sim: &Sim) -> Dusty {
    if sim.grounded {
        Dusty::running(sim.travelled / POSE)
    } else if sim.rise > FLOATS {
        Dusty::Leap
    } else if sim.rise >= -FLOATS {
        Dusty::Glide
    } else {
        // Paws out, ready to land.
        Dusty::Run4
    }
}

/// Whether paws come down between two places, a step apart: the back ones, then
/// the front ones, as in her pictures.
pub fn paws_land(before: f32, now: f32) -> bool {
    (before / POSE).floor() != (now / POSE).floor()
        && matches!(Dusty::running(now / POSE), Dusty::Run1 | Dusty::Run4)
}

pub fn draw(dusty: &Actor<Dusty>, sim: &Sim, spring: &Spring, clock: f32) {
    draw_stars(sim, clock, false);
    draw_cat(dusty, sim, spring);
    draw_stars(sim, clock, true);
}

fn draw_cat(dusty: &Actor<Dusty>, sim: &Sim, spring: &Spring) {
    // She blinks while a bump cannot hurt her, but not during zoomies.
    if sim.zoomies <= 0.0 && sim.safe > 0.0 && (sim.safe * 12.0) as u32 % 2 == 1 {
        return;
    }
    let pose = pose(sim);
    let bend = Bend {
        squash: spring.squash(),
        tilt: if sim.grounded {
            0.0
        } else {
            (-sim.rise / 3600.0).clamp(-0.18, 0.18)
        },
        ..Default::default()
    };
    let feet = vec2(DUSTY_X, sim.y + PAWS);
    if let Some(floor) = sim.floor() {
        draw::shadow(vec2(DUSTY_X, floor + 3.0), 150.0, floor - sim.y);
    }
    if sim.zoomies > 0.0 {
        for (back, colour) in [(46.0, palette::GOLD), (92.0, palette::MULBERRY)] {
            let tint = colour.with_alpha(0.5);
            dusty.draw(pose, feet - vec2(back, 0.0), WIDE, Bend { tint, ..bend });
        }
    }
    dusty.draw(pose, feet, WIDE, bend);
}

/// Stars that go round her head while she is dizzy, the far ones behind her.
fn draw_stars(sim: &Sim, clock: f32, front: bool) {
    if sim.dizzy <= 0.0 {
        return;
    }
    // They shrink away as she gets over it.
    let size = 13.0 * (sim.dizzy / 0.5).min(1.0);
    for i in 0..4_u8 {
        let turn = clock * 5.5 + f32::from(i) * std::f32::consts::FRAC_PI_2;
        if (turn.sin() > 0.0) == front {
            let at =
                vec2(DUSTY_X + 40.0, sim.y - 122.0) + vec2(turn.cos() * 52.0, turn.sin() * 13.0);
            for (size, colour) in [(size + 4.5, palette::INK), (size, palette::GOLD)] {
                draw::star(at.x, at.y, size, clock * 2.0, colour);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sim::Input;
    use super::*;
    use kit::Start;

    #[test]
    fn she_leaps_on_the_way_up_and_reaches_out_on_the_way_down() {
        let mut sim = Sim::new(Start {
            seed: 1,
            score: 0,
            board: 0,
            relaxed: false,
        });
        let mut seen = Vec::new();
        let mut jump = true;
        while jump || !sim.grounded {
            sim.step(Input {
                jump,
                hold: true,
                ..Input::default()
            });
            jump = false;
            let now = match pose(&sim) {
                Dusty::Leap => "leap",
                Dusty::Glide => "glide",
                _ => "land",
            };
            if seen.last() != Some(&now) {
                seen.push(now);
            }
        }
        assert_eq!(seen, ["leap", "glide", "land"]);
    }

    #[test]
    fn her_paws_land_twice_in_each_stride_at_any_pace() {
        const STRIDES: u32 = 20;
        for step in [3.5, 6.8, 9.3] {
            let count = (STRIDES as f32 * 6.0 * POSE / step) as u32;
            let landed = (0..count)
                .map(|i| i as f32 * step)
                .filter(|at| paws_land(*at, at + step))
                .count();
            assert!((39..=40).contains(&landed), "{landed} at {step}");
        }
    }
}
