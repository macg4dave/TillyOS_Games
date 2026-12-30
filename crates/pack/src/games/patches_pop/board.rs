//! The hex-nested wool grid, ball flight, matching, and loose-ball drops.
//!
//! Adapted from MoBeReal's Bubble Shooter (MIT, see CREDITS.md). Distances are
//! virtual pixels.

use kit::WIDTH;
use macroquad::math::{Vec2, vec2};

/// A ball's radius.
pub const R: f32 = 25.0;
pub const COLUMNS: usize = 13;
/// One more row than can be filled, for a ball that settles below the line.
pub const ROWS: usize = LINE + 2;
/// Wool in this row or lower ends the game.
pub const LINE: usize = 11;
/// Rows are closer than a ball is tall, as the balls nest.
pub const ROW_HEIGHT: f32 = R * 1.732;

/// The box the wool flies in.
pub const LEFT: f32 = (WIDTH - COLUMNS as f32 * 2.0 * R) / 2.0;
pub const RIGHT: f32 = WIDTH - LEFT;
pub const TOP: f32 = 20.0;
pub const LINE_Y: f32 = TOP + LINE as f32 * ROW_HEIGHT + 7.0;
pub const PAW: Vec2 = vec2(WIDTH / 2.0, 640.0);

/// A ball flies in short hops, so that it cannot pass through another. The aim
/// guide takes the same hops, so it always shows the truth.
pub const HOP: f32 = 5.0;
/// How near two balls touch, as a part of their width. Below 1 lets a ball
/// squeeze through a gap that looks wide enough.
const TOUCH: f32 = 0.82;

/// The colour of a rainbow ball, which is past those of all the wool.
pub const RAINBOW: usize = 6;

pub type Place = (usize, usize);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Plain,
    /// Rings when it pops, which pops every ball around it too.
    Bell,
    /// Tied up twice. It matches nothing, and a pop beside it unties it once.
    Knotted,
    /// Tied up once: one more pop beside it makes it plain.
    Tangled,
    /// A black ball. Nothing pops it, not even a bell, so it has to fall.
    Black,
    /// Adds time to the cat clock if it falls, but not if it pops.
    Clock,
    /// Dyes the balls around it in its own colour when it pops.
    Dye,
    /// Swaps between two colours after every shot.
    TwoTone,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ball {
    /// The colour it matches now. It means nothing for a black one.
    pub colour: usize,
    /// The colour a two-tone ball swaps to. For the others, the same colour.
    pub next: usize,
    pub kind: Kind,
}

impl Ball {
    pub fn plain(colour: usize) -> Ball {
        Ball {
            colour,
            next: colour,
            kind: Kind::Plain,
        }
    }

    fn matches(self, colour: usize) -> bool {
        let tied = matches!(self.kind, Kind::Knotted | Kind::Tangled | Kind::Black);
        self.colour == colour && !tied
    }
}

/// Rows of balls, every other one half a ball to the right and one shorter.
#[derive(Clone)]
pub struct Board {
    pub cells: [[Option<Ball>; COLUMNS]; ROWS],
    /// Whether the top row is a shifted one. Flips as each new row pushes the
    /// others down, so that every row keeps its place from side to side.
    pub shifted: bool,
}

/// A set of places, to look one up at once instead of searching a list.
struct Marks([[bool; COLUMNS]; ROWS]);

impl Marks {
    fn of(places: &[Place]) -> Marks {
        let mut marks = Marks([[false; COLUMNS]; ROWS]);
        for place in places {
            marks.add(*place);
        }
        marks
    }

    fn has(&self, (row, column): Place) -> bool {
        self.0[row][column]
    }

    /// Returns whether it is new.
    fn add(&mut self, (row, column): Place) -> bool {
        !std::mem::replace(&mut self.0[row][column], true)
    }
}

/// What a ball does where it settles.
pub struct Outcome {
    /// The balls that match, then any that bells took with them. None when
    /// fewer than three match.
    pub popped: Vec<(Place, Ball)>,
    /// Balls that lost a knot, and that were dyed, and stay on the board.
    pub loosened: Vec<Place>,
    pub dyed: Vec<Place>,
    /// Balls that nothing holds up any more.
    pub dropped: Vec<(Place, Ball)>,
    /// How many match, itself included.
    pub matching: usize,
}

impl Board {
    pub fn empty() -> Board {
        Board {
            cells: [[None; COLUMNS]; ROWS],
            shifted: false,
        }
    }

    pub fn is_shifted(&self, row: usize) -> bool {
        row.is_multiple_of(2) == self.shifted
    }

