//! The rules of Dusty's Wool Chase: no drawing, no clock, seeded randomness.
//!
//! Distances are virtual pixels. `y` grows downwards, as on screen.

use kit::{STEP, Start, WIDTH};
use macroquad::rand::RandGenerator;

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
const TREAT_POINTS: u32 = 500;
/// Ruby is kinder to a cat who has lost hearts, so that games neither drag on
/// nor get stuck. The next fish is never further off than this for one who is
/// behind, and this for one on her last heart.
const TREAT_IF_BEHIND: u32 = 3_000;
const TREAT_IN_NEED: u32 = 2_000;
/// A game should be won by about this score.
const FINISH: u32 = 100_000;
/// How far ahead the level is built: far enough beyond the right of the screen
/// to clear a run-up to the next gap before it shows.
const AHEAD: f32 = 2100.0;
const BEHIND: f32 = 500.0;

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

/// What the level is made of, at the start and at its hardest. It moves from one
/// to the other with `hardness`. Spaces are in seconds of running.
type Ramp = (f32, f32);
/// How many gaps out of a hundred take a double jump, and a very good one.
const WIDE_GAPS: Ramp = (14.0, 28.0);
const HUGE_GAPS: Ramp = (4.0, 14.0);
/// The widest gap of each sort. A double jump lasts about 1.4 when the far side
/// is level, so even the hardest leaves some give.
const NARROW: Ramp = (0.42, 0.58);
const WIDE: Ramp = (1.0, 1.14);
const HUGE: Ramp = (1.2, 1.3);
/// Room to land before the first obstacle, then the least and most between them.
const LANDING: Ramp = (1.8, 1.2);
const CLOSEST: Ramp = (1.6, 1.0);
const FURTHEST: Ramp = (2.6, 1.5);
/// Pixels to the next lemon, at least. It can be this and a half.
const LEMONS: Ramp = (14_000.0, 8_000.0);
/// Where the first of each may be.
const FIRST_WIDE_GAP: f32 = 4000.0;
const FIRST_HUGE_GAP: f32 = 9000.0;

/// Grace periods, in seconds, so near misses go the player's way.
const LATE_JUMP: f32 = 0.12;
const EARLY_JUMP: f32 = 0.12;
const SAFE_AFTER_HURT: f32 = 2.0;

/// Dusty's body for collisions: a little smaller than she looks.
const HALF_WIDTH: f32 = 38.0;
const TALL: f32 = 62.0;
/// How far a paw can hang over an edge, and how low she can still climb on.
const PAW: f32 = 26.0;
const CLIMB: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wool,
    Catnip,
    /// Cats cannot stand the smell: it turns the world upside down.
    Lemon,
    /// A cat treat from Ruby.
    Fish,
    Plant,
    Mug,
    Books,
}

impl Kind {
    pub fn size(self) -> (f32, f32) {
        match self {
            Kind::Wool => (34.0, 34.0),
            Kind::Catnip | Kind::Lemon => (46.0, 46.0),
            Kind::Fish => (432.0, 240.0),
            Kind::Plant => (46.0, 84.0),
            Kind::Mug => (44.0, 48.0),
            Kind::Books => (84.0, 54.0),
        }
    }

    fn obstacle(self) -> bool {
        matches!(self, Kind::Plant | Kind::Mug | Kind::Books)
    }
}

/// Something on the way. `x` is its middle and `y` its bottom.
#[derive(Clone, Copy)]
pub struct Thing {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    /// A random number for choosing its colour.
    pub look: u32,
}

/// Something to run on. Shelves hang above desks.
#[derive(Clone, Copy)]
pub struct Surface {
    pub start: f32,
    pub end: f32,
    pub top: f32,
    pub shelf: bool,
}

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
    Bump {
        kind: Kind,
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
    rng: RandGenerator,
    pub surfaces: Vec<Surface>,
    pub things: Vec<Thing>,
    /// Where the level is built up to, and the height of its last desk.
    built: f32,
    last_top: f32,
    /// Whether the last gap built was a wide one.
    after_wide: bool,
    next_catnip: f32,
    next_lemon: f32,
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
    /// Seconds left upside down.
    pub topsy: f32,
    pub lives: u32,
    /// Hearts to fill, whether full or empty.
    pub hearts: u32,
    /// Wool collected since the last bump.
    pub streak: u32,
    points: u32,
    /// Whether bumps and falls cost no hearts.
    relaxed: bool,
    pub events: Vec<Event>,
}

