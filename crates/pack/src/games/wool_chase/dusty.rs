//! How Dusty looks as she runs, jumps and lands.

use super::level::Thing;
use super::sim::{DUSTY_X, Sim};
use kit::draw::{self, Bend};
use kit::palette;
use kit::puppet::cats::{DUSTY_LEAP as LEAP, DUSTY_RUN as RUN};
use kit::puppet::face::{Face, HAPPY, LAUGH, WORRIED};
use kit::puppet::{Doll, Pose};
use macroquad::prelude::*;

/// Virtual pixels in one unit of the puppet.
const SIZE: f32 = 0.77;
/// How far she runs in one beat of her gallop, so that her paws do not slide.
const BEAT: f32 = RUN.stride * SIZE;
/// The beats at which her hind paws land, and her front paws.
const LANDINGS: [f32; 2] = [0.0, 7.0];
/// A leap goes from springing up this fast to coming down this fast.
const FASTEST_UP: f32 = 980.0;
const FASTEST_DOWN: f32 = 800.0;
/// Seconds to change between running and leaping.
const CHANGES: f32 = 0.09;
/// Seconds a squash or stretch takes to settle.
const SETTLES: f32 = 0.18;
/// She looks at the first thing this far ahead of her.
const SEES: std::ops::Range<f32> = 60.0..620.0;
/// How high her eyes are above her paws.
const EYES: f32 = 80.0;
/// How quickly her eyes move to something else, in a second.
const GLANCES: f32 = 9.0;

/// The squash and stretch of her landings and jumps, and how she changes from
/// running to leaping and back.
pub struct Spring {
    /// How she was when she last left the ground or landed, and since when.
    before: Pose,
    now: Pose,
    /// Where she looks: right, then up.
    gaze: Vec2,
    grounded: bool,
    changed: f32,
    /// Seconds since the last of each.
    landed: f32,
    jumped: f32,
}

