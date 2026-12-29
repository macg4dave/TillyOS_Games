//! What each room looks like: its colours, its walls and what stands in it.
//!
//! Rooms stay softer than what she runs on and into: middling wall colours that
//! a black cat stands out from, and no dark outlines.
//!
//! To add a room, add it to [`ROOMS`] and draw its far wall in `scenery.rs`.

use super::super::furniture::{self, Piece, on};
use super::scenery::{self, slab};
use kit::{Ground, WIDTH, draw, palette};
use macroquad::prelude::*;

/// How far the far wall moves for each step Dusty takes.
const DISTANT: f32 = 0.2;
/// The scenery repeats after this many pixels.
pub const SPAN: f32 = 900.0;
pub const FLOOR: f32 = 610.0;
pub const CREAM: Color = Color::from_hex(0xF6EBDD);

pub struct Room {
    wall: Color,
    /// Stripes or tiles, a little different from the wall.
    pattern: Color,
    pub low: Color,
    pub trim: Color,
    /// Tiled walls instead of striped ones.
    tiled: bool,
    /// Draws one span of what stands along the far wall, from its left edge.
    scenery: fn(x: f32, clock: f32),
    /// What there is to run along, in the order it is set out.
    pub pieces: &'static [Piece],
    pub fabric: Color,
    pub shade: Color,
}

pub const ROOMS: &[Room] = &[
    // The study at night.
    Room {
        wall: Color::from_hex(0xA58CC4),
        pattern: Color::from_hex(0x9A80BB),
        low: Color::from_hex(0x7F66A3),
        trim: Color::from_hex(0xE9DDF3),
        tiled: false,
        scenery: scenery::study,
        pieces: &[
            on(Ground::Soft, furniture::sofa),
            on(Ground::Wood, furniture::table),
            on(Ground::Piano, furniture::piano),
            on(Ground::Wood, furniture::low_bookcase),
        ],
        fabric: Color::from_hex(0xC4587F),
        shade: Color::from_hex(0x9C4166),
    },
    // The kitchen in the morning.
    Room {
        wall: Color::from_hex(0x9CCFC0),
        pattern: Color::from_hex(0x8EC3B4),
        low: Color::from_hex(0x6BA596),
        trim: CREAM,
        tiled: true,
        scenery: scenery::kitchen,
        pieces: &[
            on(Ground::Stone, furniture::counter),
            on(Ground::Metal, furniture::cooker),
            on(Ground::Wood, furniture::table),
            on(Ground::Stone, furniture::washer),
        ],
        fabric: Color::from_hex(0xE98F6F),
        shade: Color::from_hex(0xC76F52),
    },
    // Ruby's bedroom in the evening.
    Room {
        wall: Color::from_hex(0xE0A0B4),
        pattern: Color::from_hex(0xD793A9),
        low: Color::from_hex(0xB56F8B),
        trim: Color::from_hex(0xFBE6EC),
        tiled: false,
        scenery: scenery::bedroom,
        pieces: &[
            on(Ground::Soft, furniture::bed),
            on(Ground::Wood, furniture::drawers),
            on(Ground::Soft, furniture::sofa),
        ],
        fabric: Color::from_hex(0x8E6CC4),
        shade: Color::from_hex(0x6E4FA3),
    },
    // The workshop, full of computers.
    Room {
        wall: Color::from_hex(0x8FA6C9),
        pattern: Color::from_hex(0x849BC0),
        low: Color::from_hex(0x647CA3),
        trim: Color::from_hex(0xDCE6F4),
        tiled: true,
        scenery: scenery::workshop,
        pieces: &[
            on(Ground::Wood, furniture::workbench),
            on(Ground::Metal, furniture::flight_case),
            on(Ground::Wood, furniture::drawers),
        ],
        fabric: Color::from_hex(0xE0A03C),
        shade: Color::from_hex(0xB97F2A),
    },
    // The plant room on a sunny day.
    Room {
        wall: Color::from_hex(0xBFD79A),
        pattern: Color::from_hex(0xB2CC8C),
        low: Color::from_hex(0x8BAA66),
        trim: Color::from_hex(0xF7F6E4),
        tiled: false,
        scenery: scenery::plant_room,
        pieces: &[
            on(Ground::Wood, furniture::garden_bench),
            on(Ground::Wood, furniture::staging),
            on(Ground::Soft, furniture::sofa),
        ],
        fabric: Color::from_hex(0x4FA6A0),
        shade: Color::from_hex(0x3A857F),
    },
    // The attic at sunset.
    Room {
        wall: Color::from_hex(0xD9A878),
        pattern: Color::from_hex(0xCD9A69),
        low: Color::from_hex(0xAB7A4E),
        trim: Color::from_hex(0xF3DDBE),
        tiled: false,
        scenery: scenery::attic,
        pieces: &[
            on(Ground::Card, furniture::cardboard_boxes),
            on(Ground::Wood, furniture::trunk),
            on(Ground::Soft, furniture::bed),
        ],
        fabric: Color::from_hex(0x5E8FA8),
        shade: Color::from_hex(0x48748B),
    },
];

impl Room {
    pub fn draw(&self, start: f32, clock: f32) {
        let scroll = start * DISTANT;
        let (left, across) = (-40.0, WIDTH + 80.0);
        // Darker near the ceiling, as in a real room.
        let shaded = |x: f32, wide: f32, colour: Color| {
            let top = draw::mix(colour, self.low, 0.35);
            let bottom = draw::mix(colour, self.trim, 0.22);
            slab(x, -40.0, wide, FLOOR + 40.0, top, bottom);
        };
        shaded(left, across, self.wall);
        if self.tiled {
            for x in tiles(scroll, 90.0) {
                shaded(x, 5.0, self.pattern);
            }
            for row in 0..7_u8 {
                draw_rectangle(
                    left,
                    f32::from(row) * 90.0 + 40.0,
                    across,
                    5.0,
                    self.pattern,
                );
            }
        } else {
            for x in tiles(scroll, 80.0) {
                shaded(x, 34.0, self.pattern);
            }
        }
        for x in tiles(scroll, SPAN) {
            if x < WIDTH + 40.0 && x > -SPAN - 40.0 {
                (self.scenery)(x, clock);
            }
        }
        let near = draw::mix(self.low, palette::INK, 0.28);
        slab(left, FLOOR, across, 150.0, self.low, near);
        draw_rectangle(left, FLOOR - 6.0, across, 10.0, self.trim);
    }
}

/// Left edges of tiles that cover the screen once `scroll` has passed.
fn tiles(scroll: f32, width: f32) -> impl Iterator<Item = f32> {
    let first = -scroll.rem_euclid(width) - width;
    let count = (WIDTH / width) as u32 + 4;
    (0..count).map(move |i| first + i as f32 * width)
}
