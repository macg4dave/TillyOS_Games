//! The rules of Dusty's Wool Chase: no drawing, no clock, seeded randomness.
//!
//! Distances are virtual pixels. `y` grows downwards, as on screen.

use super::level::{Kind, Level, PAW, Surface, Thing, pace_at};
use kit::{STEP, Start, WIDTH};

/// Where Dusty runs on the screen.
pub const DUSTY_X: f32 = 270.0;
/// Hearts at the start. Big fish add more, and this many lives win: she is a cat.
const LIVES: u32 = 3;
const NINE_LIVES: u32 = 9;
pub const ZOOMIES: f32 = 5.0;
/// How long a lemon turns the world upside down, turning time included.
pub const TOPSY: f32 = 6.0;
/// How long the world takes to turn over.
pub const TURN: f32 = 0.4;
/// Ruby hands out a big fish each time this many points go by.
const TREAT_EVERY: u32 = 10_000;
pub const TREAT_POINTS: u32 = 500;
pub const SMASH_POINTS: u32 = 50;

const GRAVITY: f32 = 2600.0;
const JUMP: f32 = 980.0;
const AIR_JUMP: f32 = 850.0;
/// Speed a jump is cut to when the button is let go early.
const SHORT_JUMP: f32 = 350.0;
/// Pushes Dusty back up from below the screen to above the highest desk.
const RESCUE: f32 = 1560.0;
const BELOW: f32 = 860.0;

/// Something soft gives back this share of the speed she lands with. The most
/// it gives still passes under a lemon.
const SPRING: f32 = 0.5;
const MOST_SPRING: f32 = 600.0;
/// Landing slower than this, she just stops.
const SETTLE: f32 = 400.0;

/// A bump leaves her dizzy, and slow, for this many seconds. She picks up speed
/// again over the last of them, and before any gap: every gap can be jumped at
/// full speed only. The slowest is this share of her pace.
const DIZZY: f32 = 2.6;
const RECOVERS: f32 = 1.2;
const SLOWEST: f32 = 0.55;
/// Seconds to slow down when dizzy, and to speed up or down for the zoomies. A
/// world that changes speed all at once makes some players feel sick.
const SLOWS: f32 = 0.45;
const SPEEDS_UP: f32 = 0.6;
/// How far from the end of a desk she is back at full speed, and how far before
/// that she begins to be, in seconds of running.
const RUN_UP: f32 = 0.35;
const HURRIES: f32 = 0.6;

/// Diving onto something knocks it off, if her paws are no deeper in it than
/// this. She bounces up again at this speed.
const POUNCE_DEPTH: f32 = 28.0;
const POUNCE_BOUNCE: f32 = 720.0;
/// Points for a pounce. Each one more before she lands is worth as much again,
/// up to so many times.
const POUNCE_POINTS: u32 = 100;
const MOST_POUNCES: u32 = 5;

/// A mouse runs off when she is this near, in seconds of running, at this share
/// of her pace, and stops short of the end of its desk.
const MOUSE_NOTICES: f32 = 0.85;
const MOUSE_PACE: f32 = 0.35;
const MOUSE_STOPS: f32 = 50.0;
/// Points for catching one. A pounce is worth three times as much.
const MOUSE_POINTS: u32 = 100;

/// Grace periods, in seconds, so near misses go the player's way.
const LATE_JUMP: f32 = 0.12;
const EARLY_JUMP: f32 = 0.12;
const SAFE_AFTER_HURT: f32 = 2.0;

/// Dusty's body for collisions: a little smaller than she looks.
const HALF_WIDTH: f32 = 38.0;
const TALL: f32 = 62.0;
/// How low she can still climb on over an edge.
const CLIMB: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Jump,
    AirJump,
    Land,
    /// Landed on something soft, and off again.
    Rebound,
    Pick {
        x: f32,
        y: f32,
        look: u32,
    },
    Yuck,
    Zoomies,
    /// Ruby calls, as a big fish comes on.
    Treats,
    Munch {
        x: f32,
        y: f32,
    },
    Smash {
        kind: Kind,
        x: f32,
        y: f32,
    },
    /// She ran into something, and knocked it off. While she is safe it does not
    /// hurt.
    Bump {
        kind: Kind,
        x: f32,
        y: f32,
        hurts: bool,
    },
    /// She dived onto something, and knocked it off on purpose.
    Pounce {
        kind: Kind,
        x: f32,
        y: f32,
        points: u32,
    },
    /// She caught a mouse.
    Catch {
        x: f32,
        y: f32,
        points: u32,
    },
    /// She missed, and comes back up from below.
    Fall,
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// The button went down since the last step.
    pub jump: bool,
    pub hold: bool,
    pub drop: bool,
    /// The furniture below her is soft.
    pub soft: bool,
}

pub struct Sim {
    pub level: Level,
    /// The score that brings the next big fish.
    next_treat: u32,

    pub travelled: f32,
    pub y: f32,
    pub rise: f32,
    pub grounded: bool,
    air_jump: bool,
    /// Rebounding from something soft. She can jump as if from the ground.
    springing: bool,
    /// Whether letting go of the button may shorten this jump.
    cuttable: bool,
    late: f32,
    early: f32,
    pub safe: f32,
    pub zoomies: f32,
    /// How much of the zoomies' extra speed she has, from 0 to 1.
    rush: f32,
    /// Seconds left upside down.
    pub topsy: f32,
    /// Seconds left of being dizzy after a bump.
    pub dizzy: f32,
    /// Coming down with the button for it held.
    diving: bool,
    /// Pounces since she last landed.
    pounces: u32,
    pub lives: u32,
    /// Hearts to fill, whether full or empty.
    pub hearts: u32,
    /// Wool collected since the last bump.
    pub streak: u32,
    points: u32,
    /// What she has done so far in this game, for the badges.
    wool: u32,
    fish: u32,
    catnip: u32,
    smashed: u32,
    bounces: u32,
    lemons: u32,
    /// Whether she still has never been hurt.
    unhurt: bool,
    /// Whether bumps and falls cost no hearts.
    relaxed: bool,
    pub events: Vec<Event>,
}

