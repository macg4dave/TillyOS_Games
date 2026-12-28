//! The rules of Cable Tangle: no drawing, no clock, seeded randomness.
//!
//! Levels grow like the puzzles in tkuestner's rs-netwalk. The queue of tiles,
//! and how power finds its way through them, are adapted from Daniel Stocks's
//! Pipeline Panic (both MIT, see CREDITS.md).

use kit::{STEP, Start};
use macroquad::rand::RandGenerator;
use std::collections::VecDeque;

pub const COLUMNS: usize = 9;
pub const ROWS: usize = 7;

/// Row, then column.
pub type Place = (usize, usize);

/// Sides of a square, clockwise. A side is also the number of its bit in
/// [`Tile::links`], so turning a tile only moves its bits along.
pub type Side = usize;
pub const RIGHT: Side = 0;
pub const DOWN: Side = 1;
pub const LEFT: Side = 2;
pub const UP: Side = 3;
const SIDES: [Side; 4] = [RIGHT, DOWN, LEFT, UP];

pub fn opposite(side: Side) -> Side {
    (side + 2) % 4
}

/// How many tiles wait to be placed, with the one in hand.
pub const QUEUE: usize = 4;
pub const FUSES: u32 = 3;
/// The socket and Ruby's PC are at least this many squares apart.
const APART: usize = 6;
/// The longest cable a level is built around. Players may make longer ones.
const LONGEST: usize = 16;
/// Seconds for each tile once the player has pressed the switch.
const FAST: f32 = 0.12;
/// Seconds to look at what happened before carrying on.
const REST: f32 = 1.8;
/// Seconds left when the cat clock begins to tick aloud.
const HURRY: f32 = 5.0;
/// For each time the cable crosses itself.
const CROSS_POINTS: u32 = 50;
/// Fish on each board, a little off the shortest way.
const TREATS: usize = 2;
const TREAT_POINTS: u32 = 100;
/// Seconds added by placing a new tile, and by the alarm clock.
const TILE_SECONDS: u8 = 1;
const ALARM_SECONDS: u8 = 10;

struct Level {
    /// Seconds until the power comes on.
    seconds: f32,
    /// Seconds the power takes to pass through one tile.
    flow: f32,
    blocks: usize,
    /// Tiles that are screwed down from the start.
    given: usize,
}

const fn level(seconds: f32, flow: f32, blocks: usize, given: usize) -> Level {
    Level {
        seconds,
        flow,
        blocks,
        given,
    }
}

/// Nine boards, one for each of a cat's lives, each a little harder.
const LEVELS: [Level; 9] = [
    level(45.0, 1.6, 4, 5),
    level(43.0, 1.5, 5, 5),
    level(41.0, 1.4, 7, 4),
    level(39.0, 1.3, 8, 4),
    level(37.0, 1.2, 10, 4),
    level(35.0, 1.1, 11, 3),
    level(33.0, 1.0, 12, 3),
    level(31.0, 0.9, 13, 2),
    level(29.0, 0.8, 14, 2),
];
pub const BOARDS: usize = LEVELS.len();

/// What the `nth` tile on the way is worth: more, the longer the cable.
fn worth(nth: usize) -> u32 {
    10 * (1 + nth.saturating_sub(1) as u32 / 5)
}

/// A piece of cable: straight, a corner, or two that cross.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tile {
    /// One bit for each side that the cable reaches.
    links: u8,
    /// Screwed down: it can be neither turned nor taken away. It always fits
    /// the sure route as it is, so it never makes a board impossible.
    pub fixed: bool,
    /// Not placed yet. Each tile adds time once, however often it is moved.
    fresh: bool,
}

impl Tile {
    fn joining(a: Side, b: Side) -> Tile {
        Tile {
            links: 1 << a | 1 << b,
            fixed: false,
            fresh: true,
        }
    }

    const CROSS: Tile = Tile {
        links: 0b1111,
        fixed: false,
        fresh: true,
    };

    pub fn has(self, side: Side) -> bool {
        self.links >> side & 1 == 1
    }

    fn turned(self, quarters: usize) -> Tile {
        let links = self.links << (quarters % 4);
        Tile {
            links: (links | links >> 4) & 0b1111,
            ..self
        }
    }

    /// Where a cable that comes in on one side goes out.
    fn way_out(self, from: Side) -> Option<Side> {
        if !self.has(from) {
            None
        } else if self.has(opposite(from)) {
            Some(opposite(from))
        } else {
            SIDES
                .into_iter()
                .find(|side| *side != from && self.has(*side))
        }
    }

    /// The pieces of cable on it, each from one side to another.
    pub fn runs(self) -> impl Iterator<Item = (Side, Side)> {
        SIDES.into_iter().filter_map(move |from| {
            let to = self.way_out(from)?;
            (from < to).then_some((from, to))
        })
    }

