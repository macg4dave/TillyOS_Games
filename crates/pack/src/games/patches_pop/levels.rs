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
    /// Drawn by hand.
    Drawn(Drawing),
}

/// A board drawn by hand, in letters that [`read`] explains. Both sides match,
/// and only the left one is read.
#[derive(Clone, Copy)]
pub struct Drawing {
    /// The first balls to fire, in order.
    balls: &'static str,
    lines: &'static [&'static str],
}

pub struct Level {
    pub rows: usize,
    pub colours: usize,
    /// Seconds on the cat clock until another row comes down.
    pub seconds: f32,
    /// How far ahead the aim guide shows, in pixels.
    pub guide: f32,
    pub pattern: Pattern,
    /// What some of the plain balls turn into, one on each side for each.
    extras: &'static [Kind],
}

const fn level(rows: usize, colours: usize, seconds: f32, guide: f32, pattern: Pattern) -> Level {
    Level {
        rows,
        colours,
        seconds,
        guide,
        pattern,
        extras: &[],
    }
}

const fn drawn(colours: usize, seconds: f32, guide: f32, drawing: Drawing) -> Level {
    let rows = drawing.lines.len();
    level(rows, colours, seconds, guide, Pattern::Drawn(drawing))
}

impl Level {
    const fn with(self, extras: &'static [Kind]) -> Level {
        Level { extras, ..self }
    }
}

// Lessons. Each brings in one thing. The first shots go straight up and show
// its strong side; the sides of the board show its weak one.

/// One shot rings both bells and clears the middle, whatever its colours. At
/// the sides a bell has no match, so it is quicker to pop the wool that holds
/// it, but then it falls without ringing.
const MEET_BELLS: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "cbb..bcb..bbc", //
        "bA..bAAb..Ab",
        "c...........c",
    ],
};

/// Two shots, one after the other, untie the middle for a third. At the sides
/// no ball matches, so the wool that holds the string has to go.
const MEET_TANGLES: Drawing = Drawing {
    balls: "abc",
    lines: &[
        "dd..b333b..dd", //
        "3...baab...3",
        "33.........33",
    ],
};

/// Bells ring each other and go right through string. At the sides, string
/// keeps a bell from its match.
const BELLS_AND_TANGLES: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "ed..42324..de", //
        "C..3BAAB3..C",
        "33.........33",
    ],
};

/// One shot through the gap drops six tins. At the sides, a bell cannot shift
/// the tin beside it.
const MEET_TINS: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "bbc.aa.aa.cbb", //
        "B#.##..##.#B",
        "....#...#....",
    ],
};

/// One shot through the gap drops two clocks, which adds time. At the sides, the
/// easy match pops the clock and wastes it, while the one above drops it.
const MEET_CLOCKS: Drawing = Drawing {
    balls: "ac",
    lines: &[".cc.aa.aa.cc.", ".i..j..j..i.", ".bb.c...c.bb."],
};

/// The first shot dyes the mixed wool in the middle, and the second pops it
/// all. At the sides, dye that falls is wasted.
const MEET_DYE: Drawing = Drawing {
    balls: "aa",
    lines: &[
        "bb...cbc...bb", //
        "n...bnnb...n",
        "cc.........cc",
    ],
};

/// The first shot also changes the wool behind it, to match the second. At the
/// sides, two pairs are never the same colour at once.
const MEET_TWO_TONE: Drawing = Drawing {
    balls: "aa",
    lines: &[
        "cc...uuu...cc", //
        "u...uaau...u",
        "vv.........vv",
    ],
};

// Puzzles. Each has a short way through for those who look first.

/// Two high matches hold up all the tins, and bells cut the string.
const PANTRY: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "..aa.bbb.aa..",
        ".##..33..##.",
        ".##..3c3..##.",
        ".#..dAAd..#.",
        "....d.e.d....",
    ],
};

/// Dye turns each chequered corner into one big match.
const DYE_WORKS: Drawing = Drawing {
    balls: "aaaa",
    lines: &[
        ".cd..bbb..dc.",
        "dnd..22..dnd",
        ".aa..b#b..aa.",
        ".....bb.....",
    ],
};