impl Sim {
    pub fn new(start: Start) -> Sim {
        Sim {
            level: Level::new(start.seed),
            next_treat: TREAT_EVERY,
            travelled: 0.0,
            y: 560.0,
            rise: 0.0,
            grounded: true,
            air_jump: true,
            springing: false,
            cuttable: false,
            late: 0.0,
            early: 0.0,
            safe: 0.0,
            zoomies: 0.0,
            rush: 0.0,
            topsy: 0.0,
            dizzy: 0.0,
            diving: false,
            pounces: 0,
            lives: LIVES,
            hearts: LIVES,
            streak: 0,
            points: 0,
            wool: 0,
            fish: 0,
            catnip: 0,
            smashed: 0,
            bounces: 0,
            lemons: 0,
            unhurt: true,
            relaxed: start.relaxed,
            events: Vec::new(),
        }
    }

    pub fn pace(&self) -> f32 {
        pace_at(self.travelled) * (1.0 + 0.35 * self.rush) * self.vigour()
    }

    /// The share of her pace she manages while dizzy: 1 when she is not.
    fn vigour(&self) -> f32 {
        if self.dizzy <= 0.0 {
            return 1.0;
        }
        let left = (self.dizzy / RECOVERS).min(1.0);
        let into = ((DIZZY - self.dizzy) / SLOWS).min(1.0);
        let room = self.desk().map_or(0.0, |desk| {
            let seconds = (desk.end - self.travelled) / pace_at(self.travelled);
            ((seconds - RUN_UP) / HURRIES).clamp(0.0, 1.0)
        });
        1.0 - (1.0 - SLOWEST) * into * left * room
    }

    pub fn multiplier(&self) -> u32 {
        (1 + self.streak / 10).min(5)
    }

    pub fn score(&self) -> u32 {
        self.points + (self.travelled / 50.0) as u32
    }

    pub fn over(&self) -> bool {
        self.lives == 0 || self.won()
    }

    pub fn won(&self) -> bool {
        self.lives >= NINE_LIVES
    }

    /// Whether the player has earned a badge, by its `id`.
    pub fn earned(&self, badge: &str) -> bool {
        match badge {
            "streak" => self.multiplier() >= 5,
            "start" => self.score() >= 2_000,
            "far" => self.score() >= 20_000,
            "marathon" => self.score() >= 50_000,
            "clean" => self.unhurt && self.score() >= 10_000,
            "wool" => self.wool >= 500,
            "fish" => self.fish > 0,
            "catnip" => self.catnip >= 5,
            "smash" => self.smashed >= 10,
            "bounce" => self.bounces >= 20,
            "lemon" => self.lemons > 0,
            "win" => self.won(),
            _ => false,
        }
    }

    pub fn step(&mut self, input: Input) {
        if self.over() {
            return;
        }
        let scroll = self.pace() * STEP;
        self.travelled += scroll;
        for timer in [&mut self.late, &mut self.early, &mut self.safe] {
            *timer = (*timer - STEP).max(0.0);
        }
        let change = if self.zoomies > 0.0 { STEP } else { -STEP };
        self.rush = (self.rush + change / SPEEDS_UP).clamp(0.0, 1.0);
        self.dizzy = (self.dizzy - STEP).max(0.0);
        // Once she is off at full speed, she does not slow down again.
        if self.zoomies > 0.0 || self.vigour() >= 1.0 {
            self.dizzy = 0.0;
        }
        if self.zoomies > 0.0 {
            self.zoomies = (self.zoomies - STEP).max(0.0);
            self.safe = self.safe.max(1.0);
        }
        if self.topsy > 0.0 {
            self.topsy = (self.topsy - STEP).max(0.0);
            // Nobody can see where they are going while the world turns.
            if !(TURN..TOPSY - TURN).contains(&self.topsy) {
                self.safe = self.safe.max(0.7);
            }
        }

        self.jump(input);
        self.fall(input);
        self.diving = input.drop && !self.grounded && self.rise < 0.0;
        self.scurry();
        self.touch();

        self.level.follow(self.travelled);
        let edge = self.travelled + WIDTH - DUSTY_X;
        if self.score() >= self.next_treat && self.level.bring_fish(edge) {
            self.events.push(Event::Treats);
            // Skips any it has passed, so only one comes at a time.
            self.next_treat = (self.score() / TREAT_EVERY + 1) * TREAT_EVERY;
        }
    }

    fn jump(&mut self, input: Input) {
        if input.jump {
            self.early = EARLY_JUMP;
        }
        if self.early > 0.0 {
            if self.grounded || self.springing || self.late > 0.0 {
                self.leap(JUMP, Event::Jump);
            } else if self.air_jump && (self.cuttable || self.rise < SHORT_JUMP) {
                // Not during a rescue, which it would cut short.
                self.air_jump = false;
                self.leap(AIR_JUMP, Event::AirJump);
            }
        }
        if self.cuttable && !input.hold && self.rise > SHORT_JUMP {
            self.rise = SHORT_JUMP;
        }
    }

    fn leap(&mut self, speed: f32, event: Event) {
        self.rise = speed;
        self.grounded = false;
        self.springing = false;
        self.cuttable = true;
        self.early = 0.0;
        self.late = 0.0;
        self.events.push(event);
    }