    /// Whether some way of turning it joins these sides.
    fn can_join(self, a: Side, b: Side) -> bool {
        (0..4).any(|quarters| self.turned(quarters).way_out(a) == Some(b))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    /// Something in the way. The number says what it looks like.
    Block(usize),
    Tile(Tile),
    Socket,
    Pc,
}

/// One square that the cable passes. The ends have only one side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Leg {
    pub place: Place,
    pub from: Option<Side>,
    pub to: Option<Side>,
}

/// The cable from the socket to wherever it stops.
pub struct Cable {
    pub legs: Vec<Leg>,
    /// What each leg is worth: nothing for the socket and the PC.
    points: Vec<u32>,
    /// Whether it ends at the PC.
    pub arrives: bool,
}

impl Cable {
    /// Whether an earlier part of the cable crosses this leg.
    fn crosses(&self, leg: usize) -> bool {
        let place = self.legs[leg].place;
        self.legs[..leg].iter().any(|other| other.place == place)
    }

    /// How many tiles long it is, and what that is worth.
    pub fn length(&self) -> (usize, u32) {
        let tiles = self.legs.len() - 1 - usize::from(self.arrives);
        (tiles, self.points.iter().sum())
    }
}

/// The square next to this one, if there is one.
fn beside((row, column): Place, side: Side) -> Option<Place> {
    let (row, column) = match side {
        RIGHT => (row, column + 1),
        DOWN => (row + 1, column),
        LEFT => (row, column.checked_sub(1)?),
        _ => (row.checked_sub(1)?, column),
    };
    (row < ROWS && column < COLUMNS).then_some((row, column))
}

fn places() -> impl Iterator<Item = Place> {
    (0..ROWS).flat_map(|row| (0..COLUMNS).map(move |column| (row, column)))
}

pub struct Board {
    cells: [[Cell; COLUMNS]; ROWS],
    /// Fish that earn points when the power reaches them.
    pub treats: Vec<Place>,
    /// An alarm clock that adds time when the cable reaches it.
    pub alarm: Option<Place>,
    /// One way from the socket to the PC, past the treats and the alarm clock,
    /// that is sure to work.
    route: Vec<Leg>,
}

fn chance(rng: &RandGenerator, below: usize) -> usize {
    rng.gen_range(0, below as u32) as usize
}

fn shuffle<T>(rng: &RandGenerator, items: &mut [T]) {
    for last in (1..items.len()).rev() {
        items.swap(last, chance(rng, last + 1));
    }
}

/// Grows a tree from `root` until it fills the board. Gives the side of each
/// square that leads back towards the root.
fn grow(rng: &RandGenerator, root: Place) -> [[Option<Side>; COLUMNS]; ROWS] {
    let mut back = [[None; COLUMNS]; ROWS];
    let mut links = [[0_u8; COLUMNS]; ROWS];
    let mut grown = vec![root];
    loop {
        let mut buds = Vec::new();
        for &(row, column) in &grown {
            for side in SIDES {
                let Some(next) = beside((row, column), side) else {
                    continue;
                };
                if next == root || back[next.0][next.1].is_some() {
                    continue;
                }
                // Mostly corners, as branches make for short, dull ways.
                let links = links[row][column] | 1 << side;
                let weight = match links.count_ones() {
                    2 if links == 0b0101 || links == 0b1010 => 3,
                    2 => 4,
                    _ => 1,
                };
                buds.push(((row, column), next, side, weight));
            }
        }
        let total: usize = buds.iter().map(|bud| bud.3).sum();
        if total == 0 {
            return back;
        }
        let mut pick = chance(rng, total);
        for (from, next, side, weight) in buds {
            if pick < weight {
                links[from.0][from.1] |= 1 << side;
                links[next.0][next.1] |= 1 << opposite(side);
                back[next.0][next.1] = Some(opposite(side));
                grown.push(next);
                break;
            }
            pick -= weight;
        }
    }
}

/// The cable that passes through these squares, one after another.
fn legs_along(path: &[Place]) -> Vec<Leg> {
    let towards = |from: Place, to: Option<&Place>| {
        let to = *to?;
        SIDES
            .into_iter()
            .find(|side| beside(from, *side) == Some(to))
    };
    let legs = path.iter().enumerate().map(|(i, &place)| Leg {
        place,
        from: towards(place, i.checked_sub(1).and_then(|last| path.get(last))),
        to: towards(place, path.get(i + 1)),
    });
    legs.collect()
}