/// Everything in the middle is one colour, but only after every other shot.
const GOOD_TIMING: Drawing = Drawing {
    balls: "cb",
    lines: &["uu.vvvvvvv.uu", "#..cBbbBc..#", "#..c.....c..#"],
};

use Kind::{Bell, Clock, Dye, Knotted, Tin, TwoTone};

/// The puzzle boards, with shapes that reward chains. Each is a little harder
/// than the last, but for the drawn ones. No board has more than three kinds of
/// special ball, so there is room to explain them all beside it.
pub const LEVELS: [Level; 32] = [
    level(4, 3, 45.0, 340.0, Pattern::Clumps),
    level(4, 3, 44.5, 336.0, Pattern::Pillars),
    drawn(3, 44.0, 332.0, MEET_BELLS),
    level(5, 3, 43.5, 328.0, Pattern::Arches).with(&[Bell]),
    level(5, 3, 43.0, 324.0, Pattern::Diamonds).with(&[Bell]),
    level(5, 4, 42.5, 320.0, Pattern::Chevrons).with(&[Bell, Bell]),
    drawn(4, 42.0, 316.0, MEET_TANGLES),
    level(5, 4, 41.5, 312.0, Pattern::Chandelier).with(&[Knotted, Knotted]),
    level(6, 4, 41.0, 308.0, Pattern::Pillars).with(&[Knotted, Knotted, Knotted]),
    drawn(5, 40.5, 304.0, BELLS_AND_TANGLES),
    level(6, 5, 40.0, 300.0, Pattern::Arches).with(&[Bell, Knotted, Knotted, Knotted]),
    drawn(5, 39.5, 296.0, MEET_TINS),
    level(6, 5, 39.0, 292.0, Pattern::Diamonds).with(&[Tin, Tin]),
    level(6, 5, 38.5, 288.0, Pattern::Chevrons).with(&[Tin, Tin, Tin, Bell]),
    drawn(5, 38.0, 284.0, PANTRY),
    drawn(5, 37.8, 283.0, MEET_CLOCKS),
    level(6, 5, 37.6, 281.0, Pattern::Arches).with(&[Clock, Clock, Tin]),
    drawn(5, 37.5, 280.0, MEET_DYE),
    level(6, 5, 37.0, 276.0, Pattern::Chandelier).with(&[Dye, Dye]),
    level(7, 5, 36.5, 272.0, Pattern::Pillars).with(&[Dye, Dye, Tin, Tin, Clock]),
    level(7, 5, 36.0, 268.0, Pattern::Arches).with(&[Dye, Dye, Knotted, Knotted, Knotted]),
    drawn(5, 35.5, 264.0, DYE_WORKS),
    drawn(5, 35.0, 260.0, MEET_TWO_TONE),
    level(7, 5, 34.5, 256.0, Pattern::Diamonds).with(&[TwoTone, TwoTone, TwoTone]),
    level(7, 5, 34.0, 252.0, Pattern::Chevrons).with(&[TwoTone, TwoTone, TwoTone, Bell, Clock]),
    level(7, 5, 33.5, 248.0, Pattern::Chandelier).with(&[TwoTone, TwoTone, Dye, Dye]),
    drawn(5, 33.0, 244.0, GOOD_TIMING),
    level(7, 6, 31.0, 240.0, Pattern::Pillars).with(&[Bell, Knotted, Knotted, Knotted, Tin, Tin]),
    level(7, 6, 29.5, 236.0, Pattern::Arches).with(&[Dye, TwoTone, TwoTone, TwoTone, Tin, Tin]),
    level(8, 6, 28.0, 232.0, Pattern::Diamonds)
        .with(&[Bell, Bell, Clock, Clock, Knotted, Knotted, Knotted]),
    level(8, 6, 26.5, 228.0, Pattern::Chevrons)
        .with(&[Bell, TwoTone, TwoTone, TwoTone, Knotted, Knotted, Knotted]),
    level(8, 6, 25.0, 224.0, Pattern::Chandelier)
        .with(&[Bell, Dye, Dye, Knotted, Knotted, Knotted, Knotted]),
];

pub const BOARDS: usize = LEVELS.len();

