//! The board in Cable Tangle: the room behind it, the tiles in its squares and
//! what is in the way.

use super::board::{BOARDS, COLUMNS, Cell, LEFT, Leg, Place, RIGHT, ROWS};
use super::gadgets::gadget;
use super::pieces::{self, Held};
use super::sim::Sim;
use kit::cast::Prop;
use kit::props::Props;
use kit::{HEIGHT, WIDTH, draw, palette};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// The tile in hand, shown where it would go.
const GHOST: Color = Color::from_hex(0x9C8FC2);
const SCREWED: Color = Color::from_hex(0xCB8C5C);
pub const JOINED: Color = Color::from_hex(0x4FD6CC);

/// The width of a square.
pub const SIZE: f32 = 88.0;
pub const CORNER: Vec2 = vec2(
    (WIDTH - COLUMNS as f32 * SIZE) / 2.0,
    (HEIGHT - ROWS as f32 * SIZE) / 2.0,
);

macro_rules! bench {
    ($name:literal) => {
        include_bytes!(concat!(
            "../../../../../assets/pictures/benches/",
            $name,
            ".png"
        ))
    };
}

/// It gets later every three boards. The squares are painted on.
pub const PICTURES: [&[u8]; 3] = [bench!("day"), bench!("evening"), bench!("night")];

pub fn picture_of(board: usize) -> usize {
    board.min(BOARDS - 1) * PICTURES.len() / BOARDS
}

pub fn middle((row, column): Place) -> Vec2 {
    CORNER + (vec2(column as f32, row as f32) + 0.5) * SIZE
}

pub fn square_at(point: Vec2) -> Option<Place> {
    let at = (point - CORNER) / SIZE;
    let on_board = at.x >= 0.0 && at.y >= 0.0 && at.x < COLUMNS as f32 && at.y < ROWS as f32;
    on_board.then_some((at.y as usize, at.x as usize))
}

/// Seconds for one thing to drop into its square, and between neighbours.
const DROPS: f32 = 0.22;
const APART: f32 = 0.018;
/// Seconds until everything is in its square.
pub const LAID: f32 = DROPS + APART * (ROWS + COLUMNS) as f32;

/// What changes from frame to frame.
pub struct Moment {
    pub clock: f32,
    /// Seconds since the board was laid out.
    pub laid: f32,
    /// The square touched last, and seconds since then.
    pub touched: (Place, f32),
}

impl Moment {
    /// Where something in this square is now, unless it is still to come.
    fn at(&self, place: Place) -> Option<Vec2> {
        let wait = (place.0 + place.1) as f32 * APART;
        let left = 1.0 - ((self.laid - wait) / DROPS).min(1.0);
        (left < 1.0).then(|| middle(place) - vec2(0.0, left * left * 30.0))
    }

    /// How large a tile is: it gives a little when touched.
    fn size(&self, place: Place) -> f32 {
        let (touched, since) = self.touched;
        if touched == place && since < 0.16 {
            SIZE * (1.0 + (since / 0.16 * PI).sin() * 0.07)
        } else {
            SIZE
        }
    }
}

/// A string of lights along the frame: one for each board, lit once the PC is.
pub fn draw_lights(sim: &Sim, clock: f32) {
    let lit = sim.number + usize::from(sim.lit());
    let hook = |i: usize| vec2(CORNER.x + i as f32 * SIZE, 28.0);
    for i in 0..BOARDS {
        let (from, to) = (hook(i), hook(i + 1));
        let low = (from + to) / 2.0 + vec2(0.0, 4.0);
        draw::line(from.x, from.y, low.x, low.y, 3.0, palette::INK);
        draw::line(low.x, low.y, to.x, to.y, 3.0, palette::INK);
        let on = i < lit;
        let bulb = low + vec2(0.0, 7.0);
        if on {
            // They take turns to be a little brighter.
            let beat = (clock * 1.6 + i as f32 * 2.1).sin() * 0.12;
            let warm = Color::from_hex(0xFFE9A8).with_alpha(0.75 + beat);
            draw::glow(bulb.x, bulb.y, 32.0, warm);
        }
        draw::panel(
            Rect::new(bulb.x - 5.0, bulb.y - 10.0, 10.0, 8.0),
            2.0,
            palette::INK,
        );
        // Those that are lit are larger too.
        let (size, glass) = if on {
            (7.5, palette::GOLD)
        } else {
            (5.0, Color::from_hex(0x6B6480))
        };
        draw::disc(bulb.x, bulb.y, size + 2.5, palette::INK);
        draw::disc(bulb.x, bulb.y, size, glass);
        let shine = if on { WHITE } else { pieces::OFF };
        draw::disc(bulb.x - 2.0, bulb.y - 2.0, size * 0.35, shine);
    }
}