/// Puts treats beside the path and bends it out to reach them, two squares
/// each. Gives the treats, and the squares that must stay free for all this.
fn tempt(rng: &RandGenerator, path: &mut Vec<Place>) -> (Vec<Place>, Vec<Place>) {
    let (mut treats, mut free) = (Vec::new(), Vec::new());
    for _ in 0..TREATS {
        let mut bends = Vec::new();
        // Neither end can move.
        for i in 1..path.len() - 2 {
            let (a, b) = (path[i], path[i + 1]);
            if free.contains(&a) || free.contains(&b) {
                continue;
            }
            for side in SIDES {
                if let (Some(c), Some(d)) = (beside(a, side), beside(b, side))
                    && !path.contains(&c)
                    && !path.contains(&d)
                {
                    bends.push((i, [a, c, d, b]));
                }
            }
        }
        if bends.is_empty() {
            break;
        }
        let (i, bend) = bends.swap_remove(chance(rng, bends.len()));
        path.splice(i..i + 2, bend);
        treats.push(bend[1 + chance(rng, 2)]);
        free.extend(bend);
    }
    (treats, free)
}

impl Board {
    fn new(rng: &RandGenerator, level: &Level) -> Board {
        let socket = (chance(rng, ROWS), chance(rng, 2));
        let back = grow(rng, socket);
        // From each square, the way there from the socket.
        let way = |mut place: Place| {
            let mut path = vec![place];
            while let Some(next) = back[place.0][place.1].and_then(|side| beside(place, side)) {
                path.push(next);
                place = next;
            }
            path.reverse();
            path
        };
        let mut paths: Vec<Vec<Place>> = places()
            .filter(|place| place.0.abs_diff(socket.0) + place.1.abs_diff(socket.1) >= APART)
            .map(way)
            .collect();
        paths.sort_by_key(Vec::len);
        // The tiles, and an end each for the socket and the PC.
        let short = paths.partition_point(|path| path.len() <= LONGEST + 2);
        let mut path = paths.swap_remove(chance(rng, short.max(1)));
        let (treats, free_to_turn) = tempt(rng, &mut path);
        if treats.is_empty() {
            // Rarely, the path winds too tightly to have room for any.
            return Board::new(rng, level);
        }
        let route = legs_along(&path);

        let mut cells = [[Cell::Empty; COLUMNS]; ROWS];
        let mut tiles = Vec::new();
        for leg in &route {
            let (row, column) = leg.place;
            cells[row][column] = match (leg.from, leg.to) {
                (None, _) => Cell::Socket,
                (_, None) => Cell::Pc,
                (Some(from), Some(to)) => {
                    tiles.push((leg.place, Tile::joining(from, to)));
                    Cell::Empty
                }
            };
        }
        let mut free: Vec<Place> = places()
            .filter(|place| route.iter().all(|leg| leg.place != *place))
            .collect();
        shuffle(rng, &mut free);
        for (look, (row, column)) in free.into_iter().take(level.blocks).enumerate() {
            cells[row][column] = Cell::Block(look);
        }
        // Never a screwed tile where the cable has to choose between two ways.
        tiles.retain(|(place, _)| !free_to_turn.contains(place));
        // The alarm clock comes early on, while more time is still of use.
        let half = &route[..route.len() / 2];
        let early = tiles.partition_point(|(place, _)| half.iter().any(|leg| leg.place == *place));
        if early == 0 || tiles.len() < 2 {
            // No room for it, or for a screwed tile as well.
            return Board::new(rng, level);
        }
        let alarm = Some(tiles.remove(chance(rng, early)).0);
        shuffle(rng, &mut tiles);
        for ((row, column), tile) in tiles.into_iter().take(level.given) {
            cells[row][column] = Cell::Tile(Tile {
                fixed: true,
                ..tile
            });
        }
        Board {
            cells,
            route,
            treats,
            alarm,
        }
    }

    pub fn cells(&self) -> impl Iterator<Item = (Place, Cell)> + '_ {
        places().map(|place| (place, self.get(place)))
    }

    pub fn get(&self, (row, column): Place) -> Cell {
        self.cells[row][column]
    }

    fn set(&mut self, (row, column): Place, cell: Cell) {
        self.cells[row][column] = cell;
    }

    /// The socket and the PC, with the side where the cable joins each.
    pub fn ends(&self) -> [Leg; 2] {
        [self.route[0], self.route[self.route.len() - 1]]
    }

    /// Follows the cable from the socket. It cannot go round for ever: a way
    /// through a tile has only one way in, and nothing leads into the socket.
    pub fn cable(&self) -> Cable {
        let [socket, pc] = self.ends();
        let mut legs = vec![socket];
        let mut last = socket;
        while let Some(out) = last.to {
            let Some(place) = beside(last.place, out) else {
                break;
            };
            let from = opposite(out);
            let to = match self.get(place) {
                Cell::Tile(tile) => tile.way_out(from),
                _ => None,
            };
            if to.is_none() && (place, Some(from)) != (pc.place, pc.from) {
                break;
            }
            last = Leg {
                place,
                from: Some(from),
                to,
            };
            legs.push(last);
        }
        let mut cable = Cable {
            points: Vec::new(),
            arrives: last.place == pc.place,
            legs,
        };
        let points = (0..cable.legs.len()).map(|i| {
            let Leg { place, from, to } = cable.legs[i];
            if from.is_none() || to.is_none() {
                0
            } else if cable.crosses(i) {
                worth(i) + CROSS_POINTS
            } else if self.treats.contains(&place) {
                worth(i) + TREAT_POINTS
            } else {
                worth(i)
            }
        });
        cable.points = points.collect();
        cable
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Moves the cursor straight to a square.
    pub point: Option<Place>,
    /// Moves the cursor by one square.
    pub go: Option<Side>,
    /// Places a tile, turns one, or presses the switch on the socket.
    pub press: bool,
    /// Takes a tile back, or on an empty square swaps the next two.
    pub lift: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Move,
    Put(Place),
    Turn(Place),
    /// Time added to the clock.
    Time {
        place: Place,
        seconds: u8,
    },
    Lift(Place),
    Swap,
    /// Nothing can be done here.
    Refuse,
    /// The cable has just reached the PC.
    Joined,
    Tick,
    PowerOn,
    Powered {
        place: Place,
        points: u32,
        nth: usize,
        crossing: bool,
        treat: bool,
    },
    /// The cable stopped short, just after this square.
    Blown(Place),
    Lit {
        place: Place,
        points: u32,
    },
    NextBoard,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// Seconds until the power comes on.
    Building(f32),
    /// The power is on: whether it hurries.
    Live { fast: bool },
    /// Seconds to rest, and whether the PC is on.
    Resting { left: f32, lit: bool },
}