/// Fills a fresh board using `level`'s puzzle pattern, mirrored side to side.
/// A drawn board also says which balls come first.
pub fn lay_out(level: &Level, rng: &RandGenerator) -> (Board, Vec<usize>) {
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
                Pattern::Drawn(Drawing { lines, .. }) => lines[row]
                    .chars()
                    .nth(column)
                    .and_then(|letter| read(letter, &palette)),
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
    for kind in level.extras {
        hide(&mut board, *kind, colours, rng);
    }
    let balls = match pattern {
        Pattern::Drawn(Drawing { balls, .. }) => balls
            .chars()
            .filter_map(|letter| Some(read(letter, &palette)?.colour))
            .collect(),
        _ => Vec::new(),
    };
    (board, balls)
}

/// Reads one ball of a drawn board. These all have the first colour, and the
/// letters after them have the next ones:
///
/// - `a` is plain.
/// - `A` holds a bell.
/// - `1` is tangled in string.
/// - `h` holds a clock.
/// - `n` holds dye.
/// - `u` is two-tone: it shows the *second* colour and turns to the first.
///
/// `#` is a tin and `.` a gap.
fn read(letter: char, palette: &[usize]) -> Option<Ball> {
    let (kind, first) = match letter {
        'a'..='f' => (Kind::Plain, 'a'),
        'A'..='F' => (Bell, 'A'),
        '1'..='6' => (Knotted, '1'),
        'h'..='m' => (Clock, 'h'),
        'n'..='s' => (Dye, 'n'),
        'u'..='y' => (TwoTone, 'u'),
        '#' => (Tin, '#'),
        _ => return None,
    };
    let number = letter as usize - first as usize;
    let next = *palette.get(number)?;
    let colour = if kind == TwoTone {
        *palette.get(number + 1)?
    } else {
        next
    };
    Some(Ball { colour, next, kind })
}

/// Turns a plain ball on each side into another kind. The top row stays plain,
/// so there is always an anchor to cut.
fn hide(board: &mut Board, kind: Kind, colours: usize, rng: &RandGenerator) {
    let is_plain = |place| {
        board
            .get(place)
            .is_some_and(|ball| ball.kind == Kind::Plain)
    };
    let plain: Vec<Place> = board
        .places()
        .filter(|&(row, column)| row > 0 && column < board.row_length(row) / 2)
        .filter(|place| is_plain(*place))
        .collect();
    if plain.is_empty() {
        return;
    }
    let (row, column) = plain[chance(rng, plain.len())];
    let mirrored = board.row_length(row) - 1 - column;
    let other = 1 + chance(rng, colours - 1);
    for column in [column, mirrored] {
        if let Some(ball) = &mut board.cells[row][column] {
            ball.kind = kind;
            if kind == TwoTone {
                ball.next = (ball.colour + other) % colours;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawn_boards_match_on_both_sides_and_lose_nothing() {
        for (number, level) in LEVELS.iter().enumerate() {
            let Pattern::Drawn(Drawing { balls, lines }) = level.pattern else {
                continue;
            };
            let palette: Vec<usize> = (0..level.colours).collect();
            let known = |letter| letter == '.' || read(letter, &palette).is_some();
            assert!(balls.chars().all(|ball| ball != '.' && known(ball)));
            let (board, _) = lay_out(level, &RandGenerator::new());
            for (row, line) in lines.iter().enumerate() {
                assert_eq!(line.len(), board.row_length(row), "board {number}: {line}");
                assert!(line.chars().eq(line.chars().rev()), "{number}: {line}");
                assert!(line.chars().all(known), "board {number}: {line}");
            }
            let drawn = lines.concat().replace('.', "").len();
            assert_eq!(
                board.balls().count(),
                drawn,
                "board {number} has loose balls"
            );
        }
    }

    #[test]
    fn no_board_hangs_from_a_tin() {
        // Tins have no colour, so a board of only tins would never clear.
        for (number, level) in LEVELS.iter().enumerate() {
            for seed in 0..50 {
                let rng = RandGenerator::new();
                rng.srand(seed);
                let (board, _) = lay_out(level, &rng);
                let mut top = board.cells[0].iter().flatten();
                assert!(top.all(|ball| ball.kind != Tin), "board {number}");
                assert!(!board.colours().is_empty(), "board {number}");
            }
        }
    }
}
