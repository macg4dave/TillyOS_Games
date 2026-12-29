//! Every game in the pack. The launcher and command line are built from this.

mod cable_tangle;
mod patches_pop;
mod wool_chase;

use kit::GameInfo;

pub const GAMES: &[GameInfo] = &[wool_chase::INFO, patches_pop::INFO, cable_tangle::INFO];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_the_players_saves_never_change() {
        // Scores and badges are saved under these. Add new ones, but never
        // rename, reuse or remove one, or players lose what they have won.
        let saved = [
            ("wool-chase", ["streak", "far", "win"]),
            ("patches-pop", ["streak", "shot", "win"]),
            ("cable-tangle", ["long", "cross", "safe"]),
        ];
        for (id, badges) in saved {
            let game = GAMES.iter().find(|game| game.id == id);
            let has = |badge| game.is_some_and(|it| it.badges.iter().any(|b| b.id == badge));
            assert!(badges.into_iter().all(has), "{id}");
        }
    }

    #[test]
    fn every_name_is_used_once() {
        for (i, game) in GAMES.iter().enumerate() {
            assert!(GAMES[..i].iter().all(|other| other.id != game.id));
            for (i, badge) in game.badges.iter().enumerate() {
                assert!(game.badges[..i].iter().all(|other| other.id != badge.id));
            }
        }
    }
}