pub struct Sim {
    rng: RandGenerator,
    pub board: Board,
    /// Boards cleared so far.
    pub number: usize,
    pub cursor: Place,
    /// Tiles to place, the one in hand first.
    pub queue: VecDeque<Tile>,
    /// Tiles still to be dealt. A fresh lot has some of each kind, so the one
    /// that is needed always comes before long.
    bag: Vec<Tile>,
    stage: Stage,
    /// Legs of the cable that the power has passed, and part of the next.
    pub power: f32,
    /// Points on this board, which count only once the PC is on.
    pub won_here: u32,
    pub fuses: u32,
    pub score: u32,
    /// Whether the clock stands still.
    pub relaxed: bool,
    pub events: Vec<Event>,
}

impl Sim {
    pub fn new(start: Start) -> Sim {
        let rng = RandGenerator::new();
        rng.srand(start.seed);
        let board = Board::new(&rng, &LEVELS[start.board.min(BOARDS - 1)]);
        let mut sim = Sim {
            rng,
            board,
            number: start.board,
            cursor: (0, 0),
            queue: VecDeque::new(),
            bag: Vec::new(),
            stage: Stage::Building(0.0),
            power: 0.0,
            won_here: 0,
            fuses: FUSES,
            score: start.score,
            relaxed: start.relaxed,
            events: Vec::new(),
        };
        sim.begin();
        sim.deal();
        sim
    }