impl Spring {
    pub fn new() -> Spring {
        Spring {
            before: RUN.at(0.0),
            now: RUN.at(0.0),
            gaze: Vec2::X,
            grounded: true,
            changed: CHANGES,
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

    pub fn step(&mut self, seconds: f32, sim: &Sim) {
        self.changed += seconds;
        if sim.grounded != self.grounded {
            self.grounded = sim.grounded;
            self.before = self.now;
            self.changed = 0.0;
        }
        let share = (self.changed / CHANGES).min(1.0);
        self.now = self.before.towards(&pose(sim), share);
        self.gaze = self.gaze.lerp(gaze(sim), (GLANCES * seconds).min(1.0));
        self.landed += seconds;
        self.jumped += seconds;
    }

    fn squash(&self) -> f32 {
        let settle = |since: f32, amount: f32| amount * (1.0 - since / SETTLES).max(0.0);
        1.0 + settle(self.landed, 0.14) - settle(self.jumped, 0.12)
    }
}

fn pose(sim: &Sim) -> Pose {
    if sim.grounded {
        return RUN.at(sim.travelled / BEAT);
    }
    let through = (FASTEST_UP - sim.rise) / (FASTEST_UP + FASTEST_DOWN);
    let last = LEAP.beats() - 1.0;
    LEAP.at(through.clamp(0.0, 1.0) * last)
}

/// Where the next thing on her way is, from her eyes. With nothing near, she
/// looks straight ahead.
fn gaze(sim: &Sim) -> Vec2 {
    let ahead = |thing: &&Thing| SEES.contains(&(thing.x - sim.travelled));
    let things = sim.level.things.iter().filter(ahead);
    let next = things.min_by(|one, two| one.x.total_cmp(&two.x));
    next.map_or(Vec2::X, |thing| {
        let middle = thing.y - thing.kind.size().1 / 2.0;
        // Always to the right, where she is going.
        vec2(1.0, ((sim.y - EYES - middle) / 90.0).clamp(-1.0, 1.0))
    })
}

/// Her face shows how she feels.
fn face(sim: &Sim, gaze: Vec2, clock: f32) -> Face {
    if sim.zoomies > 0.0 {
        LAUGH
    } else if sim.dizzy > 0.0 {
        // Her eyes go round with the stars.
        WORRIED.looking(Vec2::from_angle(clock * -5.5).into())
    } else {
        let happy = HAPPY.looking(gaze.into());
        happy.beaming(clock).blinking(clock)
    }
}

/// Whether paws come down between two places, a step apart: the back ones, then
/// the front ones, as in her pictures.
pub fn paws_land(before: f32, now: f32) -> bool {
    LANDINGS.into_iter().any(|beat| {
        let bounds = |travelled: f32| ((travelled / BEAT - beat) / RUN.beats()).floor();
        bounds(before) != bounds(now)
    })
}

pub fn draw(dusty: &Doll, sim: &Sim, spring: &Spring, clock: f32) {
    draw_stars(sim, clock, false);
    draw_cat(dusty, sim, spring, clock);
    draw_stars(sim, clock, true);
}

fn draw_cat(dusty: &Doll, sim: &Sim, spring: &Spring, clock: f32) {
    // She blinks while a bump cannot hurt her, but not during zoomies.
    if sim.zoomies <= 0.0 && sim.safe > 0.0 && (sim.safe * 12.0) as u32 % 2 == 1 {
        return;
    }
    let face = face(sim, spring.gaze, clock);
    let bend = Bend {
        squash: spring.squash(),
        ..Default::default()
    };
    let feet = vec2(DUSTY_X, sim.y + 2.0);
    if let Some(floor) = sim.floor() {
        draw::shadow(vec2(DUSTY_X, floor + 3.0), 150.0, floor - sim.y);
    }
    if sim.zoomies > 0.0 {
        for (back, colour) in [(46.0, palette::GOLD), (92.0, palette::MULBERRY)] {
            let bend = Bend {
                tint: colour,
                ..bend
            };
            dusty.draw(&spring.now, &face, feet - vec2(back, 0.0), SIZE, bend);
        }
    }
    dusty.draw(&spring.now, &face, feet, SIZE, bend);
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
    use super::super::level::Kind;
    use super::super::sim::Input;
    use super::*;
    use kit::Start;

    fn start() -> Sim {
        Sim::new(Start {
            seed: 1,
            score: 0,
            board: 0,
            relaxed: false,
        })
    }

    #[test]
    fn she_moves_smoothly_through_a_jump_and_back_to_running() {
        let mut sim = start();
        let mut spring = Spring::new();
        let mut last: Option<Pose> = None;
        let mut leapt = false;
        for step in 0..240 {
            sim.step(Input {
                jump: step == 60,
                hold: true,
                ..Input::default()
            });
            spring.step(kit::STEP, &sim);
            leapt |= !sim.grounded;
            if let Some(last) = last.replace(spring.now) {
                let turn = (spring.now.lean - last.lean).abs();
                assert!(turn < 7.0, "she jerks by {turn} degrees at step {step}");
            }
        }
        assert!(leapt && sim.grounded);
    }

    #[test]
    fn her_face_shows_how_she_feels() {
        let mut sim = start();
        let name = |sim: &Sim| face(sim, Vec2::X, 0.0).name;
        assert_eq!(name(&sim), "happy");
        sim.dizzy = 1.0;
        assert_eq!(name(&sim), "worried");
        sim.zoomies = 1.0;
        assert_eq!(name(&sim), "laugh");
    }

    #[test]
    fn her_mouth_changes_from_time_to_time_as_she_runs() {
        let sim = start();
        let mouth = |tenth: u8| face(&sim, Vec2::X, f32::from(tenth) / 10.0).mouth;
        let changes = (1..=200).filter(|at| mouth(*at) != mouth(at - 1)).count();
        assert!(
            (3..=8).contains(&changes),
            "{changes} changes in 20 seconds"
        );
    }

    #[test]
    fn she_looks_where_she_is_going_and_at_what_comes_next() {
        let mut sim = start();
        let thing = |ahead: f32, y: f32| Thing {
            kind: Kind::Wool,
            x: sim.travelled + ahead,
            y,
            look: 0,
        };
        let (high, low) = (thing(200.0, sim.y - 260.0), thing(400.0, sim.y));
        let passed = thing(-200.0, sim.y);
        sim.level.things = vec![low, passed, high];
        assert!(gaze(&sim).x > 0.0 && gaze(&sim).y > 0.5);
        sim.level.things = vec![low, passed];
        assert!(gaze(&sim).x > 0.0 && gaze(&sim).y < -0.5);
        sim.level.things = vec![passed];
        assert_eq!(gaze(&sim), Vec2::X);
    }

    #[test]
    fn her_paws_land_twice_in_each_stride_at_any_pace() {
        const STRIDES: u32 = 20;
        for step in [3.5, 6.8, 9.3] {
            let count = (STRIDES as f32 * RUN.beats() * BEAT / step) as u32;
            let landed = (0..count)
                .map(|i| i as f32 * step)
                .filter(|at| paws_land(*at, at + step))
                .count();
            assert!((39..=40).contains(&landed), "{landed} at {step}");
        }
    }
}
