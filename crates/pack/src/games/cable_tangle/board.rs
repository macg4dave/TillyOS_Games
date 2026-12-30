//! The tiles, levels and boards of Cable Tangle, and how a new board grows.
//!
//! Boards grow like the puzzles in tkuestner's rs-netwalk. How power finds its
//! way through the tiles is adapted from Daniel Stocks's Pipeline Panic (both
//! MIT, see CREDITS.md).

use macroquad::rand::RandGenerator;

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

/// The socket and Ruby's PC are at least this many squares apart.
const APART: usize = 6;
/// The longest cable a level is built around. Players may make longer ones.
const LONGEST: usize = 16;
/// For each time the cable crosses itself.
const CROSS_POINTS: u32 = 50;
/// Fish on each board, a little off the shortest way.
const TREATS: usize = 2;
pub const TREAT_POINTS: u32 = 100;
/// The first blocks after Dusty are gadgets, which come on when a live cable
/// passes beside them. Each one more on a board is worth this much more again.
pub const GADGETS: usize = 3;
const GADGET_POINTS: u32 = 20;

pub struct Level {
    /// Seconds until the power comes on.
    pub seconds: f32,
    /// Seconds the power takes to pass through one tile.
    pub flow: f32,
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
pub const LEVELS: [Level; 9] = [
    level(20.0, 1.6, 4, 5),
    level(19.0, 1.5, 5, 5),
    level(18.0, 1.4, 7, 4),
    level(17.0, 1.3, 8, 4),
    level(15.0, 1.2, 10, 4),
    level(14.0, 1.1, 11, 3),
    level(13.0, 1.0, 12, 3),
    level(11.0, 0.9, 13, 2),
    level(10.0, 0.8, 14, 2),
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
    pub fresh: bool,
}

impl Tile {
    pub fn joining(a: Side, b: Side) -> Tile {
        Tile {
            links: 1 << a | 1 << b,
            fixed: false,
            fresh: true,
        }
    }

    pub const CROSS: Tile = Tile {
        links: 0b1111,
        fixed: false,
        fresh: true,
    };

    pub fn has(self, side: Side) -> bool {
        self.links >> side & 1 == 1
    }

    pub fn turned(self, quarters: usize) -> Tile {
        let links = self.links << (quarters % 4);
        Tile {
            links: (links | links >> 4) & 0b1111,
            ..self
        }
    }