    fn fall(&mut self, input: Input) {
        if self.grounded {
            if self.level.surface_at(self.travelled, self.y).is_some() {
                return;
            }
            self.grounded = false;
            self.late = LATE_JUMP;
        }
        let before = self.y;
        // Not while a rescue lifts her, or she would only fall in again.
        let rescued = self.rise > 0.0 && !self.cuttable && !self.springing;
        let pull = if input.drop && !rescued {
            GRAVITY * 2.4
        } else {
            GRAVITY
        };
        self.rise -= pull * STEP;
        self.y -= self.rise * STEP;

        if self.rise <= 0.0 {
            let landing = self.level.surfaces.iter().find(|surface| {
                let climb = if surface.shelf { 0.5 } else { CLIMB };
                surface.holds(self.travelled)
                    && before <= surface.top + climb
                    && self.y >= surface.top
            });
            if let Some(surface) = landing {
                let speed = -self.rise;
                self.springing = input.soft && !surface.shelf && speed > SETTLE;
                self.grounded = !self.springing;
                self.y = surface.top;
                self.pounces = 0;
                self.air_jump = true;
                if self.springing {
                    self.rise = (speed * SPRING).min(MOST_SPRING);
                    self.cuttable = false;
                    self.bounces += 1;
                    self.events.push(Event::Rebound);
                } else {
                    self.rise = 0.0;
                    self.events.push(Event::Land);
                }
            } else if self.y > BELOW {
                self.hurt();
                self.events.push(Event::Fall);
                self.y = BELOW;
                self.rise = RESCUE;
                self.cuttable = false;
                self.springing = false;
                self.air_jump = true;
            }
        }
    }

    /// The desk she is on or above, if she is not over a gap.
    pub fn desk(&self) -> Option<&Surface> {
        self.level.desk_at(self.travelled)
    }

    /// How high the nearest thing below her is, or nothing over a gap.
    pub fn floor(&self) -> Option<f32> {
        let surfaces = self.level.surfaces.iter();
        surfaces
            .filter(|surface| surface.holds(self.travelled))
            .map(|surface| surface.top)
            .filter(|top| *top >= self.y)
            .min_by(f32::total_cmp)
    }

    fn hurt(&mut self) {
        if self.safe > 0.0 {
            return;
        }
        if !self.relaxed {
            self.lives -= 1;
        }
        self.streak = 0;
        self.unhurt = false;
        self.safe = SAFE_AFTER_HURT;
    }

    /// Every mouse that has noticed her runs away along its desk.
    fn scurry(&mut self) {
        let pace = pace_at(self.travelled);
        for at in 0..self.level.things.len() {
            let Thing { kind, x, .. } = self.level.things[at];
            if kind == Kind::Mouse && x - self.travelled < MOUSE_NOTICES * pace {
                let end = self.level.desk_at(x).map_or(x, |desk| desk.end);
                let furthest = (end - MOUSE_STOPS).max(x);
                self.level.things[at].x = (x + MOUSE_PACE * pace * STEP).min(furthest);
            }
        }
    }

    /// Off something she has pounced on, and up again.
    fn rebound(&mut self) {
        self.pounces += 1;
        self.rise = POUNCE_BOUNCE;
        self.cuttable = false;
        self.air_jump = true;
    }

    /// Deals with everything Dusty is touching.
    fn touch(&mut self) {
        let (x, y) = (self.travelled, self.y);
        if self.zoomies > 0.0 {
            // Wool flies towards a cat with the zoomies.
            for thing in &mut self.level.things {
                let (dx, dy) = (x - thing.x, y - 20.0 - thing.y);
                if thing.kind == Kind::Wool && dx.hypot(dy) < 280.0 {
                    thing.x += dx * STEP * 12.0;
                    thing.y += dy * STEP * 12.0;
                }
            }
        }

        let mut touched = Vec::new();
        let zoomies = self.zoomies > 0.0;
        self.level.things.retain(|thing| {
            let (width, height) = thing.kind.size();
            // Generous for treats, forgiving for obstacles.
            let treat = matches!(
                thing.kind,
                Kind::Wool | Kind::Catnip | Kind::Fish | Kind::Mouse
            );
            let reach = if !treat { -8.0 } else { 14.0 };
            let hit = (thing.x - x).abs() < width / 2.0 + HALF_WIDTH + reach
                && thing.y > y - TALL - reach
                && thing.y - height < y + reach;
            if hit {
                touched.push(*thing);
            }
            !hit
        });
        for Thing { kind, x, y, look } in touched {
            let deep = self.y - (y - kind.size().1);
            let pounced = self.diving && deep < POUNCE_DEPTH;
            match kind {
                Kind::Wool => {
                    self.wool += 1;
                    self.streak += 1;
                    self.points += 10 * self.multiplier();
                    self.events.push(Event::Pick { x, y, look });
                }
                Kind::Catnip => {
                    self.catnip += 1;
                    self.zoomies = ZOOMIES;
                    // Catnip cures everything.
                    self.topsy = self.topsy.min(TURN);
                    self.events.push(Event::Zoomies);
                }
                Kind::Fish => {
                    self.fish += 1;
                    self.points += TREAT_POINTS;
                    // Fills an empty heart, or adds one when all are full.
                    self.lives += 1;
                    self.hearts = self.hearts.max(self.lives);
                    self.events.push(Event::Munch { x, y });
                }
                Kind::Mouse => {
                    let points = MOUSE_POINTS * if pounced { 3 } else { 1 };
                    self.points += points;
                    self.events.push(Event::Catch { x, y, points });
                    if pounced {
                        self.rebound();
                    }
                }
                _ if zoomies => {
                    self.smashed += 1;
                    self.points += SMASH_POINTS;
                    self.events.push(Event::Smash { kind, x, y });
                }
                Kind::Lemon => {
                    // Another lemon keeps the world turned instead of turning it again.
                    let turned = self.topsy > TURN;
                    self.topsy = if turned { TOPSY - TURN } else { TOPSY };
                    self.lemons += 1;
                    self.events.push(Event::Yuck);
                }
                _ if pounced => {
                    self.rebound();
                    let points = POUNCE_POINTS * self.pounces.min(MOST_POUNCES);
                    self.points += points;
                    self.events.push(Event::Pounce { kind, x, y, points });
                }
                _ => {
                    let hurts = self.safe <= 0.0;
                    if hurts {
                        self.hurt();
                        self.dizzy = DIZZY;
                        // Too slow to jump well, so nothing more can hurt her.
                        self.safe = self.safe.max(DIZZY);
                    }
                    self.events.push(Event::Bump { kind, x, y, hurts });
                }
            }
        }
    }

