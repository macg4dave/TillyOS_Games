//! The twenty puzzle boards of Patches Pop and their layout patterns.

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

impl Level {
    const fn with(self, bells: usize, tangles: usize) -> Level {
        Level {
            bells,
            tangles,
            ..self
        }
    }
}

/// Twenty puzzle boards, each a little harder, with shapes that reward chains.
/// Bells come in at board 6, tangles at board 11, and both from board 16.
pub const LEVELS: [Level; 20] = [
    level(4, 3, 36.0, 310.0, Pattern::Clumps),
    level(4, 3, 35.5, 300.0, Pattern::Pillars),
    level(5, 3, 35.0, 290.0, Pattern::Arches),
    level(5, 3, 34.5, 280.0, Pattern::Diamonds),
    level(5, 4, 34.0, 270.0, Pattern::Chevrons),
    level(5, 4, 33.5, 260.0, Pattern::Chandelier).with(1, 0),
    level(6, 4, 33.0, 250.0, Pattern::Pillars).with(1, 0),
    level(6, 4, 32.5, 240.0, Pattern::Arches).with(2, 0),
    level(6, 4, 32.0, 230.0, Pattern::Diamonds).with(2, 0),
    level(6, 5, 31.5, 220.0, Pattern::Chevrons).with(2, 0),
    level(6, 5, 31.0, 210.0, Pattern::Chandelier).with(0, 1),
    level(7, 5, 30.5, 200.0, Pattern::Diamonds).with(0, 2),
    level(7, 5, 30.0, 190.0, Pattern::Pillars).with(0, 2),
    level(7, 5, 29.5, 180.0, Pattern::Arches).with(0, 3),
    level(7, 5, 29.0, 170.0, Pattern::Diamonds).with(0, 3),
    level(7, 6, 28.5, 160.0, Pattern::Chevrons).with(1, 2),
    level(7, 6, 28.0, 150.0, Pattern::Chandelier).with(1, 2),
    level(8, 6, 27.5, 140.0, Pattern::Pillars).with(2, 3),
    level(8, 6, 27.0, 130.0, Pattern::Arches).with(2, 3),
    level(8, 6, 26.5, 120.0, Pattern::Chandelier).with(2, 4),
];

pub const BOARDS: usize = LEVELS.len();

/// Fills a fresh board using `level`'s puzzle pattern, mirrored side to side.
pub fn lay_out(level: &Level, rng: &RandGenerator) -> Board {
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
            let colour = match pattern {
                Pattern::Clumps => Some(clump(&board, (row, column), colours, rng)),
                Pattern::Pillars => {
                    // Columns of two with a gap between; top row is the anchor colour.
                    if column % 3 == 2 && row > 0 {
                        None
                    } else {
                        let group = column / 3;
                        let band = usize::from(row >= 2);
                        Some(palette[(group * 2 + band) % colours])
                    }
                }
                Pattern::Arches => {
                    // Arches with open pockets underneath for bank shots.
                    let pocket = (column == 2 || column == 3) && row >= 2;
                    if pocket {
                        None
                    } else {
                        let band = (row / 2 + column / 2) % colours;
                        Some(palette[band])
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
                        Some(palette[(cluster * 2 + ring) % colours])
                    }
                }
                Pattern::Chevrons => {
                    // Diagonal colour veins: popping one opens a lane to the next.
                    let notch = row == rows - 1 && column == 0;
                    if notch {
                        None
                    } else {
                        let vein = (column + row) / 2;
                        Some(palette[vein % colours])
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
                        Some(palette[(side * 2 + tier) % colours])
                    }
                }
            };
            if let Some(colour) = colour {
                board.cells[row][column] = Some(Ball::plain(colour));
                board.cells[row][length - 1 - column] = Some(Ball::plain(colour));
            }
        }
    }
    // Drop anything not anchored to the top row.
    board.take(&board.loose());
    hide(&mut board, Kind::Bell, level.bells, rng);
    hide(&mut board, Kind::Tangled, level.tangles, rng);
    board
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
