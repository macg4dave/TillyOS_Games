//! The first screen: pick a game, look at the badges or change the settings.

use crate::games::GAMES;
use kit::input::{Action, digit, held, pressed};
use kit::{Align, GameInfo, HEIGHT, Kit, Menu, Settings, WIDTH, draw, palette};
use macroquad::prelude::*;

pub const MUSIC: &[u8] = include_bytes!("../../../assets/music/title.ogg");

enum Page {
    Games(Menu),
    Badges(Menu),
    Settings(Settings),
    /// Typing the number of the board to start on, from 1.
    Board {
        game: usize,
        typed: Option<usize>,
        menu: Menu,
    },
}

fn choices() -> Vec<&'static str> {
    let games = GAMES.iter().map(|game| game.name);
    games.chain(["Badges", "Settings", "Quit"]).collect()
}

/// Which of the choices is picked out at first.
fn first_choice(leaving: bool) -> usize {
    if leaving { choices().len() - 1 } else { 0 }
}

/// The number after another digit. One that would name no board changes nothing.
fn typed_on(typed: Option<usize>, digit: usize, boards: usize) -> Option<usize> {
    let number = typed.unwrap_or(0) * 10 + digit;
    if (1..=boards).contains(&number) {
        Some(number)
    } else {
        typed
    }
}

/// Shows the launcher until a game is picked. After `leaving` one it starts on
/// Quit, so that pressing again does not open the same game.
/// Gives the game and any board chosen, from 0. `None` means quit.
pub async fn choose(kit: &mut Kit, leaving: bool) -> Option<(&'static GameInfo, Option<usize>)> {
    kit.sounds.play_music(MUSIC).await;
    let mascots = draw::picture(include_bytes!(
        "../../../assets/pictures/mascots-sitting.png"
    ));
    let games = |on: usize| Page::Games(Menu::new(70.0, 250.0, 480.0).on(on));
    let mut page = games(first_choice(leaving));

    loop {
        kit.begin();
        kit.screen.opaque(|| {
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, palette::LAVENDER);
        });
        draw::poly(930.0, 400.0, 180, 300.0, 0.0, Color::from_hex(0x9A74C4));
        if !matches!(page, Page::Badges(_)) {
            let breath = 1.0 + (get_time() as f32 * 2.0).sin() * 0.006;
            let bend = draw::Bend {
                squash: breath,
                ..Default::default()
            };
            draw::standing(&mascots, vec2(930.0, 690.0), 600.0, bend);
        }

        let write = |kit: &Kit, text: &str, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, 74.0, y, size, colour, Align::Left);
        };
        let mut next = None;
        match &mut page {
            Page::Games(menu) => {
                write(kit, "TillyOS Game Pack", 130.0, 70.0, WHITE);
                write(kit, "Pick something to play", 180.0, 32.0, palette::PAPER);
                let choices = choices();
                let picked = menu.show(kit, &choices);
                if let Some(game) = GAMES.get(menu.selected()) {
                    let line = format!("{}  Best {}", game.blurb, kit.saves.best(game.id));
                    write(kit, &line, 226.0, 26.0, palette::GOLD);
                }
                match picked.map(|index| index.checked_sub(GAMES.len()).ok_or(index)) {
                    Some(Err(game)) => {
                        let info = GAMES.get(game)?;
                        if info.boards == 0 || !held(Action::ChooseBoard) {
                            return Some((info, None));
                        }
                        next = Some(Page::Board {
                            game,
                            typed: None,
                            menu: Menu::new(70.0, 370.0, 480.0),
                        });
                    }
                    Some(Ok(0)) => next = Some(Page::Badges(Menu::new(70.0, 640.0, 240.0))),
                    Some(Ok(1)) => {
                        next = Some(Page::Settings(Settings::new(70.0, 250.0, 480.0)));
                    }
                    Some(Ok(_)) => return None,
                    None if pressed(Action::Pause) => return None,
                    None => {}
                }
            }
            Page::Badges(menu) => {
                write(kit, "Badges", 100.0, 70.0, WHITE);
                draw_badges(kit);
                if menu.show(kit, &["Back"]).is_some() || pressed(Action::Pause) {
                    next = Some(games(GAMES.len()));
                }
            }
            Page::Settings(settings) => {
                write(kit, "Settings", 130.0, 70.0, WHITE);
                let line = "Left and Right change them";
                write(kit, line, 180.0, 32.0, palette::PAPER);
                if settings.show(kit) {
                    next = Some(games(GAMES.len() + 1));
                }
            }
            Page::Board { game, typed, menu } => {
                let info = GAMES.get(*game)?;
                if let Some(digit) = digit() {
                    *typed = typed_on(*typed, digit, info.boards);
                }
                if pressed(Action::Erase) {
                    *typed = typed.map(|number| number / 10).filter(|left| *left > 0);
                }
                write(kit, info.name, 130.0, 70.0, WHITE);
                let line = format!("Type a board, from 1 to {}", info.boards);
                write(kit, &line, 180.0, 32.0, palette::PAPER);
                draw::panel(Rect::new(70.0, 220.0, 480.0, 120.0), 20.0, palette::INK);
                let number = typed.map_or("_".to_owned(), |number| number.to_string());
                kit.screen
                    .text(&number, 310.0, 305.0, 72.0, palette::GOLD, Align::Centre);
                let picked = menu.show(kit, &["Play", "Back"]);
                if picked == Some(1) || pressed(Action::Pause) {
                    next = Some(games(*game));
                } else if let (Some(_), Some(number)) = (picked, *typed) {
                    return Some((info, Some(number - 1)));
                }
            }
        }
        page = next.unwrap_or(page);
        if kit.end().await {
            return None;
        }
    }
}

/// A column of cards for each game. A heart as well as the colour shows which
/// badges are won.
fn draw_badges(kit: &Kit) {
    for (column, game) in GAMES.iter().enumerate() {
        let x = 70.0 + column as f32 * 390.0;
        let text = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
            kit.screen.text(text, x, y, size, colour, Align::Left);
        };
        text(game.name, x + 4.0, 170.0, 32.0, palette::GOLD);
        for (row, badge) in game.badges.iter().enumerate() {
            let y = 196.0 + row as f32 * 138.0;
            let won = kit.has_badge(game, badge);
            let (back, front) = if won {
                (palette::PAPER, palette::INK)
            } else {
                (palette::INK, palette::PAPER)
            };
            draw::panel(Rect::new(x, y, 370.0, 122.0), 20.0, back);
            if won {
                draw::heart(x + 336.0, y + 40.0, 20.0, palette::MULBERRY);
            }
            text(badge.name, x + 22.0, y + 52.0, 32.0, front);
            text(badge.how, x + 22.0, y + 98.0, 21.0, front);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaving_a_game_and_pressing_again_does_not_open_it() {
        assert_eq!(choices()[first_choice(true)], "Quit");
    }

    #[test]
    fn the_pack_opens_on_the_first_game() {
        assert_eq!(choices()[first_choice(false)], GAMES[0].name);
    }

    #[test]
    fn only_the_number_of_a_real_board_can_be_typed() {
        let typing = |digits: &[usize]| {
            let on = |typed, digit: &usize| typed_on(typed, *digit, 32);
            digits.iter().fold(None, on)
        };
        assert_eq!(typing(&[]), None);
        assert_eq!(typing(&[0]), None);
        assert_eq!(typing(&[0, 7]), Some(7));
        assert_eq!(typing(&[3, 2]), Some(32));
        assert_eq!(typing(&[3, 3]), Some(3));
        assert_eq!(typing(&[1, 0, 5]), Some(10));
    }
}