pub fn draw_tiles(sim: &Sim, now: &Moment) {
    let empty = sim.board.get(sim.cursor) == Cell::Empty;
    if let Some(tile) = sim.queue.front().filter(|_| empty && !sim.resting()) {
        pieces::tile(middle(sim.cursor), SIZE * 0.84, *tile, Held::Loose, GHOST);
    }
    for (place, cell) in sim.board.cells() {
        if let (Cell::Tile(tile), Some(at)) = (cell, now.at(place)) {
            let (held, plate) = if tile.fixed {
                (Held::Screwed, SCREWED)
            } else {
                (Held::Sewn, pieces::PLATE)
            };
            pieces::tile(at, now.size(place), tile, held, plate);
        }
    }
    if now.laid < LAID {
        return;
    }
    // The cable from the socket: a light stripe along what is joined, and
    // sparks along what has power.
    let cable = sim.board.cable();
    let legs = &cable.legs;
    let draw_leg = |i: usize, leg: &Leg| {
        let (at, run) = (middle(leg.place), (leg.from, leg.to));
        pieces::run(at, SIZE, run, 1.0, JOINED);
        let power = sim.power - i as f32;
        if sim.live() && power > 0.0 {
            pieces::run(at, SIZE, run, power.min(1.0), palette::GOLD);
        }
    };
    for (i, leg) in legs.iter().enumerate() {
        draw_leg(i, leg);
    }
    // The upper cable of a crossing goes on again, over the lower one.
    for (i, leg) in legs.iter().enumerate() {
        if let Cell::Tile(tile) = sim.board.get(leg.place)
            && tile.runs().count() == 2
            && matches!(leg.from, Some(LEFT | RIGHT))
        {
            pieces::outline(middle(leg.place), SIZE, (leg.from, leg.to), 0.55);
            draw_leg(i, leg);
        }
    }
    for (leg, place, on) in sim.gadgets() {
        let from = pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), 0.5);
        let colour = if on { palette::GOLD } else { JOINED };
        // It goes in near the foot, where each of them has room for it.
        let way = (middle(leg.place) - middle(place)) / SIZE;
        let foot = middle(place) + way * 24.0 + vec2(0.0, 18.0 * way.x.abs());
        pieces::lead(from, foot, colour);
    }
    if let Some(last) = legs.last().filter(|_| !cable.arrives)
        && let Some(side) = last.to
    {
        let end = pieces::along_run(middle(last.place), SIZE, (last.from, last.to), 1.0);
        let reached = sim.live() && sim.power + 1.0 >= legs.len() as f32;
        let colour = if reached { palette::GOLD } else { JOINED };
        pieces::plug(end, side, colour);
    }
    if sim.live() {
        draw_power(sim, legs, now.clock);
    }
}

/// Sparks along what has power, and a larger one at its head.
fn draw_power(sim: &Sim, legs: &[Leg], clock: f32) {
    for (i, leg) in legs.iter().enumerate().take(sim.power as usize + 1) {
        let point =
            |along: f32| pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), along);
        let head = (sim.power - i as f32).min(1.0);
        let along = (clock * 1.6).fract();
        if along < head {
            let spark = point(along);
            draw::disc(spark.x, spark.y, 8.0, palette::INK);
            draw::disc(spark.x, spark.y, 6.0, WHITE);
        }
        if head < 1.0 && !sim.lit() {
            let tip = point(head);
            let size = 16.0 + (clock * 14.0).sin() * 2.0;
            draw::glow(tip.x, tip.y, 46.0, palette::GOLD.with_alpha(0.8));
            pieces::spark(tip, size + 5.0, palette::INK);
            pieces::spark(tip, size, palette::PAPER);
        }
    }
}

