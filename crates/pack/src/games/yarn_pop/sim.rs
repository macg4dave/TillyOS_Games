//! The rules of Yarn Pop: no drawing, no clock, seeded randomness.
//!
//! The board, and how a ball flies and settles, are adapted from MoBeReal's
//! Bubble Shooter (MIT, see CREDITS.md). Distances are virtual pixels.

use kit::{STEP, WIDTH};
use macroquad::math::{Vec2, vec2};
use macroquad::rand::RandGenerator;

/// A ball's radius.
pub const R: f32 = 25.0;
const COLUMNS: usize = 13;
/// One more row than can be filled, for a ball that settles below the line.
const ROWS: usize = LINE + 2;
/// Wool in this row or lower ends the game.
const LINE: usize = 11;
/// Rows are closer than a ball is tall, as the balls nest.
pub const ROW_HEIGHT: f32 = R * 1.732;

/// The box the wool flies in.
pub const LEFT: f32 = (WIDTH - COLUMNS as f32 * 2.0 * R) / 2.0;
pub const RIGHT: f32 = WIDTH - LEFT;
pub const TOP: f32 = 20.0;
pub const LINE_Y: f32 = TOP + LINE as f32 * ROW_HEIGHT + 7.0;
pub const PAW: Vec2 = vec2(WIDTH / 2.0, 640.0);

/// The furthest aim from straight up, in radians. Flatter shots take too long.
const WIDEST: f32 = 1.4;
/// A ball flies in short hops, so that it cannot pass through another. The aim
/// guide takes the same hops, so it always shows the truth.
const HOP: f32 = 5.0;
const HOPS_IN_A_STEP: usize = 2;
/// How near two balls touch, as a part of their width. Below 1 lets a ball
/// squeeze through a gap that looks wide enough.
const TOUCH: f32 = 0.82;
/// Seconds to enjoy an empty board before the next one.
const REST: f32 = 1.4;

const POP_POINTS: u32 = 10;
const DROP_POINTS: u32 = 20;
const CLEAR_POINTS: u32 = 500;
const MOST_STREAK: u32 = 5;

struct Level {
    rows: usize,
    colours: usize,
    /// Shots without a pop before another row comes down.
    misses: u32,
}

const fn level(rows: usize, colours: usize, misses: u32) -> Level {
    Level {
        rows,
        colours,
        misses,
    }
}

/// Nine boards, one for each of a cat's lives.
const LEVELS: [Level; 9] = [
    level(4, 3, 8),
    level(5, 3, 7),
    level(5, 4, 7),
    level(6, 4, 7),
    level(5, 5, 7),
    level(6, 5, 6),
    level(7, 5, 6),
    level(6, 6, 6),
    level(7, 6, 6),
];
pub const BOARDS: usize = LEVELS.len();

type Place = (usize, usize);

/// Rows of balls, every other one half a ball to the right and one shorter.
#[derive(Clone)]
pub struct Board {
    cells: [[Option<usize>; COLUMNS]; ROWS],
    /// Whether the top row is a shifted one. Flips as each new row pushes the
    /// others down, so that every row keeps its place from side to side.
    shifted: bool,
}

/// What a ball does where it settles.
struct Outcome {
    /// The balls that match, or none when there are fewer than three.
    popped: Vec<Place>,
    /// Balls that nothing holds up any more.
    dropped: Vec<(Place, usize)>,
    /// How many match, itself included.
    matching: usize,
}

impl Board {
    fn empty() -> Board {
        Board {
            cells: [[None; COLUMNS]; ROWS],
            shifted: false,
        }
    }

    fn is_shifted(&self, row: usize) -> bool {
        row.is_multiple_of(2) == self.shifted
    }

    fn row_length(&self, row: usize) -> usize {
        COLUMNS - usize::from(self.is_shifted(row))
    }

    fn middle(&self, (row, column): Place) -> Vec2 {
        let shift = if self.is_shifted(row) { R } else { 0.0 };
        vec2(
            LEFT + R + shift + column as f32 * 2.0 * R,
            TOP + R + row as f32 * ROW_HEIGHT,
        )
    }