/// Running speed after a distance: quick to pick up, then levelling off.
fn pace_at(travelled: f32) -> f32 {
    420.0 + 400.0 * (1.0 - (-travelled / 32_000.0).exp())
}

/// How hard the level is after a distance, from 0 to 1. Most of it comes in the
/// first minute or so, and the rest creeps up until about when a good player
/// wins. Then it stays: she never meets anything she cannot do.
fn hardness(travelled: f32) -> f32 {
    0.75 * (1.0 - (-travelled / 20_000.0).exp()) + 0.25 * (travelled / 240_000.0).min(1.0)
}

impl Sim {
    pub fn new(start: Start) -> Sim {
        let rng = RandGenerator::new();
        rng.srand(start.seed);
        let mut sim = Sim {
            rng,
            surfaces: vec![Surface {
                start: -600.0,
                end: 1100.0,
                top: 560.0,
                shelf: false,
            }],
            things: Vec::new(),
            built: 1100.0,
            last_top: 560.0,
            after_wide: false,
            next_catnip: 9000.0,
            next_lemon: 6000.0,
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
            topsy: 0.0,
            lives: LIVES,
            hearts: LIVES,
            streak: 0,
            points: 0,
            relaxed: start.relaxed,
            events: Vec::new(),
        };
        sim.row_of_wool(600.0, 5, 520.0);
        sim.build();
        sim
    }

