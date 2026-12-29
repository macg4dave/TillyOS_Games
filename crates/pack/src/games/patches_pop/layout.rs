//! Fills a board from its level: the pattern, then the special wool, put where
//! it makes the best puzzle.

use super::board::{Ball, Board, Kind, Place};
use super::drawings::{Drawing, read};
use super::levels::{Level, Pattern};
use Kind::{Bell, Black, Clock, Dye, Knotted, TwoTone};
use macroquad::rand::RandGenerator;

/// Fills a fresh board using `level`'s puzzle pattern, mirrored side to side.
/// A drawn board also says which balls come first.
pub fn lay_out(level: &Level, rng: &RandGenerator) -> (Board, Vec<usize>) {
    let mut board = Board::empty();
    let palette = shuffled_colours(level.colours, rng);
    for row in 0..level.rows {
        let length = board.row_length(row);
        for column in 0..length.div_ceil(2) {
            let ball = ball_at(level, &palette, (row, column));
            board.cells[row][column] = ball;
            board.cells[row][length - 1 - column] = ball;
        }
    }
    // Drop anything not anchored to the top row.
    board.take(&board.loose());
    for kind in level.extras {
        hide(&mut board, *kind, rng);
    }
    let balls = match level.pattern {
        Pattern::Drawn(Drawing { balls, .. }) => balls
            .chars()
            .filter_map(|letter| Some(read(letter, &palette)?.colour))
            .collect(),
        _ => Vec::new(),
    };
    (board, balls)
}

/// What the level's pattern has at a place in the left half, if not a gap.
fn ball_at(level: &Level, palette: &[usize], (row, column): Place) -> Option<Ball> {
    let (gap, colour) = match level.pattern {
        Pattern::Drawn(Drawing { lines, .. }) => {
            return read(lines[row].chars().nth(column)?, palette);
        }
        // Arches with open pockets underneath for bank shots.
        Pattern::Arches => (
            (column == 2 || column == 3) && row >= 2,
            row / 2 + column / 2,
        ),
        // Diagonal colour veins: popping one opens a lane to the next.
        Pattern::Chevrons => (row == level.rows - 1 && column == 0, (column + row) / 2),
        // Side pendants and a central chandelier hung from top anchors.
        Pattern::Chandelier => (
            (column == 2 && row >= 1) || (column == 3 && row == 0),
            usize::from(column >= 3) * 2 + row / 2,
        ),
    };
    (!gap).then(|| Ball::plain(palette[colour % palette.len()]))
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
        Black | Clock => usize::from(can_be_cut_down(board, place)),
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
    near.filter(|ball| ball.kind != Black && Some(ball.colour) != own)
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

#[cfg(test)]
mod tests {
    use super::super::levels::LEVELS;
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
        assert_eq!(found(&chains, Black), Some((1, 0)));
        assert_eq!(found(&chains, Clock), Some((1, 0)));
        // A knot goes where the most hangs from it.
        let long = ["aa..c...c..aa", "b..d....d..b", "c...........c"];
        assert_eq!(found(&long, Knotted), Some((1, 0)));
        // A bell goes where its own colour leaves the most behind.
        let mixed = ["aa..bdcdb..aa", "a....dd....a"];
        assert_eq!(found(&mixed, Bell), Some((1, 5)));
    }

    #[test]
    fn special_wool_is_never_wasted_on_a_place_with_no_puzzle() {
        let patterned = |level: &&Level| !matches!(level.pattern, Pattern::Drawn(_));
        for level in LEVELS.iter().filter(patterned) {
            for seed in 0..50 {
                let rng = RandGenerator::new();
                rng.srand(seed);
                let (board, _) = lay_out(level, &rng);
                for place in board.places() {
                    let Some(ball) = board.get(place) else {
                        continue;
                    };
                    let puzzle = match ball.kind {
                        // String is always in the way of something.
                        Kind::Plain | Knotted => true,
                        TwoTone => ball.next != ball.colour,
                        kind => interest(&board, place, kind) > 0,
                    };
                    assert!(puzzle, "{:?} at {place:?}, seed {seed}", ball.kind);
                }
            }
        }
    }

    #[test]
    fn no_board_hangs_from_a_black_ball() {
        // Black balls match nothing, so a board of only those would never clear.
        for (number, level) in LEVELS.iter().enumerate() {
            for seed in 0..50 {
                let rng = RandGenerator::new();
                rng.srand(seed);
                let (board, _) = lay_out(level, &rng);
                let mut top = board.cells[0].iter().flatten();
                assert!(top.all(|ball| ball.kind != Black), "board {number}");
                assert!(!board.colours().is_empty(), "board {number}");
            }
        }
    }
}
