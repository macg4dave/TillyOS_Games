//! The boards of Patches Pop that are drawn by hand.

use super::board::{Ball, Kind};
use Kind::{Bell, Black, Clock, Dye, Knotted, TwoTone};

/// A board drawn by hand, in letters that [`read`] explains. Both sides match,
/// and only the left one is read.
#[derive(Clone, Copy)]
pub struct Drawing {
    /// The first balls to fire, in order.
    pub balls: &'static str,
    pub lines: &'static [&'static str],
}

// Lessons. Each brings in one thing. The first shots go straight up and show
// its strong side; the sides of the board show its weak one.

/// One big chain is draped over the whole board, and one shot up the middle
/// brings all of it down. A miss still finds easy threes along the chain.
pub const ONE_BIG_CHAIN: Drawing = Drawing {
    balls: "aa",
    lines: &[
        ".....a.a.....",
        "....b..b....",
        "...bb...bb...",
        "..cc....cc..",
        ".ca.......ac.",
        "aa........aa",
    ],
};

/// One shot through the gap rings the first two bells, and each bell rings the
/// next until nothing is left. From below, the other bells match nothing.
pub const MEET_BELLS: Drawing = Drawing {
    balls: "aa",
    lines: &[
        ".cbbcA.Acbbc.",
        ".BCBC..CBCB.",
        ".accab.bacca.",
        ".b.b....b.b.",
    ],
};

/// Two shots, one after the other, untie the middle for a third. At the sides
/// no ball matches, so the wool that holds the string has to go.
pub const MEET_TANGLES: Drawing = Drawing {
    balls: "abc",
    lines: &[
        "dd..b333b..dd", //
        "3...baab...3",
        "33.........33",
    ],
};

/// Bells ring each other and go right through string. At the sides, string
/// keeps a bell from its match.
pub const BELLS_AND_TANGLES: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "ed..42324..de", //
        "C..3BAAB3..C",
        "33.........33",
    ],
};

/// One shot through the gap drops six black balls. At the sides, a bell cannot shift
/// the black ball beside it.
pub const MEET_BLACK: Drawing = Drawing {
    balls: "ab",
    lines: &[
        "bbc.aa.aa.cbb", //
        "B#.##..##.#B",
        "....#...#....",
    ],
};

/// One shot through the gap drops two clocks, which adds time. At the sides, the
/// easy match pops the clock and wastes it, while the one above drops it.
pub const MEET_CLOCKS: Drawing = Drawing {
    balls: "ac",
    lines: &[".cc.aa.aa.cc.", ".i..j..j..i.", ".bb.c...c.bb."],
};

/// The first shot dyes the mixed wool in the middle, and the second pops it
/// all. At the sides, dye that falls is wasted.
pub const MEET_DYE: Drawing = Drawing {
    balls: "aa",
    lines: &[
        "bb...cbc...bb", //
        "n...bnnb...n",
        "cc.........cc",
    ],
};

/// The first shot also changes the wool behind it, to match the second. At the
/// sides, two pairs are never the same colour at once.
pub const MEET_TWO_TONE: Drawing = Drawing {
    balls: "aa",
    lines: &[
        "cc...uuu...cc", //
        "u...uaau...u",
        "vv.........vv",
    ],
};

// Puzzles. Each has a short way through for those who look first.

/// Two high matches hold up all the black balls, and bells cut the string.
pub const BLACK_CORNERS: Drawing = Drawing {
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
pub const DYE_WORKS: Drawing = Drawing {
    balls: "aaaa",
    lines: &[
        ".cd..bbb..dc.",
        "dnd..22..dnd",
        ".aa..b#b..aa.",
        ".....bb.....",
    ],
};

/// Everything in the middle is one colour, but only after every other shot.
pub const GOOD_TIMING: Drawing = Drawing {
    balls: "cb",
    lines: &["uu.vvvvvvv.uu", "#..cBbbBc..#", "#..c.....c..#"],
};

// Chains. Long strings of wool hang from a few balls. Popping the easy wool low
// down takes a link or two; one careful shot at the top brings down the lot.

/// The straight way up between the middle chains cuts both of them.
pub const CHAINS: Drawing = Drawing {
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
pub const GARLAND: Drawing = Drawing {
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
pub const TIED_CHAINS: Drawing = Drawing {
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

/// Nothing pops the black balls, so each chain has to be cut at the top, through the lane
/// beside it. The middle comes apart a link at a time.
pub const HEAVY_CHAINS: Drawing = Drawing {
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

/// The black balls hang from wool that matches nothing until the dye makes it match.
/// The clocks have to fall with them, not pop.
pub const DYED_CHAINS: Drawing = Drawing {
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
pub const TIMED_CHAINS: Drawing = Drawing {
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

/// Each side is a fuse of bells: ring any one and they all go, and the black
/// balls with them.
pub const FUSES: Drawing = Drawing {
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
pub const LONG_CHAINS: Drawing = Drawing {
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
/// `#` is a black ball and `.` a gap.
pub fn read(letter: char, palette: &[usize]) -> Option<Ball> {
    let (kind, first) = match letter {
        'a'..='f' => (Kind::Plain, 'a'),
        'A'..='F' => (Bell, 'A'),
        '1'..='6' => (Knotted, '1'),
        'h'..='m' => (Clock, 'h'),
        'n'..='s' => (Dye, 'n'),
        'u'..='y' => (TwoTone, 'u'),
        '#' => (Black, '#'),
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
