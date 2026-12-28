//! The first screen: pick a game.

use crate::games::GAMES;
use kit::input::{Action, pressed};
use kit::{Align, GameInfo, HEIGHT, Kit, Menu, WIDTH, draw, palette};
use macroquad::prelude::*;

/// Shows the launcher until a game is picked. `None` means quit.
pub async fn choose(kit: &mut Kit) -> Option<&'static GameInfo> {
    let mascots = draw::picture(include_bytes!(
        "../../../assets/pictures/ruby-and-dusty-sitting.png"
    ));
    let mut menu = Menu::new(70.0, 250.0, 480.0);

    loop {
        kit.begin();
        kit.screen.opaque(|| {
            draw_rectangle(0.0, 0.0, WIDTH, HEIGHT, palette::LAVENDER);
            draw_poly(930.0, 400.0, 90, 300.0, 0.0, Color::from_hex(0x9A74C4));
        });
        let breath = 1.0 + (get_time() as f32 * 2.0).sin() * 0.006;
        let pose = draw::Pose {
            squash: breath,
            ..Default::default()
        };
        draw::standing(&mascots, vec2(930.0, 690.0), 600.0, pose);

        kit.screen
            .text("TillyOS Game Pack", 70.0, 130.0, 70.0, WHITE, Align::Left);
        kit.screen.text(
            "Pick something to play",
            74.0,
            180.0,
            32.0,
            palette::PAPER,
            Align::Left,
        );

        let sound = if kit.sounds.muted() {
            "Sound: off"
        } else {
            "Sound: on"
        };
        let screen = if kit.full_screen() {
            "Full screen: on"
        } else {
            "Full screen: off"
        };
        let choices: Vec<&str> = GAMES
            .iter()
            .map(|game| game.name)
            .chain([sound, screen, "Quit"])
            .collect();
        let picked = menu.show(kit, &choices);
        if let Some(game) = GAMES.get(menu.selected()) {
            let line = format!("{}  Best {}", game.blurb, kit.saves.best(game.id));
            kit.screen
                .text(&line, 74.0, 226.0, 26.0, palette::GOLD, Align::Left);
        }
        match picked.map(|index| index.checked_sub(GAMES.len()).ok_or(index)) {
            Some(Err(game)) => return GAMES.get(game),
            Some(Ok(0)) => kit.toggle_mute(),
            Some(Ok(1)) => kit.toggle_full_screen(),
            Some(Ok(_)) => return None,
            None if pressed(Action::Pause) => return None,
            None => {}
        }
        if kit.end().await {
            return None;
        }
    }
}
