//! What is written over the game: hearts, score, wool and moods.

use super::sim::{Sim, TOPSY, ZOOMIES};
use super::things::LEMON;
use kit::{Align, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;

const EMPTY: Color = Color::from_hex(0x6A5B78);

pub fn draw_status(kit: &Kit, sim: &Sim) {
    for i in 0..sim.hearts {
        let colour = if i < sim.lives {
            palette::MULBERRY
        } else {
            EMPTY
        };
        let x = 50.0 + i as f32 * 48.0;
        draw::heart(x, 46.0, 23.0, palette::INK);
        draw::heart(x, 46.0, 18.0, colour);
    }
    // On a dark plate, to stay readable in every room.
    draw::panel(
        Rect::new(WIDTH - 204.0, 14.0, 190.0, 94.0),
        20.0,
        palette::INK,
    );
    let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
        kit.screen.text(text, x, y, size, colour, Align::Centre);
    };
    let best = kit.best(sim.score());
    let right = WIDTH - 109.0;
    write(&sim.score().to_string(), right, 64.0, 52.0, palette::PAPER);
    write(&format!("Best {best}"), right, 95.0, 26.0, palette::GOLD);

    let middle = WIDTH / 2.0;
    let mood = if sim.zoomies > 0.0 {
        Some(("ZOOMIES!", sim.zoomies / ZOOMIES, palette::GOLD))
    } else if sim.topsy > 0.0 {
        Some(("YUCK! LEMON!", sim.topsy / TOPSY, LEMON))
    } else {
        None
    };
    if let Some((text, left, colour)) = mood {
        draw::panel(
            Rect::new(middle - 176.0, 14.0, 352.0, 78.0),
            20.0,
            palette::INK,
        );
        write(text, middle, 58.0, 42.0, colour);
        draw_rectangle(middle - 160.0, 70.0, 320.0 * left, 12.0, colour);
    } else if sim.multiplier() > 1 {
        draw::panel(
            Rect::new(middle - 96.0, 14.0, 192.0, 58.0),
            20.0,
            palette::INK,
        );
        let text = format!("Wool x{}", sim.multiplier());
        write(&text, middle, 55.0, 38.0, palette::PAPER);
    }
}
