//! The rules of Patches Pop: no drawing, no clock, seeded randomness.
//!
//! Grid geometry lives in [`super::board`] and the puzzle layouts in
//! [`super::levels`].

use super::board::{Ball, Board, COLUMNS, Flight, HOP, Kind, LINE, LINE_Y, Outcome, PAW, Place, R};
use super::layout::lay_out;
use super::levels::{BOARDS, LEVELS, Level};
use kit::{STEP, Start};
use macroquad::math::Vec2;
use macroquad::rand::RandGenerator;
use std::collections::VecDeque;

/// The furthest aim from straight up, in radians. Flatter shots take too long.
const WIDEST: f32 = 1.4;
const HOPS_IN_A_STEP: usize = 2;
/// A bounce below this, near the line or under it, counts as low.
const LOW: f32 = LINE_Y - 4.0 * R;
/// How far past a low bounce the aim guide shows, in pixels.
const REBOUND: f32 = 150.0;
/// Seconds to enjoy an empty board before the next one.
const REST: f32 = 1.4;
/// Seconds on the cat clock until another row comes down, on the first board and
/// on the last. It shrinks evenly between them.
const ROW_SECONDS: [f32; 2] = [18.0, 10.0];
/// Seconds left when the cat clock begins to tick aloud.
const HURRY: f32 = 5.0;

const POP_POINTS: u32 = 10;
const DROP_POINTS: u32 = 20;
const CLEAR_POINTS: u32 = 500;
/// For each second left on the cat clock when a board is cleared.
const SECOND_POINTS: u32 = 50;
/// For each shot fewer than par when a board is cleared.
const SHOT_POINTS: u32 = 100;
/// How many balls a shot has to clear, on average, to reach par.
const PAR_BALLS: usize = 3;
/// Seconds a clock adds when it falls.
const CLOCK_SECONDS: u32 = 5;
const MOST_STREAK: u32 = 5;
/// Firing within this many seconds of being ready builds the quick-shot
/// multiplier. Every time this long passes without a shot, it loses a step.
const QUICK_SHOT: f32 = 1.6;
/// Every time this many seconds pass without a shot, the streak loses a step.
const STREAK_LASTS: f32 = 4.0;
const MOST_PACE: u32 = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Skill {
    /// Three or more wall bounces before popping.
    TrickBank,
    /// Two wall bounces before popping.
    Bank,
    /// Threaded past lower wool through a narrow gap.
    TightGap,
    /// Snapped an anchor and dropped five or more hanging balls.
    Avalanche,
}

