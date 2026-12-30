//! What is written beside the box: scores, bonuses and what special wool does.

use super::board::{Ball, Board, Kind, LEFT, PAW, RAINBOW, RIGHT};
use super::levels::BOARDS;
use super::sim::Sim;
use super::wool::{self, Seen};
use kit::draw::Spinner;
use kit::{Align, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The middle of the wall on each side of the box.
const LEFT_WALL: f32 = (LEFT - 20.0) / 2.0;
pub const RIGHT_WALL: f32 = (RIGHT + 20.0 + WIDTH) / 2.0;

/// Where the next ball waits.
pub const NEXT: Vec2 = vec2(PAW.x + 130.0, 640.0);
/// Coral, light enough to read on a plate.
const QUICK: Color = Color::from_hex(0xFF9C86);

/// Where the notes go. No board begins with more kinds than this, as a fourth
/// note would cover Ruby.
const NOTES: [f32; 3] = [24.0, 130.0, 236.0];

/// What each kind of special wool does, in two lines and a smaller one.
/// Black is last: when a black row makes a fourth kind, its note is left out.
const KEY: [(Kind, [&str; 3]); 6] = [
    (Kind::Bell, ["Pops all", "around it", "but not if it falls"]),
    (
        Kind::Knotted,
        ["Pop beside", "it twice", "or ring a bell by it"],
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
    (
        Kind::Black,
        ["Never pops", "so drop it", "bells cannot help"],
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
        let area = Rect::new(RIGHT_WALL - 116.0, y, 232.0, 98.0);
        draw::plate(area);

        wool::draw_wool(wool, &balls);
        wool::draw_marks(&balls);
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
    draw::plate(Rect::new(34.0, 24.0, 228.0, 118.0));
    draw::plate(Rect::new(34.0, 158.0, 228.0, 92.0));
    kit.clock.draw(dial, sim.time_left(), sim.hurry(), swing);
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
    // A bar under each bonus shrinks until waiting takes a step off it.
    let bonus = |text: String, y: f32, share: f32, colour: Color| {
        draw::plate(Rect::new(34.0, y, 228.0, 62.0));
        write(&text, middle, y + 37.0, 34.0, colour);
        if !sim.relaxed {
            draw::bar(
                Rect::new(middle - 92.0, y + 46.0, 184.0, 9.0),
                share,
                colour,
            );
        }
    };
    if sim.pace > 1 {
        bonus(format!("Quick x{}", sim.pace), 554.0, quick, QUICK);
    }
    if sim.streak > 1 {
        let text = format!("Streak x{}", sim.streak);
        bonus(text, 630.0, streak, palette::GOLD);
    }
}

/// The ball that comes next, and a ring of beads that fills up with wool until
/// there is enough for a rainbow ball.
pub fn draw_coming(kit: &Kit, sim: &Sim, clock: f32) {
    const BEADS: u8 = 10;
    let write = |text: &str, x: f32, size: f32| {
        let y = NEXT.y + 53.0;
        kit.screen
            .text(text, x, y, size, palette::PAPER, Align::Centre);
    };
    draw::plate(Rect::new(NEXT.x - 44.0, NEXT.y - 39.0, 198.0, 102.0));
    write("Next", NEXT.x, 24.0);
    let at = NEXT + vec2(98.0, 0.0);
    write("Rainbow", at.x, 22.0);
    let filled = (sim.towards_rainbow() * f32::from(BEADS)) as u8;
    for i in 0..BEADS {
        let turn = f32::from(i) / f32::from(BEADS) * TAU - FRAC_PI_2;
        let bead = at + Vec2::from_angle(turn) * 27.0;
        // Those that are filled are larger too.
        if i < filled {
            let colour = wool::rainbow(f32::from(i) / f32::from(BEADS));
            draw::disc(bead.x, bead.y, 7.0, colour);
        } else {
            draw::disc(bead.x, bead.y, 4.0, draw::EMPTY);
        }
    }
    let beat = 1.0 + (clock * 3.0).sin() * 0.05;
    wool::draw_badge(at, RAINBOW, 1.1 * beat);
}
