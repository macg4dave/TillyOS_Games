//! The puzzle boards of Patches Pop and their layout patterns.

use super::board::{Ball, Board, Kind, Place};
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy)]
pub enum Pattern {
    /// Classic symmetric clumps.
    Clumps,
    /// Vertical hanging columns with colour anchors at the top.
    Pillars,
    /// Open arches where bank shots reach the top anchors.
    Arches,
    /// Hanging diamond clusters suspended from narrow necks.
    Diamonds,
    /// Diagonal colour veins that open lanes as they pop.
    Chevrons,
    /// A central chandelier with side pendants on 2-ball anchors.
    Chandelier,
    /// Drawn by hand, to teach something: see [`read`]. Both sides match.
    Lesson(&'static [&'static str]),
}

pub struct Level {
    pub rows: usize,
    pub colours: usize,
    /// Seconds on the cat clock until another row comes down.
    pub seconds: f32,
    /// How far ahead the aim guide shows, in pixels.
    pub guide: f32,
    pub pattern: Pattern,
    /// How many balls on each side hold a bell, and how many are tangled.
    pub bells: usize,
    pub tangles: usize,
}

const fn level(rows: usize, colours: usize, seconds: f32, guide: f32, pattern: Pattern) -> Level {
    Level {
        rows,
        colours,
        seconds,
        guide,
        pattern,
        bells: 0,
        tangles: 0,
    }
}

const fn lesson(colours: usize, seconds: f32, guide: f32, lines: &'static [&'static str]) -> Level {
    level(lines.len(), colours, seconds, guide, Pattern::Lesson(lines))
}

impl Level {
    const fn with(self, bells: usize, tangles: usize) -> Level {
        Level {
            bells,
            tangles,
            ..self
        }
    }
}

/// The first board with bells. Straight up, one shot rings both and clears the
/// middle, whatever its colours: their strength. At the sides, each bell has no
/// match, so it is quicker to pop the wool that holds it. It falls without
/// ringing: their weakness.
const MEET_BELLS: &[&str] = &["cbb..bcb..bbc", "bA..bAAb..Ab", "c...........c"];

/// The first board with tangles. Straight up, one shot frees all the string
/// around it, ready for the next ball to pop: their weakness. At the sides, no
/// ball matches the string, so the wool that holds it has to go.
const MEET_TANGLES: &[&str] = &["cc...222...cc", "4...2aa2...4", "44.........44"];

/// The first board with both. Straight up, bells ring each other and go right
/// through string. At the sides, string keeps a bell from its match.
const MEET_BOTH: &[&str] = &["ed..42324..de", "C..3BAAB3..C", "33.........33"];

/// The puzzle boards, with shapes that reward chains. Each is a little harder
/// than the last, but for the small lessons that bring in something new.
pub const LEVELS: [Level; 24] = [
    level(4, 3, 36.0, 310.0, Pattern::Clumps),
    level(4, 3, 35.6, 302.0, Pattern::Pillars),
    lesson(3, 35.2, 294.0, MEET_BELLS),
    level(5, 3, 34.8, 286.0, Pattern::Arches).with(1, 0),
    level(5, 3, 34.4, 278.0, Pattern::Diamonds).with(1, 0),
    level(5, 4, 34.0, 270.0, Pattern::Chevrons).with(2, 0),
    lesson(4, 33.6, 262.0, MEET_TANGLES),
    level(5, 4, 33.2, 254.0, Pattern::Chandelier).with(0, 1),
    level(6, 4, 32.8, 246.0, Pattern::Pillars).with(0, 2),
    level(6, 4, 32.4, 238.0, Pattern::Arches).with(0, 2),
    level(6, 4, 32.0, 230.0, Pattern::Diamonds).with(0, 3),
    lesson(5, 31.6, 222.0, MEET_BOTH),
    level(6, 5, 31.2, 214.0, Pattern::Chevrons).with(1, 2),
    level(6, 5, 30.8, 206.0, Pattern::Chandelier).with(1, 2),
    level(7, 5, 30.4, 198.0, Pattern::Pillars).with(1, 2),
    level(7, 5, 30.0, 190.0, Pattern::Arches).with(1, 3),
    level(7, 5, 29.6, 182.0, Pattern::Diamonds).with(1, 3),
    level(7, 6, 29.2, 174.0, Pattern::Chevrons).with(2, 3),
    level(7, 6, 28.8, 166.0, Pattern::Chandelier).with(2, 3),
    level(7, 6, 28.4, 158.0, Pattern::Pillars).with(2, 4),
    level(7, 6, 28.0, 150.0, Pattern::Diamonds).with(2, 4),
    level(8, 6, 27.6, 142.0, Pattern::Arches).with(2, 4),
    level(8, 6, 27.2, 134.0, Pattern::Chevrons).with(2, 4),
    level(8, 6, 26.8, 126.0, Pattern::Chandelier).with(2, 5),
];

pub const BOARDS: usize = LEVELS.len();