impl Skill {
    /// Added after the multiplier, so it is worth the same at any streak.
    fn points(self) -> u32 {
        match self {
            Skill::Bank => 100,
            Skill::TightGap => 150,
            Skill::Avalanche => 200,
            Skill::TrickBank => 300,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    Fire,
    Bounce,
    Swap,
    /// Settled without a match.
    Stick {
        at: Vec2,
    },
    /// One of a group, `nth` in order from where the ball settled.
    Pop {
        at: Vec2,
        ball: Ball,
        nth: usize,
    },
    Drop {
        at: Vec2,
        ball: Ball,
    },
    /// A tangled ball lost a knot.
    Loosen {
        at: Vec2,
    },
    /// A clock fell and added time.
    Time {
        at: Vec2,
        seconds: u32,
    },
    /// A ball was dyed.
    Dye {
        at: Vec2,
        colour: usize,
    },
    /// Points for a shot, after its pops and drops.
    Scored {
        at: Vec2,
        points: u32,
        skill: Option<Skill>,
    },
    /// One of the last seconds before a new row.
    Tick,
    /// A row of black balls pushed the rest down.
    Row,
    Clear {
        points: u32,
        /// Whether it took half of par or less.
        few_shots: bool,
    },
    NextBoard,
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Turns the aim: -1 for left, 1 for right.
    pub turn: f32,
    /// Aims straight at an angle from upright, in radians.
    pub aim: Option<f32>,
    pub fire: bool,
    pub swap: bool,
}

pub struct Sim {
    rng: RandGenerator,
    pub board: Board,
    /// Which of the boards this is, from 0.
    pub number: usize,
    /// Radians from straight up, to the right.
    pub angle: f32,
    /// Seconds the aim has been turning, as it starts slowly.
    turning: f32,
    /// The colours ready to fire now and after.
    pub loaded: usize,
    pub next: usize,
    /// The balls a drawn board wants dealt after those.
    coming: VecDeque<usize>,
    /// The ball in the air and its colour.
    pub flying: Option<(Flight, usize)>,
    /// Seconds until another row comes down.
    pub clock: f32,
    /// Shots fired at this board, and how many it should take.
    pub shots: usize,
    pub par: usize,
    /// Shots in a row that popped something, less any lost by waiting.
    pub streak: u32,
    /// Quick-shot multiplier (1..=MOST_PACE) for rapid consecutive pops.
    pub pace: u32,
    /// Seconds spent ready to fire since the last shot settled.
    since_shot: f32,
    /// Whether the shot currently in the air was fired quickly.
    quick_shot: bool,
    /// Wall bounces on the shot currently in the air.
    bounces: u8,
    /// Lowest `y` where the flying ball brushed close past another ball.
    brushed_y: Option<f32>,
    /// Seconds until the next board, while an empty one is enjoyed.
    rest: f32,
    pub score: u32,
    /// The score on arrival at this board, for carrying on from here later.
    arrived: u32,
    /// The most points won with one shot.
    best_shot: u32,
    /// What the player has done so far in this game, for the badges.
    cleared: u32,
    /// Boards cleared in half of par or less.
    few_shots: u32,
    clocks: u32,
    banked: bool,
    squeezed: bool,
    /// Whether the clock stands still.
    pub relaxed: bool,
    pub events: Vec<Event>,
}

/// The angle that aims at a point. Below the paw, it stays as wide as it can.
pub fn angle_to(point: Vec2) -> f32 {
    let way = point - PAW;
    way.x.atan2((-way.y).max(1.0)).clamp(-WIDEST, WIDEST)
}

impl Sim {
    pub fn new(start: Start) -> Sim {
        let rng = RandGenerator::new();
        rng.srand(start.seed);
        let mut sim = Sim {
            rng,
            board: Board::empty(),
            number: start.board.min(BOARDS - 1),
            angle: 0.0,
            turning: 0.0,
            loaded: 0,
            next: 0,
            coming: VecDeque::new(),
            flying: None,
            clock: 0.0,
            shots: 0,
            par: 0,
            streak: 0,
            pace: 1,
            since_shot: QUICK_SHOT,
            quick_shot: false,
            bounces: 0,
            brushed_y: None,
            rest: 0.0,
            score: start.score,
            arrived: start.score,
            best_shot: 0,
            cleared: 0,
            few_shots: 0,
            clocks: 0,
            banked: false,
            squeezed: false,
            relaxed: start.relaxed,
            events: Vec::new(),
        };
        sim.lay_out();
        sim
    }

    pub fn won(&self) -> bool {
        self.number >= BOARDS
    }

    pub fn over(&self) -> bool {
        self.won() || self.board.lowest() >= LINE
    }

    /// The board to carry on from, and the score to begin it with.
    pub fn reached(&self) -> Option<(usize, u32)> {
        (!self.won()).then_some((self.number, self.arrived))
    }

    /// Whether the player has earned a badge, by its `id`.
    pub fn earned(&self, badge: &str) -> bool {
        match badge {
            "streak" => self.streak >= 5,
            "first" => self.cleared > 0,
            "nine" => self.number >= 8,
            "half" => self.number >= 16,
            "quick" => self.pace >= MOST_PACE,
            "few" => self.few_shots >= 5,
            "bank" => self.banked,
            "gap" => self.squeezed,
            "clock" => self.clocks >= 3,
            "shot" => self.best_shot >= 2000,
            "score" => self.score >= 100_000,
            "win" => self.won(),
            _ => false,
        }
    }

    /// Whether the wool is within two rows of the line.
    pub fn danger(&self) -> bool {
        self.board.lowest() + 2 >= LINE
    }

    /// What the next points are multiplied by.
    fn multiplier(&self) -> u32 {
        self.streak + self.pace - 1
    }

    /// Whether a ball can be fired now.
    pub fn ready(&self) -> bool {
        self.flying.is_none() && self.rest <= 0.0 && !self.over()
    }

    /// How much of the time until the next row is left, from 1 to 0.
    pub fn time_left(&self) -> f32 {
        // Clocks can add more than it holds.
        (self.clock / self.row_seconds()).min(1.0)
    }

    /// Whether the next row is only moments away.
    pub fn hurry(&self) -> bool {
        self.clock <= HURRY
    }

    fn row_seconds(&self) -> f32 {
        let [first, last] = ROW_SECONDS;
        let along = self.number.min(BOARDS - 1) as f32 / (BOARDS - 1) as f32;
        first + (last - first) * along
    }

    fn level(&self) -> &'static Level {
        &LEVELS[self.number.min(BOARDS - 1)]
    }

    fn chance(&self, below: usize) -> usize {
        self.rng.gen_range(0, below as u32) as usize
    }

    /// Fills a new board using the level's puzzle pattern.
    fn lay_out(&mut self) {
        let level = self.level();
        let (board, balls) = lay_out(level, &self.rng);
        self.board = board;
        self.shots = 0;
        self.par = self.board.balls().count().div_ceil(PAR_BALLS);
        self.clock = self.row_seconds();
        if !balls.is_empty() {
            // Boards are drawn around a first shot straight up.
            self.angle = 0.0;
        }
        self.coming = balls.into();
        self.loaded = self.deal();
        self.next = self.deal();
    }

    /// The next ball a drawn board asks for, or else any colour. It is always
    /// one that is still on the board, so every ball is of use.
    fn deal(&mut self) -> usize {
        let colours = self.board.colours();
        while let Some(colour) = self.coming.pop_front() {
            if colours.contains(&colour) {
                return colour;
            }
        }
        match colours.len() {
            0 => 0,
            count => colours[self.chance(count)],
        }
    }

    pub fn step(&mut self, input: Input) {
        if self.over() {
            return;
        }
        self.turn(input);
        if self.rest > 0.0 {
            self.rest -= STEP;
            if self.rest <= 0.0 {
                self.number += 1;
                self.arrived = self.score;
                if !self.won() {
                    self.lay_out();
                    self.events.push(Event::NextBoard);
                }
            }
            return;
        }
        if input.swap && self.loaded != self.next {
            std::mem::swap(&mut self.loaded, &mut self.next);
            self.events.push(Event::Swap);
        }
        if self.ready() {
            self.wear_down();
        }
        if input.fire && self.ready() {
            self.quick_shot = !self.relaxed && self.since_shot <= QUICK_SHOT;
            self.shots += 1;
            self.since_shot = 0.0;
            self.bounces = 0;
            self.brushed_y = None;
            self.flying = Some((Flight::new(self.angle), self.loaded));
            self.loaded = self.next;
            self.next = self.deal();
            self.events.push(Event::Fire);
        }
        self.fly();
        self.tick();
    }

    /// Takes a step off the quick-shot bonus, and more slowly off the streak,
    /// while a ball waits to be fired. Time in the air costs nothing.
    fn wear_down(&mut self) {
        let before = self.since_shot;
        self.since_shot += STEP;
        if self.relaxed {
            return;
        }
        let passed = |lasts: f32| (self.since_shot / lasts) as u32 > (before / lasts) as u32;
        let (slow, slower) = (passed(QUICK_SHOT), passed(STREAK_LASTS));
        if slow && self.pace > 1 {
            self.pace -= 1;
        }
        if slower && self.streak > 1 {
            self.streak -= 1;
        }
    }

    /// How much is left, from 1 to 0, until waiting takes a step off the
    /// quick-shot bonus and off the streak.
    pub fn bonuses_left(&self) -> [f32; 2] {
        [QUICK_SHOT, STREAK_LASTS].map(|lasts| {
            if self.relaxed {
                1.0
            } else {
                1.0 - self.since_shot % lasts / lasts
            }
        })
    }

    /// Runs the cat clock. A row waits for a ball in the air to settle.
    fn tick(&mut self) {
        if self.relaxed {
            return;
        }
        let before = self.clock.ceil();
        self.clock = (self.clock - STEP).max(0.0);
        if self.clock.ceil() < before && self.hurry() && self.clock > 0.0 {
            self.events.push(Event::Tick);
        }
        if self.clock <= 0.0 && self.ready() {
            self.clock = self.row_seconds();
            self.add_row();
        }
    }

    fn turn(&mut self, input: Input) {
        if input.turn == 0.0 {
            self.turning = 0.0;
        } else {
            self.turning += STEP;
            // Slow at first, for a small nudge, then quick to cross the board.
            let speed = (0.25 + self.turning * 2.2).min(1.7);
            self.angle += input.turn * speed * STEP;
        }
        self.angle = input.aim.unwrap_or(self.angle).clamp(-WIDEST, WIDEST);
    }

    fn fly(&mut self) {
        let Some((mut flight, colour)) = self.flying else {
            return;
        };
        for _ in 0..HOPS_IN_A_STEP {
            if flight.hop() {
                self.bounces = self.bounces.saturating_add(1);
                self.events.push(Event::Bounce);
            }
            if self.board.stops(flight.at) {
                self.flying = None;
                self.land(flight.at, colour);
                return;
            }
            if self.board.near_ball(flight.at, 2.0 * R * 1.25) {
                self.brushed_y = Some(self.brushed_y.map_or(flight.at.y, |y| y.max(flight.at.y)));
            }
        }
        self.flying = Some((flight, colour));
    }

    /// The start of the way a ball fired now would fly, hop by hop. It always
    /// reaches past a bounce low down, to show the rebound.
    pub fn guide(&self) -> Vec<Vec2> {
        let mut path = self.trace(self.angle).0;
        let low_bounce = path.windows(3).rposition(|hops| {
            let turned = (hops[1].x - hops[0].x) * (hops[2].x - hops[1].x) < 0.0;
            turned && hops[1].y > LOW
        });
        let rebound = low_bounce.map_or(0, |hop| hop + (REBOUND / HOP) as usize);
        path.truncate(rebound.max((self.level().guide / HOP) as usize));
        path
    }

    fn trace(&self, angle: f32) -> (Vec<Vec2>, Option<Place>) {
        let mut flight = Flight::new(angle);
        let mut path = vec![flight.at];
        // The top stops everything, as no aim is flat.
        while !self.board.stops(flight.at) {
            flight.hop();
            path.push(flight.at);
        }
        (path, self.board.settle(flight.at))
    }

    fn land(&mut self, at: Vec2, colour: usize) {
        let Some(place) = self.board.settle(at) else {
            return;
        };
        let at = self.board.middle(place);
        let outcome = self.board.put(place, colour);
        if outcome.popped.is_empty() {
            self.streak = 0;
            self.pace = 1;
            self.events.push(Event::Stick { at });
        } else {
            self.pop(at, &outcome);
        }
        self.board.swap_tones();

        if self.board.colours().is_empty() {
            // Only black balls are left, and nothing could ever bring those
            // down. They earn nothing, or it would pay to let rows pile up.
            let black: Vec<Place> = self.board.places().collect();
            for (place, ball) in self.board.take(&black) {
                let at = self.board.middle(place);
                self.events.push(Event::Drop { at, ball });
            }
            let seconds = if self.relaxed { 0 } else { self.clock as u32 };
            let spared = self.par.saturating_sub(self.shots) as u32;
            let points = CLEAR_POINTS + seconds * SECOND_POINTS + spared * SHOT_POINTS;
            self.score += points;
            self.rest = REST;
            let few_shots = self.shots * 2 <= self.par;
            self.cleared += 1;
            self.few_shots += u32::from(few_shots);
            self.events.push(Event::Clear { points, few_shots });
            return;
        }
        // Change any waiting ball whose colour has gone from the board.
        let colours = self.board.colours();
        if !colours.contains(&self.loaded) {
            self.loaded = self.deal();
        }
        if !colours.contains(&self.next) {
            self.next = self.deal();
        }
    }

    fn pop(&mut self, at: Vec2, outcome: &Outcome) {
        self.streak = (self.streak + 1).min(MOST_STREAK);
        if self.quick_shot {
            self.pace = (self.pace + 1).min(MOST_PACE);
        }
        for (nth, &(place, ball)) in outcome.popped.iter().enumerate() {
            let at = self.board.middle(place);
            self.events.push(Event::Pop { at, ball, nth });
        }
        for &(place, ball) in &outcome.dropped {
            let at = self.board.middle(place);
            self.events.push(Event::Drop { at, ball });
            if ball.kind == Kind::Clock && !self.relaxed {
                let seconds = CLOCK_SECONDS;
                self.clock += seconds as f32;
                self.clocks += 1;
                self.events.push(Event::Time { at, seconds });
            }
        }
        for place in &outcome.loosened {
            let at = self.board.middle(*place);
            self.events.push(Event::Loosen { at });
        }
        for place in &outcome.dyed {
            if let Some(ball) = self.board.get(*place) {
                let (at, colour) = (self.board.middle(*place), ball.colour);
                self.events.push(Event::Dye { at, colour });
            }
        }
        let tight_gap = self.brushed_y.is_some_and(|y| y - at.y >= 2.0 * R);
        let skill = if self.bounces >= 3 {
            Some(Skill::TrickBank)
        } else if outcome.dropped.len() >= 5 {
            Some(Skill::Avalanche)
        } else if tight_gap {
            Some(Skill::TightGap)
        } else if self.bounces == 2 {
            Some(Skill::Bank)
        } else {
            None
        };
        self.banked |= skill == Some(Skill::TrickBank);
        self.squeezed |= skill == Some(Skill::TightGap);
        let (popped, dropped) = (outcome.popped.len(), outcome.dropped.len());
        let points = (popped as u32 * POP_POINTS + dropped as u32 * DROP_POINTS)
            * self.multiplier()
            + skill.map_or(0, Skill::points);
        self.score += points;
        self.best_shot = self.best_shot.max(points);
        self.events.push(Event::Scored { at, points, skill });
    }

    /// Pushes the wool down with a row of black balls. They hang from the top,
    /// so they stay until all the other wool has gone.
    fn add_row(&mut self) {
        self.board.cells.rotate_right(1);
        self.board.cells[0] = [None; COLUMNS];
        self.board.shifted = !self.board.shifted;
        for column in 0..self.board.row_length(0) {
            self.board.cells[0][column] = Some(Ball {
                kind: Kind::Black,
                ..Ball::plain(0)
            });
        }
        self.events.push(Event::Row);
    }

    /// Every place a ball can reach, each with one aim that gets it there.
    fn in_reach(&self) -> Vec<(f32, Place)> {
        const ANGLES: i32 = 60;
        let mut found: Vec<(f32, Place)> = Vec::new();
        for i in -ANGLES..=ANGLES {
            let angle = i as f32 / ANGLES as f32 * WIDEST;
            if let Some(place) = self.trace(angle).1
                && !found.iter().any(|(_, other)| *other == place)
            {
                found.push((angle, place));
            }
        }
        found
    }

    /// Plays a sensible shot, for demos and tests.
    pub fn autopilot(&self) -> Input {
        if !self.ready() {
            return Input::default();
        }
        let mut best = (f32::MIN, Input::default());
        for (angle, place) in self.in_reach() {
            for (swap, colour) in [(false, self.loaded), (true, self.next)] {
                let mut board = self.board.clone();
                let outcome = board.put(place, colour);
                let worth = outcome.popped.len() * 10
                    + outcome.dropped.len() * 20
                    + outcome.loosened.len() * 8
                    + outcome.matching.min(3) * 8;
                let worth = worth as f32 - board.lowest() as f32 * 6.0;
                if worth > best.0 {
                    let input = Input {
                        turn: 0.0,
                        aim: Some(angle),
                        fire: true,
                        swap,
                    };
                    best = (worth, input);
                }
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::{LEFT, RIGHT};
    use super::super::levels::Pattern;
    use super::*;
    use macroquad::math::vec2;

    fn from_seed(seed: u64) -> Start {
        Start {
            seed,
            ..Start::default()
        }
    }

    /// A game with only these balls, from the top left. A dot is a gap.
    fn game(rows: &[&str]) -> Sim {
        let mut sim = Sim::new(from_seed(1));
        sim.board = Board::empty();
        for (row, line) in rows.iter().enumerate() {
            for (column, letter) in line.chars().enumerate() {
                sim.board.cells[row][column] = letter
                    .to_digit(10)
                    .map(|colour| Ball::plain(colour as usize));
            }
        }
        sim
    }

    fn count(sim: &Sim) -> usize {
        sim.board.balls().count()
    }

    /// Fires and waits until the ball has settled.
    fn shoot(sim: &mut Sim, input: Input) {
        sim.step(Input {
            fire: true,
            ..input
        });
        while sim.flying.is_some() {
            sim.step(Input::default());
        }
    }

    #[test]
    fn neighbours_touch_and_agree() {
        for shifted in [false, true] {
            let board = Board {
                shifted,
                ..Board::empty()
            };
            for place in board.places() {
                let near: Vec<Place> = board.neighbours(place).collect();
                let touching = board.places().filter(|other| {
                    *other != place
                        && board.middle(*other).distance(board.middle(place)) < 2.0 * R + 1.0
                });
                let mut touching: Vec<Place> = touching.collect();
                touching.retain(|other| !near.contains(other));
                assert!(touching.is_empty(), "{place:?} misses {touching:?}");
                for other in near {
                    let gap = board.middle(other).distance(board.middle(place));
                    assert!(gap < 2.0 * R + 1.0, "{place:?} and {other:?} do not touch");
                }
            }
        }
    }

    #[test]
    fn three_pop_and_what_hung_from_them_drops() {
        let mut board = game(&["0.11.........", "..2.........."]).board;
        let outcome = board.put((0, 4), 1);
        assert_eq!((outcome.popped.len(), outcome.dropped.len()), (3, 1));
        assert_eq!(board.balls().count(), 1);

        let mut board = game(&["0.1.........."]).board;
        let outcome = board.put((0, 3), 1);
        assert_eq!((outcome.popped.len(), outcome.matching), (0, 2));
        assert_eq!(board.balls().count(), 3);
    }

    #[test]
    fn popping_in_a_row_is_worth_more() {
        let mut sim = game(&["....11.11...0"]);
        sim.loaded = 1;
        shoot(&mut sim, Input::default());
        assert_eq!(
            (sim.score, sim.streak, sim.pace, count(&sim)),
            (50, 1, 1, 1)
        );
        sim.board = game(&["....11.11...0"]).board;
        sim.loaded = 1;
        shoot(&mut sim, Input::default());
        assert_eq!((sim.score, sim.streak, sim.pace), (200, 2, 2));
        // Waiting wears the speed multiplier down, before the streak.
        sim.board = game(&["....11.11...0"]).board;
        sim.loaded = 1;
        for _ in 0..((QUICK_SHOT + 0.5) / STEP) as u32 {
            sim.step(Input::default());
        }
        shoot(&mut sim, Input::default());
        assert_eq!((sim.score, sim.streak, sim.pace), (350, 3, 1));
    }

    #[test]
    fn waiting_to_fire_wears_the_bonuses_down() {
        let after = |seconds: f32, relaxed| {
            let mut sim = game(&["0...........0"]);
            (sim.streak, sim.pace, sim.since_shot) = (MOST_STREAK, MOST_PACE, 0.0);
            (sim.relaxed, sim.clock) = (relaxed, 60.0);
            for _ in 0..(seconds / STEP) as u32 {
                sim.step(Input::default());
            }
            (sim.pace, sim.streak)
        };
        assert_eq!(after(1.0, false), (4, 5));
        // The quick bonus goes first, a step at a time, and the streak after.
        assert_eq!(after(2.0, false), (3, 5));
        assert_eq!(after(4.5, false), (2, 4));
        assert_eq!(after(30.0, false), (1, 1));
        // A relaxed game is in no rush.
        assert_eq!(after(30.0, true), (4, 5));
    }

    /// Three of a colour with a ball of this kind on the end, joined to others.
    fn three_with(kind: Kind) -> Board {
        let mut board = game(&["0.112........", ".............", "............."]).board;
        for column in 3..5 {
            board.cells[0][column].as_mut().unwrap().kind = kind;
        }
        board
    }

    #[test]
    fn a_bell_takes_its_neighbours_and_rings_the_next() {
        let mut board = three_with(Kind::Bell);
        board.cells[0][5] = Some(Ball::plain(3));
        board.cells[0][6] = Some(Ball::plain(3));
        // The 1 rings the 2, which takes the nearest 3.
        let outcome = board.put((0, 1), 1);
        assert_eq!((outcome.matching, outcome.popped.len()), (3, 5));
        assert_eq!(board.balls().count(), 2);
    }

    #[test]
    fn a_bell_cuts_straight_through_string() {
        for kind in [Kind::Knotted, Kind::Tangled] {
            let mut board = game(&["1123........."]).board;
            board.cells[0][1].as_mut().unwrap().kind = Kind::Bell;
            board.cells[0][2].as_mut().unwrap().kind = kind;
            let outcome = board.put((1, 0), 1);
            assert_eq!((outcome.popped.len(), outcome.loosened.len()), (4, 0));
            assert_eq!(board.get((0, 2)), None);
        }
    }

    #[test]
    fn tangled_wool_matches_only_after_a_pop_beside_it() {
        let mut board = three_with(Kind::Tangled);
        let outcome = board.put((0, 1), 1);
        assert_eq!((outcome.matching, outcome.popped.len()), (2, 0));
        assert_eq!(board.get((0, 3)).unwrap().kind, Kind::Tangled);

        let mut board = game(&["11.1........."]).board;
        board.cells[0][3].as_mut().unwrap().kind = Kind::Tangled;
        let outcome = board.put((0, 2), 1);
        assert_eq!((outcome.popped.len(), outcome.loosened), (3, vec![(0, 3)]));
        assert_eq!(board.get((0, 3)), Some(Ball::plain(1)));
    }

    #[test]
    fn a_relaxed_game_has_no_reward_for_haste() {
        let mut sim = game(&["....11.11...0"]);
        sim.relaxed = true;
        sim.par = 0;
        for _ in 0..2 {
            sim.board = game(&["....11.11...0"]).board;
            sim.loaded = 1;
            shoot(&mut sim, Input::default());
        }
        assert_eq!((sim.streak, sim.pace), (2, 1));
        sim.board = game(&["....11.11...."]).board;
        sim.loaded = 1;
        shoot(&mut sim, Input::default());
        let plain =
            |event: &Event| matches!(event, Event::Clear { points, .. } if *points == CLEAR_POINTS);
        assert!(sim.events.iter().any(plain));
    }

    #[test]
    fn a_skill_shot_adds_its_bonus_once() {
        let mut sim = game(&["....11.11...0"]);
        sim.loaded = 1;
        sim.streak = MOST_STREAK;
        sim.pace = MOST_PACE;
        sim.since_shot = 0.0;
        sim.step(Input {
            fire: true,
            ..Input::default()
        });
        sim.bounces = 2;
        while sim.flying.is_some() {
            sim.step(Input::default());
        }
        let banked = |event: &Event| {
            matches!(
                event,
                Event::Scored {
                    skill: Some(Skill::Bank),
                    ..
                }
            )
        };
        assert!(sim.events.iter().any(banked));
        assert_eq!(sim.score, 5 * POP_POINTS * 8 + Skill::Bank.points());
    }

    #[test]
    fn a_double_knot_takes_two_pops() {
        let mut board = game(&["11.2.11......"]).board;
        board.cells[0][3].as_mut().unwrap().kind = Kind::Knotted;
        for (column, kind) in [(2, Kind::Tangled), (4, Kind::Plain)] {
            let outcome = board.put((0, column), 1);
            assert_eq!((outcome.popped.len(), outcome.loosened.len()), (3, 1));
            assert_eq!(board.get((0, 3)).unwrap().kind, kind);
        }
    }

    #[test]
    fn a_black_ball_only_falls() {
        // The bell rings beside the black ball, which still hangs from the 2.
        let mut board = game(&["11..........", "..........."]).board;
        board.cells[0][1].as_mut().unwrap().kind = Kind::Bell;
        board.cells[0][3] = Some(Ball::plain(2));
        board.cells[1][1] = Some(Ball {
            kind: Kind::Black,
            ..Ball::plain(0)
        });
        board.cells[1][2] = Some(Ball::plain(2));
        assert_eq!(board.colours(), [1, 2]);
        let outcome = board.put((1, 0), 1);
        assert_eq!((outcome.popped.len(), outcome.dropped.len()), (3, 0));
        // Without the 2s, it falls.
        let outcome = board.put((0, 2), 2);
        assert_eq!((outcome.popped.len(), outcome.dropped.len()), (3, 1));
    }

    #[test]
    fn dye_colours_what_is_left_around_it() {
        let mut board = game(&["11.23........"]).board;
        board.cells[0][1].as_mut().unwrap().kind = Kind::Dye;
        board.cells[1][1] = Some(Ball::plain(3));
        let outcome = board.put((1, 0), 1);
        assert_eq!((outcome.popped.len(), outcome.dyed.len()), (3, 0));

        let mut board = game(&["1123........."]).board;
        board.cells[0][1].as_mut().unwrap().kind = Kind::Dye;
        let outcome = board.put((1, 0), 1);
        assert_eq!((outcome.popped.len(), outcome.dyed), (3, vec![(0, 2)]));
        assert_eq!(board.get((0, 2)), Some(Ball::plain(1)));
        assert_eq!(board.get((0, 3)), Some(Ball::plain(3)));
    }

    #[test]
    fn a_clock_adds_time_only_if_it_falls() {
        let clock = Ball {
            kind: Kind::Clock,
            ..Ball::plain(2)
        };
        for (relaxed, colour, wanted) in [(false, 1, 1), (false, 2, 0), (true, 1, 0)] {
            // It hangs from a pair, or is one of the pair.
            let mut sim = game(&["....11.11...0"]);
            sim.relaxed = relaxed;
            sim.board.cells[1][4] = Some(clock);
            if colour == 2 {
                sim.board = game(&[".....2.2....0"]).board;
                sim.board.cells[0][5] = Some(clock);
            }
            sim.loaded = colour;
            sim.clock = 20.0;
            shoot(&mut sim, Input::default());
            let falls = |event: &&Event| matches!(event, Event::Time { .. });
            assert_eq!(sim.events.iter().filter(falls).count(), wanted);
            assert_eq!(sim.clock > 20.0, wanted > 0);
        }
    }

    #[test]
    fn a_board_cleared_in_few_shots_is_worth_more() {
        let clear = |shots| {
            let mut sim = game(&["....11.11...."]);
            (sim.loaded, sim.relaxed) = (1, true);
            (sim.par, sim.shots) = (10, shots);
            let before = sim.score;
            shoot(&mut sim, Input::default());
            sim.score - before
        };
        // The shot that clears the board counts too.
        assert_eq!(clear(3) - clear(9), 6 * SHOT_POINTS);
        assert_eq!(clear(9), clear(30));
    }

    #[test]
    fn two_tone_wool_swaps_after_every_shot() {
        let mut sim = game(&["0...........0"]);
        let ball = Ball {
            colour: 1,
            next: 2,
            kind: Kind::TwoTone,
        };
        sim.board.cells[0][0] = Some(ball);
        assert_eq!(sim.board.colours(), [0, 1, 2]);
        for colour in [2, 1] {
            sim.loaded = 0;
            shoot(&mut sim, Input::default());
            assert_eq!(sim.board.get((0, 0)).unwrap().colour, colour);
        }
    }

    #[test]
    fn new_kinds_arrive_in_turn_and_never_more_than_three_at_once() {
        let kinds = [
            (Kind::Bell, 2),
            (Kind::Knotted, 6),
            (Kind::Black, 11),
            (Kind::Clock, 15),
            (Kind::Dye, 17),
            (Kind::TwoTone, 22),
        ];
        for number in 0..BOARDS {
            let sim = Sim::new(Start {
                board: number,
                ..from_seed(1)
            });
            let has = |kind| sim.board.balls().any(|(_, ball)| ball.kind == kind);
            let here = kinds.iter().filter(|(kind, _)| has(*kind));
            assert!(here.clone().count() <= 3, "board {number}");
            for (kind, first) in here {
                assert!(number >= *first, "{kind:?} on board {number}");
            }
            for (kind, first) in kinds {
                assert!(number != first || has(kind), "no {kind:?} on {number}");
            }
        }
    }

    #[test]
    fn most_later_boards_have_black_balls_to_the_very_last() {
        let has_black = |board: &usize| {
            let sim = Sim::new(Start {
                board: *board,
                ..from_seed(1)
            });
            sim.board.balls().any(|(_, ball)| ball.kind == Kind::Black)
        };
        let later = 16..BOARDS;
        let half = later.len() / 2;
        assert!(later.filter(has_black).count() > half);
        assert!((BOARDS - 2..BOARDS).all(|board| has_black(&board)));
    }

    #[test]
    fn the_first_shots_of_a_lesson_show_what_is_new() {
        // The board, and how many balls go with each shot straight up.
        let lessons: [(usize, &[usize]); 8] = [
            // These two clear the board.
            (0, &[21]),
            (2, &[33]),
            (6, &[3, 3, 3]),
            (9, &[12]),
            (11, &[11]),
            (15, &[9]),
            (17, &[3, 6]),
            (22, &[3, 6]),
        ];
        for (board, shots) in lessons {
            for seed in 0..5 {
                let mut sim = Sim::new(Start {
                    board,
                    ..from_seed(seed)
                });
                for gone in shots {
                    let before = count(&sim) + 1;
                    shoot(&mut sim, Input::default());
                    assert_eq!(before - count(&sim), *gone, "board {board}");
                }
            }
        }
    }

    /// The fewest shots found that clear a board, if every ball is the one
    /// wanted. Follows the most promising boards after each shot.
    fn fewest_shots(number: usize, most: usize) -> Option<usize> {
        const FOLLOWED: usize = 60;
        let mut sim = Sim::new(Start {
            board: number,
            ..from_seed(1)
        });
        let mut boards = vec![sim.board.clone()];
        for shots in 1..=most {
            let mut after = Vec::new();
            for board in boards {
                sim.board = board;
                for (_, place) in sim.in_reach() {
                    for colour in sim.board.colours() {
                        let mut board = sim.board.clone();
                        if board.put(place, colour).popped.is_empty() {
                            continue;
                        }
                        board.swap_tones();
                        after.push((board.balls().count(), board));
                    }
                }
            }
            after.sort_by_key(|(left, _)| *left);
            if after.first().is_some_and(|(left, _)| *left == 0) {
                return Some(shots);
            }
            after.dedup_by(|(_, a), (_, b)| a.cells == b.cells);
            after.truncate(FOLLOWED);
            boards = after.into_iter().map(|(_, board)| board).collect();
        }
        None
    }

    /// The boards made of long hanging chains.
    const CHAINS: [usize; 8] = [1, 4, 8, 12, 19, 23, 27, 29];

    #[test]
    fn every_chain_board_can_be_cleared_in_few_shots() {
        let mut wrong = Vec::new();
        for number in CHAINS {
            let par = Sim::new(Start {
                board: number,
                ..from_seed(1)
            })
            .par;
            let shots = fewest_shots(number, par / 2);
            println!("board {number}: {shots:?} shots, par {par}");
            if shots.is_none_or(|shots| shots < 2) {
                wrong.push(number);
            }
        }
        assert!(wrong.is_empty(), "boards {wrong:?}");
    }

    #[test]
    fn a_careful_shot_brings_down_a_chain() {
        let mut wrong = Vec::new();
        // The most that goes with one of the first two balls it deals.
        for number in CHAINS {
            let mut sim = Sim::new(Start {
                board: number,
                ..from_seed(1)
            });
            let mut most = 0;
            for shot in 0..2 {
                let falls = sim.in_reach().into_iter().map(|(angle, place)| {
                    let outcome = sim.board.clone().put(place, sim.loaded);
                    (outcome.dropped.len(), outcome.popped.len(), angle)
                });
                let best = falls.max_by_key(|(dropped, popped, _)| dropped + popped);
                let (dropped, popped, angle) = best.unwrap();
                println!("board {number}, shot {shot}: {popped} pop, {dropped} drop at {angle}");
                most = most.max(dropped + popped);
                shoot(
                    &mut sim,
                    Input {
                        aim: Some(angle),
                        ..Input::default()
                    },
                );
            }
            if most < 8 {
                wrong.push(number);
            }
        }
        assert!(wrong.is_empty(), "boards {wrong:?}");
    }

    #[test]
    fn the_guide_shows_only_the_start_of_the_true_way() {
        for seed in 0..20 {
            for i in -30..=30 {
                let mut sim = Sim::new(from_seed(seed));
                let angle = i as f32 / 30.0 * 2.0;
                sim.step(Input {
                    aim: Some(angle),
                    ..Input::default()
                });
                let guide = sim.guide();
                assert!(guide.len() < sim.trace(sim.angle).0.len());
                sim.step(Input {
                    fire: true,
                    ..Input::default()
                });
                for shown in guide.iter().skip(HOPS_IN_A_STEP).step_by(HOPS_IN_A_STEP) {
                    let at = sim.flying.map(|(flight, _)| flight.at);
                    assert_eq!(at, Some(*shown), "level {seed}, angle {angle}");
                    sim.step(Input::default());
                }
            }
        }
    }

    #[test]
    fn the_guide_shows_the_rebound_from_a_low_bounce() {
        let mut sim = Sim::new(from_seed(1));
        // On the last board the guide is too short to reach the wall by itself.
        sim.number = BOARDS - 1;
        for side in [-1.0, 1.0] {
            let wall = if side < 0.0 { LEFT + R } else { RIGHT - R };
            // Below the line, on it, and a little above it.
            for height in [LINE_Y + 60.0, LINE_Y, LINE_Y - 60.0] {
                sim.angle = angle_to(vec2(wall, height));
                let guide = sim.guide();
                let bounce = guide.iter().position(|at| (at.x - wall).abs() < HOP);
                let bounce = bounce.unwrap();
                let after = (guide.len() - bounce) as f32 * HOP;
                assert!(after > REBOUND * 0.9, "only {after} after {height}");
            }
            // High up the wall, the bounce stays hidden.
            sim.angle = angle_to(vec2(wall, LINE_Y - 200.0));
            assert_eq!(sim.guide().len(), (sim.level().guide / HOP) as usize);
        }
    }

    #[test]
    fn the_clock_brings_a_row_and_keeps_the_rest_in_line() {
        let mut sim = game(&["0............"]);
        let before = sim.board.middle((0, 0));
        sim.clock = 3.5;
        for _ in 0..(3.6 / STEP) as u32 {
            sim.step(Input::default());
        }
        let count_of = |wanted| sim.events.iter().filter(|event| **event == wanted).count();
        assert_eq!((count_of(Event::Tick), count_of(Event::Row)), (3, 1));
        assert_eq!(sim.board.middle((1, 0)).x, before.x);
        assert_eq!(count(&sim), 12 + 1);
        assert!(sim.board.loose().is_empty());
        assert!(sim.time_left() > 0.9);
    }

    #[test]
    fn black_rows_come_every_eighteen_seconds_at_first_and_ten_at_the_end() {
        let first_row = |board| {
            let mut sim = Sim::new(Start {
                board,
                ..from_seed(1)
            });
            let mut steps = 0;
            while !sim.events.contains(&Event::Row) {
                sim.step(Input::default());
                steps += 1;
                assert!(!sim.over(), "no row on board {board}");
            }
            let top = &sim.board.cells[0][..sim.board.row_length(0)];
            let black = |ball: &Option<Ball>| ball.is_some_and(|ball| ball.kind == Kind::Black);
            assert!(top.iter().all(black), "board {board}");
            steps as f32 * STEP
        };
        let waits: Vec<f32> = (0..BOARDS).map(first_row).collect();
        assert!((waits[0] - 18.0).abs() < 0.1, "{waits:?}");
        assert!((waits[BOARDS - 1] - 10.0).abs() < 0.1, "{waits:?}");
        assert!(waits.windows(2).all(|pair| pair[1] < pair[0]), "{waits:?}");
    }

    #[test]
    fn black_rows_fall_for_no_points_once_the_other_wool_has_gone() {
        let clear = |rows| {
            let mut sim = game(&["....11.11...."]);
            (sim.loaded, sim.relaxed, sim.par) = (1, true, 0);
            for _ in 0..rows {
                sim.add_row();
            }
            shoot(&mut sim, Input::default());
            assert_eq!(count(&sim), 0, "after {rows} rows");
            assert!(!sim.over());
            let falls = |event: &&Event| matches!(event, Event::Drop { .. });
            (sim.events.iter().filter(falls).count(), sim.score)
        };
        let (none, plain) = clear(0);
        assert_eq!((none, clear(2)), (0, (12 + 13, plain)));
    }

    #[test]
    fn a_row_waits_for_a_ball_in_the_air() {
        let mut sim = game(&["0...........0"]);
        sim.clock = 0.1;
        sim.step(Input {
            fire: true,
            ..Input::default()
        });
        while sim.flying.is_some() {
            assert!(!sim.events.contains(&Event::Row));
            sim.step(Input::default());
        }
        assert!(sim.events.contains(&Event::Row));
    }

    #[test]
    fn every_board_is_harder_than_the_last() {
        for pair in LEVELS.windows(2) {
            let (easy, hard) = (&pair[0], &pair[1]);
            assert!(hard.colours >= easy.colours);
            assert!(hard.guide < easy.guide);
        }
        let boards = LEVELS
            .iter()
            .filter(|level| !matches!(level.pattern, Pattern::Drawn(_)));
        let rows: Vec<usize> = boards.map(|level| level.rows).collect();
        assert!(rows.is_sorted());
    }

    #[test]
    fn doing_nothing_ends_the_game() {
        let mut sim = Sim::new(from_seed(3));
        for _ in 0..(600.0 / STEP) as u32 {
            sim.step(Input::default());
        }
        assert!(sim.over() && !sim.won());
    }

    #[test]
    fn swapping_changes_the_two_waiting_balls() {
        let mut sim = Sim::new(from_seed(1));
        (sim.loaded, sim.next) = (0, 1);
        sim.step(Input {
            swap: true,
            ..Input::default()
        });
        assert_eq!((sim.loaded, sim.next), (1, 0));
    }

    /// Plays whole games, taking `think` seconds over each shot with an
    /// unsteady paw: `wobble` radians off at most.
    /// Gives the games won, and the boards cleared in an average one.
    fn wins(think: f32, wobble: f32) -> (usize, usize) {
        let play = |seed| {
            let mut sim = Sim::new(from_seed(seed));
            let rng = RandGenerator::new();
            rng.srand(seed);
            let (mut shots, mut thought) = (0, 0.0);
            while !sim.over() {
                thought += STEP;
                let mut input = Input::default();
                if sim.ready() && thought >= think {
                    input = sim.autopilot();
                    input.aim = input.aim.map(|aim| aim + rng.gen_range(-wobble, wobble));
                    thought = 0.0;
                    shots += 1;
                    assert!(shots < 2000, "game {seed} never ends");
                    let colours = sim.board.colours();
                    assert!(colours.contains(&sim.loaded) && colours.contains(&sim.next));
                }
                sim.step(input);
            }
            println!(
                "{think} s, {wobble}: game {seed} cleared {}, {shots} shots, {}",
                sim.number, sim.score
            );
            sim.number
        };
        // Four games at a time, as they take a while.
        std::thread::scope(|scope| {
            let games = (0..4).map(|first| {
                scope.spawn(move || (first..GAMES).step_by(4).map(play).collect::<Vec<_>>())
            });
            let games: Vec<_> = games.collect();
            let cleared: Vec<usize> = games
                .into_iter()
                .flat_map(|game| game.join().unwrap())
                .collect();
            let won = cleared.iter().filter(|boards| **boards == BOARDS).count();
            (won, cleared.iter().sum::<usize>() / cleared.len())
        })
    }

    const GAMES: u64 = 40;

    #[test]
    fn a_skilled_player_can_clear_every_board() {
        let (won, cleared) = wins(2.0, 0.01);
        println!("skilled: {won}, {cleared} boards");
        assert!(won >= GAMES as usize * 7 / 10, "won only {won} of {GAMES}");
    }

    #[test]
    fn an_ordinary_player_rarely_wins_in_one_go_but_gets_somewhere() {
        let (won, cleared) = wins(3.0, 0.03);
        println!("ordinary: {won}, {cleared} boards");
        assert!(won <= GAMES as usize / 10, "won {won} of {GAMES}");
        assert!((12..=26).contains(&cleared), "cleared {cleared} boards");
    }

    #[test]
    fn a_relaxed_game_brings_no_rows() {
        let mut sim = Sim::new(Start {
            relaxed: true,
            ..from_seed(1)
        });
        let before = count(&sim);
        for _ in 0..(120.0 / STEP) as u32 {
            sim.step(Input::default());
        }
        assert_eq!((count(&sim), sim.over()), (before, false));
    }

    #[test]
    fn a_game_can_begin_at_any_board() {
        for (board, level) in LEVELS.iter().enumerate() {
            let sim = Sim::new(Start {
                board,
                score: 700,
                ..from_seed(1)
            });
            assert_eq!((sim.number, sim.score, sim.over()), (board, 700, false));
            assert_eq!(sim.board.lowest() + 1, level.rows);
        }
    }

    #[test]
    fn carrying_on_later_brings_only_the_score_on_arrival() {
        let mut sim = game(&["000"]);
        (sim.number, sim.score, sim.arrived) = (2, 700, 700);
        sim.loaded = 0;
        while count(&sim) > 0 {
            let input = sim.autopilot();
            shoot(&mut sim, input);
        }
        // The board is clear, but only counts once she moves on.
        assert!(sim.score > 700);
        assert_eq!(sim.reached(), Some((2, 700)));
        while sim.number == 2 {
            sim.step(Input::default());
        }
        assert_eq!(sim.reached(), Some((3, sim.score)));
        sim.number = BOARDS;
        assert_eq!(sim.reached(), None);
    }

    #[test]
    fn a_saved_board_that_does_not_exist_is_not_a_win() {
        let sim = Sim::new(Start {
            board: 99,
            ..from_seed(1)
        });
        assert!(!sim.won() && !sim.over() && !sim.earned("win"));
        assert_eq!(sim.number, BOARDS - 1);
    }

    #[test]
    fn badges_are_earned_exactly_when_they_say() {
        let mut sim = game(&["000"]);
        let earned = |sim: &Sim| ["streak", "shot", "win"].map(|badge| sim.earned(badge));
        assert_eq!(earned(&sim), [false; 3]);
        (sim.streak, sim.best_shot) = (4, 1999);
        assert_eq!(earned(&sim), [false; 3]);
        (sim.streak, sim.best_shot) = (5, 2000);
        assert_eq!(earned(&sim), [true, true, false]);
        sim.number = BOARDS;
        assert!(sim.earned("win"));
    }

    #[test]
    fn the_best_shot_is_kept_after_a_worse_one() {
        let mut sim = game(&["000"]);
        sim.loaded = 0;
        let input = sim.autopilot();
        shoot(&mut sim, input);
        let best = sim.best_shot;
        // Only the shot itself, without the points for clearing the board.
        assert!((4 * POP_POINTS..CLEAR_POINTS).contains(&best), "{best}");
        let before = sim.score;
        let smaller = game(&["00"]).board.put((0, 2), 0);
        (sim.streak, sim.bounces) = (0, 0);
        (sim.quick_shot, sim.brushed_y) = (false, None);
        sim.pop(PAW, &smaller);
        assert_eq!(sim.score - before, 3 * POP_POINTS);
        assert_eq!(sim.best_shot, best);
    }

    #[test]
    fn reaching_a_board_earns_its_badge() {
        for (number, nine, half) in [(7, false, false), (8, true, false), (16, true, true)] {
            let sim = Sim::new(Start {
                board: number,
                ..from_seed(1)
            });
            assert_eq!((sim.earned("nine"), sim.earned("half")), (nine, half));
            assert!(!sim.earned("first"));
        }
    }

    #[test]
    fn clearing_boards_earns_badges_and_few_shots_another() {
        let mut sim = game(&[]);
        let mut clear = |shots| {
            sim.board = game(&["....11.11...."]).board;
            (sim.loaded, sim.par, sim.shots, sim.rest) = (1, 10, shots, 0.0);
            shoot(&mut sim, Input::default());
            (sim.earned("first"), sim.earned("few"))
        };
        // The shot that clears the board counts too, so this is one too many.
        assert_eq!(clear(5), (true, false));
        for _ in 0..4 {
            assert_eq!(clear(4), (true, false));
        }
        assert_eq!(clear(4), (true, true));
    }

    #[test]
    fn clever_shots_earn_their_own_badges() {
        let shot = |bounces, brushed_y| {
            let mut sim = game(&["0"]);
            let outcome = game(&["00"]).board.put((0, 2), 0);
            (sim.bounces, sim.brushed_y) = (bounces, brushed_y);
            sim.pop(PAW, &outcome);
            (sim.earned("bank"), sim.earned("gap"))
        };
        assert_eq!(shot(2, None), (false, false));
        assert_eq!(shot(3, None), (true, false));
        assert_eq!(shot(0, Some(PAW.y + 2.0 * R)), (false, true));
    }

    #[test]
    fn three_dropped_clocks_and_quick_shots_earn_badges() {
        let mut sim = game(&["0"]);
        let clock = Ball {
            kind: Kind::Clock,
            ..Ball::plain(2)
        };
        let outcome = Outcome {
            dropped: vec![((0, 0), clock)],
            ..game(&["00"]).board.put((0, 2), 0)
        };
        for quick in [2, 3, 4] {
            assert!(!sim.earned("clock") && !sim.earned("quick"));
            sim.quick_shot = true;
            sim.pop(PAW, &outcome);
            assert_eq!(sim.pace, quick);
        }
        assert!(sim.earned("clock") && sim.earned("quick"));
        assert!(!sim.earned("score"));
        sim.score = 100_000;
        assert!(sim.earned("score"));
    }
}
