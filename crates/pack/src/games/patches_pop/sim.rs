//! The rules of Patches Pop: no drawing, no clock, seeded randomness.
//!
//! Grid geometry lives in [`super::board`] and the puzzle layouts in
//! [`super::levels`].

use super::board::{Ball, Board, COLUMNS, Flight, HOP, LINE, LINE_Y, Outcome, PAW, Place, R};
use super::levels::{BOARDS, LEVELS, Level, lay_out};
use kit::{STEP, Start};
use macroquad::math::Vec2;
use macroquad::rand::RandGenerator;

/// The furthest aim from straight up, in radians. Flatter shots take too long.
const WIDEST: f32 = 1.4;
const HOPS_IN_A_STEP: usize = 2;
/// A bounce below this, near the line or under it, counts as low.
const LOW: f32 = LINE_Y - 4.0 * R;
/// How far past a low bounce the aim guide shows, in pixels.
const REBOUND: f32 = 150.0;
/// Seconds to enjoy an empty board before the next one.
const REST: f32 = 1.4;
/// Seconds left when the cat clock begins to tick aloud.
const HURRY: f32 = 5.0;

const POP_POINTS: u32 = 10;
const DROP_POINTS: u32 = 20;
const CLEAR_POINTS: u32 = 500;
/// For each second left on the cat clock when a board is cleared.
const SECOND_POINTS: u32 = 50;
const MOST_STREAK: u32 = 5;
/// Firing within this many seconds of being ready builds the quick-shot multiplier.
const QUICK_SHOT: f32 = 2.6;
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
    /// A tangled ball came loose.
    Loosen {
        at: Vec2,
    },
    /// Points for a shot, after its pops and drops.
    Scored {
        at: Vec2,
        points: u32,
        skill: Option<Skill>,
    },
    /// One of the last seconds before a new row.
    Tick,
    /// Another row pushed the rest down.
    Row,
    Clear {
        points: u32,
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
    /// The ball in the air and its colour.
    pub flying: Option<(Flight, usize)>,
    /// Seconds until another row comes down.
    pub clock: f32,
    /// Shots in a row that popped something.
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
            number: start.board,
            angle: 0.0,
            turning: 0.0,
            loaded: 0,
            next: 0,
            flying: None,
            clock: 0.0,
            streak: 0,
            pace: 1,
            since_shot: QUICK_SHOT,
            quick_shot: false,
            bounces: 0,
            brushed_y: None,
            rest: 0.0,
            score: start.score,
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
        self.clock / self.level().seconds
    }

    /// Whether the next row is only moments away.
    pub fn hurry(&self) -> bool {
        self.clock <= HURRY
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
        let (board, first) = lay_out(level, &self.rng);
        self.board = board;
        self.clock = level.seconds;
        if first.is_some() {
            // Lessons are drawn around a first shot straight up.
            self.angle = 0.0;
        }
        (self.loaded, self.next) = first.unwrap_or_else(|| (self.deal(), self.deal()));
    }

    /// A colour that is still on the board, so every ball is of use.
    fn deal(&self) -> usize {
        let colours = self.board.colours();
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
            self.since_shot += STEP;
        }
        if input.fire && self.ready() {
            self.quick_shot = !self.relaxed && self.since_shot <= QUICK_SHOT;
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
            self.clock = self.level().seconds;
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

        if self.board.balls().next().is_none() {
            let seconds = if self.relaxed { 0 } else { self.clock as u32 };
            let points = CLEAR_POINTS + seconds * SECOND_POINTS;
            self.score += points;
            self.rest = REST;
            self.events.push(Event::Clear { points });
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
        self.pace = if self.quick_shot {
            (self.pace + 1).min(MOST_PACE)
        } else {
            1
        };
        for (nth, &(place, ball)) in outcome.popped.iter().enumerate() {
            let at = self.board.middle(place);
            self.events.push(Event::Pop { at, ball, nth });
        }
        for &(place, ball) in &outcome.dropped {
            let at = self.board.middle(place);
            self.events.push(Event::Drop { at, ball });
        }
        for place in &outcome.loosened {
            let at = self.board.middle(*place);
            self.events.push(Event::Loosen { at });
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
        let (popped, dropped) = (outcome.popped.len(), outcome.dropped.len());
        let points = (popped as u32 * POP_POINTS + dropped as u32 * DROP_POINTS)
            * self.multiplier()
            + skill.map_or(0, Skill::points);
        self.score += points;
        self.events.push(Event::Scored { at, points, skill });
    }

    fn add_row(&mut self) {
        // Only colours still in play, so a nearly empty board stays easy.
        let colours = self.board.colours();
        self.board.cells.rotate_right(1);
        self.board.cells[0] = [None; COLUMNS];
        self.board.shifted = !self.board.shifted;
        for column in 0..self.board.row_length(0) {
            let beside = column.checked_sub(1).and_then(|c| self.board.get((0, c)));
            let colour = match beside {
                Some(ball) if self.chance(100) < 45 => ball.colour,
                _ => colours[self.chance(colours.len())],
            };
            self.board.cells[0][column] = Some(Ball::plain(colour));
        }
        self.events.push(Event::Row);
    }

    /// Plays a sensible shot, for demos and tests.
    pub fn autopilot(&self) -> Input {
        if !self.ready() {
            return Input::default();
        }
        const ANGLES: i32 = 60;
        let mut tried = Vec::new();
        let mut best = (f32::MIN, Input::default());
        for i in -ANGLES..=ANGLES {
            let angle = i as f32 / ANGLES as f32 * WIDEST;
            let Some(place) = self.trace(angle).1.filter(|place| !tried.contains(place)) else {
                continue;
            };
            tried.push(place);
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
    use super::super::board::{Kind, LEFT, RIGHT};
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
        // Waiting longer than QUICK_SHOT resets the speed multiplier but keeps the streak.
        sim.board = game(&["....11.11...0"]).board;
        sim.loaded = 1;
        for _ in 0..((QUICK_SHOT + 0.5) / STEP) as u32 {
            sim.step(Input::default());
        }
        shoot(&mut sim, Input::default());
        assert_eq!((sim.score, sim.streak, sim.pace), (350, 3, 1));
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
        for _ in 0..2 {
            sim.board = game(&["....11.11...0"]).board;
            sim.loaded = 1;
            shoot(&mut sim, Input::default());
        }
        assert_eq!((sim.streak, sim.pace), (2, 1));
        sim.board = game(&["....11.11...."]).board;
        sim.loaded = 1;
        shoot(&mut sim, Input::default());
        let points = CLEAR_POINTS;
        assert!(sim.events.contains(&Event::Clear { points }));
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
    fn new_kinds_arrive_in_turn() {
        for number in 0..BOARDS {
            for seed in 0..5 {
                let sim = Sim::new(Start {
                    board: number,
                    ..from_seed(seed)
                });
                let has = |kind| sim.board.balls().any(|(_, ball)| ball.kind == kind);
                let wanted = ((2..6).contains(&number) || number >= 11, number >= 6);
                assert_eq!((has(Kind::Bell), has(Kind::Tangled)), wanted, "{number}");
            }
        }
    }

    /// Plays the first shot of a lesson, straight up as it is aimed.
    fn first_shot(board: usize) -> (Sim, usize) {
        let mut sim = Sim::new(Start {
            board,
            ..from_seed(1)
        });
        let before = count(&sim);
        shoot(&mut sim, Input::default());
        let gone = before + 1 - count(&sim);
        (sim, gone)
    }

    #[test]
    fn the_first_shot_of_a_lesson_shows_what_is_new() {
        // Both bells ring, and the whole middle goes.
        assert_eq!(first_shot(2).1, 8);
        // The string comes off, and the next ball pops all it held.
        let (mut sim, gone) = first_shot(6);
        assert_eq!(gone, 3);
        let before = count(&sim);
        shoot(&mut sim, Input::default());
        assert_eq!(before + 1 - count(&sim), 6);
        // Four bells ring each other, right through the string.
        assert_eq!(first_shot(11).1, 12);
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
    fn a_row_waits_for_a_ball_in_the_air() {
        let mut sim = Sim::new(from_seed(1));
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
            assert!(hard.seconds < easy.seconds && hard.guide < easy.guide);
        }
        let boards = LEVELS
            .iter()
            .filter(|level| !matches!(level.pattern, Pattern::Lesson(_)));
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
    fn wins(think: f32, wobble: f32) -> usize {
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
            sim.won()
        };
        // Four games at a time, as they take a while.
        std::thread::scope(|scope| {
            let games = (0..4).map(|first| {
                scope.spawn(move || (first..GAMES).step_by(4).filter(|seed| play(*seed)).count())
            });
            let games: Vec<_> = games.collect();
            games.into_iter().map(|game| game.join().unwrap()).sum()
        })
    }

    const GAMES: u64 = 40;

    #[test]
    fn a_skilled_player_can_clear_every_board() {
        let won = wins(2.0, 0.01);
        println!("skilled: {won}");
        assert!(won >= GAMES as usize * 9 / 10, "won only {won} of {GAMES}");
    }

    #[test]
    fn an_ordinary_player_wins_some_and_loses_some() {
        let won = wins(3.0, 0.03);
        println!("ordinary: {won}");
        let fair = GAMES as usize / 4..=GAMES as usize * 3 / 4;
        assert!(fair.contains(&won), "won {won} of {GAMES}");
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
}