    pub fn row_length(&self, row: usize) -> usize {
        COLUMNS - usize::from(self.is_shifted(row))
    }

    pub fn middle(&self, (row, column): Place) -> Vec2 {
        let shift = if self.is_shifted(row) { R } else { 0.0 };
        vec2(
            LEFT + R + shift + column as f32 * 2.0 * R,
            TOP + R + row as f32 * ROW_HEIGHT,
        )
    }

    pub fn places(&self) -> impl Iterator<Item = Place> + '_ {
        (0..ROWS).flat_map(|row| (0..self.row_length(row)).map(move |column| (row, column)))
    }

    pub fn get(&self, (row, column): Place) -> Option<Ball> {
        self.cells[row][column]
    }

    /// Every ball, with its middle.
    pub fn balls(&self) -> impl Iterator<Item = (Vec2, Ball)> + '_ {
        self.places()
            .filter_map(|place| Some((self.middle(place), self.get(place)?)))
    }

    pub fn neighbours(&self, (row, column): Place) -> impl Iterator<Item = Place> + '_ {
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
        let mut seen = Marks::of(&found);
        let mut next = 0;
        while let Some(place) = found.get(next).copied() {
            next += 1;
            for near in self.neighbours(place) {
                if pass(near) && seen.add(near) {
                    found.push(near);
                }
            }
        }
        found
    }

    /// Every group of balls that match each other, however small.
    pub fn groups(&self) -> Vec<Vec<Place>> {
        let mut seen = Marks::of(&[]);
        let mut groups = Vec::new();
        for place in self.places() {
            let Some(ball) = self.get(place).filter(|ball| ball.matches(ball.colour)) else {
                continue;
            };
            if seen.has(place) {
                continue;
            }
            let group = self.joined(vec![place], |near| {
                self.get(near).is_some_and(|near| near.matches(ball.colour))
            });
            for place in &group {
                seen.add(*place);
            }
            groups.push(group);
        }
        groups
    }

    /// Puts a plain ball in an empty place and takes out all that pops or drops.
    pub fn put(&mut self, place: Place, colour: usize) -> Outcome {
        self.cells[place.0][place.1] = Some(Ball::plain(colour));
        let mut popped = if colour == RAINBOW {
            self.rainbow(place)
        } else {
            self.joined(vec![place], |near| {
                self.get(near).is_some_and(|ball| ball.matches(colour))
            })
        };
        let matching = popped.len();
        if matching < 3 && colour != RAINBOW {
            popped.clear();
        }
        self.ring(&mut popped);
        let mut loosened = self.loosen(&popped);
        let mut dyed = self.dye(&popped);
        let popped = self.take(&popped);
        let dropped = self.take(&self.loose());
        loosened.retain(|place| self.get(*place).is_some());
        dyed.retain(|place| self.get(*place).is_some());
        Outcome {
            popped,
            loosened,
            dyed,
            dropped,
            matching,
        }
    }

    /// A rainbow ball, with every group of matching wool that it touches,
    /// however small.
    fn rainbow(&self, place: Place) -> Vec<Place> {
        let mut popped = vec![place];
        for near in self.neighbours(place) {
            let Some(touched) = self.get(near).filter(|_| !popped.contains(&near)) else {
                continue;
            };
            popped.extend(self.joined(vec![near], |near| {
                self.get(near)
                    .is_some_and(|ball| ball.matches(touched.colour))
            }));
        }
        popped
    }

    /// Adds the neighbours of every bell that pops. One bell can ring another.
    fn ring(&self, popped: &mut Vec<Place>) {
        let mut seen = Marks::of(popped);
        let mut next = 0;
        while let Some(place) = popped.get(next).copied() {
            next += 1;
            if self.get(place).is_some_and(|ball| ball.kind == Kind::Bell) {
                for near in self.neighbours(place) {
                    let there = self.get(near).is_some_and(|ball| ball.kind != Kind::Black);
                    if there && seen.add(near) {
                        popped.push(near);
                    }
                }
            }
        }
    }

    /// Takes one knot out of the balls beside those that pop.
    fn loosen(&mut self, popped: &[Place]) -> Vec<Place> {
        let mut loosened = Vec::new();
        for place in self.beside(popped) {
            if let Some(ball) = &mut self.cells[place.0][place.1] {
                ball.kind = match ball.kind {
                    Kind::Knotted => Kind::Tangled,
                    Kind::Tangled => Kind::Plain,
                    _ => continue,
                };
                loosened.push(place);
            }
        }
        loosened
    }

    /// Spreads the colour of any dye that pops to the balls left around it.
    fn dye(&mut self, popped: &[Place]) -> Vec<Place> {
        let mut dyed = Vec::new();
        let gone = Marks::of(popped);
        for place in popped {
            let Some(dye) = self.get(*place).filter(|ball| ball.kind == Kind::Dye) else {
                continue;
            };
            let around: Vec<Place> = self.neighbours(*place).collect();
            for near in around.into_iter().filter(|near| !gone.has(*near)) {
                if let Some(ball) = &mut self.cells[near.0][near.1]
                    && ball.kind != Kind::Black
                {
                    (ball.colour, ball.next) = (dye.colour, dye.colour);
                    if ball.kind == Kind::TwoTone {
                        ball.kind = Kind::Plain;
                    }
                    dyed.push(near);
                }
            }
        }
        dyed
    }

    /// The balls that touch any of these but are not among them.
    fn beside(&self, places: &[Place]) -> Vec<Place> {
        let marks = Marks::of(places);
        self.places()
            .filter(|place| self.get(*place).is_some() && !marks.has(*place))
            .filter(|place| self.neighbours(*place).any(|near| marks.has(near)))
            .collect()
    }

    /// Swaps the colours of the two-tone balls, once a shot is over.
    pub fn swap_tones(&mut self) {
        for ball in self.cells.iter_mut().flatten().flatten() {
            std::mem::swap(&mut ball.colour, &mut ball.next);
        }
    }

    /// Takes these balls off the board.
    pub fn take(&mut self, places: &[Place]) -> Vec<(Place, Ball)> {
        let take = |&(row, column): &Place| Some(((row, column), self.cells[row][column].take()?));
        places.iter().filter_map(take).collect()
    }

    /// Balls with nothing between them and the top to hold on to.
    pub fn loose(&self) -> Vec<Place> {
        let top = (0..self.row_length(0)).map(|column| (0, column)).collect();
        let held = Marks::of(&self.joined(top, |place| self.get(place).is_some()));
        self.places()
            .filter(|place| self.get(*place).is_some() && !held.has(*place))
            .collect()
    }

    /// Every colour that can match, now or after a shot.
    pub fn colours(&self) -> Vec<usize> {
        let wool = self.balls().filter(|(_, ball)| ball.kind != Kind::Black);
        let mut colours: Vec<usize> = wool
            .flat_map(|(_, ball)| [ball.colour, ball.next])
            .collect();
        colours.sort_unstable();
        colours.dedup();
        colours
    }

    pub fn lowest(&self) -> usize {
        let filled = |row: &usize| {
            self.cells[*row][..self.row_length(*row)]
                .iter()
                .any(Option::is_some)
        };
        (0..ROWS).rev().find(filled).unwrap_or(0)
    }

    /// Whether a flying ball at this point has met the top or another ball.
    pub fn stops(&self, at: Vec2) -> bool {
        if at.y <= TOP + R {
            return true;
        }
        self.near_ball(at, 2.0 * R * TOUCH)
    }

    /// Whether any ball on the board is closer than `reach` to `at`.
    ///
    /// Only looks at the few near enough to touch: an aimed shot asks this
    /// hundreds of times, and the game tries many shots to play by itself.
    pub fn near_ball(&self, at: Vec2, reach: f32) -> bool {
        let within = |along: f32, apart: f32, count: usize| {
            let first = ((along - reach) / apart).max(0.0) as usize;
            let last = ((along + reach) / apart).max(0.0) as usize;
            first..(last + 1).min(count)
        };
        within(at.y - TOP - R, ROW_HEIGHT, ROWS).any(|row| {
            let across = at.x - self.middle((row, 0)).x;
            within(across, 2.0 * R, self.row_length(row)).any(|column| {
                let place = (row, column);
                self.get(place).is_some() && self.middle(place).distance(at) < reach
            })
        })
    }

    /// The nearest empty place that has something to hold on to.
    pub fn settle(&self, at: Vec2) -> Option<Place> {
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
    pub fn new(angle: f32) -> Flight {
        Flight {
            at: PAW,
            way: vec2(angle.sin(), -angle.cos()),
        }
    }

    /// Moves a little, turning back at the sides. Returns whether it bounced.
    pub fn hop(&mut self) -> bool {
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

#[cfg(test)]
impl Board {
    /// A board with only these balls, from the top left. A dot is a gap.
    pub fn of(rows: &[&str]) -> Board {
        let mut board = Board::empty();
        for (row, line) in rows.iter().enumerate() {
            for (column, letter) in line.chars().enumerate() {
                board.cells[row][column] = letter
                    .to_digit(10)
                    .map(|colour| Ball::plain(colour as usize));
            }
        }
        board
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::rand::RandGenerator;

    #[test]
    fn looking_only_nearby_misses_no_ball() {
        let rng = RandGenerator::new();
        rng.srand(1);
        let mut near = 0;
        for i in 0..200 {
            let mut board = Board::empty();
            board.shifted = i % 2 == 1;
            let places: Vec<Place> = board.places().collect();
            for (row, column) in places {
                if rng.gen_range(0, 4) == 0 {
                    board.cells[row][column] = Some(Ball::plain(0));
                }
            }
            for _ in 0..200 {
                let at = vec2(rng.gen_range(LEFT, RIGHT), rng.gen_range(0.0, PAW.y));
                for reach in [2.0 * R * TOUCH, 3.0 * R] {
                    let truth = board.balls().any(|(ball, _)| ball.distance(at) < reach);
                    assert_eq!(board.near_ball(at, reach), truth, "{at} within {reach}");
                    near += u32::from(truth);
                }
            }
        }
        assert!(near > 1000);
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
        let mut board = Board::of(&["0.11.........", "..2.........."]);
        let outcome = board.put((0, 4), 1);
        assert_eq!((outcome.popped.len(), outcome.dropped.len()), (3, 1));
        assert_eq!(board.balls().count(), 1);

        let mut board = Board::of(&["0.1.........."]);
        let outcome = board.put((0, 3), 1);
        assert_eq!((outcome.popped.len(), outcome.matching), (0, 2));
        assert_eq!(board.balls().count(), 3);
    }

    /// Three of a colour with a ball of this kind on the end, joined to others.
    fn three_with(kind: Kind) -> Board {
        let mut board = Board::of(&["0.112........", ".............", "............."]);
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
            let mut board = Board::of(&["1123........."]);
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

        let mut board = Board::of(&["11.1........."]);
        board.cells[0][3].as_mut().unwrap().kind = Kind::Tangled;
        let outcome = board.put((0, 2), 1);
        assert_eq!((outcome.popped.len(), outcome.loosened), (3, vec![(0, 3)]));
        assert_eq!(board.get((0, 3)), Some(Ball::plain(1)));
    }

    #[test]
    fn a_double_knot_takes_two_pops() {
        let mut board = Board::of(&["11.2.11......"]);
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
        let mut board = Board::of(&["11..........", "..........."]);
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
        let mut board = Board::of(&["11.23........"]);
        board.cells[0][1].as_mut().unwrap().kind = Kind::Dye;
        board.cells[1][1] = Some(Ball::plain(3));
        let outcome = board.put((1, 0), 1);
        assert_eq!((outcome.popped.len(), outcome.dyed.len()), (3, 0));

        let mut board = Board::of(&["1123........."]);
        board.cells[0][1].as_mut().unwrap().kind = Kind::Dye;
        let outcome = board.put((1, 0), 1);
        assert_eq!((outcome.popped.len(), outcome.dyed), (3, vec![(0, 2)]));
        assert_eq!(board.get((0, 2)), Some(Ball::plain(1)));
        assert_eq!(board.get((0, 3)), Some(Ball::plain(3)));
    }

    #[test]
    fn a_rainbow_ball_takes_every_group_it_touches() {
        // Between a pair of 1s and a single 2; the 3 is out of reach.
        let mut board = Board::of(&["11.23........"]);
        let outcome = board.put((0, 2), RAINBOW);
        assert_eq!((outcome.popped.len(), outcome.dropped.len()), (4, 0));
        assert_eq!(board.get((0, 4)), Some(Ball::plain(3)));
        assert_eq!(board.balls().count(), 1);

        // Two of the balls it touches are in the same group, which goes once.
        let mut board = Board::of(&[".11.........."]);
        assert_eq!(board.put((1, 1), RAINBOW).popped.len(), 3);
    }

    #[test]
    fn a_rainbow_ball_never_stays_even_among_wool_it_cannot_take() {
        let mut board = Board::of(&["1.2.........."]);
        for (column, kind) in [(0, Kind::Black), (2, Kind::Tangled)] {
            board.cells[0][column].as_mut().unwrap().kind = kind;
        }
        let outcome = board.put((0, 1), RAINBOW);
        assert_eq!(outcome.popped.len(), 1);
        // It still loosens the string, as any pop does.
        assert_eq!(outcome.loosened, [(0, 2)]);
        assert_eq!(board.balls().count(), 2);
    }
}