/// Fills a fresh board using `level`'s puzzle pattern, mirrored side to side.
/// A lesson also says which two balls come first.
pub fn lay_out(level: &Level, rng: &RandGenerator) -> (Board, Option<(usize, usize)>) {
    let Level {
        rows,
        colours,
        pattern,
        ..
    } = *level;
    let mut board = Board::empty();
    let palette = shuffled_colours(colours, rng);
    for row in 0..rows {
        let length = board.row_length(row);
        for column in 0..length.div_ceil(2) {
            let ball = match pattern {
                Pattern::Clumps => Some(Ball::plain(clump(&board, (row, column), colours, rng))),
                Pattern::Lesson(lines) => read(lines[row], column, &palette),
                Pattern::Pillars => {
                    // Columns of two with a gap between; top row is the anchor colour.
                    if column % 3 == 2 && row > 0 {
                        None
                    } else {
                        let group = column / 3;
                        let band = usize::from(row >= 2);
                        Some(Ball::plain(palette[(group * 2 + band) % colours]))
                    }
                }
                Pattern::Arches => {
                    // Arches with open pockets underneath for bank shots.
                    let pocket = (column == 2 || column == 3) && row >= 2;
                    if pocket {
                        None
                    } else {
                        let band = (row / 2 + column / 2) % colours;
                        Some(Ball::plain(palette[band]))
                    }
                }
                Pattern::Diamonds => {
                    // Narrow necks at row 0 widen into hanging diamond clusters.
                    let neck = row == 0 && (column == 0 || column == 3 || column == 4);
                    let cut = row >= 3 && (column == 0 || column == 4);
                    if neck || cut {
                        None
                    } else {
                        let cluster = usize::from(column >= 3);
                        let ring = usize::from(row >= 2);
                        Some(Ball::plain(palette[(cluster * 2 + ring) % colours]))
                    }
                }
                Pattern::Chevrons => {
                    // Diagonal colour veins: popping one opens a lane to the next.
                    let notch = row == rows - 1 && column == 0;
                    if notch {
                        None
                    } else {
                        let vein = (column + row) / 2;
                        Some(Ball::plain(palette[vein % colours]))
                    }
                }
                Pattern::Chandelier => {
                    // Side pendants and a central chandelier hung from top anchors.
                    let gap = (column == 2 && row >= 1) || (column == 3 && row == 0);
                    if gap {
                        None
                    } else {
                        let side = usize::from(column >= 3);
                        let tier = row / 2;
                        Some(Ball::plain(palette[(side * 2 + tier) % colours]))
                    }
                }
            };
            if ball.is_some() {
                board.cells[row][column] = ball;
                board.cells[row][length - 1 - column] = ball;
            }
        }
    }
    // Drop anything not anchored to the top row.
    board.take(&board.loose());
    hide(&mut board, Kind::Bell, level.bells, rng);
    hide(&mut board, Kind::Tangled, level.tangles, rng);
    let first = matches!(pattern, Pattern::Lesson(_)).then(|| (palette[0], palette[1]));
    (board, first)
}

/// Reads a ball from a drawn board: a small letter is plain, a capital holds a
/// bell, a number is tangled and a dot is a gap. "a", "A" and "1" match.
fn read(line: &str, column: usize, palette: &[usize]) -> Option<Ball> {
    let letter = *line.as_bytes().get(column)?;
    let (kind, first) = match letter {
        b'a'..=b'z' => (Kind::Plain, b'a'),
        b'A'..=b'Z' => (Kind::Bell, b'A'),
        b'1'..=b'9' => (Kind::Tangled, b'1'),
        _ => return None,
    };
    let colour = *palette.get(usize::from(letter - first))?;
    Some(Ball { colour, kind })
}

/// Turns `count` plain balls on each side into another kind. The top row stays
/// plain, so there is always an anchor to cut.
fn hide(board: &mut Board, kind: Kind, count: usize, rng: &RandGenerator) {
    for _ in 0..count {
        let plain: Vec<Place> = board
            .places()
            .filter(|&(row, column)| row > 0 && column < board.row_length(row) / 2)
            .filter(|place| {
                board
                    .get(*place)
                    .is_some_and(|ball| ball.kind == Kind::Plain)
            })
            .collect();
        if plain.is_empty() {
            return;
        }
        let (row, column) = plain[chance(rng, plain.len())];
        let mirrored = board.row_length(row) - 1 - column;
        for column in [column, mirrored] {
            if let Some(ball) = &mut board.cells[row][column] {
                ball.kind = kind;
            }
        }
    }
}

fn chance(rng: &RandGenerator, below: usize) -> usize {
    rng.gen_range(0, below as u32) as usize
}

fn shuffled_colours(colours: usize, rng: &RandGenerator) -> Vec<usize> {
    let mut order: Vec<usize> = (0..colours).collect();
    for i in (1..order.len()).rev() {
        let j = chance(rng, i + 1);
        order.swap(i, j);
    }
    order
}

/// Often the colour of a ball beside this place, otherwise any of the first
/// `colours`.
fn clump(board: &Board, place: Place, colours: usize, rng: &RandGenerator) -> usize {
    let near: Vec<usize> = board
        .neighbours(place)
        .filter_map(|near| Some(board.get(near)?.colour))
        .collect();
    if !near.is_empty() && chance(rng, 100) < 45 {
        near[chance(rng, near.len())]
    } else {
        chance(rng, colours)
    }
}
