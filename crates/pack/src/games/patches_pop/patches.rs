//! How Patches moves: batting, chasing special wool, worrying and resting.

use super::board::{LEFT, PAW, RIGHT};
use kit::cast::{Actor, Clip, Patches};
use kit::draw::{self, Bend};
use macroquad::prelude::*;

const FEET: Vec2 = vec2(PAW.x - 112.0, 712.0);
/// Seconds a swat lasts, and when its parts begin.
const SWAT: f32 = 0.36;
const BAT: f32 = 0.05;
const FOLLOW: f32 = 0.22;
/// Seconds she stays with the wool she chased.
const CHASE: f32 = 0.9;
/// From this near she is home.
const HOME: f32 = 3.0;

pub struct Moves {
    clock: f32,
    /// Seconds since the last swat.
    swung: f32,
    swat: Clip<Patches>,
    scamper: Clip<Patches>,
    /// Seconds left before she turns back.
    chasing: f32,
    /// How far she is from home, and where she is going.
    x: f32,
    target: f32,
    facing_left: bool,
}

struct Stance {
    pose: Patches,
    /// From home.
    shift: Vec2,
    bend: Bend,
}

impl Moves {
    pub fn new() -> Moves {
        Moves {
            clock: 0.0,
            swung: SWAT,
            swat: Clip::once(Patches::SWAT),
            scamper: Clip::looping(Patches::SCAMPER),
            chasing: 0.0,
            x: 0.0,
            target: 0.0,
            facing_left: false,
        }
    }

    pub fn swat(&mut self) {
        self.swung = 0.0;
        self.swat = Clip::once(Patches::SWAT);
    }

    /// Sends her darting playfully towards wool at `x`.
    pub fn chase(&mut self, x: f32) {
        self.target = x.clamp(LEFT + 76.0, RIGHT - 76.0) - FEET.x;
        self.chasing = CHASE;
    }

    /// Out after wool, or on the way back.
    fn running(&self) -> bool {
        self.chasing > 0.0 || self.x.abs() > HOME
    }

    pub fn step(&mut self, seconds: f32) {
        self.clock += seconds;
        self.swung += seconds;
        self.swat.step(seconds);
        self.chasing = (self.chasing - seconds).max(0.0);
        if self.chasing <= 0.0 {
            self.target = 0.0;
        }
        let way = self.target - self.x;
        if way.abs() > 2.0 {
            self.facing_left = way < 0.0;
            self.x += way * (seconds * 8.0).min(1.0);
        } else {
            self.x = self.target;
        }
        if self.running() {
            self.scamper.step(seconds);
        } else {
            self.scamper = Clip::looping(Patches::SCAMPER);
            self.facing_left = false;
        }
    }

    /// `aim` is how far the shot leans from straight up, in radians.
    fn stance(&self, danger: bool, aim: f32) -> Stance {
        let breath = draw::breath(self.clock);
        let stance = |pose, squash, tilt, shift| Stance {
            pose,
            shift: vec2(self.x, 0.0) + shift,
            bend: Bend {
                squash,
                tilt,
                ..Default::default()
            },
        };
        if self.swung < SWAT {
            // She crouches, stretches up to bat, then settles.
            let (squash, tilt, hop) = if self.swung < BAT {
                (1.10, -0.06, 0.0)
            } else if self.swung < FOLLOW {
                (0.92, 0.08, 6.0)
            } else {
                let left = (SWAT - self.swung) / (SWAT - FOLLOW);
                (1.0 + left * 0.05, left * 0.03, 0.0)
            };
            let pose = self.swat.pose().unwrap_or(Patches::Bat);
            stance(pose, squash, tilt, vec2(0.0, -hop))
        } else if self.running() {
            let arc = (self.clock * 14.0).sin().abs();
            let tilt = if self.facing_left { -0.06 } else { 0.06 };
            let pose = self.scamper.pose().unwrap_or(Patches::Chase);
            let mut stance = stance(pose, 1.08 - arc * 0.18, tilt, vec2(0.0, -arc * 16.0));
            stance.bend.flip_x = self.facing_left;
            stance
        } else if danger {
            let shiver = (self.clock * 45.0).sin() * 1.5;
            stance(Patches::Worried, 0.04 + breath, 0.0, vec2(shiver, 0.0))
        } else {
            stance(Patches::resting(self.clock), breath, aim * 0.08, Vec2::ZERO)
        }
    }

    pub fn draw(&self, patches: &Actor<Patches>, danger: bool, aim: f32) {
        let Stance { pose, shift, bend } = self.stance(danger, aim);
        let ground = FEET + vec2(shift.x, -3.0);
        draw::shadow(ground, 124.0, -shift.y);
        patches.draw(pose, FEET + shift, 170.0, bend);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::STEP;

    /// Every stance from now until she is back home and still.
    fn until_home(moves: &mut Moves) -> Vec<Stance> {
        let mut seen = Vec::new();
        while moves.running() {
            seen.push(moves.stance(false, 0.0));
            moves.step(STEP);
            assert!(seen.len() < 1000, "she never comes home");
        }
        seen
    }

    #[test]
    fn she_keeps_running_all_the_way_home() {
        let mut moves = Moves::new();
        moves.chase(RIGHT);
        while moves.chasing > 0.0 {
            moves.step(STEP);
        }
        let back = until_home(&mut moves);
        for pose in [Patches::Chase, Patches::Pounce] {
            assert!(
                back.iter()
                    .any(|stance| stance.pose as usize == pose as usize)
            );
        }
        assert!(back.iter().all(|stance| stance.bend.flip_x));
        let home = moves.stance(false, 0.0);
        assert!(!home.bend.flip_x && home.shift.x.abs() <= HOME);
    }

    #[test]
    fn she_keeps_facing_the_wool_she_caught() {
        let mut moves = Moves::new();
        moves.chase(LEFT);
        while moves.chasing > STEP {
            moves.step(STEP);
            assert!(moves.stance(false, 0.0).bend.flip_x);
        }
        assert!(
            until_home(&mut moves)
                .iter()
                .skip(2)
                .all(|stance| !stance.bend.flip_x)
        );
    }

    #[test]
    fn a_shot_comes_before_the_chase_and_the_chase_goes_on_after_it() {
        let mut moves = Moves::new();
        moves.chase(RIGHT);
        moves.step(STEP);
        moves.swat();
        assert!(matches!(moves.stance(true, 0.0).pose, Patches::Windup));
        while moves.swung < SWAT {
            moves.step(STEP);
        }
        let pose = moves.stance(true, 0.0).pose;
        assert!(matches!(pose, Patches::Chase | Patches::Pounce));
        until_home(&mut moves);
        assert!(matches!(moves.stance(true, 0.0).pose, Patches::Worried));
    }
}
