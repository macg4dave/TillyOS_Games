//! What is written over the game: hearts, score, wool and moods.

use super::sim::{Sim, TOPSY, ZOOMIES};
use super::things::{LEMON, Pictures};
use kit::{Align, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;

const EMPTY: Color = Color::from_hex(0x6A5B78);
const EDGE: Color = Color::from_hex(0x6B4766);
/// Seconds that the plate for the wool jumps when it is worth more.
const JUMPS: f32 = 0.35;

/// A dark plate, so that what is on it can be read in every room.
fn plate(area: Rect) {
    let grown = |by: f32| {
        Rect::new(
            area.x - by,
            area.y - by,
            area.w + by * 2.0,
            area.h + by * 2.0,
        )
    };
    draw::panel(grown(3.0), 23.0, EDGE);
    draw::shaded(area, 20.0, Color::from_hex(0x3A2D48), palette::INK);
}

/// How far up a bar is, in the colour given.
fn bar(area: Rect, full: f32, colour: Color) {
    let round = area.h / 2.0;
    draw::panel(area, round, draw::mix(palette::INK, EMPTY, 0.6));
    if full > 0.0 {
        let filled = Rect {
            w: (area.w * full).max(area.h),
            ..area
        };
        let light = draw::mix(colour, palette::PAPER, 0.35);
        draw::shaded(filled, round, light, colour);
    }
}

fn hearts(sim: &Sim, clock: f32) {
    // The last one beats.
    let beat = 1.0 + (clock * 9.0).sin().max(0.0) * 0.14;
    for i in 0..sim.hearts {
        let x = 50.0 + i as f32 * 48.0;
        let size = if sim.lives == 1 && i == 0 { beat } else { 1.0 };
        draw::heart(x, 46.0, 23.0 * size, palette::INK);
        if i < sim.lives {
            let red = palette::MULBERRY;
            draw::heart(x, 46.0, 18.0 * size, draw::mix(red, palette::INK, 0.22));
            draw::heart(x - 0.8, 44.6, 16.0 * size, Color::from_hex(0xDB6A94));
            draw::oval(x - 8.0, 38.0, 4.4, 3.0, -35.0, Color::from_hex(0xFBD3E2));
        } else {
            draw::heart(x, 46.0, 18.0, EMPTY);
        }
    }
}

/// How much of the way to being worth more the wool is, from 0 to 1.
fn towards_more(sim: &Sim) -> f32 {
    if sim.multiplier() >= 5 {
        1.0
    } else {
        (sim.streak % 10) as f32 / 10.0
    }
}

/// `since` is seconds since the wool was last worth more.
pub fn draw_status(kit: &Kit, sim: &Sim, pictures: &Pictures, clock: f32, since: f32) {
    hearts(sim, clock);
    let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
        kit.screen.text(text, x, y, size, colour, Align::Centre);
    };
    plate(Rect::new(WIDTH - 204.0, 14.0, 190.0, 94.0));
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
        plate(Rect::new(middle - 176.0, 14.0, 352.0, 78.0));
        write(text, middle, 56.0, 42.0, colour);
        bar(
            Rect::new(middle - 156.0, 68.0, 312.0, 13.0),
            left.min(1.0),
            colour,
        );
    } else if sim.streak > 0 {
        let jump = (1.0 - since / JUMPS).max(0.0);
        let grow = 9.0 * jump * jump;
        plate(Rect::new(
            middle - 104.0 - grow,
            14.0 - grow / 2.0,
            208.0 + grow * 2.0,
            70.0 + grow,
        ));
        let at = vec2(middle - 68.0, 49.0);
        // A new colour each time it is worth more.
        let look = palette::yarn(sim.multiplier() as usize - 1);
        pictures.wool(clock * 0.6, at, 50.0 + grow, look);
        let worth = format!("x{}", sim.multiplier());
        let colour = draw::mix(palette::PAPER, palette::GOLD, jump);
        write(&worth, middle + 32.0, 53.0, 42.0 + grow, colour);
        let area = Rect::new(middle - 26.0, 63.0, 116.0, 10.0);
        bar(area, towards_more(sim), palette::GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::Start;

    #[test]
    fn the_bar_fills_up_to_each_step_and_stays_full_at_the_most() {
        let mut sim = Sim::new(Start::default());
        let mut at = |streak| {
            sim.streak = streak;
            (sim.multiplier(), towards_more(&sim))
        };
        assert_eq!(at(0), (1, 0.0));
        assert_eq!(at(9), (1, 0.9));
        assert_eq!(at(10), (2, 0.0));
        assert_eq!(at(40), (5, 1.0));
        assert_eq!(at(47), (5, 1.0));
    }
}
