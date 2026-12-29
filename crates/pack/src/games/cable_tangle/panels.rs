//! What is written beside the board: scores, fuses, the time and the next tiles.

use super::board::BOARDS;
use super::desk::{CORNER, SIZE};
use super::pieces;
use super::sim::{FUSES, QUEUE, Sim};
use kit::{Align, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;

/// The middles of the panels on either side.
const LEFT_X: f32 = CORNER.x / 2.0;
pub const RIGHT_X: f32 = WIDTH - LEFT_X;

pub fn draw_status(kit: &Kit, sim: &Sim, swing: f32) {
    let dial = vec2(LEFT_X, 440.0);
    let side = |x: f32, y: f32, tall: f32| {
        let area = Rect::new(x - 102.0, y, 204.0, tall);
        draw::panel(area, 20.0, palette::INK);
    };
    let waiting = |i: usize| vec2(RIGHT_X + (i as f32 - 2.0) * 64.0, 244.0);
    {
        side(LEFT_X, 24.0, 118.0);
        side(LEFT_X, 154.0, 104.0);
        side(LEFT_X, 612.0, 90.0);
        side(RIGHT_X, 24.0, 264.0);
        for i in 0..FUSES {
            let x = LEFT_X + (i as f32 - 1.0) * 58.0;
            pieces::fuse(vec2(x, 230.0), i < sim.fuses);
        }
        for (i, tile) in sim.queue.iter().enumerate().take(QUEUE) {
            match i {
                0 => pieces::tile(vec2(RIGHT_X, 120.0), SIZE, *tile, pieces::PLATE),
                _ => pieces::tile(waiting(i), 56.0, *tile, pieces::PLATE),
            }
        }
    }
    kit.clock.draw(dial, sim.time_left(), sim.hurry(), swing);
    let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
        kit.screen.text(text, x, y, size, colour, Align::Centre);
    };
    let best = kit.best(sim.score);
    write(&sim.score.to_string(), LEFT_X, 82.0, 52.0, palette::PAPER);
    write(&format!("Best {best}"), LEFT_X, 122.0, 28.0, palette::GOLD);
    let number = (sim.number + 1).min(BOARDS);
    let text = format!("Board {number} of {BOARDS}");
    write(&text, LEFT_X, 194.0, 30.0, palette::PAPER);
    let text = if sim.live() {
        "ON".to_owned()
    } else if sim.relaxed {
        "Zzz".to_owned()
    } else {
        sim.clock().ceil().to_string()
    };
    write(&text, dial.x, dial.y + 12.0, 36.0, palette::INK);

    let (tiles, worth) = sim.board.cable().length();
    write(
        &format!("Cable: {tiles}"),
        LEFT_X,
        648.0,
        30.0,
        palette::PAPER,
    );
    write(
        &format!("Worth {worth}"),
        LEFT_X,
        684.0,
        28.0,
        palette::GOLD,
    );
    write("Now", RIGHT_X, 60.0, 28.0, palette::PAPER);
    write("Next", RIGHT_X, 200.0, 24.0, palette::PAPER);
}
