//! The rules of Cable Tangle: no drawing, no clock, seeded randomness.
//!
//! The queue of tiles is adapted from Daniel Stocks's Pipeline Panic (MIT, see
//! CREDITS.md).

use super::board::{
    BOARDS, Board, Cell, LEFT, LEVELS, Leg, Level, Place, RIGHT, Side, Tile, UP, beside, chance,
    shuffle,
};
use super::wishes::{self, SPARE_POINTS, STARS, Wish};
use kit::{STEP, Start};
use macroquad::rand::RandGenerator;
use std::collections::VecDeque;

/// The tile in hand and the next one.
pub const QUEUE: usize = 2;
pub const FUSES: u32 = 3;
/// Patches to begin each go at a board with. Any left over are not kept.
pub const PATCHES: u32 = 3;
/// Seconds for each tile once the player has pressed the switch.
const FAST: f32 = 0.12;
/// Seconds to look at what happened before carrying on.
const REST: f32 = 1.8;
/// Seconds left when the cat clock begins to tick aloud.
const HURRY: f32 = 5.0;
/// Seconds added by placing a new tile, and by the alarm clock.
const TILE_SECONDS: u8 = 1;
const ALARM_SECONDS: u8 = 5;
/// Seconds left that make pressing the switch worth a badge.
const EARLY: f32 = 15.0;
/// Dusty hops to one of this many places, the nearest there are. She is a cat,
/// so she decides which.
const PERCHES: usize = 3;

#[derive(Clone, Copy, Default)]
pub struct Input {
    /// Moves the cursor straight to a square.
    pub point: Option<Place>,
    /// Moves the cursor by one square.
    pub go: Option<Side>,
    /// Places a tile for good, presses the switch on the socket, or shoos
    /// Dusty.
    pub press: bool,
    /// Quarter turns to the right, for the tile in hand.
    pub turn: usize,
    /// Uses a patch to remove a tile the player has placed. On an empty square
    /// it turns the tile in hand, so that the touchpad can do that too.
    pub patch: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Move,
    Put(Place),
    Turn,
    /// Time added to the clock.
    Time {
        place: Place,
        seconds: u8,
    },
    /// A patch has removed the tile here.
    Patched(Place),
    /// Dusty has gone to sit somewhere else.
    Hop {
        from: Place,
        to: Place,
    },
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
    /// The power has come past a gadget.
    SwitchOn(Place),
    /// The cable stopped short, just after this square.
    Blown(Place),
    Lit {
        place: Place,
        points: u32,
    },
    /// Ruby has her wish. With all the stars already, it is worth points.
    Granted {
        stars: usize,
        points: u32,
    },
    /// All the stars have gone into a fuse.
    Mended,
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
    /// Patches left. A relaxed game never runs out, or a board could be spoiled
    /// for good with no clock to end it.
    pub patches: u32,
    pub wish: Wish,
    /// Wishes kept since the last fuse was mended, up to `STARS`.
    pub stars: usize,
    /// Whether the switch was pressed on this board with time to spare.
    spare: bool,
    /// Whether a fuse has blown on this board, and with it the wish.
    pub spoiled: bool,
    pub score: u32,
    /// The score on arrival at this board, for carrying on from here later.
    arrived: u32,
    /// The longest cable powered, and the most times one has crossed itself.
    longest: usize,
    crossings: usize,
    /// Fish on the cables that lit the PC.
    fish: usize,
    /// Whether a cable has reached an alarm clock, and whether the player has
    /// pressed the switch with a lot of time left.
    woken: bool,
    early: bool,
    /// Whether this game began at the first board and no fuse has blown.
    unhurt: bool,
    /// Whether the clock stands still.
    pub relaxed: bool,
    pub events: Vec<Event>,
}