pub fn draw_ends(sim: &Sim, props: &Props, now: &Moment) {
    for leg in sim.board.ends() {
        let Some(at) = now.at(leg.place) else {
            continue;
        };
        if leg.from.is_none() {
            pieces::socket(at, sim.live());
        } else {
            // The plug at the back of the PC.
            pieces::outline(at, SIZE, (leg.from, None), 1.0);
            let colour = if sim.lit() {
                palette::GOLD
            } else {
                pieces::OFF
            };
            pieces::run(at, SIZE, (leg.from, None), 1.0, colour);
            pieces::pc(at, sim.lit(), now.clock);
        }
    }
    for (place, cell) in sim.board.cells() {
        let (Cell::Block(look), Some(at)) = (cell, now.at(place)) else {
            continue;
        };
        if cell == Cell::DUSTY {
            continue;
        }
        if cell.is_gadget() {
            let mut gadgets = sim.gadgets();
            let on = gadgets.any(|(_, it, on)| on && it == place);
            gadget(look, at, on, now.clock);
            continue;
        }
        let foot = at + vec2(0.0, SIZE / 2.0 - 6.0);
        draw::shadow(foot, 84.0, 0.0);
        match look % 3 {
            1 => props.draw(Prop::Plant, foot.x, foot.y + 4.0, 0.0),
            2 => props.draw(Prop::Books, foot.x, foot.y - 6.0, 0.0),
            _ => props.draw(Prop::Mug, foot.x, foot.y - 6.0, 0.0),
        }
    }
}

/// Fish and an alarm clock on the board. One under a tile peeks out of the
/// corner until it is won.
pub fn draw_prizes(sim: &Sim, now: &Moment) {
    let spot = |place: Place| {
        let at = now.at(place)?;
        Some(if sim.board.get(place) == Cell::Empty {
            let bob = (now.clock * 3.0).sin() * 2.0;
            let light = palette::PAPER.with_alpha(0.3);
            draw::glow(at.x, at.y, 42.0, light);
            (at + vec2(0.0, bob), 1.0)
        } else {
            (at + vec2(SIZE, -SIZE) * 0.27, 0.55)
        })
    };
    let left = sim.board.treats.iter().filter(|fish| !sim.powered(**fish));
    for (at, size) in left.filter_map(|place| spot(*place)) {
        pieces::fish(at, size);
    }
    // More time is no use once the power is on.
    let alarm = sim.board.alarm.filter(|_| !sim.live());
    if let Some((at, size)) = alarm.and_then(spot) {
        pieces::alarm(at, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_later_every_three_boards_and_stays_night_once_won() {
        let pictures = [0, 2, 3, 5, 6, 8, BOARDS].map(picture_of);
        assert_eq!(pictures, [0, 0, 1, 1, 2, 2, 2]);
    }

    #[test]
    fn everything_on_a_new_board_lands_in_its_square_in_time() {
        let now = |laid| Moment {
            clock: 0.0,
            laid,
            touched: ((0, 0), 9.0),
        };
        for place in [(0, 0), (3, 4), (ROWS - 1, COLUMNS - 1)] {
            assert_eq!(now(0.0).at(place), None);
            let at = now(LAID).at(place).unwrap();
            assert!((at - middle(place)).length() < 0.1);
        }
    }

    #[test]
    fn the_pointer_finds_every_square_and_nothing_beside_them() {
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                assert_eq!(square_at(middle((row, column))), Some((row, column)));
            }
        }
        let far = CORNER + vec2(COLUMNS as f32, ROWS as f32) * SIZE;
        for beside in [CORNER - vec2(1.0, -5.0), CORNER - vec2(-5.0, 1.0), far] {
            assert_eq!(square_at(beside), None);
        }
    }
}