    fn level(&self) -> &'static Level {
        &LEVELS[self.number.min(BOARDS - 1)]
    }

    /// Winds the clock and starts at the socket.
    fn begin(&mut self) {
        self.stage = Stage::Building(self.level().seconds);
        self.power = 0.0;
        self.won_here = 0;
        self.cursor = self.board.route[1].place;
        if self.relaxed {
            self.board.alarm = None;
        }
    }

    fn deal(&mut self) {
        while self.queue.len() < QUEUE {
            if self.bag.is_empty() {
                let straight = Tile::joining(LEFT, RIGHT);
                let corner = Tile::joining(UP, RIGHT);
                self.bag.extend([straight; 3]);
                self.bag.extend([corner; 4]);
                self.bag.push(Tile::CROSS);
                shuffle(&self.rng, &mut self.bag);
            }
            if let Some(tile) = self.bag.pop() {
                let quarters = chance(&self.rng, 4);
                self.queue.push_back(tile.turned(quarters));
            }
        }
    }

    pub fn won(&self) -> bool {
        self.number >= BOARDS
    }

    pub fn over(&self) -> bool {
        self.won() || self.fuses == 0
    }

    /// Seconds until the power comes on.
    pub fn clock(&self) -> f32 {
        match self.stage {
            Stage::Building(left) => left,
            _ => 0.0,
        }
    }

    /// The share of the starting time that is left: 1 when it is more.
    pub fn time_left(&self) -> f32 {
        (self.clock() / self.level().seconds).min(1.0)
    }

    pub fn hurry(&self) -> bool {
        self.clock() <= HURRY
    }

    /// Whether the power is on, or was when the fuse blew.
    pub fn live(&self) -> bool {
        !matches!(self.stage, Stage::Building(_))
    }

    /// Whether the player has pressed the switch.
    pub fn fast(&self) -> bool {
        self.stage == Stage::Live { fast: true }
    }

    /// Whether the PC is on.
    pub fn lit(&self) -> bool {
        matches!(self.stage, Stage::Resting { lit: true, .. })
    }

    pub fn resting(&self) -> bool {
        matches!(self.stage, Stage::Resting { .. })
    }

    /// Whether the power has got to a square, which then stays as it is.
    pub fn powered(&self, place: Place) -> bool {
        let legs = self.board.cable().legs;
        let reached = self.power as usize + 1;
        self.live() && legs.iter().take(reached).any(|leg| leg.place == place)
    }

    pub fn step(&mut self, input: Input) {
        if self.over() {
            return;
        }
        if let Stage::Resting { left, lit } = &mut self.stage {
            *left -= STEP;
            if *left <= 0.0 {
                let lit = *lit;
                self.carry_on(lit);
            }
            return;
        }
        let before = self.cursor;
        if let Some(place) = input.go.and_then(|side| beside(self.cursor, side)) {
            self.cursor = place;
        }
        self.cursor = input.point.unwrap_or(self.cursor);
        if self.cursor != before {
            self.events.push(Event::Move);
        }
        if input.press || input.lift {
            let joined = self.board.cable().arrives;
            let event = if input.press {
                self.press()
            } else {
                self.lift()
            };
            self.events.push(event);
            let cable = self.board.cable();
            let reached = |place: &Place| cable.legs.iter().any(|leg| leg.place == *place);
            if let Some(place) = self.board.alarm.filter(reached)
                && !self.live()
            {
                self.board.alarm = None;
                self.add_time(place, ALARM_SECONDS);
            }
            if !joined && cable.arrives {
                self.events.push(Event::Joined);
            }
        }
        match self.stage {
            Stage::Building(left) => self.tick(left),
            Stage::Live { fast } => self.flow(if fast { FAST } else { self.level().flow }),
            Stage::Resting { .. } => {}
        }
    }

    /// Adds to the clock, unless the power is already on.
    fn add_time(&mut self, place: Place, seconds: u8) {
        if let Stage::Building(left) = &mut self.stage
            && !self.relaxed
        {
            *left += f32::from(seconds);
            self.events.push(Event::Time { place, seconds });
        }
    }

    fn press(&mut self) -> Event {
        let place = self.cursor;
        match self.board.get(place) {
            Cell::Empty => {
                let Some(tile) = self.queue.pop_front() else {
                    return Event::Refuse;
                };
                let placed = Tile {
                    fresh: false,
                    ..tile
                };
                self.board.set(place, Cell::Tile(placed));
                self.deal();
                if tile.fresh {
                    self.add_time(place, TILE_SECONDS);
                }
                Event::Put(place)
            }
            Cell::Tile(tile) if !tile.fixed && !self.powered(place) => {
                self.board.set(place, Cell::Tile(tile.turned(1)));
                Event::Turn(place)
            }
            // The switch, which only helps once the cable is finished.
            Cell::Socket if self.board.cable().arrives => {
                self.stage = Stage::Live { fast: true };
                Event::PowerOn
            }
            _ => Event::Refuse,
        }
    }

    fn lift(&mut self) -> Event {
        let place = self.cursor;
        match self.board.get(place) {
            Cell::Tile(tile) if !tile.fixed && !self.powered(place) => {
                self.board.set(place, Cell::Empty);
                self.queue.push_front(tile);
                Event::Lift(place)
            }
            Cell::Empty => {
                self.queue.swap(0, 1);
                Event::Swap
            }
            _ => Event::Refuse,
        }
    }

    fn tick(&mut self, before: f32) {
        if self.relaxed {
            return;
        }
        let left = before - STEP;
        self.stage = if left > 0.0 {
            Stage::Building(left)
        } else {
            self.events.push(Event::PowerOn);
            Stage::Live { fast: false }
        };
        if left > 0.0 && left.ceil() < before.ceil() && self.hurry() {
            self.events.push(Event::Tick);
        }
    }

    /// Moves the power along, `seconds` for each tile.
    fn flow(&mut self, seconds: f32) {
        let before = self.power as usize;
        self.power += STEP / seconds;
        let leg = self.power as usize;
        if leg == before {
            return;
        }
        let cable = self.board.cable();
        let Some(Leg { place, to, .. }) = cable.legs.get(leg).copied() else {
            // Stay at the end of the cable, for the picture.
            self.power = leg as f32 - 0.001;
            self.fuses -= 1;
            self.rest(false);
            self.events.push(Event::Blown(cable.legs[before].place));
            return;
        };
        if to.is_none() {
            self.score += self.won_here;
            self.rest(true);
            self.events.push(Event::Lit {
                place,
                points: self.won_here,
            });
            return;
        }
        let points = cable.points[leg];
        self.won_here += points;
        self.events.push(Event::Powered {
            place,
            points,
            nth: leg,
            crossing: cable.crosses(leg),
            treat: self.board.treats.contains(&place) && !cable.crosses(leg),
        });
    }

    fn rest(&mut self, lit: bool) {
        self.stage = Stage::Resting { left: REST, lit };
    }

    /// On to the next board, or another go at this one with the tiles as left.
    fn carry_on(&mut self, lit: bool) {
        if lit {
            self.number += 1;
            if self.won() {
                return;
            }
            self.board = Board::new(&self.rng, self.level());
            self.events.push(Event::NextBoard);
        }
        self.begin();
    }

    /// Does one sensible thing, for demos and tests.
    pub fn autopilot(&self) -> Input {
        let at = |place: Place| Input {
            point: Some(place),
            press: true,
            ..Input::default()
        };
        if self.over() || self.resting() {
            return Input::default();
        }
        let mut gaps = Vec::new();
        for leg in &self.board.route {
            let (Some(from), Some(to)) = (leg.from, leg.to) else {
                continue;
            };
            match self.board.get(leg.place) {
                Cell::Tile(tile) if tile.way_out(from) != Some(to) => return at(leg.place),
                Cell::Empty => gaps.push((leg.place, from, to)),
                _ => {}
            }
        }
        if gaps.is_empty() {
            return if self.fast() {
                Input::default()
            } else {
                at(self.board.route[0].place)
            };
        }
        let gap_for = |tile: Tile| gaps.iter().find(|(_, from, to)| tile.can_join(*from, *to));
        if let Some((place, ..)) = gap_for(self.queue[0]) {
            return at(*place);
        }
        if gap_for(self.queue[1]).is_some() {
            return Input {
                point: Some(gaps[0].0),
                lift: true,
                ..Input::default()
            };
        }
        // Neither will do, so put one out of the way.
        let spare = self.board.cells().find(|(place, cell)| {
            *cell == Cell::Empty && gaps.iter().all(|(gap, ..)| gap != place)
        });
        spare.map_or(Input::default(), |(place, _)| at(place))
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

    const PRESS: Input = Input {
        point: None,
        go: None,
        press: true,
        lift: false,
    };

    /// A board with the socket and PC at the ends of the top row, and `tiles`
    /// from the square after the socket.
    fn game(tiles: &[Tile]) -> Sim {
        let mut sim = Sim::new(from_seed(1));
        let end = |place, from, to| Leg { place, from, to };
        sim.board.cells = [[Cell::Empty; COLUMNS]; ROWS];
        sim.board.treats.clear();
        sim.board.alarm = None;
        sim.board.route = (0..COLUMNS)
            .map(|column| {
                let (from, to) = (column > 0, column + 1 < COLUMNS);
                end((0, column), from.then_some(LEFT), to.then_some(RIGHT))
            })
            .collect();
        sim.board.set((0, 0), Cell::Socket);
        sim.board.set((0, COLUMNS - 1), Cell::Pc);
        for (i, tile) in tiles.iter().enumerate() {
            sim.board.set((0, i + 1), Cell::Tile(*tile));
        }
        sim
    }

    fn wait(sim: &mut Sim, until: impl Fn(&Sim) -> bool) {
        let mut steps = 0;
        while !until(sim) {
            sim.step(Input::default());
            steps += 1;
            assert!(steps < 120 * 600, "waited too long");
        }
    }

    fn straight() -> Tile {
        Tile::joining(LEFT, RIGHT)
    }

    #[test]
    fn four_turns_bring_a_tile_back() {
        for tile in [straight(), Tile::joining(UP, RIGHT), Tile::CROSS] {
            assert_eq!(tile.turned(4), tile);
            assert_eq!(tile.turned(1).turned(3), tile);
        }
        assert_eq!(straight().turned(1), Tile::joining(UP, DOWN));
        assert_eq!(
            Tile::joining(UP, RIGHT).turned(1),
            Tile::joining(RIGHT, DOWN)
        );
        assert_eq!(Tile::CROSS.runs().count(), 2);
    }

    #[test]
    fn every_level_can_be_finished() {
        let rng = RandGenerator::new();
        for seed in 0..500 {
            rng.srand(seed);
            for level in &LEVELS {
                let mut board = Board::new(&rng, level);
                let blocks = board
                    .cells()
                    .filter(|(_, cell)| matches!(cell, Cell::Block(_)));
                assert_eq!(blocks.count(), level.blocks);
                assert!(!board.cable().arrives, "seed {seed} starts finished");
                assert!(!board.treats.is_empty(), "seed {seed} has no treats");
                let route = board.route.clone();
                assert!((APART + 1..=LONGEST + 2 + 2 * TREATS).contains(&route.len()));
                for leg in &route {
                    let (Some(from), Some(to)) = (leg.from, leg.to) else {
                        continue;
                    };
                    match board.get(leg.place) {
                        // Screwed down, so it has to do as it is.
                        Cell::Tile(tile) => assert_eq!(tile.way_out(from), Some(to)),
                        cell => {
                            assert_eq!(cell, Cell::Empty);
                            board.set(leg.place, Cell::Tile(Tile::joining(from, to)));
                        }
                    }
                }
                let cable = board.cable();
                assert!(cable.arrives);
                assert_eq!(cable.legs, route);
                let passed = |treat: &Place| route.iter().any(|leg| leg.place == *treat);
                assert!(board.treats.iter().chain(&board.alarm).all(passed));
                let alarm = route.iter().position(|leg| Some(leg.place) == board.alarm);
                assert!(alarm.unwrap() < route.len() / 2, "seed {seed}: too late");
            }
        }
    }

    #[test]
    fn a_screwed_tile_cannot_be_turned_or_taken() {
        let mut sim = game(&[]);
        let tile = Cell::Tile(Tile {
            fixed: true,
            ..straight()
        });
        sim.board.set((3, 3), tile);
        sim.cursor = (3, 3);
        for press in [true, false] {
            sim.events.clear();
            sim.step(Input {
                press,
                lift: !press,
                ..Input::default()
            });
            assert_eq!(sim.events, [Event::Refuse]);
            assert_eq!(sim.board.get((3, 3)), tile);
        }
    }

    #[test]
    fn screwed_tiles_never_lead_nowhere() {
        let rng = RandGenerator::new();
        for seed in 0..500 {
            rng.srand(seed);
            for level in &LEVELS {
                let board = Board::new(&rng, level);
                let mut screwed = 0;
                for (place, cell) in board.cells() {
                    let Cell::Tile(tile) = cell else { continue };
                    screwed += 1;
                    let leg = board.route.iter().find(|leg| leg.place == place).unwrap();
                    assert_eq!(tile.way_out(leg.from.unwrap()), leg.to);
                    for side in SIDES.into_iter().filter(|side| tile.has(*side)) {
                        let next = beside(place, side).map(|next| board.get(next));
                        let open = next.is_some_and(|next| !matches!(next, Cell::Block(_)));
                        assert!(open, "seed {seed}: {place:?} leads nowhere");
                    }
                }
                assert!(screwed > 0, "seed {seed} has no screwed tiles");
            }
        }
    }

    #[test]
    fn a_finished_cable_lights_the_pc_when_the_clock_runs_out() {
        let mut sim = game(&[straight(); 7]);
        let (tiles, points) = sim.board.cable().length();
        assert_eq!((tiles, points), (7, 5 * 10 + 2 * 20));
        wait(&mut sim, Sim::live);
        assert_eq!(sim.score, 0);
        wait(&mut sim, Sim::resting);
        assert!(sim.lit());
        assert_eq!((sim.score, sim.fuses), (points, FUSES));
        wait(&mut sim, |sim| sim.number == 1);
        assert_eq!(sim.power, 0.0);
    }

    #[test]
    fn a_gap_blows_a_fuse_and_scores_nothing_but_keeps_the_tiles() {
        let mut sim = game(&[straight(); 3]);
        wait(&mut sim, Sim::resting);
        assert!(!sim.lit() && sim.won_here > 0);
        assert_eq!((sim.score, sim.fuses), (0, FUSES - 1));
        wait(&mut sim, |sim| !sim.resting());
        assert_eq!((sim.number, sim.won_here), (0, 0));
        assert_eq!(sim.board.cable().length().0, 3);
    }

    #[test]
    fn longer_cables_and_crossings_score_more() {
        let mut last = 0;
        for tiles in 1..COLUMNS - 1 {
            let points = game(&vec![straight(); tiles]).board.cable().length().1;
            assert!(points > last);
            last = points;
        }
        // Right over the cross, round below it, and up through it again.
        let mut sim = game(&[straight(), straight(), Tile::joining(LEFT, DOWN)]);
        sim.board.set((1, 3), Cell::Tile(Tile::joining(UP, DOWN)));
        sim.board.set((2, 3), Cell::Tile(Tile::joining(UP, LEFT)));
        sim.board
            .set((2, 2), Cell::Tile(Tile::joining(RIGHT, LEFT)));
        sim.board.set((2, 1), Cell::Tile(Tile::joining(RIGHT, UP)));
        sim.board
            .set((1, 1), Cell::Tile(Tile::joining(DOWN, RIGHT)));
        sim.board.set((1, 2), Cell::Tile(straight()));
        let plain = sim.board.cable().length();
        assert_eq!(plain.0, 9);
        sim.board.set((1, 3), Cell::Tile(Tile::CROSS));
        let crossed = sim.board.cable().length();
        assert_eq!(crossed, (10, plain.1 + worth(10) + CROSS_POINTS));
    }

    #[test]
    fn a_treat_is_worth_a_detour() {
        let mut sim = game(&[straight(); 7]);
        let plain = sim.board.cable().length().1;
        sim.board.treats.push((0, 4));
        let points = sim.board.cable().length().1;
        assert_eq!(points, plain + TREAT_POINTS);
        wait(&mut sim, Sim::lit);
        assert_eq!(sim.score, points);
    }

    #[test]
    fn a_new_tile_adds_time_only_once() {
        let mut sim = game(&[]);
        sim.cursor = (3, 3);
        let lift = Input {
            press: false,
            lift: true,
            ..PRESS
        };
        let start = sim.clock();
        sim.step(PRESS);
        let placed = sim.clock();
        assert!((placed - start - f32::from(TILE_SECONDS)).abs() < 0.1);
        for input in [lift, PRESS, lift, PRESS] {
            sim.step(input);
        }
        assert!(sim.clock() < placed);
    }

    #[test]
    fn the_alarm_clock_adds_time_once_the_cable_reaches_it() {
        let mut sim = game(&[straight(), straight().turned(1), straight()]);
        sim.board.alarm = Some((0, 3));
        let start = sim.clock();
        // A tile on it is not enough: the cable has to get there.
        sim.cursor = (4, 4);
        sim.step(PRESS);
        assert!(sim.board.alarm.is_some());
        sim.cursor = (0, 2);
        sim.step(PRESS);
        assert_eq!(sim.board.alarm, None);
        let added = f32::from(ALARM_SECONDS + TILE_SECONDS);
        assert!((sim.clock() - start - added).abs() < 0.1);
        // Turning it away and back again adds no more.
        let before = sim.clock();
        sim.step(PRESS);
        sim.step(PRESS);
        assert!(sim.clock() < before);
    }

    #[test]
    fn the_switch_works_only_on_a_finished_cable() {
        let socket = Input {
            point: Some((0, 0)),
            ..PRESS
        };
        let mut sim = game(&[straight(); 6]);
        sim.step(socket);
        assert!(!sim.live() && sim.events.contains(&Event::Refuse));
        sim.board.set((0, 7), Cell::Tile(straight()));
        sim.step(socket);
        assert!(sim.live());
        wait(&mut sim, Sim::lit);
    }

    #[test]
    fn a_tile_can_be_placed_turned_and_taken_back() {
        let mut sim = game(&[]);
        let tile = Tile {
            fresh: false,
            ..sim.queue[0]
        };
        sim.cursor = (3, 3);
        sim.step(PRESS);
        assert_eq!(sim.board.get((3, 3)), Cell::Tile(tile));
        assert_eq!(sim.queue.len(), QUEUE);
        sim.step(PRESS);
        assert_eq!(sim.board.get((3, 3)), Cell::Tile(tile.turned(1)));
        sim.step(Input {
            press: false,
            lift: true,
            ..PRESS
        });
        assert_eq!(sim.board.get((3, 3)), Cell::Empty);
        assert_eq!(sim.queue[0], tile.turned(1));
    }

    #[test]
    fn powered_tiles_stay_put_but_the_next_ones_can_change() {
        let mut sim = game(&[straight(); 7]);
        wait(&mut sim, |sim| sim.power > 2.5);
        let turn = |place| Input {
            point: Some(place),
            ..PRESS
        };
        sim.step(turn((0, 2)));
        assert_eq!(sim.board.get((0, 2)), Cell::Tile(straight()));
        sim.step(turn((0, 3)));
        assert_eq!(sim.board.get((0, 3)), Cell::Tile(straight().turned(1)));
    }

    #[test]
    fn doing_nothing_ends_the_game() {
        let mut sim = Sim::new(from_seed(3));
        wait(&mut sim, Sim::over);
        assert_eq!((sim.score, sim.number), (0, 0));
    }

    /// Plays whole games, with `think` seconds between one touch and the next.
    fn boards_cleared(think: f32) -> f32 {
        const GAMES: u64 = 40;
        let play = |seed| {
            let mut sim = Sim::new(from_seed(seed));
            let mut thought = 0.0;
            while !sim.over() {
                thought += STEP;
                let mut input = Input::default();
                if thought >= think {
                    input = sim.autopilot();
                    thought = 0.0;
                }
                sim.step(input);
                sim.events.clear();
            }
            sim.number
        };
        (0..GAMES).map(play).sum::<usize>() as f32 / GAMES as f32
    }

    #[test]
    fn a_steady_player_can_win_and_a_slow_one_struggles() {
        let (steady, slow) = (boards_cleared(1.0), boards_cleared(2.5));
        println!("steady: {steady}, slow: {slow}");
        assert!(steady > 8.5, "a steady player cleared {steady}");
        assert!((2.0..8.0).contains(&slow), "a slow player cleared {slow}");
    }

    #[test]
    fn a_relaxed_game_waits_for_the_switch() {
        let mut sim = Sim::new(Start {
            relaxed: true,
            ..from_seed(1)
        });
        for _ in 0..(120.0 / STEP) as u32 {
            sim.step(Input::default());
        }
        assert!(!sim.live() && sim.board.alarm.is_none());
        // It can still be won, by pressing the switch on each board.
        while !sim.over() {
            let input = sim.autopilot();
            sim.step(input);
            sim.events.clear();
        }
        assert_eq!((sim.number, sim.fuses), (BOARDS, FUSES));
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
            assert_eq!(sim.clock(), level.seconds);
        }
    }
}