    /// What a careful player would press now. Plays demos and the fairness test.
    pub fn autopilot(&self) -> Input {
        let pace = self.pace();
        let top = match self.desk() {
            Some(desk) if self.springing => desk.top,
            _ => self.y,
        };
        let ahead = |distance: f32| distance > 0.0 && distance < 0.16 * pace;
        let obstacle = self.level.things.iter().any(|thing| {
            let front = thing.x - thing.kind.size().0 / 2.0 - self.travelled - HALF_WIDTH;
            thing.kind.obstacle() && (thing.y - top).abs() < 1.0 && ahead(front)
        });
        let edge = self
            .level
            .surface_at(self.travelled, top)
            .is_some_and(|surface| surface.end - self.travelled < 0.05 * pace);
        Input {
            jump: if self.grounded || self.springing {
                obstacle || edge
            } else {
                self.rise < -600.0 && self.lands_badly()
            },
            hold: true,
            ..Input::default()
        }
    }

    /// Whether she will come down in a gap, or right by an obstacle, unless she
    /// jumps again.
    fn lands_badly(&self) -> bool {
        // The desk she is over or, once past the edge, the next one.
        let ahead = |desk: &&Surface| !desk.shelf && desk.end + PAW > self.travelled;
        let lands_by = |top: f32| {
            let height = (top - self.y).max(0.0);
            let speed = (self.rise * self.rise + 2.0 * GRAVITY * height).sqrt();
            self.travelled + (self.rise + speed) / GRAVITY * self.pace()
        };
        let next = self
            .level
            .surfaces
            .iter()
            .filter(ahead)
            .find(|desk| lands_by(desk.top) < desk.end + PAW);
        next.is_some_and(|desk| {
            let spot = lands_by(desk.top);
            let close = 0.16 * self.pace();
            let blocked = self.level.things.iter().any(|thing| {
                thing.kind.obstacle() && thing.y == desk.top && (thing.x - spot).abs() < close
            });
            spot < desk.start || blocked
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::rand::RandGenerator;

    fn from_seed(seed: u64) -> Start {
        Start {
            seed,
            ..Start::default()
        }
    }

    fn run(sim: &mut Sim, seconds: f32, input: Input) {
        for _ in 0..(seconds / STEP) as u32 {
            sim.step(input);
        }
    }

    #[test]
    fn every_level_can_be_finished_without_a_bump() {
        let (mut lemons, mut doubles, mut rebounds) = (0, 0, 0);
        for seed in 0..200 {
            let mut sim = Sim::new(from_seed(seed));
            for _ in 0..(180.0 / STEP) as u32 {
                // Every other level is all sofas and beds.
                let soft = seed % 2 == 1;
                let input = sim.autopilot();
                sim.step(Input { soft, ..input });
                for event in sim.events.drain(..) {
                    doubles += u32::from(event == Event::AirJump);
                    rebounds += u32::from(event == Event::Rebound);
                }
                lemons += sim
                    .level
                    .things
                    .iter()
                    .filter(|thing| thing.kind == Kind::Lemon)
                    .count();
                assert_eq!(
                    sim.topsy, 0.0,
                    "a lemon could not be dodged in level {seed}"
                );
                assert_eq!(
                    sim.lives, sim.hearts,
                    "bumped in level {seed} at {}",
                    sim.travelled
                );
            }
        }
        assert!(lemons > 0 && doubles > 200 && rebounds > 200);
    }

    #[test]
    fn some_gaps_take_a_double_jump() {
        for seed in 0..20 {
            let mut sim = Sim::new(from_seed(seed));
            while sim.lives == sim.hearts {
                let input = sim.autopilot();
                let jump = input.jump && sim.grounded;
                sim.step(Input { jump, ..input });
                assert!(sim.travelled < 60_000.0, "level {seed} is too easy");
            }
            assert!(sim.events.contains(&Event::Fall));
        }
    }

    #[test]
    fn no_button_spoils_a_rescue() {
        // Tapping jump, then holding down.
        for drop in [false, true] {
            let mut sim = Sim::new(from_seed(1));
            sim.level.things.clear();
            while !sim.events.contains(&Event::Fall) {
                sim.step(Input::default());
            }
            let mut highest = sim.y;
            for i in 0..72 {
                sim.step(Input {
                    jump: !drop && i % 12 == 0,
                    drop,
                    ..Input::default()
                });
                highest = highest.min(sim.y);
            }
            assert!(highest < 440.0, "only rose to {highest}, drop: {drop}");
        }
    }

    /// Plays like a person: a share of the jumps come up to a third of a second
    /// late. Returns whether she won, the seconds taken and the score.
    fn play_loosely(seed: u64, slips: f32) -> (bool, f32, u32) {
        let mut sim = Sim::new(from_seed(seed));
        let rng = RandGenerator::new();
        rng.srand(seed + 1000);
        let (mut time, mut late, mut wanted) = (0.0, 0.0, false);
        while !sim.over() && time < 1200.0 {
            let mut input = sim.autopilot();
            if input.jump && !wanted && rng.gen_range(0.0, 1.0) < slips {
                late = rng.gen_range(0.05, 0.33);
            }
            wanted = input.jump;
            late -= STEP;
            input.jump &= late <= 0.0;
            input.soft = ((sim.travelled / 700.0) as u32).is_multiple_of(4);
            sim.step(input);
            sim.events.clear();
            time += STEP;
        }
        (sim.won(), time, sim.score())
    }

    #[test]
    fn good_players_finish_by_about_100_000_and_clumsy_ones_lose() {
        let games = |slips| {
            let all: Vec<_> = (0..60).map(|seed| play_loosely(seed, slips)).collect();
            let won: Vec<_> = all.into_iter().filter(|(won, ..)| *won).collect();
            let score = won.iter().map(|(.., score)| *score as f32).sum::<f32>();
            let longest = won.iter().map(|(_, time, _)| *time).fold(0.0, f32::max);
            (won.len(), score / won.len().max(1) as f32, longest)
        };
        let players = [
            (0.02, 54..=60, 105_000.0),
            // Over 400 games they average 127,000 to 131,000, and 60 vary around that.
            (0.04, 8..=35, 140_000.0),
            (0.1, 0..=3, 125_000.0),
        ];
        for (slips, wins, finish) in players {
            let (won, score, longest) = games(slips);
            assert!(wins.contains(&won), "won {won} of 60 with {slips} slips");
            assert!(score < finish, "wins at {score} with {slips} slips");
            assert!(longest < 1200.0, "a win took {longest} seconds");
        }
    }

    #[test]
    fn every_wide_gap_forgives_loose_timing() {
        let (mut gaps, mut huge) = (0, 0);
        for seed in 0..20 {
            let mut level = Level::new(seed);
            level.build(200_000.0);
            let desks: Vec<Surface> = level.surfaces.into_iter().filter(|s| !s.shelf).collect();
            for pair in desks.windows(2) {
                let [from, to] = [pair[0], pair[1]];
                let pace = pace_at(from.end);
                let gap = (to.start - from.end) / pace;
                if gap < 0.7 {
                    continue;
                }
                gaps += 1;
                huge += u32::from(gap > 1.14);
                // Taking off early or at the edge, then again sooner or later.
                for early in [0.0, 0.06] {
                    for second in [0.55, 0.65, 0.75] {
                        let mut sim = Sim::new(from_seed(seed));
                        sim.level = Level::of(vec![from, to]);
                        sim.y = from.top;
                        sim.travelled = from.end - early * pace;
                        let again = (second / STEP) as u32;
                        let mut step = 0;
                        while step == 0 || !sim.grounded {
                            sim.step(Input {
                                jump: step == 0 || step == again,
                                hold: true,
                                ..Input::default()
                            });
                            step += 1;
                            assert!(
                                !sim.events.contains(&Event::Fall),
                                "missed a gap of {gap}, {early} early, again at {second}"
                            );
                        }
                    }
                }
            }
        }
        // Huge ones turn up, but not often.
        assert!(huge > 0 && huge * 2 < gaps, "{huge} of {gaps}");
    }

    #[test]
    fn her_shadow_falls_on_the_nearest_thing_below_her() {
        let surface = |start, end, top, shelf| Surface {
            start,
            end,
            top,
            shelf,
        };
        let mut sim = Sim::new(from_seed(1));
        sim.level = Level::of(vec![
            surface(0.0, 500.0, 600.0, false),
            surface(0.0, 500.0, 400.0, true),
        ]);
        sim.travelled = 250.0;
        for (y, floor) in [(300.0, 400.0), (400.0, 400.0), (450.0, 600.0)] {
            sim.y = y;
            assert_eq!(sim.floor(), Some(floor), "from {y}");
        }
        sim.travelled = 900.0;
        assert_eq!(sim.floor(), None, "over a gap");
    }

    #[test]
    fn soft_things_bounce_her_less_each_time_and_let_her_jump() {
        let land = |soft| {
            let mut sim = Sim::new(from_seed(1));
            sim.level.surfaces[0].end = 1e6;
            sim.level.things.clear();
            sim.y = 400.0;
            sim.grounded = false;
            while !sim.grounded && !sim.springing {
                sim.step(Input {
                    soft,
                    ..Input::default()
                });
            }
            sim
        };
        assert!(land(false).grounded);

        let mut sim = land(true);
        let first = sim.rise;
        assert!(first > 0.0);
        run(
            &mut sim,
            1.5,
            Input {
                soft: true,
                ..Input::default()
            },
        );
        assert!(sim.grounded && sim.y == 560.0);

        let mut sim = land(true);
        run(&mut sim, 0.1, Input::default());
        sim.events.clear();
        for expected in [Event::Jump, Event::AirJump] {
            sim.step(Input {
                jump: true,
                hold: true,
                ..Input::default()
            });
            assert_eq!(sim.events.pop(), Some(expected));
        }
    }

    #[test]
    fn doing_nothing_ends_the_game() {
        let mut sim = Sim::new(from_seed(1));
        run(&mut sim, 60.0, Input::default());
        assert!(sim.over());
        let score = sim.score();
        run(&mut sim, 1.0, Input::default());
        assert_eq!(sim.score(), score);
    }

    #[test]
    fn holding_jumps_higher_than_tapping() {
        let peak = |hold| {
            let mut sim = Sim::new(from_seed(1));
            let mut top = sim.y;
            sim.step(Input {
                jump: true,
                hold: true,
                ..Input::default()
            });
            for _ in 0..60 {
                sim.step(Input {
                    hold,
                    ..Input::default()
                });
                top = top.min(sim.y);
            }
            560.0 - top
        };
        assert!(peak(true) > 170.0, "full jump {}", peak(true));
        assert!(peak(false) < 60.0, "tap {}", peak(false));
    }

    /// On one long desk, with nothing on it but these, by kind and distance.
    fn on_a_desk(things: &[(Kind, f32)]) -> Sim {
        let mut sim = Sim::new(from_seed(1));
        let desk = Surface {
            start: -600.0,
            end: 1e6,
            top: 560.0,
            shelf: false,
        };
        sim.level = Level::of(vec![desk]);
        let things = things.iter().map(|(kind, x)| Thing {
            kind: *kind,
            x: *x,
            y: 560.0,
            look: 0,
        });
        sim.level.things = things.collect();
        sim
    }

    /// Runs until she is right over `x`, `height` above the desk, and dives.
    fn dive_at(sim: &mut Sim, x: f32) {
        (sim.travelled, sim.y) = (x - 60.0, 330.0);
        (sim.grounded, sim.rise) = (false, -100.0);
        let bounced = |sim: &Sim| sim.rise > 0.0 || sim.grounded;
        while !bounced(sim) {
            sim.step(Input {
                drop: true,
                ..Input::default()
            });
        }
    }

    #[test]
    fn a_bump_knocks_the_thing_off_and_slows_her_for_a_few_seconds() {
        let mut sim = on_a_desk(&[(Kind::Plant, 200.0)]);
        let full = sim.pace();
        while sim.dizzy <= 0.0 {
            sim.step(Input::default());
        }
        assert_eq!(sim.lives, LIVES - 1);
        assert!(sim.level.things.is_empty());
        // She eases down to it.
        run(&mut sim, SLOWS + 2.0 * STEP, Input::default());
        assert!(sim.pace() < full * 0.6);
        let mut last = sim.pace();
        let mut seconds = SLOWS;
        while sim.dizzy > 0.0 {
            sim.step(Input::default());
            assert!(sim.pace() >= last - 0.01, "slowed down again");
            last = sim.pace();
            seconds += STEP;
        }
        assert!((2.0..3.0).contains(&seconds), "{seconds}");
        assert!(sim.pace() >= full);
    }

    #[test]
    fn what_she_hits_while_safe_goes_flying_but_costs_nothing() {
        let mut sim = on_a_desk(&[(Kind::Plant, 200.0), (Kind::Books, 420.0)]);
        run(&mut sim, 1.4, Input::default());
        assert!(sim.level.things.is_empty());
        assert_eq!(sim.lives, LIVES - 1);
        let hurts = sim.events.iter().filter_map(|event| match event {
            Event::Bump { hurts, .. } => Some(*hurts),
            _ => None,
        });
        assert_eq!(hurts.collect::<Vec<_>>(), [true, false]);
    }

    #[test]
    fn a_bump_never_makes_a_gap_too_wide_to_jump() {
        for (from, gap) in [(20_000.0, 1.3), (20_000.0, 0.58), (200_000.0, 1.3)] {
            let pace = pace_at(from);
            // From a bump right at the edge to one with plenty of room.
            for before in 0..40_u8 {
                let mut sim = on_a_desk(&[]);
                let surface = |start, end| Surface {
                    start,
                    end,
                    top: 560.0,
                    shelf: false,
                };
                let end = from + f32::from(before) * 0.05 * pace;
                sim.level = Level::of(vec![
                    surface(from - 600.0, end),
                    surface(end + gap * pace, end + 9000.0),
                ]);
                sim.travelled = from;
                sim.dizzy = DIZZY;
                while end - sim.travelled > 0.05 * pace {
                    sim.step(Input::default());
                }
                let mut since = 0;
                while since == 0 || !sim.grounded {
                    sim.step(Input {
                        jump: since == 0 || since == (0.65 / STEP) as u32,
                        hold: true,
                        ..Input::default()
                    });
                    since += 1;
                    assert!(!sim.events.contains(&Event::Fall), "{gap}, {before}");
                }
            }
        }
    }

    #[test]
    fn diving_onto_something_scores_and_bounces_and_falling_onto_it_hurts() {
        for kind in [Kind::Plant, Kind::Mug, Kind::Books] {
            let mut sim = on_a_desk(&[(kind, 400.0)]);
            dive_at(&mut sim, 400.0);
            let pounce = |event: &Event| matches!(event, Event::Pounce { points: 100, .. });
            assert!(sim.events.iter().any(pounce), "missed the {kind:?}");
            assert!(sim.rise > 0.0 && sim.level.things.is_empty());
            assert_eq!((sim.lives, sim.dizzy), (LIVES, 0.0));

            let mut sim = on_a_desk(&[(kind, 400.0)]);
            (sim.travelled, sim.y, sim.grounded) = (250.0, 330.0, false);
            run(&mut sim, 0.6, Input::default());
            assert_eq!(sim.lives, LIVES - 1);
        }
    }

    #[test]
    fn running_into_something_with_the_button_down_is_no_pounce() {
        let mut sim = on_a_desk(&[(Kind::Books, 200.0)]);
        let drop = Input {
            drop: true,
            ..Input::default()
        };
        run(&mut sim, 0.6, drop);
        assert_eq!(sim.lives, LIVES - 1);
    }

    #[test]
    fn each_pounce_before_she_lands_is_worth_more() {
        let mut sim = on_a_desk(&[(Kind::Mug, 400.0), (Kind::Mug, 900.0), (Kind::Mug, 1400.0)]);
        dive_at(&mut sim, 400.0);
        dive_at(&mut sim, 900.0);
        run(&mut sim, 0.9, Input::default());
        assert!(sim.grounded);
        dive_at(&mut sim, 1400.0);
        let points = sim.events.iter().filter_map(|event| match event {
            Event::Pounce { points, .. } => Some(*points),
            _ => None,
        });
        assert_eq!(points.collect::<Vec<_>>(), [100, 200, 100]);
    }

    #[test]
    fn a_mouse_runs_away_but_never_off_the_desk_and_can_always_be_caught() {
        let mut mice = 0;
        for seed in 0..60 {
            let mut sim = Sim::new(from_seed(seed));
            let (mut seen, mut last) = (None, 0.0);
            for _ in 0..(90.0 / STEP) as u32 {
                let input = sim.autopilot();
                sim.step(input);
                let caught = |event: &Event| matches!(event, Event::Catch { .. });
                if sim.events.drain(..).any(|event| caught(&event)) {
                    (seen, mice) = (None, mice + 1);
                }
                let mouse = sim.level.things.iter().find(|it| it.kind == Kind::Mouse);
                if let Some(mouse) = mouse {
                    let desk = sim.level.surface_at(mouse.x, mouse.y);
                    assert!(desk.is_some_and(|desk| mouse.x < desk.end));
                    if seen.is_some() {
                        assert!(mouse.x >= last);
                    }
                    (seen, last) = (Some(mouse.x), mouse.x);
                    // Running along is enough to catch it.
                    assert!(sim.travelled < mouse.x, "missed one in level {seed}");
                }
            }
        }
        assert!(mice > 100, "only {mice}");
    }

    #[test]
    fn a_pounce_on_a_mouse_is_worth_three_times_as_much() {
        let points = |dive: bool| {
            let mut sim = on_a_desk(&[(Kind::Mouse, 400.0)]);
            if dive {
                dive_at(&mut sim, 400.0);
            } else {
                run(&mut sim, 3.0, Input::default());
            }
            assert!(sim.level.things.is_empty());
            sim.points
        };
        assert_eq!(points(true), 3 * points(false));
    }

    #[test]
    fn zoomies_smash_through_obstacles() {
        let mut sim = Sim::new(from_seed(1));
        sim.level.things = vec![Thing {
            kind: Kind::Plant,
            x: 200.0,
            y: 560.0,
            look: 0,
        }];
        sim.zoomies = ZOOMIES;
        run(&mut sim, 0.6, Input::default());
        assert_eq!(sim.lives, LIVES);
        assert!(
            sim.events
                .iter()
                .any(|event| matches!(event, Event::Smash { .. }))
        );
    }

    #[test]
    fn a_lemon_turns_the_world_over_for_a_while_and_catnip_cures_it() {
        let eat = |kind| Thing {
            kind,
            x: 100.0,
            y: 540.0,
            look: 0,
        };
        let mut sim = Sim::new(from_seed(1));
        sim.level.things = vec![eat(Kind::Lemon)];
        run(&mut sim, 0.5, Input::default());
        assert!(sim.topsy > 5.0);
        assert_eq!(sim.lives, LIVES);

        let mut cured = Sim::new(from_seed(1));
        cured.topsy = 5.0;
        cured.level.things = vec![eat(Kind::Catnip)];
        run(&mut cured, 1.0, Input::default());
        assert_eq!(cured.topsy, 0.0);

        sim.level.surfaces[0].end = 1e6;
        sim.level.things.clear();
        run(&mut sim, TOPSY, Input::default());
        assert_eq!(sim.topsy, 0.0);
    }

    #[test]
    fn every_big_fish_comes_on_next_and_cannot_be_missed() {
        for seed in 0..200 {
            let mut sim = Sim::new(from_seed(seed));
            sim.next_treat = 1000 + 20 * seed as u32;
            while !sim.events.contains(&Event::Treats) {
                sim.events.clear();
                let input = sim.autopilot();
                sim.step(input);
            }
            let edge = sim.travelled + WIDTH - DUSTY_X;
            let half = Kind::Fish.size().0 / 2.0;
            let fish = sim
                .level
                .things
                .iter()
                .find(|thing| thing.kind == Kind::Fish);
            let fish = fish.map_or(0.0, |thing| thing.x);
            assert!((edge..edge + 100.0).contains(&(fish - half)));
            assert!(sim.level.things.iter().all(|thing| {
                thing.kind == Kind::Fish || !(edge + 45.0..fish + half).contains(&thing.x)
            }));

            // The autopilot only jumps for gaps and obstacles, never for fish.
            while sim.travelled < fish + half {
                let input = sim.autopilot();
                sim.step(input);
            }
            assert_eq!(sim.lives, LIVES + 1, "missed the fish in level {seed}");
        }
    }

    #[test]
    fn one_big_fish_comes_every_ten_thousand_points() {
        let mut most = 0;
        for seed in 0..20 {
            let mut sim = Sim::new(from_seed(seed));
            let (mut treats, mut owed) = (0, 0.0);
            for _ in 0..(180.0 / STEP) as u32 {
                let input = sim.autopilot();
                sim.step(input);
                let new = sim.events.drain(..);
                treats += new.filter(|event| *event == Event::Treats).count() as u32;
                // It may wait a moment for a desk to come on over.
                let due = sim.score() / 10_000;
                owed = if treats == due { 0.0 } else { owed + STEP };
                assert!(treats <= due && owed < 3.0, "{owed} seconds late");
            }
            most = most.max(treats);
        }
        assert!(most > 1);
    }

    #[test]
    fn losing_hearts_does_not_bring_a_big_fish_early() {
        for lives in 1..=LIVES {
            let mut sim = Sim::new(from_seed(1));
            sim.lives = lives + 1;
            sim.points = 2_000;
            sim.hurt();
            assert_eq!(sim.lives, lives);
            while sim.score() < TREAT_EVERY {
                assert!(!sim.events.contains(&Event::Treats), "at {}", sim.score());
                let input = sim.autopilot();
                sim.step(input);
            }
            assert!(sim.score() < 2 * TREAT_EVERY);
        }
    }

    #[test]
    fn a_big_fish_fills_a_heart_then_adds_more_until_nine_win() {
        let mut sim = Sim::new(from_seed(1));
        sim.level.surfaces[0].end = 1e6;
        sim.lives = 2;
        for (lives, hearts) in [(3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (8, 8), (9, 9)] {
            assert!(!sim.over());
            sim.level.things = vec![Thing {
                kind: Kind::Fish,
                x: sim.travelled,
                y: sim.y,
                look: 0,
            }];
            sim.step(Input::default());
            assert_eq!((sim.lives, sim.hearts), (lives, hearts));
        }
        assert!(sim.won() && sim.over());
    }

    #[test]
    fn a_double_jump_reaches_a_shelf_but_a_single_jump_does_not() {
        for (double, expected) in [(false, 560.0), (true, 335.0)] {
            let mut sim = Sim::new(from_seed(1));
            sim.level.things.clear();
            sim.level.surfaces.push(Surface {
                start: 0.0,
                end: 900.0,
                top: 335.0,
                shelf: true,
            });
            for i in 0..150 {
                sim.step(Input {
                    jump: i == 0 || double && i == 40,
                    hold: true,
                    ..Input::default()
                });
            }
            assert_eq!(sim.y, expected);
        }
    }

    #[test]
    fn a_relaxed_game_costs_no_hearts() {
        let mut sim = Sim::new(Start {
            relaxed: true,
            ..from_seed(1)
        });
        let mut falls = 0;
        for _ in 0..(60.0 / STEP) as u32 {
            sim.step(Input::default());
            falls += sim.events.iter().filter(|e| **e == Event::Fall).count();
            sim.events.clear();
        }
        assert!(falls > 0 && sim.lives >= LIVES);
    }

    #[test]
    fn badges_are_earned_exactly_when_they_say() {
        let mut sim = Sim::new(from_seed(1));
        let earned = |sim: &Sim| ["streak", "far", "win"].map(|badge| sim.earned(badge));
        (sim.streak, sim.points, sim.lives) = (39, 19_999, NINE_LIVES - 1);
        assert_eq!(earned(&sim), [false; 3]);
        sim.streak = 40;
        assert_eq!(earned(&sim), [true, false, false]);
        sim.points = 20_000;
        assert_eq!(earned(&sim), [true, true, false]);
        sim.lives = NINE_LIVES;
        assert_eq!(earned(&sim), [true; 3]);
    }

    #[test]
    fn the_badges_for_one_game_count_what_she_does() {
        let mut sim = Sim::new(from_seed(1));
        let counted = ["wool", "fish", "catnip", "smash", "bounce", "lemon"];
        assert!(!counted.iter().any(|badge| sim.earned(badge)));
        let mut meet = |kind, times| {
            for _ in 0..times {
                let (x, y) = (sim.travelled, sim.y);
                sim.level.things = vec![Thing {
                    kind,
                    x,
                    y,
                    look: 0,
                }];
                sim.touch();
            }
            counted.map(|badge| sim.earned(badge))
        };
        let [no, yes] = [false, true];
        assert_eq!(meet(Kind::Lemon, 1), [no, no, no, no, no, yes]);
        assert_eq!(meet(Kind::Fish, 1), [no, yes, no, no, no, yes]);
        assert_eq!(meet(Kind::Wool, 499), [no, yes, no, no, no, yes]);
        assert_eq!(meet(Kind::Wool, 1), [yes, yes, no, no, no, yes]);
        assert_eq!(meet(Kind::Catnip, 4), [yes, yes, no, no, no, yes]);
        assert_eq!(meet(Kind::Catnip, 1), [yes, yes, yes, no, no, yes]);
        // With the zoomies, she smashes even lemons.
        assert_eq!(meet(Kind::Lemon, 9), [yes, yes, yes, no, no, yes]);
        assert_eq!(meet(Kind::Lemon, 1), [yes, yes, yes, yes, no, yes]);
        sim.bounces = 20;
        assert!(sim.earned("bounce"));
    }

    #[test]
    fn light_paws_must_never_lose_a_heart() {
        let mut sim = Sim::new(from_seed(1));
        sim.points = 9_999;
        assert!(sim.earned("start") && !sim.earned("clean"));
        sim.points = 10_000;
        assert!(sim.earned("clean"));
        sim.hurt();
        assert!(!sim.earned("clean"));
        sim.points = 50_000;
        assert!(sim.earned("marathon") && !sim.earned("clean"));
    }

    #[test]
    fn a_player_who_goes_for_the_catnip_can_earn_the_harder_badges() {
        let mut sim = Sim::new(from_seed(3));
        while !sim.over() {
            let mut input = sim.autopilot();
            let near = |thing: &Thing| {
                let ahead = thing.x - sim.travelled;
                thing.kind == Kind::Catnip && ahead > 0.0 && ahead < 0.2 * sim.pace()
            };
            input.jump |= sim.grounded && sim.level.things.iter().any(near);
            // With the zoomies, only the end of a desk is worth a jump.
            let beyond = sim.travelled + 0.2 * sim.pace();
            let safe = sim.grounded && sim.level.surface_at(beyond, sim.y).is_some();
            input.jump &= sim.zoomies < 0.5 || !safe;
            input.soft = ((sim.travelled / 700.0) as u32).is_multiple_of(4);
            sim.step(input);
            sim.events.clear();
        }
        let harder = [
            "marathon", "clean", "streak", "wool", "catnip", "smash", "bounce", "win",
        ];
        for badge in harder {
            assert!(sim.earned(badge), "{badge}");
        }
    }

    #[test]
    fn the_world_never_lurches_when_she_is_bumped_or_gets_the_zoomies() {
        for kind in [Kind::Plant, Kind::Catnip] {
            let mut sim = Sim::new(Start::default());
            sim.level = Level::of(vec![Surface {
                start: 0.0,
                end: 20_000.0,
                top: 560.0,
                shelf: false,
            }]);
            sim.level.things = vec![Thing {
                x: sim.travelled + 200.0,
                y: 560.0,
                kind,
                look: 0,
            }];
            let usual = sim.pace();
            let (mut last, mut least, mut most) = (usual, usual, usual);
            for _ in 0..(9.0 / STEP) as u32 {
                sim.step(Input::default());
                let pace = sim.pace();
                // Under two hundredths of her pace in a sixtieth of a second.
                assert!((pace - last).abs() < usual * 0.01, "{last} to {pace}");
                (last, least, most) = (pace, least.min(pace), most.max(pace));
            }
            // It still slows her down, or speeds her up, and then wears off.
            assert!(least < usual * 0.7 || most > usual * 1.3, "{kind:?}");
            assert!((last / pace_at(sim.travelled) - 1.0).abs() < 0.01);
        }
    }
}
