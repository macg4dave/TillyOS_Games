//! What is written beside the box: scores, bonuses and what special wool does.

use super::board::{Ball, Board, Kind, LEFT, RIGHT};
use super::levels::BOARDS;
use super::sim::Sim;
use super::wool::{self, Seen};
use kit::draw::Spinner;
use kit::{Align, Kit, WIDTH, cat_clock, draw, palette};
use macroquad::prelude::*;

/// The middle of the wall on each side of the box.
const LEFT_WALL: f32 = (LEFT - 20.0) / 2.0;
pub const RIGHT_WALL: f32 = (RIGHT + 20.0 + WIDTH) / 2.0;

/// Where the notes go. No board has more kinds than this, as a fourth note would
/// cover Ruby.
const NOTES: [f32; 3] = [24.0, 130.0, 236.0];

/// What each kind of special wool does, in two lines and a smaller one.
const KEY: [(Kind, [&str; 3]); 6] = [
    (Kind::Bell, ["Pops all", "around it", "but not if it falls"]),
    (
        Kind::Knotted,
        ["Pop beside", "it twice", "or ring a bell by it"],
    ),
    (
        Kind::Black,
        ["Never pops", "so drop it", "bells cannot help"],
    ),
    (
        Kind::Clock,
        ["Drop it for", "more time", "popping wastes it"],
    ),
    (
        Kind::Dye,
        ["Pop it to dye", "all around it", "but not if it falls"],
    ),
    (
        Kind::TwoTone,
        ["Swaps colour", "every shot", "small label is next"],
    ),
];

/// The notes for the special wool on this board.
fn notes(board: &Board) -> impl Iterator<Item = (Kind, [&'static str; 3])> {
    KEY.into_iter().filter(|(kind, _)| {
        board.balls().any(|(_, ball)| {
            ball.kind == *kind || (*kind == Kind::Knotted && ball.kind == Kind::Tangled)
        })
    })
}

pub fn draw_key(kit: &Kit, board: &Board, wool: &Spinner) {
    for ((kind, lines), y) in notes(board).zip(NOTES) {
        let ball = Ball {
            kind,
            next: usize::from(kind == Kind::TwoTone),
            ..Ball::plain(0)
        };
        let balls = [Seen {
            at: vec2(RIGHT_WALL - 78.0, y + 48.0),
            spin: 0.0,
            ball,
        }];
        kit.screen.opaque(|| {
            let area = Rect::new(RIGHT_WALL - 116.0, y, 232.0, 98.0);
            draw::panel(area, 20.0, palette::INK);
        });
        wool::draw_wool(wool, &balls);
        kit.screen.opaque(|| wool::draw_marks(&balls));
        let places = [(34.0, 23.0), (59.0, 23.0), (83.0, 17.0)];
        for (text, (down, size)) in lines.into_iter().zip(places) {
            let x = RIGHT_WALL + 32.0;
            let colour = palette::PAPER;
            kit.screen
                .text(text, x, y + down, size, colour, Align::Centre);
        }
    }
}

/// `swing` is how far the tail of the cat clock has swung.
pub fn draw_status(kit: &Kit, sim: &Sim, swing: f32) {
    let middle = LEFT_WALL;
    let dial = vec2(middle, 424.0);
    let write = |text: &str, x: f32, y: f32, size: f32, colour: Color| {
        kit.screen.text(text, x, y, size, colour, Align::Centre);
    };
    kit.screen.opaque(|| {
        draw::panel(Rect::new(34.0, 24.0, 228.0, 118.0), 20.0, palette::INK);
        draw::panel(Rect::new(34.0, 158.0, 228.0, 92.0), 20.0, palette::INK);
        cat_clock(dial, sim.time_left(), sim.hurry(), swing);
    });
    let best = kit.best(sim.score);
    write(&sim.score.to_string(), middle, 82.0, 52.0, palette::PAPER);
    write(&format!("Best {best}"), middle, 122.0, 28.0, palette::GOLD);
    let number = (sim.number + 1).min(BOARDS);
    let text = format!("Board {number} of {BOARDS}");
    write(&text, middle, 198.0, 32.0, palette::PAPER);
    let text = format!("Shots {}, par {}", sim.shots, sim.par);
    let colour = if sim.shots <= sim.par {
        palette::GOLD
    } else {
        palette::PAPER
    };
    write(&text, middle, 234.0, 25.0, colour);
    // Rounded up, so the row comes as it reaches nothing.
    let seconds = if sim.relaxed {
        "Zzz".to_owned()
    } else {
        sim.clock.ceil().to_string()
    };
    write(&seconds, dial.x, dial.y + 12.0, 36.0, palette::INK);
    let [quick, streak] = sim.bonuses_left();
    // A line under each bonus shrinks until waiting takes a step off it.
    let left = |y: f32, share: f32, colour: Color| {
        if !sim.relaxed {
            let width = 180.0 * share;
            draw_rectangle(middle - width / 2.0, y, width, 5.0, colour);
        }
    };
    if sim.pace > 1 {
        draw::panel(Rect::new(34.0, 550.0, 228.0, 58.0), 20.0, palette::CORAL);
        let text = format!("Quick x{}", sim.pace);
        write(&text, middle, 587.0, 34.0, palette::PAPER);
        left(596.0, quick, palette::PAPER);
    }
    if sim.streak > 1 {
        draw::panel(Rect::new(34.0, 622.0, 228.0, 64.0), 20.0, palette::GOLD);
        let text = format!("Streak x{}", sim.streak);
        write(&text, middle, 660.0, 36.0, palette::INK);
        left(671.0, streak, palette::INK);
    }
}
