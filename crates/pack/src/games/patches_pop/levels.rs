//! The puzzle boards of Patches Pop and their layout patterns.

use super::board::{Ball, Board, Kind, Place};
use macroquad::rand::RandGenerator;

#[derive(Clone, Copy)]
pub enum Pattern {
    /// Classic symmetric clumps.
    Clumps,
    /// Open arches where bank shots reach the top anchors.
    Arches,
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

// Chains. Long strings of wool hang from a few balls. Popping the easy wool low
// down takes a link or two; one careful shot at the top brings down the lot.

/// The straight way up between the middle chains cuts both of them.
const CHAINS: Drawing = Drawing {
    balls: "ba",
    lines: &[
        ".aa.bb.bb.aa.", //
        ".c..c..c..c.",
        ".c..c...c..c.",
        ".b..a..a..b.",
        ".b..a...a..b.",
    ],
};

/// One garland hangs from both ends, so it takes a cut on each side. The bells
/// at the bottom are easy to ring, but leave the ends hanging.
const GARLAND: Drawing = Drawing {
    balls: "cc",
    lines: &[
        "..cc.bbb.cc..",
        "..a......a..",
        "...a.....a...",
        "...aB..Ba...",
        ".....BBB.....",
    ],
};

/// String ties the middle to the top. The side chains are full of it too, but
/// fall whole when cut above it.
const TIED_CHAINS: Drawing = Drawing {
    balls: "ba",
    lines: &[
        ".aa..bbb..aa.",
        ".c...33...c.",
        ".c....b....c.",
        "3....bb....3",
        "aa.........aa",
        "d..........d",
    ],
};

/// Nothing pops the tins, so each chain has to be cut at the top, through the lane
/// beside it. The middle comes apart a link at a time.
const HEAVY_CHAINS: Drawing = Drawing {
    balls: "ec",
    lines: &[
        "bb.ccaaacc.bb",
        "#..#.ee.#..#",
        "#..d..B..d..#",
        "a..#.ee.#..a",
        "a..dd.a.dd..a",
        "#..#....#..#",
    ],
};

/// The tins hang from wool that matches nothing until the dye makes it match.
/// The clocks have to fall with them, not pop.
const DYED_CHAINS: Drawing = Drawing {
    balls: "aa",
    lines: &[
        "dd..cbebc..dd",
        "i...cnnc...i",
        ".b..#...#..b.",
        ".e..b..b..e.",
        ".e..#...#..e.",
        "#...e..e...#",
        "b...i...i...b",
    ],
};

/// The way to the middle is one ball wide. The side chains hang from two-tone
/// wool, so the colour that cuts them depends on the shot.
const TIMED_CHAINS: Drawing = Drawing {
    balls: "da",
    lines: &[
        ".uu..vcv..uu.",
        ".e...dd...e.",
        ".e...2.2...e.",
        "uu..h..h..uu",
        "u...c...c...u",
        "....c..c....",
    ],
};

/// Each side is a fuse of bells: ring any one and they all go, and the tins
/// with them.
const FUSES: Drawing = Drawing {
    balls: "af",
    lines: &[
        "ee..cdddc..ee",
        "3...BffB...3",
        "3...C.f.C...3",
        "#..#A..A#..#",
        "#..dA...Ad..#",
        "d..aa..aa..d",
        "d..#.....#..d",
    ],
};

/// The longest chains, with clocks halfway down. The easy match at the bottom
/// pops the clocks and wastes them, while a cut at the top drops them all.
const LONG_CHAINS: Drawing = Drawing {
    balls: "bb",
    lines: &[
        ".bb..ddd..bb.",
        ".4...ee...4.",
        ".4....E....4.",
        ".ic..ff..ci.",
        ".ah...e...ha.",
        ".ah..aa..ha.",
        ".c....A....c.",
        ".c........c.",
    ],
};

use Kind::{Bell, Clock, Dye, Knotted, Tin, TwoTone};

/// The puzzle boards, with shapes that reward chains. Each is a little harder
/// than the last, but for the drawn ones. No board has more than three kinds of
/// special ball, so there is room to explain them all beside it.
pub const LEVELS: [Level; 32] = [
    level(4, 3, 45.0, 340.0, Pattern::Clumps),
    drawn(3, 44.5, 336.0, CHAINS),
    drawn(3, 44.0, 332.0, MEET_BELLS),
    level(5, 3, 43.5, 328.0, Pattern::Arches).with(&[Bell]),
    drawn(3, 43.0, 324.0, GARLAND),
    level(5, 4, 42.5, 320.0, Pattern::Chevrons).with(&[Bell, Bell]),
    drawn(4, 42.0, 316.0, MEET_TANGLES),
    level(5, 4, 41.5, 312.0, Pattern::Chandelier).with(&[Knotted, Knotted]),
    drawn(4, 41.0, 308.0, TIED_CHAINS),
    drawn(5, 40.5, 304.0, BELLS_AND_TANGLES),
    level(6, 5, 40.0, 300.0, Pattern::Arches).with(&[Bell, Knotted, Knotted, Knotted]),
    drawn(5, 39.5, 296.0, MEET_TINS),
    drawn(5, 39.0, 292.0, HEAVY_CHAINS),
    level(6, 5, 38.5, 288.0, Pattern::Chevrons).with(&[Tin, Tin, Tin, Bell]),
    drawn(5, 38.0, 284.0, PANTRY),
    drawn(5, 37.8, 283.0, MEET_CLOCKS),
    level(6, 5, 37.6, 281.0, Pattern::Arches).with(&[Clock, Clock, Tin]),
    drawn(5, 37.5, 280.0, MEET_DYE),
    level(6, 5, 37.0, 276.0, Pattern::Chandelier).with(&[Dye, Dye]),
    drawn(5, 36.5, 272.0, DYED_CHAINS),
    level(7, 5, 36.0, 268.0, Pattern::Arches).with(&[Dye, Dye, Knotted, Knotted, Knotted]),
    drawn(5, 35.5, 264.0, DYE_WORKS),
    drawn(5, 35.0, 260.0, MEET_TWO_TONE),
    drawn(5, 34.5, 256.0, TIMED_CHAINS),
    level(7, 5, 34.0, 252.0, Pattern::Chevrons).with(&[TwoTone, TwoTone, TwoTone, Bell, Clock]),
    level(7, 5, 33.5, 248.0, Pattern::Chandelier).with(&[TwoTone, TwoTone, Dye, Dye]),
    drawn(5, 33.0, 244.0, GOOD_TIMING),
    drawn(6, 31.0, 240.0, FUSES),
    level(7, 6, 29.5, 236.0, Pattern::Arches).with(&[Dye, TwoTone, TwoTone, TwoTone, Tin, Tin]),
    drawn(6, 28.0, 232.0, LONG_CHAINS),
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
        hide(&mut board, *kind, rng);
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

/// Turns a plain ball on each side into another kind, where it makes the best
/// puzzle. The top row stays plain, so there is always an anchor to cut.
fn hide(board: &mut Board, kind: Kind, rng: &RandGenerator) {
    let half = board.places().filter(|&(row, column)| {
        let plain = |ball: Ball| ball.kind == Kind::Plain;
        row > 0 && column < board.row_length(row) / 2 && board.get((row, column)).is_some_and(plain)
    });
    let places: Vec<(usize, Place)> = half
        .map(|place| (interest(board, place, kind), place))
        .collect();
    let most = places.iter().map(|(interest, _)| *interest).max();
    let best: Vec<Place> = places
        .iter()
        .filter(|(interest, _)| Some(*interest) == most)
        .map(|(_, place)| *place)
        .collect();
    if best.is_empty() {
        return;
    }
    let (row, column) = best[chance(rng, best.len())];
    let others = other_colours(board, (row, column));
    let mirrored = board.row_length(row) - 1 - column;
    for column in [column, mirrored] {
        if let Some(ball) = &mut board.cells[row][column] {
            ball.kind = kind;
            if kind == TwoTone && !others.is_empty() {
                // It joins the wool beside it, but only after every other shot.
                ball.next = others[chance(rng, others.len())];
            }
        }
    }
}

/// How much thought a kind of ball asks for in this place. Each kind has a best
/// way to go, and this is how much that way gains.
fn interest(board: &Board, place: Place, kind: Kind) -> usize {
    match kind {
        // Best popped, among wool that its own colour would leave behind.
        Bell | Dye | TwoTone => other_colours(board, place).len(),
        // Best cut down, so there must be a match to make above it.
        Tin | Clock => usize::from(can_be_cut_down(board, place)),
        // In the way, where the most hangs from it.
        Knotted | Kind::Tangled => falls_without(board, &[place]).len(),
        Kind::Plain => 0,
    }
}

/// The colours of the balls around this one that differ from its own, one for
/// each ball.
fn other_colours(board: &Board, place: Place) -> Vec<usize> {
    let own = board.get(place).map(|ball| ball.colour);
    let near = board.neighbours(place).filter_map(|near| board.get(near));
    near.filter(|ball| ball.kind != Tin && Some(ball.colour) != own)
        .map(|ball| ball.colour)
        .collect()
}

/// Whether popping one group of matching wool would drop this ball.
fn can_be_cut_down(board: &Board, place: Place) -> bool {
    board.groups().iter().any(|group| {
        group.len() >= 2 && !group.contains(&place) && falls_without(board, group).contains(&place)
    })
}

/// What drops when these balls go.
fn falls_without(board: &Board, places: &[Place]) -> Vec<Place> {
    let mut board = board.clone();
    board.take(places);
    board.loose()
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
    fn special_wool_goes_where_it_makes_a_puzzle() {
        let lay = |lines: &[&str]| {
            let mut board = Board::empty();
            for (row, line) in lines.iter().enumerate() {
                for (column, letter) in line.chars().enumerate() {
                    board.cells[row][column] = read(letter, &[0, 1, 2, 3, 4, 5]);
                }
            }
            board
        };
        let found = |lines: &[&str], kind| {
            let mut board = lay(lines);
            hide(&mut board, kind, &RandGenerator::new());
            let mut places = board.places();
            places.find(|place| board.get(*place).is_some_and(|ball| ball.kind == kind))
        };
        // Only the left chain hangs from a pair that can be cut.
        let chains = ["aa..c...c..aa", "b..d....d..b", "............."];
        assert_eq!(found(&chains, Tin), Some((1, 0)));
        assert_eq!(found(&chains, Clock), Some((1, 0)));
        // A knot goes where the most hangs from it.
        let long = ["aa..c...c..aa", "b..d....d..b", "c...........c"];
        assert_eq!(found(&long, Knotted), Some((1, 0)));
        // A bell goes where its own colour leaves the most behind.
        let mixed = ["aa..bdcdb..aa", "a....dd....a"];
        assert_eq!(found(&mixed, Bell), Some((1, 5)));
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