    fn places(&self) -> impl Iterator<Item = Place> + '_ {
        (0..ROWS).flat_map(|row| (0..self.row_length(row)).map(move |column| (row, column)))
    }

    fn get(&self, (row, column): Place) -> Option<usize> {
        self.cells[row][column]
    }

    /// Every ball: its middle and its colour.
    pub fn balls(&self) -> impl Iterator<Item = (Vec2, usize)> + '_ {
        self.places()
            .filter_map(|place| Some((self.middle(place), self.get(place)?)))
    }

    fn neighbours(&self, (row, column): Place) -> impl Iterator<Item = Place> + '_ {
        // Columns to the lower left and right in the rows above and below.
        let near = usize::from(self.is_shifted(row));
        [
            (Some(row), column.checked_sub(1)),
            (Some(row), Some(column + 1)),
            (row.checked_sub(1), (column + near).checked_sub(1)),
            (row.checked_sub(1), Some(column + near)),
            (Some(row + 1), (column + near).checked_sub(1)),
            (Some(row + 1), Some(column + near)),
        ]
        .into_iter()
        .filter_map(|(row, column)| Some((row?, column?)))
        .filter(|&(row, column)| row < ROWS && column < self.row_length(row))
    }

    /// Every place joined to `starts` through places that `pass`.
    fn joined(&self, starts: Vec<Place>, pass: impl Fn(Place) -> bool) -> Vec<Place> {
        let mut found = starts;
        found.retain(|place| pass(*place));
        let mut next = 0;
        while let Some(place) = found.get(next).copied() {
            next += 1;
            for near in self.neighbours(place) {
                if pass(near) && !found.contains(&near) {
                    found.push(near);
                }
            }
        }
        found
    }

    /// Puts a ball in an empty place and takes out all that pops or drops.
    fn put(&mut self, place: Place, colour: usize) -> Outcome {
        self.cells[place.0][place.1] = Some(colour);
        let mut popped = self.joined(vec![place], |near| self.get(near) == Some(colour));
        let matching = popped.len();
        if matching < 3 {
            popped.clear();
        }
        self.remove(&popped);
        let loose = self.loose();
        let dropped = loose
            .iter()
            .filter_map(|place| Some((*place, self.get(*place)?)))
            .collect();
        self.remove(&loose);
        Outcome {
            popped,
            dropped,
            matching,
        }
    }

    fn remove(&mut self, places: &[Place]) {
        for &(row, column) in places {
            self.cells[row][column] = None;
        }
    }

    /// Balls with nothing between them and the top to hold on to.
    fn loose(&self) -> Vec<Place> {
        let top = (0..self.row_length(0)).map(|column| (0, column)).collect();
        let held = self.joined(top, |place| self.get(place).is_some());
        self.places()
            .filter(|place| self.get(*place).is_some() && !held.contains(place))
            .collect()
    }

    fn colours(&self) -> Vec<usize> {
        let mut colours: Vec<usize> = self.balls().map(|(_, colour)| colour).collect();
        colours.sort_unstable();
        colours.dedup();
        colours
    }

    fn lowest(&self) -> usize {
        let filled = self.places().filter(|place| self.get(*place).is_some());
        filled.map(|(row, _)| row).max().unwrap_or(0)
    }

    /// Whether a flying ball at this point has met the top or another ball.
    fn stops(&self, at: Vec2) -> bool {
        if at.y <= TOP + R {
            return true;
        }
        // Only the rows beside it can be near enough to touch.
        let above = ((at.y - TOP - R) / ROW_HEIGHT) as usize;
        (above.saturating_sub(1)..(above + 3).min(ROWS)).any(|row| {
            (0..self.row_length(row)).any(|column| {
                let place = (row, column);
                self.get(place).is_some() && self.middle(place).distance(at) < 2.0 * R * TOUCH
            })
        })
    }

    /// The nearest empty place that has something to hold on to.
    fn settle(&self, at: Vec2) -> Option<Place> {
        let distance = |place: &Place| self.middle(*place).distance(at);
        self.places()
            .filter(|place| self.get(*place).is_none())
            .filter(|place| {
                place.0 == 0 || self.neighbours(*place).any(|near| self.get(near).is_some())
            })
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

/// A ball on its way.
#[derive(Clone, Copy)]
pub struct Flight {
    pub at: Vec2,
    way: Vec2,
}

impl Flight {
    fn new(angle: f32) -> Flight {
        Flight {
            at: PAW,
            way: vec2(angle.sin(), -angle.cos()),
        }
    }

    /// Moves a little, turning back at the sides. Returns whether it bounced.
    fn hop(&mut self) -> bool {
        self.at += self.way * HOP;
        let inside = self.at.x.clamp(LEFT + R, RIGHT - R);
        let bounced = inside != self.at.x;
        if bounced {
            self.at.x = 2.0 * inside - self.at.x;
            self.way.x = -self.way.x;
        }
        bounced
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
    /// One of a matching group, `nth` in order from where the ball settled.
    Pop {
        at: Vec2,
        colour: usize,
        nth: usize,
    },
    Drop {
        at: Vec2,
        colour: usize,
    },
    /// Points for a shot, after its pops and drops.
    Scored {
        at: Vec2,
        points: u32,
    },
    /// Another row pushed the rest down.
    Row,
    Clear,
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
    misses: u32,
    /// Shots in a row that popped something.
    pub streak: u32,
    /// Seconds until the next board, while an empty one is enjoyed.
    rest: f32,
    pub score: u32,
    pub events: Vec<Event>,
}

/// The angle that aims at a point. Below the paw, it stays as wide as it can.
pub fn angle_to(point: Vec2) -> f32 {
    let way = point - PAW;
    way.x.atan2((-way.y).max(1.0)).clamp(-WIDEST, WIDEST)
}

impl Sim {
    pub fn new(seed: u64) -> Sim {
        let rng = RandGenerator::new();
        rng.srand(seed);
        let mut sim = Sim {
            rng,
            board: Board::empty(),
            number: 0,
            angle: 0.0,
            turning: 0.0,
            loaded: 0,
            next: 0,
            flying: None,
            misses: 0,
            streak: 0,
            rest: 0.0,
            score: 0,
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

    /// Whether a ball can be fired now.
    pub fn ready(&self) -> bool {
        self.flying.is_none() && self.rest <= 0.0 && !self.over()
    }

    /// Shots left without a pop before another row comes down.
    pub fn patience(&self) -> u32 {
        self.level().misses - self.misses
    }

    fn level(&self) -> &'static Level {
        &LEVELS[self.number.min(BOARDS - 1)]
    }

    fn chance(&self, below: usize) -> usize {
        self.rng.gen_range(0, below as u32) as usize
    }

    /// Fills a new board, the same on both sides and with colours in clumps.
    fn lay_out(&mut self) {
        let Level { rows, colours, .. } = *self.level();
        self.board = Board::empty();
        self.misses = 0;
        for row in 0..rows {
            let length = self.board.row_length(row);
            for column in 0..length.div_ceil(2) {
                let colour = self.clump((row, column), colours);
                self.board.cells[row][column] = Some(colour);
                self.board.cells[row][length - 1 - column] = Some(colour);
            }
        }
        self.loaded = self.deal();
        self.next = self.deal();
    }

    /// Often the colour of a ball beside this place, otherwise any of the first
    /// `colours`.
    fn clump(&self, place: Place, colours: usize) -> usize {
        let near: Vec<usize> = self
            .board
            .neighbours(place)
            .filter_map(|near| self.board.get(near))
            .collect();
        if !near.is_empty() && self.chance(100) < 45 {
            near[self.chance(near.len())]
        } else {
            self.chance(colours)
        }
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
        if input.fire && self.ready() {
            self.flying = Some((Flight::new(self.angle), self.loaded));
            self.loaded = self.next;
            self.next = self.deal();
            self.events.push(Event::Fire);
        }
        self.fly();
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
                self.events.push(Event::Bounce);
            }
            if self.board.stops(flight.at) {
                self.flying = None;
                self.land(flight.at, colour);
                return;
            }
        }
        self.flying = Some((flight, colour));
    }

    /// Where a ball fired at this angle flies, and where it settles.
    pub fn path(&self, angle: f32) -> (Vec<Vec2>, Option<Vec2>) {
        let (path, place) = self.trace(angle);
        (path, place.map(|place| self.board.middle(place)))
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
            self.misses += 1;
            self.events.push(Event::Stick { at });
            if self.patience() == 0 {
                self.misses = 0;
                self.add_row();
            }
        } else {
            self.pop(at, colour, &outcome);
        }

        if self.board.balls().next().is_none() {
            self.score += CLEAR_POINTS;
            self.rest = REST;
            self.events.push(Event::Clear);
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

    fn pop(&mut self, at: Vec2, colour: usize, outcome: &Outcome) {
        self.streak = (self.streak + 1).min(MOST_STREAK);
        for (nth, place) in outcome.popped.iter().enumerate() {
            let at = self.board.middle(*place);
            self.events.push(Event::Pop { at, colour, nth });
        }
        for &(place, colour) in &outcome.dropped {
            let at = self.board.middle(place);
            self.events.push(Event::Drop { at, colour });
        }
        let points = (outcome.popped.len() as u32 * POP_POINTS
            + outcome.dropped.len() as u32 * DROP_POINTS)
            * self.streak;
        self.score += points;
        self.events.push(Event::Scored { at, points });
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
                Some(colour) if self.chance(100) < 45 => colour,
                _ => colours[self.chance(colours.len())],
            };
            self.board.cells[0][column] = Some(colour);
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
    use super::*;

    /// A game with only these balls, from the top left. A dot is a gap.
    fn game(rows: &[&str]) -> Sim {
        let mut sim = Sim::new(1);
        sim.board = Board::empty();
        for (row, line) in rows.iter().enumerate() {
            for (column, letter) in line.chars().enumerate() {
                sim.board.cells[row][column] = letter.to_digit(10).map(|colour| colour as usize);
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
        assert_eq!((sim.score, sim.streak, count(&sim)), (50, 1, 1));
        sim.board = game(&["....11.11...0"]).board;
        sim.loaded = 1;
        shoot(&mut sim, Input::default());
        assert_eq!((sim.score, sim.streak), (150, 2));
    }

    #[test]
    fn the_guide_shows_where_the_ball_settles() {
        for seed in 0..20 {
            for i in -30..=30 {
                let mut sim = Sim::new(seed);
                let angle = i as f32 / 30.0 * 2.0;
                sim.step(Input {
                    aim: Some(angle),
                    ..Input::default()
                });
                let (_, shown) = sim.path(sim.angle);
                shoot(&mut sim, Input::default());
                let settled = sim.events.iter().find_map(|event| match event {
                    Event::Stick { at } | Event::Pop { at, nth: 0, .. } => Some(*at),
                    _ => None,
                });
                assert_eq!(shown, settled, "level {seed}, angle {angle}");
            }
        }
    }

    #[test]
    fn too_many_misses_bring_a_row_and_keep_the_rest_in_line() {
        let mut sim = game(&["0............"]);
        sim.misses = sim.level().misses - 1;
        sim.loaded = 1;
        let before = sim.board.middle((0, 0));
        shoot(&mut sim, Input::default());
        assert!(sim.events.contains(&Event::Row));
        assert_eq!(sim.board.middle((1, 0)).x, before.x);
        assert_eq!(count(&sim), 12 + 2);
        assert!(sim.board.loose().is_empty());
        assert_eq!(sim.patience(), sim.level().misses);
    }

    #[test]
    fn missing_every_time_ends_the_game() {
        let mut sim = Sim::new(3);
        for _ in 0..500 {
            shoot(&mut sim, Input::default());
        }
        assert!(sim.over() && !sim.won());
        let score = sim.score;
        shoot(&mut sim, Input::default());
        assert_eq!(sim.score, score);
    }

    #[test]
    fn swapping_changes_the_two_waiting_balls() {
        let mut sim = Sim::new(1);
        (sim.loaded, sim.next) = (0, 1);
        sim.step(Input {
            swap: true,
            ..Input::default()
        });
        assert_eq!((sim.loaded, sim.next), (1, 0));
    }

    /// Plays whole games with an unsteady paw, `wobble` radians off at most.
    fn wins(wobble: f32) -> usize {
        let play = |seed| {
            let mut sim = Sim::new(seed);
            let rng = RandGenerator::new();
            rng.srand(seed);
            let mut shots = 0;
            while !sim.over() {
                let mut input = sim.autopilot();
                if input.fire {
                    shots += 1;
                    assert!(shots < 2000, "game {seed} never ends");
                    let colours = sim.board.colours();
                    assert!(colours.contains(&sim.loaded) && colours.contains(&sim.next));
                }
                input.aim = input.aim.map(|aim| aim + rng.gen_range(-wobble, wobble));
                sim.step(input);
            }
            println!(
                "game {seed}: board {}, {shots} shots, {}",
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
    fn every_board_can_be_cleared() {
        assert_eq!(wins(0.0001), GAMES as usize);
    }

    #[test]
    fn an_unsteady_paw_still_wins_often() {
        let won = wins(0.03);
        assert!(won >= GAMES as usize / 2, "won only {won} of {GAMES}");
    }
}
