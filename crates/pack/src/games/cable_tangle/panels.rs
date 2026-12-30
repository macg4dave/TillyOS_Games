//! What is written beside the board: scores, fuses, the time, the next tile, the
//! patches and what Ruby wishes for.

use super::board::BOARDS;
use super::pieces;
use super::sim::{FUSES, QUEUE, Sim};
use super::wishes::STARS;
use kit::{Align, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;

/// The middles of the walls on either side of the board, and how wide the
/// plates on them are.
const LEFT_X: f32 = 116.0;
pub const RIGHT_X: f32 = WIDTH - LEFT_X;
const WIDE: f32 = 192.0;
/// The next tile and the patches share a row.
const NEXT_X: f32 = RIGHT_X - 52.0;
const PATCH_X: f32 = RIGHT_X + 32.0;
/// The row of stars, which ends in the fuse that they mend.
const STARS_Y: f32 = 325.0;
const FUSES_Y: f32 = 228.0;

fn star_at(i: usize) -> Vec2 {
    vec2(RIGHT_X - 76.0 + i as f32 * 25.0, STARS_Y)
}

/// The star won last.
pub fn last_star(stars: usize) -> Vec2 {
    star_at(stars.saturating_sub(1))
}

fn fuse_at(i: u32) -> Vec2 {
    vec2(LEFT_X + (i as f32 - 1.0) * 58.0, FUSES_Y)
}

/// The fuse that has just been mended, with so many whole.
pub fn mended_fuse(fuses: u32) -> Vec2 {
    fuse_at(fuses.saturating_sub(1))
}

fn plate(x: f32, y: f32, tall: f32) {
    draw::plate(Rect::new(x - WIDE / 2.0, y, WIDE, tall));
}

pub fn draw_status(kit: &Kit, sim: &Sim, swing: f32) {
    let dial = vec2(LEFT_X, 440.0);
    plate(LEFT_X, 20.0, 116.0);
    plate(LEFT_X, 150.0, 104.0);
    plate(LEFT_X, 612.0, 88.0);
    plate(RIGHT_X, 20.0, 214.0);
    for i in 0..FUSES {
        pieces::fuse(fuse_at(i), i < sim.fuses);
    }
    for (i, tile) in sim.queue.iter().enumerate().take(QUEUE) {
        let (at, size) = match i {
            0 => (vec2(RIGHT_X, 98.0), 84.0),
            _ => (vec2(NEXT_X, 199.0), 58.0),
        };
        pieces::tile(at, size, *tile, pieces::Held::Loose, pieces::PLATE);
    }
    pieces::patch(vec2(PATCH_X, 199.0), 50.0, sim.patches > 0);
    kit.clock.draw(dial, sim.time_left(), sim.hurry(), swing);
    let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
        kit.screen.text(text, x, y, size, colour, Align::Centre);
    };
    let best = kit.best(sim.score);
    write(&sim.score.to_string(), LEFT_X, 77.0, 52.0, palette::PAPER);
    write(&format!("Best {best}"), LEFT_X, 117.0, 28.0, palette::GOLD);
    let number = (sim.number + 1).min(BOARDS);
    let text = format!("Board {number} of {BOARDS}");
    write(&text, LEFT_X, 192.0, 29.0, palette::PAPER);
    let text = if sim.live() {
        "ON".to_owned()
    } else if sim.relaxed {
        "Zzz".to_owned()
    } else {
        sim.clock().ceil().to_string()
    };
    write(&text, dial.x, dial.y + 12.0, 36.0, palette::INK);

    let (tiles, worth) = sim.board.cable().length();
    let text = format!("Cable: {tiles}");
    write(&text, LEFT_X, 648.0, 30.0, palette::PAPER);
    let text = format!("Worth {worth}");
    write(&text, LEFT_X, 682.0, 28.0, palette::GOLD);
    write("Now", RIGHT_X, 46.0, 25.0, palette::PAPER);
    write("Next", NEXT_X, 162.0, 21.0, palette::PAPER);
    write("Patches", PATCH_X + 12.0, 162.0, 21.0, palette::PAPER);
    if !sim.relaxed {
        let left = sim.patches.to_string();
        write(&left, PATCH_X + 41.0, 208.0, 28.0, palette::PAPER);
    }
}

/// What Ruby wishes for on this board, and the stars for those she has had.
pub fn draw_wish(kit: &Kit, sim: &Sim) {
    plate(RIGHT_X, 248.0, 94.0);
    let (have, all) = sim.towards_wish();
    let words = if sim.spoiled {
        "Next time!".to_owned()
    } else {
        sim.wish.words()
    };
    let kept = have >= all && !sim.spoiled;
    let colour = if kept { palette::GOLD } else { palette::PAPER };
    let y = 276.0;
    kit.screen
        .text(&words, RIGHT_X, y, 25.0, colour, Align::Centre);
    let share = if sim.spoiled {
        0.0
    } else {
        have as f32 / all.max(1) as f32
    };
    let area = Rect::new(RIGHT_X - 80.0, 287.0, 160.0, 12.0);
    draw::bar(area, share, palette::GOLD);
    if kept {
        // A tick, so that a full bar is not told by its colour alone.
        let at = vec2(area.x + area.w - 2.0, 293.0);
        draw::disc(at.x, at.y, 12.0, palette::INK);
        draw::disc(at.x, at.y, 9.5, palette::GOLD);
        let (a, b, c) = (
            at + vec2(-5.0, 0.0),
            at + vec2(-1.0, 4.0),
            at + vec2(5.0, -4.0),
        );
        draw::line(a.x, a.y, b.x, b.y, 3.0, palette::INK);
        draw::line(b.x, b.y, c.x, c.y, 3.0, palette::INK);
    }
    for i in 0..STARS {
        let at = star_at(i);
        let turn = -std::f32::consts::FRAC_PI_2;
        if i < sim.stars {
            draw::star(at.x, at.y, 12.0, turn, palette::GOLD);
        } else {
            draw::star(at.x, at.y, 8.0, turn, Color::from_hex(0x6A5B78));
        }
    }
    pieces::fuse(vec2(RIGHT_X + 66.0, STARS_Y), sim.stars == STARS);
}