    /// Where a cable that comes in on one side goes out.
    pub fn way_out(self, from: Side) -> Option<Side> {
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
    pub fn can_join(self, a: Side, b: Side) -> bool {
        (0..4).any(|quarters| self.turned(quarters).way_out(a) == Some(b))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Empty,
    /// Something in the way. The number says what it is: [`Cell::DUSTY`], then
    /// the gadgets, then clutter.
    Block(usize),
    Tile(Tile),
    Socket,
    Pc,
}

impl Cell {
    pub const DUSTY: Cell = Cell::Block(0);

    /// Whether it comes on when a live cable passes beside it.
    pub fn is_gadget(self) -> bool {
        matches!(self, Cell::Block(1..=GADGETS))
    }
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
    pub points: Vec<u32>,
    /// The gadgets it passes, each with the first leg beside it.
    pub gadgets: Vec<(usize, Place)>,
    /// Whether it ends at the PC.
    pub arrives: bool,
}

impl Cable {
    /// Whether an earlier part of the cable crosses this leg.
    pub fn crosses(&self, leg: usize) -> bool {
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
pub fn beside((row, column): Place, side: Side) -> Option<Place> {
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
    pub route: Vec<Leg>,
}

pub fn chance(rng: &RandGenerator, below: usize) -> usize {
    rng.gen_range(0, below as u32) as usize
}

pub fn shuffle<T>(rng: &RandGenerator, items: &mut [T]) {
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
    pub fn new(rng: &RandGenerator, level: &Level) -> Board {
        loop {
            if let Some(board) = Board::attempt(rng, level) {
                return board;
            }
        }
    }

    /// One try at a board. Nothing if the way winds too tightly for the prizes.
    fn attempt(rng: &RandGenerator, level: &Level) -> Option<Board> {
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
            return None;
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
            return None;
        }
        let alarm = Some(tiles.remove(chance(rng, early)).0);
        shuffle(rng, &mut tiles);
        for ((row, column), tile) in tiles.into_iter().take(level.given) {
            cells[row][column] = Cell::Tile(Tile {
                fixed: true,
                ..tile
            });
        }
        Some(Board {
            cells,
            route,
            treats,
            alarm,
        })
    }

    pub fn cells(&self) -> impl Iterator<Item = (Place, Cell)> + '_ {
        places().map(|place| (place, self.get(place)))
    }

    pub fn get(&self, (row, column): Place) -> Cell {
        self.cells[row][column]
    }

    pub fn set(&mut self, (row, column): Place, cell: Cell) {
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
            gadgets: self.gadgets_beside(&legs),
            arrives: last.place == pc.place,
            legs,
        };
        let points = (0..cable.legs.len()).map(|i| {
            let Leg { place, from, to } = cable.legs[i];
            let tile = if from.is_none() || to.is_none() {
                0
            } else if cable.crosses(i) {
                worth(i) + CROSS_POINTS
            } else if self.treats.contains(&place) {
                worth(i) + TREAT_POINTS
            } else {
                worth(i)
            };
            let gadgets = (1..).zip(&cable.gadgets);
            let here = gadgets.filter(|(_, (leg, _))| *leg == i);
            tile + here.map(|(nth, _)| nth * GADGET_POINTS).sum::<u32>()
        });
        cable.points = points.collect();
        cable
    }

    /// The gadgets that a cable along these legs passes, each with the first leg
    /// beside it. The socket and the PC have no cable to spare for one.
    pub fn gadgets_beside(&self, legs: &[Leg]) -> Vec<(usize, Place)> {
        let mut gadgets: Vec<(usize, Place)> = Vec::new();
        let tiles = legs.iter().enumerate();
        for (i, leg) in tiles.filter(|(_, leg)| leg.from.is_some() && leg.to.is_some()) {
            for place in SIDES.into_iter().filter_map(|side| beside(leg.place, side)) {
                if self.get(place).is_gadget() && gadgets.iter().all(|(_, it)| *it != place) {
                    gadgets.push((i, place));
                }
            }
        }
        gadgets
    }

    fn is_on_route(&self, place: Place) -> bool {
        self.route.iter().any(|leg| leg.place == place)
    }

    /// Whether the cable can cross itself somewhere on the sure route: where a
    /// corner can go straight on instead, and round through three free squares.
    pub fn has_room_to_cross(&self) -> bool {
        let free = |place: Place| self.get(place) == Cell::Empty && !self.is_on_route(place);
        self.route.iter().any(|leg| {
            let (Some(from), Some(to)) = (leg.from, leg.to) else {
                return false;
            };
            let ahead = beside(leg.place, opposite(from));
            let behind = beside(leg.place, opposite(to));
            let corner = ahead.and_then(|place| beside(place, opposite(to)));
            to != opposite(from)
                && self.get(leg.place) == Cell::Empty
                && [ahead, corner, behind]
                    .iter()
                    .all(|it| it.is_some_and(free))
        })
    }

    /// Where Dusty may go from `from`, the nearest first. She keeps off the sure
    /// route, so wherever she settles there is still a way through.
    pub fn perches(&self, from: Place) -> Vec<Place> {
        let free = |place: &Place| self.get(*place) == Cell::Empty && !self.is_on_route(*place);
        let mut perches: Vec<Place> = places().filter(free).collect();
        let far = |to: &Place| to.0.abs_diff(from.0) + to.1.abs_diff(from.1);
        perches.sort_by_key(far);
        perches
    }
}

#[cfg(test)]
impl Board {
    /// A board with the socket and PC at the ends of the top row, and `tiles`
    /// from the square after the socket.
    pub fn in_a_row(tiles: &[Tile]) -> Board {
        let mut board = Board {
            cells: [[Cell::Empty; COLUMNS]; ROWS],
            treats: Vec::new(),
            alarm: None,
            route: legs_along(&std::array::from_fn::<_, COLUMNS, _>(|column| (0, column))),
        };
        board.set((0, 0), Cell::Socket);
        board.set((0, COLUMNS - 1), Cell::Pc);
        for (i, tile) in tiles.iter().enumerate() {
            board.set((0, i + 1), Cell::Tile(*tile));
        }
        board
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn longer_cables_and_crossings_score_more() {
        let mut last = 0;
        for tiles in 1..COLUMNS - 1 {
            let points = Board::in_a_row(&vec![straight(); tiles]).cable().length().1;
            assert!(points > last);
            last = points;
        }
        // Right over the cross, round below it, and up through it again.
        let mut board = Board::in_a_row(&[straight(), straight(), Tile::joining(LEFT, DOWN)]);
        board.set((1, 3), Cell::Tile(Tile::joining(UP, DOWN)));
        board.set((2, 3), Cell::Tile(Tile::joining(UP, LEFT)));
        board.set((2, 2), Cell::Tile(Tile::joining(RIGHT, LEFT)));
        board.set((2, 1), Cell::Tile(Tile::joining(RIGHT, UP)));
        board.set((1, 1), Cell::Tile(Tile::joining(DOWN, RIGHT)));
        board.set((1, 2), Cell::Tile(straight()));
        let plain = board.cable().length();
        assert_eq!(plain.0, 9);
        board.set((1, 3), Cell::Tile(Tile::CROSS));
        let crossed = board.cable().length();
        assert_eq!(crossed, (10, plain.1 + worth(10) + CROSS_POINTS));
    }
}
