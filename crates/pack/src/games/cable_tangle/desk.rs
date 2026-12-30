//! The desk in Cable Tangle: its squares, the tiles on them and what is in the way.

use super::board::{COLUMNS, Cell, LEFT, Leg, Place, RIGHT, ROWS};
use super::pieces;
use super::sim::Sim;
use kit::cast::Prop;
use kit::props::Props;
use kit::{HEIGHT, WIDTH, draw, palette};
use macroquad::prelude::*;

const WALL: Color = Color::from_hex(0x7FB0AC);
const STRIPE: Color = Color::from_hex(0x74A4A0);
const DESK: Color = Color::from_hex(0x3A2F58);
const SQUARE: Color = Color::from_hex(0x4B3D70);
/// The tile in hand, shown where it would go.
const GHOST: Color = Color::from_hex(0x6F609A);
const SCREWED: Color = Color::from_hex(0xCB8C5C);
pub const JOINED: Color = Color::from_hex(0x4FD6CC);

/// The width of a square.
pub const SIZE: f32 = 88.0;
pub const CORNER: Vec2 = vec2(
    (WIDTH - COLUMNS as f32 * SIZE) / 2.0,
    (HEIGHT - ROWS as f32 * SIZE) / 2.0,
);

pub fn middle((row, column): Place) -> Vec2 {
    CORNER + (vec2(column as f32, row as f32) + 0.5) * SIZE
}

pub fn square_at(point: Vec2) -> Option<Place> {
    let at = (point - CORNER) / SIZE;
    let on_board = at.x >= 0.0 && at.y >= 0.0 && at.x < COLUMNS as f32 && at.y < ROWS as f32;
    on_board.then_some((at.y as usize, at.x as usize))
}

pub fn draw_desk() {
    // Side by side rather than in layers, as this GPU is slow to paint over.
    let tall = HEIGHT + 80.0;
    let edge = CORNER.x - 14.0;
    for (side, inward) in [(-40.0, edge), (WIDTH - edge, WIDTH + 40.0)] {
        draw_rectangle(side, -40.0, inward - side, tall, WALL);
        for i in 0..4_u8 {
            let x = side + 20.0 + f32::from(i) * 70.0;
            draw_rectangle(x, -40.0, 30.0, tall, STRIPE);
        }
    }
    let wide = WIDTH - edge * 2.0;
    draw_rectangle(edge, -40.0, wide, CORNER.y + 26.0, palette::WOOD);
    let low = HEIGHT - CORNER.y + 14.0;
    draw_rectangle(edge, low, wide, CORNER.y + 26.0, palette::WOOD);
    // One fill with lines over it, rather than a desk under 63 squares.
    draw_rectangle(edge, CORNER.y - 14.0, wide, low - CORNER.y + 14.0, SQUARE);
    let board = vec2(COLUMNS as f32, ROWS as f32) * SIZE;
    for column in 0..=COLUMNS {
        let x = CORNER.x + column as f32 * SIZE - 2.0;
        draw_rectangle(x, CORNER.y, 4.0, board.y, DESK);
    }
    for row in 0..=ROWS {
        let y = CORNER.y + row as f32 * SIZE - 2.0;
        draw_rectangle(CORNER.x, y, board.x, 4.0, DESK);
    }
}

pub fn draw_tiles(sim: &Sim, clock: f32) {
    let empty = sim.board.get(sim.cursor) == Cell::Empty;
    if let Some(tile) = sim.queue.front().filter(|_| empty && !sim.resting()) {
        pieces::tile(middle(sim.cursor), SIZE * 0.86, *tile, GHOST);
    }
    for (place, cell) in sim.board.cells() {
        if let Cell::Tile(tile) = cell {
            let plate = if tile.fixed { SCREWED } else { pieces::PLATE };
            pieces::tile(middle(place), SIZE, tile, plate);
        }
    }
    // The cable from the socket: a light stripe along what is joined, and
    // sparks along what has power.
    let legs = sim.board.cable().legs;
    let cable = |i: usize, leg: &Leg| {
        let (at, run) = (middle(leg.place), (leg.from, leg.to));
        pieces::run(at, SIZE, run, 1.0, JOINED);
        let power = sim.power - i as f32;
        if sim.live() && power > 0.0 {
            pieces::run(at, SIZE, run, power.min(1.0), palette::GOLD);
        }
    };
    for (i, leg) in legs.iter().enumerate() {
        cable(i, leg);
    }
    // The upper cable of a crossing goes on again, over the lower one.
    for (i, leg) in legs.iter().enumerate() {
        if let Cell::Tile(tile) = sim.board.get(leg.place)
            && tile.runs().count() == 2
            && matches!(leg.from, Some(LEFT | RIGHT))
        {
            pieces::outline(middle(leg.place), SIZE, (leg.from, leg.to), 0.55);
            cable(i, leg);
        }
    }
    if sim.live() {
        for (i, leg) in legs.iter().enumerate().take(sim.power as usize + 1) {
            let head = (sim.power - i as f32).min(1.0);
            let along = (clock * 1.6).fract();
            if along < head {
                let spark = pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), along);
                draw::poly(spark.x, spark.y, 8, 6.0, 0.0, WHITE);
            }
            if head < 1.0 {
                let tip = pieces::along_run(middle(leg.place), SIZE, (leg.from, leg.to), head);
                let size = 16.0 + (clock * 30.0).sin() * 3.0;
                pieces::spark(tip, size + 5.0, palette::INK);
                pieces::spark(tip, size, palette::PAPER);
            }
        }
    }
}

pub fn draw_ends(sim: &Sim, props: &Props) {
    for leg in sim.board.ends() {
        let at = middle(leg.place);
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
            pieces::pc(at, sim.lit());
        }
    }
    for (place, cell) in sim.board.cells() {
        let foot = middle(place) + vec2(0.0, SIZE / 2.0 - 6.0);
        match cell {
            Cell::Block(0) => {}
            Cell::Block(look) if look % 3 == 1 => {
                props.draw(Prop::Plant, foot.x, foot.y + 4.0, 0.0)
            }
            Cell::Block(look) if look % 3 == 2 => {
                props.draw(Prop::Books, foot.x, foot.y - 10.0, 0.0)
            }
            Cell::Block(_) => props.draw(Prop::Mug, foot.x, foot.y - 10.0, 0.0),
            _ => {}
        }
    }
}

/// Fish and an alarm clock on the desk. One under a tile peeks out of the
/// corner until it is won.
pub fn draw_prizes(sim: &Sim, clock: f32) {
    let spot = |place: Place| {
        if sim.board.get(place) == Cell::Empty {
            let bob = (clock * 3.0).sin() * 2.0;
            (middle(place) + vec2(0.0, bob), 1.0)
        } else {
            (middle(place) + vec2(SIZE, -SIZE) * 0.27, 0.55)
        }
    };
    for place in sim
        .board
        .treats
        .iter()
        .filter(|place| !sim.powered(**place))
    {
        let (at, size) = spot(*place);
        pieces::fish(at, size);
    }
    // More time is no use once the power is on.
    if let Some(place) = sim.board.alarm.filter(|_| !sim.live()) {
        let (at, size) = spot(place);
        pieces::alarm(at, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