    pub fn pace(&self) -> f32 {
        let boost = if self.zoomies > 0.0 { 1.35 } else { 1.0 };
        pace_at(self.travelled) * boost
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

    pub fn step(&mut self, input: Input) {
        if self.over() {
            return;
        }
        let scroll = self.pace() * STEP;
        self.travelled += scroll;
        for timer in [&mut self.late, &mut self.early, &mut self.safe] {
            *timer = (*timer - STEP).max(0.0);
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
        self.touch();

        let behind = self.travelled - BEHIND;
        self.surfaces.retain(|surface| surface.end > behind);
        self.things.retain(|thing| thing.x > behind);
        self.build();
        if self.score() >= self.next_treat && self.bring_fish() {
            self.next_treat = self.treat_due();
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
            if self.surface_at(self.travelled, self.y).is_some() {
                return;
            }
            self.grounded = false;
            self.late = LATE_JUMP;
        }
        let before = self.y;
        let pull = if input.drop { GRAVITY * 2.4 } else { GRAVITY };
        self.rise -= pull * STEP;
        self.y -= self.rise * STEP;

        if self.rise <= 0.0 {
            let landing = self.surfaces.iter().find(|surface| {
                let climb = if surface.shelf { 0.5 } else { CLIMB };
                surface.start - PAW <= self.travelled
                    && self.travelled <= surface.end + PAW
                    && before <= surface.top + climb
                    && self.y >= surface.top
            });
            if let Some(surface) = landing {
                let speed = -self.rise;
                self.springing = input.soft && !surface.shelf && speed > SETTLE;
                self.grounded = !self.springing;
                self.y = surface.top;
                self.air_jump = true;
                if self.springing {
                    self.rise = (speed * SPRING).min(MOST_SPRING);
                    self.cuttable = false;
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
        self.surfaces.iter().find(|surface| {
            !surface.shelf
                && surface.start - PAW <= self.travelled
                && self.travelled <= surface.end + PAW
        })
    }

    fn surface_at(&self, x: f32, top: f32) -> Option<&Surface> {
        self.surfaces.iter().find(|surface| {
            surface.start - PAW <= x && x <= surface.end + PAW && surface.top == top
        })
    }

    /// The score for the next big fish. Skips any it has passed, so only one
    /// comes at a time.
    fn treat_due(&self) -> u32 {
        let score = self.score();
        let usual = (score / TREAT_EVERY + 1) * TREAT_EVERY;
        // The lives she would have on the way to nine at the finish.
        let on_time = LIVES + (NINE_LIVES - LIVES) * score / FINISH;
        if self.lives == 1 {
            usual.min(score + TREAT_IN_NEED)
        } else if self.lives < on_time {
            usual.min(score + TREAT_IF_BEHIND)
        } else {
            usual
        }
    }

    fn hurt(&mut self) {
        if self.safe > 0.0 {
            return;
        }
        if !self.relaxed {
            self.lives -= 1;
            self.next_treat = self.next_treat.min(self.treat_due());
        }
        self.streak = 0;
        self.safe = SAFE_AFTER_HURT;
    }

    /// Deals with everything Dusty is touching.
    fn touch(&mut self) {
        let (x, y) = (self.travelled, self.y);
        if self.zoomies > 0.0 {
            // Wool flies towards a cat with the zoomies.
            for thing in &mut self.things {
                let (dx, dy) = (x - thing.x, y - 20.0 - thing.y);
                if thing.kind == Kind::Wool && dx.hypot(dy) < 280.0 {
                    thing.x += dx * STEP * 12.0;
                    thing.y += dy * STEP * 12.0;
                }
            }
        }

        let mut touched = Vec::new();
        let zoomies = self.zoomies > 0.0;
        self.things.retain(|thing| {
            let (width, height) = thing.kind.size();
            // Generous for treats, forgiving for obstacles.
            let treat = matches!(thing.kind, Kind::Wool | Kind::Catnip | Kind::Fish);
            let reach = if !treat { -8.0 } else { 14.0 };
            let hit = (thing.x - x).abs() < width / 2.0 + HALF_WIDTH + reach
                && thing.y > y - TALL - reach
                && thing.y - height < y + reach;
            if hit {
                touched.push(*thing);
            }
            !hit || thing.kind.obstacle() && !zoomies
        });
        for Thing { kind, x, y, look } in touched {
            match kind {
                Kind::Wool => {
                    self.streak += 1;
                    self.points += 10 * self.multiplier();
                    self.events.push(Event::Pick { x, y, look });
                }
                Kind::Catnip => {
                    self.zoomies = ZOOMIES;
                    // Catnip cures everything.
                    self.topsy = self.topsy.min(TURN);
                    self.events.push(Event::Zoomies);
                }
                Kind::Fish => {
                    self.points += TREAT_POINTS;
                    // Fills an empty heart, or adds one when all are full.
                    self.lives += 1;
                    self.hearts = self.hearts.max(self.lives);
                    self.events.push(Event::Munch { x, y });
                }
                _ if zoomies => {
                    self.points += 50;
                    self.events.push(Event::Smash { kind, x, y });
                }
                Kind::Lemon => {
                    // Another lemon keeps the world turned instead of turning it again.
                    let turned = self.topsy > TURN;
                    self.topsy = if turned { TOPSY - TURN } else { TOPSY };
                    self.events.push(Event::Yuck);
                }
                _ if self.safe <= 0.0 => {
                    self.hurt();
                    self.events.push(Event::Bump { kind });
                }
                _ => {}
            }
        }
    }

    /// Adds desks until the level reaches past the right of the screen.
    ///
    /// Spaces are measured in seconds of running, so every jump stays possible
    /// as the pace rises. A test plays many levels to prove it.
    fn build(&mut self) {
        while self.built < self.travelled + AHEAD {
            let pace = pace_at(self.built);
            let hardness = hardness(self.built);
            let now = |(easy, hard): Ramp| easy + (hard - easy) * hardness;
            // The narrowest and widest gap, then how far the next desk can be up
            // or down. After a wide one comes an easy one, to catch her breath.
            let chance = self.rng.gen_range(0.0, 100.0);
            let huge = now(HUGE_GAPS);
            let wide = huge + now(WIDE_GAPS);
            let huge = !self.after_wide && self.built > FIRST_HUGE_GAP && chance < huge;
            let wide = !self.after_wide && self.built > FIRST_WIDE_GAP && chance < wide;
            self.after_wide = wide;
            let (narrowest, widest, climb, drop) = if huge {
                (1.15, now(HUGE), -20.0, 60.0)
            } else if wide {
                (0.8, now(WIDE), -60.0, 40.0)
            } else {
                (0.25, now(NARROW), -100.0, 110.0)
            };
            let gap = self.rng.gen_range(narrowest, widest) * pace;
            if wide {
                // Room to land and take off again.
                let run_up = self.built - pace;
                self.things
                    .retain(|thing| !thing.kind.obstacle() || thing.x < run_up);
            }
            let start = self.built + gap;
            let end = start + self.rng.gen_range(2.2, 4.4) * pace;
            let top = (self.last_top + self.rng.gen_range(climb, drop)).clamp(440.0, 600.0);
            self.surfaces.push(Surface {
                start,
                end,
                top,
                shelf: false,
            });
            // Wool over the gap shows the way across.
            let highest = self.last_top.min(top);
            if wide {
                self.arc_of_wool(self.built + 0.3 * pace, highest, pace);
                self.arc_of_wool(self.built + gap * 0.72, highest - 110.0, pace);
            } else {
                self.arc_of_wool(self.built + gap / 2.0, highest, pace);
            }

            let mut at = start + now(LANDING) * pace;
            let mut last = start;
            while at < end - 0.6 * pace {
                let kinds = [Kind::Plant, Kind::Mug, Kind::Books];
                let kind = kinds[self.rng.gen_range(0, kinds.len() as u32) as usize];
                self.place(kind, at, top);
                last = at;
                if self.rng.gen_range(0.0, 1.0) < 0.6 {
                    self.arc_of_wool(at, top, pace);
                }
                at += self.rng.gen_range(now(CLOSEST), now(FURTHEST)) * pace;
            }

            if !wide && self.rng.gen_range(0.0, 1.0) < 0.4 {
                // Only a double jump reaches a shelf. After a wide gap she has
                // just used hers, and would hit the shelf by chance.
                let shelf = Surface {
                    start: start + 0.5 * pace,
                    end: start + 1.6 * pace,
                    top: top - 225.0,
                    shelf: true,
                };
                self.surfaces.push(shelf);
                self.row_of_wool(shelf.start + 40.0, 8, shelf.top - 24.0);
            } else {
                self.row_of_wool(start + 0.35 * pace, 4, top - 30.0);
            }
            if end > self.next_catnip {
                self.place(Kind::Catnip, end - 0.3 * pace, top - 130.0);
                self.next_catnip = end + self.rng.gen_range(14_000.0, 22_000.0);
            } else if end > self.next_lemon && end - last > 1.1 * pace {
                // Clear of the last jump, so running underneath always dodges it.
                self.place(Kind::Lemon, end - 0.3 * pace, top - 130.0);
                self.next_lemon = end + self.rng.gen_range(1.0, 1.5) * now(LEMONS);
            }
            self.built = end;
            self.last_top = top;
        }
    }

    /// Puts a big fish just off the right of the screen, too big and low to miss.
    /// Returns whether there was a desk for it to come on over.
    fn bring_fish(&mut self) -> bool {
        let edge = self.travelled + WIDTH - DUSTY_X;
        let half = Kind::Fish.size().0 / 2.0;
        let x = edge + half + 80.0;
        // Running along the desk is enough to catch it.
        let under = self
            .surfaces
            .iter()
            .find(|desk| !desk.shelf && desk.start < x - half && desk.end > x + half);
        let Some(top) = under.map(|desk| desk.top) else {
            return false;
        };
        // It would hide anything there, so that goes. What already shows stays.
        let hidden = edge + 45.0..x + half + 60.0;
        self.things.retain(|thing| !hidden.contains(&thing.x));
        self.place(Kind::Fish, x, top - 60.0);
        self.events.push(Event::Treats);
        true
    }

    fn place(&mut self, kind: Kind, x: f32, y: f32) {
        let look = self.rng.rand();
        self.things.push(Thing { kind, x, y, look });
    }

    fn row_of_wool(&mut self, start: f32, count: u32, y: f32) {
        for i in 0..count {
            self.place(Kind::Wool, start + i as f32 * 52.0, y);
        }
    }

    /// Five balls along the path of a jump.
    fn arc_of_wool(&mut self, middle: f32, top: f32, pace: f32) {
        for i in -2..=2_i32 {
            let across = i as f32;
            let y = top - 150.0 + across * across * 14.0;
            self.place(Kind::Wool, middle + across * 0.1 * pace, y);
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
        let obstacle = self.things.iter().any(|thing| {
            let front = thing.x - thing.kind.size().0 / 2.0 - self.travelled - HALF_WIDTH;
            thing.kind.obstacle() && (thing.y - top).abs() < 1.0 && ahead(front)
        });
        let edge = self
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
            .surfaces
            .iter()
            .filter(ahead)
            .find(|desk| lands_by(desk.top) < desk.end + PAW);
        next.is_some_and(|desk| {
            let spot = lands_by(desk.top);
            let close = 0.16 * self.pace();
            let blocked = self.things.iter().any(|thing| {
                thing.kind.obstacle() && thing.y == desk.top && (thing.x - spot).abs() < close
            });
            spot < desk.start || blocked
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn pressing_jump_does_not_spoil_a_rescue() {
        let mut sim = Sim::new(from_seed(1));
        sim.things.clear();
        while !sim.events.contains(&Event::Fall) {
            sim.step(Input::default());
        }
        let mut highest = sim.y;
        for i in 0..72 {
            sim.step(Input {
                jump: i % 12 == 0,
                ..Input::default()
            });
            highest = highest.min(sim.y);
        }
        assert!(highest < 440.0, "only rose to {highest}");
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
    fn decent_players_finish_by_about_100_000_and_clumsy_ones_lose() {
        let games = |slips| {
            let all: Vec<_> = (0..60).map(|seed| play_loosely(seed, slips)).collect();
            let won: Vec<_> = all.into_iter().filter(|(won, ..)| *won).collect();
            let score = won.iter().map(|(.., score)| *score as f32).sum::<f32>();
            let longest = won.iter().map(|(_, time, _)| *time).fold(0.0, f32::max);
            (won.len(), score / won.len().max(1) as f32, longest)
        };
        for (slips, wins) in [(0.04, 54..=60), (0.1, 15..=45), (0.2, 0..=6)] {
            let (won, score, longest) = games(slips);
            assert!(wins.contains(&won), "won {won} of 60 with {slips} slips");
            assert!(score < 105_000.0, "wins at {score} with {slips} slips");
            assert!(longest < 900.0, "a win took {longest} seconds");
        }
    }

    #[test]
    fn it_gets_harder_steadily_then_stays_the_same() {
        // Wide gaps and obstacles for each minute or so of the level.
        let mut counts = [0; 7];
        for seed in 0..100 {
            let mut level = Sim::new(from_seed(seed));
            level.travelled = 350_000.0;
            level.build();
            let desks: Vec<_> = level.surfaces.iter().filter(|s| !s.shelf).collect();
            let gaps = desks.windows(2).filter_map(|pair| {
                let gap = pair[1].start - pair[0].end;
                (gap > 0.7 * pace_at(pair[0].end)).then_some(pair[0].end)
            });
            let obstacles = level.things.iter().filter(|thing| thing.kind.obstacle());
            for x in gaps.chain(obstacles.map(|thing| thing.x)) {
                if let Some(count) = counts.get_mut((x / 50_000.0) as usize) {
                    *count += 1;
                }
            }
        }
        // By time, as she covers the ground faster later on.
        let rates: Vec<f32> = (0_u8..)
            .zip(counts)
            .map(|(part, count)| count as f32 * pace_at(f32::from(part) * 50_000.0 + 25_000.0))
            .collect();
        assert!(rates[0] < rates[1] && rates[1] < rates[2], "{rates:?}");
        assert!(rates[2] > rates[0] * 1.2, "{rates:?}");
        let (last, before) = (rates[6], rates[4]);
        assert!((last / before - 1.0).abs() < 0.05, "{rates:?}");
    }

    #[test]
    fn every_wide_gap_forgives_loose_timing() {
        let (mut gaps, mut huge) = (0, 0);
        for seed in 0..20 {
            let mut level = Sim::new(from_seed(seed));
            level.travelled = 200_000.0;
            level.build();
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
                        sim.surfaces = vec![from, to];
                        sim.things.clear();
                        sim.built = 1e6;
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
    fn soft_things_bounce_her_less_each_time_and_let_her_jump() {
        let land = |soft| {
            let mut sim = Sim::new(from_seed(1));
            sim.surfaces[0].end = 1e6;
            sim.things.clear();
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

    #[test]
    fn zoomies_smash_through_obstacles() {
        let mut sim = Sim::new(from_seed(1));
        sim.things = vec![Thing {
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
        sim.things = vec![eat(Kind::Lemon)];
        run(&mut sim, 0.5, Input::default());
        assert!(sim.topsy > 5.0);
        assert_eq!(sim.lives, LIVES);

        let mut cured = Sim::new(from_seed(1));
        cured.topsy = 5.0;
        cured.things = vec![eat(Kind::Catnip)];
        run(&mut cured, 1.0, Input::default());
        assert_eq!(cured.topsy, 0.0);

        sim.surfaces[0].end = 1e6;
        sim.things.clear();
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
            let fish = sim.things.iter().find(|thing| thing.kind == Kind::Fish);
            let fish = fish.map_or(0.0, |thing| thing.x);
            assert!((edge..edge + 100.0).contains(&(fish - half)));
            assert!(sim.things.iter().all(|thing| {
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
    fn a_big_fish_fills_a_heart_then_adds_more_until_nine_win() {
        let mut sim = Sim::new(from_seed(1));
        sim.surfaces[0].end = 1e6;
        sim.lives = 2;
        for (lives, hearts) in [(3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (8, 8), (9, 9)] {
            assert!(!sim.over());
            sim.things = vec![Thing {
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
            sim.things.clear();
            sim.surfaces.push(Surface {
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
}
