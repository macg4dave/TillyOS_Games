//! What Ruby wishes for on a board. Each one kept is a star, and enough stars
//! mend a fuse.

use super::board::{Board, Cable, chance};
use macroquad::rand::RandGenerator;

/// Stars that mend a fuse.
pub const STARS: usize = 5;
/// Points for a wish kept with all the stars already there.
pub const SPARE_POINTS: u32 = 20;
/// Seconds that must be left when she wants the PC on early.
pub const EARLY: f32 = 5.0;
/// A shorter cable than this is not worth wishing for.
const LONG: usize = 11;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wish {
    /// Every fish on the board.
    Fish,
    /// A cable of so many tiles.
    Long(usize),
    /// So many gadgets switched on.
    Gadgets(usize),
    Cross,
    /// The switch pressed with seconds to spare.
    Early,
}

impl Wish {
    /// Those that the sure route can keep on this board, so that no wish is ever
    /// out of reach.
    fn possible(board: &Board, relaxed: bool) -> Vec<Wish> {
        let tiles = board.route.len() - 2;
        let gadgets = board.gadgets_beside(&board.route).len();
        let wishes = [
            (Wish::Fish, !board.treats.is_empty()),
            (Wish::Long(tiles), tiles >= LONG),
            (Wish::Gadgets(gadgets), gadgets > 0),
            (Wish::Cross, board.has_room_to_cross()),
            (Wish::Early, !relaxed),
        ];
        let possible = wishes.into_iter().filter(|(_, possible)| *possible);
        possible.map(|(wish, _)| wish).collect()
    }

    /// A wish for a new board, of another kind than the `last`. The first is
    /// always for fish, which are easy to see.
    pub fn new(rng: &RandGenerator, board: &Board, relaxed: bool, last: Option<Wish>) -> Wish {
        let Some(last) = last else {
            return Wish::Fish;
        };
        let mut wishes = Wish::possible(board, relaxed);
        wishes.retain(|wish| std::mem::discriminant(wish) != std::mem::discriminant(&last));
        if wishes.is_empty() {
            // Every board has fish.
            return Wish::Fish;
        }
        wishes.swap_remove(chance(rng, wishes.len()))
    }

    /// How much of it this cable would keep, and how much it takes. `early` is
    /// whether the switch was, or still can be, pressed with time to spare.
    pub fn progress(self, board: &Board, cable: &Cable, early: bool) -> (usize, usize) {
        let (have, all) = match self {
            Wish::Fish => {
                let passed = |fish: &&_| cable.legs.iter().any(|leg| leg.place == **fish);
                let have = board.treats.iter().filter(passed).count();
                (have, board.treats.len())
            }
            Wish::Long(tiles) => (cable.length().0, tiles),
            Wish::Gadgets(count) => (cable.gadgets.len(), count),
            Wish::Cross => {
                let crossed = (0..cable.legs.len()).any(|leg| cable.crosses(leg));
                (usize::from(crossed), 1)
            }
            Wish::Early => (usize::from(early && cable.arrives), 1),
        };
        (have.min(all), all)
    }

    /// As written beside the board.
    pub fn words(self) -> String {
        match self {
            Wish::Fish => "Pass the fish".to_owned(),
            Wish::Long(tiles) => format!("Use {tiles} tiles"),
            Wish::Gadgets(1) => "Start a gadget".to_owned(),
            Wish::Gadgets(count) => format!("Start {count} gadgets"),
            Wish::Cross => "Cross the cable".to_owned(),
            Wish::Early => format!("Finish {EARLY:.0}s early"),
        }
    }

    /// As Ruby says it when a board begins.
    pub fn asked(self) -> &'static str {
        match self {
            Wish::Fish => "Fish, please!",
            Wish::Long(_) => "A long one!",
            Wish::Gadgets(_) => "Gadgets on!",
            Wish::Cross => "Criss-cross it!",
            Wish::Early => "Be quick!",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::board::{Cell, LEVELS, Tile, beside, opposite};
    use super::*;

    /// Lays the sure route, going round to cross it once if `cross`.
    fn lay(board: &mut Board, cross: bool) {
        let mut crossed = !cross;
        for leg in board.route.clone() {
            let (Some(from), Some(to)) = (leg.from, leg.to) else {
                continue;
            };
            if board.get(leg.place) != Cell::Empty {
                continue;
            }
            let way = |place, side| beside(place, opposite(side));
            let loop_of_three = || {
                let ahead = way(leg.place, from)?;
                Some([ahead, way(ahead, to)?, way(leg.place, to)?])
            };
            let on_route = |place| board.route.iter().any(|leg| leg.place == place);
            let free = |place| board.get(place) == Cell::Empty && !on_route(place);
            let mut tile = Tile::joining(from, to);
            if let Some([ahead, corner, behind]) = loop_of_three()
                && !crossed
                && to != opposite(from)
                && [ahead, corner, behind].into_iter().all(free)
            {
                crossed = true;
                tile = Tile::CROSS;
                board.set(ahead, Cell::Tile(Tile::joining(from, opposite(to))));
                board.set(corner, Cell::Tile(Tile::joining(to, from)));
                board.set(behind, Cell::Tile(Tile::joining(opposite(from), to)));
            }
            board.set(leg.place, Cell::Tile(tile));
        }
    }

    #[test]
    fn every_wish_can_be_kept() {
        let rng = RandGenerator::new();
        let mut seen = [0; 5];
        for seed in 0..300 {
            rng.srand(seed);
            for level in &LEVELS {
                let mut board = Board::new(&rng, level);
                let wishes = Wish::possible(&board, false);
                assert!(wishes.contains(&Wish::Fish));
                lay(&mut board, wishes.contains(&Wish::Cross));
                let cable = board.cable();
                assert!(cable.arrives);
                for wish in wishes {
                    let (have, all) = wish.progress(&board, &cable, true);
                    assert_eq!(have, all, "seed {seed}: {wish:?} is out of reach");
                    seen[match wish {
                        Wish::Fish => 0,
                        Wish::Long(_) => 1,
                        Wish::Gadgets(_) => 2,
                        Wish::Cross => 3,
                        Wish::Early => 4,
                    }] += 1;
                }
            }
        }
        // None is so rare that players would never meet it.
        assert!(seen.iter().all(|count| *count > 500), "{seen:?}");
    }

    #[test]
    fn the_first_wish_is_for_fish_and_no_kind_comes_twice_running() {
        let rng = RandGenerator::new();
        rng.srand(1);
        let mut last = None;
        for round in 0..200 {
            let board = Board::new(&rng, &LEVELS[round % LEVELS.len()]);
            let relaxed = round % 2 == 0;
            let wish = Wish::new(&rng, &board, relaxed, last);
            match last {
                None => assert_eq!(wish, Wish::Fish),
                Some(last) => {
                    assert_ne!(std::mem::discriminant(&wish), std::mem::discriminant(&last));
                }
            }
            // There is no time to spare without a clock.
            assert!(!relaxed || wish != Wish::Early);
            last = Some(wish);
        }
    }
}
