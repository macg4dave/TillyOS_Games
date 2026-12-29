//! How Patches moves: batting, chasing special wool, worrying and resting.

use super::board::{LEFT, PAW, RIGHT};
use kit::cast::{Actor, Clip, Patches};
use kit::draw::{self, Bend};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const FEET: Vec2 = vec2(PAW.x - 112.0, 712.0);
/// Seconds she stays with the wool she chased.
const CHASE: f32 = 0.9;
/// From this near she is home.
const HOME: f32 = 3.0;
/// Within this far of either end of a run, her bounds are smaller.
const BOUNDS: f32 = 40.0;

pub struct Moves {
    clock: f32,
    swat: Option<Clip<Patches>>,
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
            swat: None,
            scamper: Clip::looping(Patches::SCAMPER),
            chasing: 0.0,
            x: 0.0,
            target: 0.0,
            facing_left: false,
        }
    }

    pub fn swat(&mut self) {
        self.swat = Some(Clip::once(Patches::SWAT));
    }

    /// Her pose in a swat, if it is not over.
    fn swatting(&self) -> Option<Patches> {
        self.swat.as_ref().and_then(Clip::pose)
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

    /// Moving along the floor towards her target.
    fn moving(&self) -> bool {
        (self.target - self.x).abs() > 2.0
    }

    pub fn step(&mut self, seconds: f32) {
        self.clock += seconds;
        if let Some(swat) = &mut self.swat {
            swat.step(seconds);
        }
        self.chasing = (self.chasing - seconds).max(0.0);
        if self.chasing <= 0.0 {
            self.target = 0.0;
        }
        let way = self.target - self.x;
        if self.moving() {
            self.facing_left = way < 0.0;
            self.x += way * (seconds * 8.0).min(1.0);
        } else {
            self.x = self.target;
            self.facing_left &= self.running();
        }
        if self.moving() && self.swatting().is_none() {
            self.scamper.step(seconds);
        } else {
            // The next run starts with her paws on the ground.
            self.scamper = Clip::looping(Patches::SCAMPER);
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
        if let Some(pose) = self.swatting() {
            // She crouches, stretches up to bat, then settles.
            let left = 1.0 - self.swat.map_or(1.0, |swat| swat.through());
            let (squash, tilt, hop) = match pose {
                Patches::Windup => (1.10, -0.06, 0.0),
                Patches::Bat => (0.92, 0.08, 6.0),
                _ => (1.0 + left * 0.13, left * 0.08, 0.0),
            };
            stance(pose, squash, tilt, vec2(0.0, -hop))
        } else if self.running() {
            let scamper = self.scamper.pose().filter(|_| self.moving());
            let (pose, squash, tilt, hop) = if let Some(pose) = scamper {
                // Two bounds in a stride, which start and end on the ground.
                let arc = (self.scamper.through() * TAU).sin().abs();
                let end = self.x.abs().min((self.target - self.x).abs());
                let full = (end / BOUNDS).min(1.0);
                let tilt = if self.facing_left { -0.05 } else { 0.05 };
                let squash = 1.0 + (0.04 - arc * 0.10) * full;
                (pose, squash, tilt * full, arc * 10.0 * full)
            } else {
                // She reached the wool and pounces playfully until she turns back.
                (Patches::Pounce, 0.02 + breath, 0.0, 0.0)
            };
            let mut stance = stance(pose, squash, tilt, vec2(0.0, -hop));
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
        for pose in [Patches::Run1, Patches::Run2, Patches::Chase, Patches::Run4] {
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
    fn she_pounces_instead_of_running_in_place_once_she_reaches_the_wool() {
        let mut moves = Moves::new();
        moves.chase(RIGHT);
        while moves.chasing > STEP && moves.moving() {
            moves.step(STEP);
        }
        assert!(moves.chasing > STEP && !moves.moving());
        assert!(matches!(moves.stance(false, 0.0).pose, Patches::Pounce));
    }

    #[test]
    fn a_shot_comes_before_the_chase_and_the_chase_goes_on_after_it() {
        let mut moves = Moves::new();
        moves.chase(RIGHT);
        moves.step(STEP);
        moves.swat();
        assert!(matches!(moves.stance(true, 0.0).pose, Patches::Windup));
        while moves.swatting().is_some() {
            moves.step(STEP);
        }
        let pose = moves.stance(true, 0.0).pose;
        assert!(matches!(
            pose,
            Patches::Run1 | Patches::Run2 | Patches::Chase | Patches::Run4 | Patches::Pounce
        ));
        until_home(&mut moves);
        assert!(matches!(moves.stance(true, 0.0).pose, Patches::Worried));
    }

    #[test]
    fn she_never_pops_into_the_air_or_drops_out_of_it() {
        for wait in 0..30 {
            let mut moves = Moves::new();
            for _ in 0..wait {
                moves.step(STEP);
            }
            moves.chase(RIGHT);
            let mut hops = until_home(&mut moves);
            hops.push(moves.stance(false, 0.0));
            let mut last = 0.0;
            let mut highest: f32 = 0.0;
            for stance in hops {
                let height = -stance.shift.y;
                let squash = stance.bend.squash;
                assert!((0.9..=1.1).contains(&squash), "{squash} as wide");
                assert!((height - last).abs() < 3.0, "from {last} to {height}");
                last = height;
                highest = highest.max(height);
            }
            assert!(highest > 8.0, "she only hops {highest}");
        }
    }
}