impl Sim {
    pub fn new(start: Start) -> Sim {
        let rng = RandGenerator::new();
        rng.srand(start.seed);
        let board = Board::new(&rng, &LEVELS[start.board.min(BOARDS - 1)]);
        let wish = Wish::new(&rng, &board, start.relaxed, None);
        let mut sim = Sim {
            rng,
            board,
            number: start.board.min(BOARDS - 1),
            cursor: (0, 0),
            queue: VecDeque::new(),
            bag: Vec::new(),
            stage: Stage::Building(0.0),
            power: 0.0,
            won_here: 0,
            fuses: FUSES,
            patches: PATCHES,
            wish,
            stars: 0,
            spare: false,
            spoiled: false,
            score: start.score,
            arrived: start.score,
            longest: 0,
            crossings: 0,
            fish: 0,
            woken: false,
            early: false,
            unhurt: start.board == 0,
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
        self.spare = false;
        self.patches = PATCHES;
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

    /// The board to carry on from, and the score to begin it with.
    pub fn reached(&self) -> Option<(usize, u32)> {
        (!self.won()).then_some((self.number, self.arrived))
    }

    /// Whether the player has earned a badge, by its `id`.
    pub fn earned(&self, badge: &str) -> bool {
        match badge {
            "long" => self.longest >= 20,
            "longer" => self.longest >= 30,
            "cross" => self.crossings > 0,
            "knot" => self.crossings >= 3,
            "first" => self.lit() || self.number > 0,
            "five" => self.number >= 4,
            "fish" => self.fish >= 10,
            "alarm" => self.woken,
            "early" => self.early,
            "score" => self.score >= 5_000,
            "win" => self.won(),
            "safe" => self.won() && self.unhurt,
            _ => false,
        }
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

    /// The gadgets beside the cable, and whether the power has got to each.
    pub fn gadgets(&self) -> impl Iterator<Item = (Leg, Place, bool)> {
        let cable = self.board.cable();
        let reached = self.live().then_some(self.power as usize);
        let gadgets = cable.gadgets.into_iter();
        gadgets.map(move |(leg, place)| {
            let on = reached.is_some_and(|reached| leg <= reached);
            (cable.legs[leg], place, on)
        })
    }

    /// How much of her wish the cable would keep, and how much it takes.
    pub fn towards_wish(&self) -> (usize, usize) {
        let early = if self.live() {
            self.spare
        } else {
            self.clock() >= wishes::EARLY
        };
        let cable = self.board.cable();
        self.wish.progress(&self.board, &cable, early)
    }

    /// Gives a star for a wish kept, or points once there are enough.
    fn grant(&mut self) {
        let (have, all) = self.towards_wish();
        if have < all || self.spoiled {
            return;
        }
        let points = if self.stars < STARS { 0 } else { SPARE_POINTS };
        self.score += points;
        self.stars = (self.stars + 1).min(STARS);
        let stars = self.stars;
        self.events.push(Event::Granted { stars, points });
    }

    /// Mends a blown fuse as soon as there are enough stars for it.
    fn mend(&mut self) {
        if self.stars == STARS && self.fuses < FUSES {
            self.stars = 0;
            self.fuses += 1;
            self.events.push(Event::Mended);
        }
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
        if input.press || input.patch || input.turn > 0 {
            let joined = self.board.cable().arrives;
            // In this order, so that turning and placing in one go does both.
            if input.turn > 0 {
                let event = self.turn(input.turn);
                self.events.push(event);
            }
            if input.press {
                let event = self.press();
                self.events.push(event);
            } else if input.patch {
                let event = self.patch();
                self.events.push(event);
            }
            let cable = self.board.cable();
            let reached = |place: &Place| cable.legs.iter().any(|leg| leg.place == *place);
            if let Some(place) = self.board.alarm.filter(reached)
                && !self.live()
            {
                self.board.alarm = None;
                self.woken = true;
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
                self.board.set(place, Cell::Tile(tile));
                self.deal();
                self.add_time(place, TILE_SECONDS);
                Event::Put(place)
            }
            // The switch, which only helps once, on a finished cable.
            Cell::Socket if self.board.cable().arrives && !self.fast() => {
                self.early |= self.clock() >= EARLY;
                self.spare |= self.clock() >= wishes::EARLY;
                self.stage = Stage::Live { fast: true };
                Event::PowerOn
            }
            Cell::DUSTY => self.shoo(place),
            _ => Event::Refuse,
        }
    }

    fn turn(&mut self, quarters: usize) -> Event {
        let Some(tile) = self.queue.front_mut() else {
            return Event::Refuse;
        };
        *tile = tile.turned(quarters);
        Event::Turn
    }

    /// Whether a patch would remove the tile on a square.
    fn can_patch(&self, place: Place) -> bool {
        let placed = matches!(self.board.get(place), Cell::Tile(tile) if !tile.fixed);
        placed && self.patches > 0 && !self.powered(place)
    }

    /// Sends Dusty off to another square.
    fn shoo(&mut self, from: Place) -> Event {
        let mut perches = self.board.perches(from);
        perches.truncate(PERCHES);
        if perches.is_empty() {
            // She is comfortable where she is.
            return Event::Refuse;
        }
        let to = perches[chance(&self.rng, perches.len())];
        self.board.set(from, Cell::Empty);
        self.board.set(to, Cell::DUSTY);
        Event::Hop { from, to }
    }

    fn patch(&mut self) -> Event {
        let place = self.cursor;
        if self.board.get(place) == Cell::Empty {
            return self.turn(1);
        }
        if !self.can_patch(place) {
            return Event::Refuse;
        }
        self.board.set(place, Cell::Empty);
        if !self.relaxed {
            self.patches -= 1;
        }
        Event::Patched(place)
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
            self.unhurt = false;
            self.spoiled = true;
            self.rest(false);
            self.events.push(Event::Blown(cable.legs[before].place));
            self.mend();
            return;
        };
        if to.is_none() {
            self.score += self.won_here;
            let on_cable = |fish: &&Place| cable.legs.iter().any(|leg| leg.place == **fish);
            self.fish += self.board.treats.iter().filter(on_cable).count();
            self.rest(true);
            self.events.push(Event::Lit {
                place,
                points: self.won_here,
            });
            self.grant();
            self.mend();
            return;
        }
        let points = cable.points[leg];
        self.won_here += points;
        self.longest = self.longest.max(leg);
        let crossings = (1..=leg).filter(|leg| cable.crosses(*leg)).count();
        self.crossings = self.crossings.max(crossings);
        let beside = cable.gadgets.iter().filter(|(first, _)| *first == leg);
        self.events
            .extend(beside.map(|(_, place)| Event::SwitchOn(*place)));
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
            self.arrived = self.score;
            if self.won() {
                return;
            }
            self.board = Board::new(&self.rng, self.level());
            self.spoiled = false;
            self.wish = Wish::new(&self.rng, &self.board, self.relaxed, Some(self.wish));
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
                Cell::Tile(tile) if tile.way_out(from) != Some(to) && self.can_patch(leg.place) => {
                    return Input {
                        point: Some(leg.place),
                        patch: true,
                        ..Input::default()
                    };
                }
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
        // The tile in hand as it is, and turned one way, the other and right round.
        for turn in [0, 1, 3, 2] {
            let tile = self.queue[0].turned(turn);
            let gap = gaps
                .iter()
                .find(|(_, from, to)| tile.way_out(*from) == Some(*to));
            match gap {
                Some((place, ..)) if turn == 0 => return at(*place),
                Some((place, ..)) => {
                    return Input {
                        point: Some(*place),
                        turn: if turn == 3 { 3 } else { 1 },
                        ..Input::default()
                    };
                }
                None => {}
            }
        }
        // It will not do, so put one out of the way.
        let spare = self.board.cells().find(|(place, cell)| {
            *cell == Cell::Empty && gaps.iter().all(|(gap, ..)| gap != place)
        });
        spare.map_or(Input::default(), |(place, _)| at(place))
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::{DOWN, TREAT_POINTS};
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
        turn: 0,
        patch: false,
    };
    const PATCH: Input = Input {
        press: false,
        patch: true,
        ..PRESS
    };
    fn game(tiles: &[Tile]) -> Sim {
        let mut sim = Sim::new(from_seed(1));
        sim.board = Board::in_a_row(tiles);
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
    fn a_screwed_tile_cannot_be_turned_or_patched() {
        let mut sim = game(&[]);
        let mut tile = straight();
        tile.fixed = true;
        let tile = Cell::Tile(tile);
        sim.board.set((3, 3), tile);
        sim.cursor = (3, 3);
        for (press, patch) in [(true, false), (false, true)] {
            sim.events.clear();
            sim.step(Input {
                press,
                patch,
                ..Input::default()
            });
            assert_eq!(sim.events, [Event::Refuse]);
            assert_eq!(sim.board.get((3, 3)), tile);
        }
        assert_eq!(sim.patches, PATCHES);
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
    fn each_tile_placed_adds_time_and_a_patch_does_not() {
        let mut sim = game(&[]);
        sim.cursor = (3, 3);
        let start = sim.clock();
        sim.step(PRESS);
        let placed = sim.clock();
        assert!((placed - start - f32::from(TILE_SECONDS)).abs() < 0.1);
        sim.step(PATCH);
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
        sim.step(PATCH);
        sim.queue[0] = straight();
        sim.step(PRESS);
        assert_eq!(sim.board.alarm, None);
        let added = f32::from(ALARM_SECONDS + 2 * TILE_SECONDS);
        assert!((sim.clock() - start - added).abs() < 0.1);
        // Taking the tile away and joining it up again adds only for the tile.
        let before = sim.clock();
        sim.step(PATCH);
        sim.queue[0] = straight();
        sim.step(PRESS);
        assert!(sim.clock() - before < f32::from(TILE_SECONDS));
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
        // Pressing it again does nothing more.
        sim.events.clear();
        sim.step(socket);
        assert_eq!(sim.events, [Event::Refuse]);
        wait(&mut sim, Sim::lit);
    }

    #[test]
    fn a_placed_tile_stays_as_it_is_until_a_patch_removes_it() {
        let mut sim = game(&[]);
        let tile = sim.queue[0];
        sim.cursor = (3, 3);
        sim.step(PRESS);
        let (placed, next) = (sim.board.get((3, 3)), sim.queue[0]);
        assert_eq!((placed, sim.queue.len()), (Cell::Tile(tile), QUEUE));
        // Pressing it does nothing, and turning turns the one in hand.
        sim.step(PRESS);
        sim.step(Input {
            turn: 1,
            ..Input::default()
        });
        assert_eq!(sim.board.get((3, 3)), placed);
        assert_eq!(sim.queue[0], next.turned(1));
        sim.step(PATCH);
        assert_eq!(sim.board.get((3, 3)), Cell::Empty);
        // It is gone, not back in hand.
        assert_eq!((sim.queue[0], sim.queue.len()), (next.turned(1), QUEUE));
        assert_eq!(sim.patches, PATCHES - 1);
    }

    /// Places a tile on each of these squares, and then patches it.
    fn patch_all(sim: &mut Sim, columns: std::ops::Range<usize>) {
        for x in columns {
            sim.cursor = (3, x);
            sim.step(PRESS);
            sim.step(PATCH);
        }
    }

    #[test]
    fn patches_run_out_and_come_back_with_every_go_at_a_board() {
        let mut sim = game(&[straight(); 3]);
        let some = PATCHES as usize;
        patch_all(&mut sim, 0..some);
        assert_eq!(sim.patches, 0);
        patch_all(&mut sim, some..some + 1);
        assert!(sim.events.contains(&Event::Refuse));
        assert_ne!(sim.board.get((3, some)), Cell::Empty);
        // Another go after a blown fuse, and then a new board.
        wait(&mut sim, Sim::resting);
        wait(&mut sim, |sim| !sim.resting());
        assert_eq!((sim.number, sim.patches), (0, PATCHES));
        sim.board = Board::in_a_row(&[straight(); 7]);
        sim.patches = 0;
        wait(&mut sim, |sim| sim.number == 1);
        assert_eq!(sim.patches, PATCHES);
    }

    #[test]
    fn a_relaxed_game_never_runs_out_of_patches() {
        let mut sim = Sim::new(Start {
            relaxed: true,
            ..from_seed(1)
        });
        sim.board = Board::in_a_row(&[]);
        patch_all(&mut sim, 0..8);
        assert!((0..8).all(|x| sim.board.get((3, x)) == Cell::Empty));
    }

    #[test]
    fn a_tile_turns_both_ways_in_hand() {
        let turn = |turn| Input {
            turn,
            ..Input::default()
        };
        let mut sim = game(&[]);
        sim.cursor = (3, 3);
        let corner = Tile::joining(UP, RIGHT);
        sim.queue[0] = corner;
        sim.step(turn(1));
        assert_eq!(sim.queue[0], Tile::joining(RIGHT, DOWN));
        sim.step(turn(3));
        sim.step(turn(3));
        assert_eq!(sim.queue[0], Tile::joining(LEFT, UP));
        // With the touchpad too, which uses no patch on an empty square.
        sim.step(PATCH);
        assert_eq!((sim.queue[0], sim.patches), (corner, PATCHES));
        // Turned and placed in one go, it lands turned.
        sim.step(Input { turn: 1, ..PRESS });
        let turned = Cell::Tile(corner.turned(1));
        assert_eq!(sim.board.get((3, 3)), turned);
    }

    #[test]
    fn powered_tiles_stay_put_but_the_next_ones_can_be_patched() {
        let mut sim = game(&[straight(); 7]);
        wait(&mut sim, |sim| sim.power > 2.5);
        let patch = |place| Input {
            point: Some(place),
            ..PATCH
        };
        sim.step(patch((0, 2)));
        assert_eq!(sim.board.get((0, 2)), Cell::Tile(straight()));
        sim.step(patch((0, 3)));
        assert_eq!(sim.board.get((0, 3)), Cell::Empty);
    }

    #[test]
    fn the_autopilot_patches_a_tile_that_is_in_the_way() {
        let mut sim = Sim::new(from_seed(3));
        let mut route = sim
            .board
            .route
            .iter()
            .filter_map(|leg| Some((leg, leg.from?)));
        let empty = |place| sim.board.get(place) == Cell::Empty;
        let (leg, from) = route.find(|(leg, _)| empty(leg.place)).unwrap();
        // One that does not let the cable in at all.
        let wrong = (0..4).map(|turn| straight().turned(turn));
        let wrong = wrong.clone().find(|tile| tile.way_out(from).is_none());
        let place = leg.place;
        sim.board.set(place, Cell::Tile(wrong.unwrap()));
        let input = sim.autopilot();
        assert!(input.patch && input.point == Some(place));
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
        assert!((1.0..3.0).contains(&slow), "a slow player cleared {slow}");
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

    #[test]
    fn carrying_on_later_brings_only_the_score_on_arrival() {
        let mut sim = Sim::new(Start {
            board: 2,
            score: 700,
            ..from_seed(1)
        });
        sim.board = Board::in_a_row(&[straight(); 7]);
        wait(&mut sim, Sim::lit);
        // The points are won, but the board only counts once she moves on.
        assert!(sim.score > 700);
        assert_eq!(sim.reached(), Some((2, 700)));
        wait(&mut sim, |sim| sim.number == 3);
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
        assert!(!sim.won() && !sim.over());
        assert_eq!(sim.number, BOARDS - 1);
    }

    #[test]
    fn a_long_cable_earns_its_badge_at_twenty_tiles() {
        let mut sim = game(&[straight(); 7]);
        wait(&mut sim, Sim::lit);
        assert_eq!((sim.longest, sim.earned("long")), (7, false));
        sim.longest = 19;
        assert!(!sim.earned("long"));
        sim.longest = 20;
        assert!(sim.earned("long"));
        assert!(!sim.earned("cross"));
    }

    #[test]
    fn a_cable_that_crosses_itself_earns_its_badge_once_it_has_power() {
        // Along the top, over a cross, and round a loop back through it.
        let mut sim = game(&[straight(), Tile::CROSS]);
        for (place, from, to) in [
            ((0, 3), LEFT, DOWN),
            ((1, 3), UP, LEFT),
            ((1, 2), RIGHT, UP),
        ] {
            sim.board.set(place, Cell::Tile(Tile::joining(from, to)));
        }
        let legs = sim.board.cable().legs.len();
        assert!((0..legs).any(|leg| sim.board.cable().crosses(leg)));
        assert!(!sim.earned("cross"));
        wait(&mut sim, Sim::resting);
        assert!(sim.earned("cross"));
    }

    #[test]
    fn only_a_whole_game_with_every_fuse_earns_safe_hands() {
        // From the first board, from a later one, and with a blown fuse.
        for (board, tiles, safe) in [(0, 7, true), (1, 7, false), (0, 3, false)] {
            let mut sim = Sim::new(Start {
                board,
                ..from_seed(1)
            });
            sim.board = Board::in_a_row(&vec![straight(); tiles]);
            wait(&mut sim, Sim::resting);
            assert!(!sim.earned("safe"));
            sim.number = BOARDS;
            assert_eq!(sim.earned("safe"), safe, "board {board}, {tiles} tiles");
        }
    }

    #[test]
    fn lighting_the_pc_and_getting_further_earn_badges() {
        let mut sim = game(&[straight(); 7]);
        sim.board.treats = vec![(0, 3), (0, 4), (4, 4)];
        sim.fish = 8;
        assert!(!sim.earned("first"));
        wait(&mut sim, Sim::live);
        assert!(!sim.earned("first") && !sim.earned("fish"));
        wait(&mut sim, Sim::lit);
        // The fish off to the side does not count.
        assert!(sim.earned("first") && sim.earned("fish") && sim.fish == 10);
        for (number, five, win) in [(3, false, false), (4, true, false), (BOARDS, true, true)] {
            sim.number = number;
            assert_eq!((sim.earned("five"), sim.earned("win")), (five, win));
        }
        (sim.score, sim.longest, sim.crossings) = (4_999, 29, 2);
        let earned = |sim: &Sim| ["score", "longer", "knot"].map(|badge| sim.earned(badge));
        assert_eq!(earned(&sim), [false; 3]);
        (sim.score, sim.longest, sim.crossings) = (5_000, 30, 3);
        assert_eq!(earned(&sim), [true; 3]);
    }

    #[test]
    fn only_pressing_the_switch_early_earns_its_badge() {
        for (left, early) in [(EARLY + 1.0, true), (EARLY - 1.0, false)] {
            let mut sim = game(&[straight(); 7]);
            sim.stage = Stage::Building(left);
            sim.step(Input {
                point: Some((0, 0)),
                ..PRESS
            });
            assert!(sim.live());
            assert_eq!(sim.earned("early"), early);
        }
    }

    #[test]
    fn a_cable_to_the_alarm_clock_earns_its_badge() {
        let mut sim = game(&[straight(), straight()]);
        sim.board.alarm = Some((0, 3));
        sim.cursor = (4, 4);
        sim.step(PRESS);
        assert!(!sim.earned("alarm"));
        sim.board.set((0, 3), Cell::Tile(straight()));
        sim.step(PRESS);
        assert!(sim.earned("alarm"));
    }

    #[test]
    fn a_gadget_comes_on_as_the_power_passes_and_pays_with_the_pc() {
        let mut sim = game(&[straight(); 7]);
        let plain = sim.board.cable().length().1;
        // Two beside the cable, and one that it does not reach.
        for (look, place) in [(1, (1, 3)), (2, (1, 5)), (3, (3, 3))] {
            sim.board.set(place, Cell::Block(look));
        }
        let points = sim.board.cable().length().1;
        assert_eq!(points, plain + 20 + 40);
        let on = |sim: &Sim| sim.gadgets().map(|(_, _, on)| on).collect::<Vec<_>>();
        assert_eq!(on(&sim), [false, false]);
        wait(&mut sim, |sim| sim.power > 4.0);
        assert_eq!(on(&sim), [true, false]);
        assert!(sim.events.contains(&Event::SwitchOn((1, 3))) && sim.score == 0);
        wait(&mut sim, Sim::lit);
        assert_eq!((on(&sim), sim.score), (vec![true, true], points));
    }

    /// Plays one board with a wish for a cable of seven tiles.
    fn wish_for_seven(sim: &mut Sim, tiles: usize) {
        sim.board = Board::in_a_row(&vec![straight(); tiles]);
        sim.wish = Wish::Long(7);
        sim.events.clear();
        wait(sim, Sim::resting);
    }

    #[test]
    fn a_wish_kept_is_a_star_and_enough_of_them_mend_a_fuse() {
        let mut sim = game(&[]);
        sim.fuses = 1;
        for stars in 1..STARS {
            wish_for_seven(&mut sim, 7);
            assert_eq!((sim.stars, sim.fuses), (stars, 1));
            wait(&mut sim, |sim| !sim.resting());
        }
        wish_for_seven(&mut sim, 7);
        assert_eq!((sim.stars, sim.fuses), (0, 2));
        assert!(sim.events.contains(&Event::Mended));
    }

    #[test]
    fn all_the_stars_save_the_last_fuse_but_not_the_badge_for_safe_hands() {
        let mut sim = game(&[]);
        (sim.stars, sim.fuses) = (STARS, 1);
        wish_for_seven(&mut sim, 3);
        assert!(!sim.over());
        assert_eq!((sim.stars, sim.fuses), (0, 1));
        sim.number = BOARDS;
        assert!(!sim.earned("safe"));
    }

    #[test]
    fn with_all_the_stars_and_fuses_a_wish_is_worth_points() {
        let mut sim = game(&[]);
        sim.stars = STARS;
        wish_for_seven(&mut sim, 7);
        let cable = sim.board.cable().length().1;
        assert_eq!((sim.stars, sim.fuses), (STARS, FUSES));
        assert_eq!(sim.score, cable + SPARE_POINTS);
    }

    #[test]
    fn a_blown_fuse_spoils_the_wish_until_the_next_board() {
        let mut sim = game(&[]);
        wish_for_seven(&mut sim, 3);
        assert!(sim.spoiled);
        wait(&mut sim, |sim| !sim.resting());
        wish_for_seven(&mut sim, 7);
        assert!(sim.lit());
        assert_eq!(sim.stars, 0);
        wait(&mut sim, |sim| sim.number == 1);
        assert!(!sim.spoiled);
    }

    #[test]
    fn a_wish_for_time_to_spare_takes_the_switch() {
        for (left, stars) in [(wishes::EARLY + 1.0, 1), (wishes::EARLY - 1.0, 0)] {
            let mut sim = game(&[straight(); 7]);
            sim.wish = Wish::Early;
            sim.stage = Stage::Building(left);
            sim.step(Input {
                point: Some((0, 0)),
                ..PRESS
            });
            wait(&mut sim, Sim::lit);
            assert_eq!(sim.stars, stars, "with {left} seconds left");
        }
        // Waiting for the clock to run out will not do.
        let mut sim = game(&[straight(); 7]);
        sim.wish = Wish::Early;
        wait(&mut sim, Sim::lit);
        assert_eq!(sim.stars, 0);
    }

    #[test]
    fn dusty_hops_out_of_the_way_and_never_onto_the_sure_route() {
        let find = |sim: &Sim| {
            let mut cells = sim.board.cells();
            cells.find(|(_, cell)| *cell == Cell::DUSTY).unwrap().0
        };
        for seed in 0..40 {
            let mut sim = Sim::new(Start {
                board: seed as usize % BOARDS,
                ..from_seed(seed)
            });
            let count = |sim: &Sim| {
                let cells = sim.board.cells();
                cells.filter(|(_, cell)| *cell == Cell::Empty).count()
            };
            let empty = count(&sim);
            for _ in 0..30 {
                let from = find(&sim);
                sim.events.clear();
                sim.step(Input {
                    point: Some(from),
                    ..PRESS
                });
                let to = find(&sim);
                assert!(sim.events.contains(&Event::Hop { from, to }) && from != to);
                assert!(sim.board.route.iter().all(|leg| leg.place != to));
                assert_eq!((sim.board.get(from), count(&sim)), (Cell::Empty, empty));
            }
        }
    }

    #[test]
    fn dusty_stays_put_when_there_is_nowhere_to_go() {
        let mut sim = game(&[]);
        for (place, _) in sim.board.cells().collect::<Vec<_>>() {
            if place.0 > 0 {
                sim.board.set(place, Cell::Tile(straight()));
            }
        }
        sim.board.set((3, 3), Cell::DUSTY);
        sim.cursor = (3, 3);
        sim.step(PRESS);
        assert_eq!(sim.events, [Event::Refuse]);
        assert_eq!(sim.board.get((3, 3)), Cell::DUSTY);
    }
}
