//! The puzzle boards of Patches Pop, in order. `layout.rs` fills them.

use super::board::Kind;
use super::drawings::*;
use Kind::{Bell, Black, Clock, Dye, Knotted, TwoTone};

#[derive(Clone, Copy)]
pub enum Pattern {
    /// Open arches where bank shots reach the top anchors.
    Arches,
    /// Diagonal colour veins that open lanes as they pop.
    Chevrons,
    /// A central chandelier with side pendants on 2-ball anchors.
    Chandelier,
    /// Drawn by hand.
    Drawn(Drawing),
}

pub struct Level {
    pub rows: usize,
    pub colours: usize,
    /// How far ahead the aim guide shows, in pixels.
    pub guide: f32,
    pub pattern: Pattern,
    /// What some of the plain balls turn into, one on each side for each.
    pub extras: &'static [Kind],
}

const fn level(rows: usize, colours: usize, guide: f32, pattern: Pattern) -> Level {
    Level {
        rows,
        colours,
        guide,
        pattern,
        extras: &[],
    }
}

const fn drawn(colours: usize, guide: f32, drawing: Drawing) -> Level {
    let rows = drawing.lines.len();
    level(rows, colours, guide, Pattern::Drawn(drawing))
}

impl Level {
    const fn with(self, extras: &'static [Kind]) -> Level {
        Level { extras, ..self }
    }
}

/// The puzzle boards, with shapes that reward chains. Each is a little harder
/// than the last, but for the drawn ones. No board begins with more than three
/// kinds of special ball, so there is room to explain them all beside it.
pub const LEVELS: [Level; 32] = [
    drawn(3, 340.0, ONE_BIG_CHAIN),
    drawn(3, 336.0, CHAINS),
    drawn(3, 332.0, MEET_BELLS),
    level(5, 3, 328.0, Pattern::Arches).with(&[Bell]),
    drawn(3, 324.0, GARLAND),
    level(5, 4, 320.0, Pattern::Chevrons).with(&[Bell, Bell]),
    drawn(4, 316.0, MEET_TANGLES),
    level(5, 4, 312.0, Pattern::Chandelier).with(&[Knotted, Knotted]),
    drawn(4, 308.0, TIED_CHAINS),
    drawn(5, 304.0, BELLS_AND_TANGLES),
    level(6, 5, 300.0, Pattern::Arches).with(&[Bell, Knotted, Knotted, Knotted]),
    drawn(5, 296.0, MEET_BLACK),
    drawn(5, 292.0, HEAVY_CHAINS),
    level(6, 5, 288.0, Pattern::Chevrons).with(&[Black, Black, Black, Bell]),
    drawn(5, 284.0, BLACK_CORNERS),
    drawn(5, 283.0, MEET_CLOCKS),
    level(6, 5, 281.0, Pattern::Arches).with(&[Clock, Clock, Black]),
    drawn(5, 280.0, MEET_DYE),
    level(6, 5, 276.0, Pattern::Chandelier).with(&[Dye, Dye, Black, Black]),
    drawn(5, 272.0, DYED_CHAINS),
    level(7, 5, 268.0, Pattern::Arches).with(&[Dye, Dye, Knotted, Knotted, Knotted, Black]),
    drawn(5, 264.0, DYE_WORKS),
    drawn(5, 260.0, MEET_TWO_TONE),
    drawn(5, 256.0, TIMED_CHAINS),
    level(7, 5, 252.0, Pattern::Chevrons).with(&[TwoTone, TwoTone, TwoTone, Bell, Clock]),
    level(7, 5, 248.0, Pattern::Chandelier).with(&[TwoTone, TwoTone, Dye, Dye, Black, Black]),
    drawn(5, 244.0, GOOD_TIMING),
    drawn(6, 240.0, FUSES),
    level(7, 6, 236.0, Pattern::Arches).with(&[Dye, TwoTone, TwoTone, TwoTone, Black, Black]),
    drawn(6, 232.0, LONG_CHAINS),
    level(8, 6, 228.0, Pattern::Chevrons)
        .with(&[Bell, TwoTone, TwoTone, TwoTone, Black, Black, Black]),
    level(8, 6, 224.0, Pattern::Chandelier)
        .with(&[Dye, Dye, Knotted, Knotted, Knotted, Knotted, Black, Black]),
];

pub const BOARDS: usize = LEVELS.len();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_board_is_harder_than_the_last() {
        for pair in LEVELS.windows(2) {
            let (easy, hard) = (&pair[0], &pair[1]);
            assert!(hard.colours >= easy.colours);
            assert!(hard.guide < easy.guide);
        }
        let boards = LEVELS
            .iter()
            .filter(|level| !matches!(level.pattern, Pattern::Drawn(_)));
        let rows: Vec<usize> = boards.map(|level| level.rows).collect();
        assert!(rows.is_sorted());
    }
}
