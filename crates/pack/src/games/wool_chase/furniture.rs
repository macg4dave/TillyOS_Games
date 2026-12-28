//! Things a cat runs along. Each is drawn below a flat, clear top edge, so that
//! what she lands on is always obvious, with the dark outline that marks
//! everything she can touch.

use kit::{HEIGHT, draw, palette, props};
use macroquad::prelude::*;

/// Where one piece goes: its top edge, and the room's fabric colours.
#[derive(Clone, Copy)]
pub struct Spot {
    pub left: f32,
    pub top: f32,
    pub wide: f32,
    pub fabric: Color,
    pub shade: Color,
}

pub struct Piece {
    pub draw: fn(Spot),
    /// Whether she bounces on it.
    pub soft: bool,
}

pub const fn hard(draw: fn(Spot)) -> Piece {
    Piece { draw, soft: false }
}

pub const fn soft(draw: fn(Spot)) -> Piece {
    Piece { draw, soft: true }
}

/// Below the bottom of the screen, even while it shakes.
const DOWN: f32 = HEIGHT + 60.0;
const LINE: f32 = 4.0;
const SHINE: Color = Color::from_hex(0xCB8C5C);
const STEEL: Color = Color::from_hex(0xC9D3DE);
const DARK_STEEL: Color = Color::from_hex(0x8593A6);
const CREAM: Color = Color::from_hex(0xF6EBDD);

/// Blends `a` toward `b` by `amount`, so highlights stay opaque.
fn mix(a: Color, b: Color, amount: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * amount,
        a.g + (b.g - a.g) * amount,
        a.b + (b.b - a.b) * amount,
        1.0,
    )
}

/// An outlined box with rounded corners.
fn boxed(x: f32, y: f32, wide: f32, tall: f32, radius: f32, colour: Color) {
    let outside = Rect::new(x - LINE, y - LINE, wide + LINE * 2.0, tall + LINE * 2.0);
    draw::panel(outside, radius + LINE, palette::INK);
    draw::panel(Rect::new(x, y, wide, tall), radius, colour);
}

/// Splits a width into equal parts about this wide. Gives each part's left edge
/// and the width they share.
fn parts(left: f32, wide: f32, about: f32) -> (impl Iterator<Item = f32>, f32) {
    let count = (wide / about).round().max(1.0);
    let each = wide / count;
    ((0..count as u32).map(move |i| left + i as f32 * each), each)
}

/// A wooden top, for whatever stands under it.
fn wooden_top(spot: Spot, thick: f32) {
    let Spot {
        left, top, wide, ..
    } = spot;
    boxed(left, top, wide, thick, 0.0, palette::DARK_WOOD);
    draw_rectangle(left, top, wide, thick * 0.55, palette::WOOD);
    draw_rectangle(left, top, wide, 5.0, SHINE);
}

pub fn table(spot: Spot) {
    for x in [spot.left + 26.0, spot.left + spot.wide - 54.0] {
        boxed(x, spot.top + 20.0, 28.0, DOWN, 0.0, palette::DARK_WOOD);
    }
    wooden_top(spot, 34.0);
}

pub fn shelf(spot: Spot) {
    for x in [spot.left + 40.0, spot.left + spot.wide - 52.0] {
        let y = spot.top + 14.0;
        let (a, b, c) = (vec2(x, y), vec2(x + 12.0, y), vec2(x + 6.0, y + 34.0));
        draw_triangle(a, b, c, palette::INK);
    }
    wooden_top(spot, 18.0);
}

/// She runs along the back of it.
pub fn sofa(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        shade,
    } = spot;
    boxed(left, top, wide, DOWN - top, 20.0, fabric);
    draw_rectangle(
        left + 20.0,
        top + 5.0,
        wide - 40.0,
        7.0,
        mix(fabric, CREAM, 0.45),
    );
    let (cushions, each) = parts(left + 48.0, wide - 96.0, 190.0);
    for x in cushions {
        // A buttoned back cushion over a seat cushion.
        boxed(x + 4.0, top + 34.0, each - 8.0, 90.0, 18.0, fabric);
        draw_circle(x + each / 2.0, top + 78.0, 6.0, shade);
        boxed(x + 2.0, top + 116.0, each - 4.0, 46.0, 16.0, shade);
    }
    boxed(
        left + 40.0,
        top + 164.0,
        wide - 80.0,
        DOWN - top,
        0.0,
        fabric,
    );
    for x in [left, left + wide - 54.0] {
        boxed(x, top + 78.0, 54.0, DOWN - top, 24.0, fabric);
        draw_circle(x + 27.0, top + 106.0, 13.0, shade);
    }
}

pub fn bed(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        ..
    } = spot;
    for x in [left + 14.0, left + wide - 40.0] {
        boxed(x, top + 60.0, 26.0, DOWN, 0.0, palette::DARK_WOOD);
    }
    boxed(left + 4.0, top + 84.0, wide - 8.0, 40.0, 6.0, palette::WOOD);
    boxed(left, top, wide, 92.0, 18.0, CREAM);
    for x in parts(left, wide, 60.0).0.skip(1) {
        draw_circle(x, top + 74.0, 4.0, Color::from_hex(0xD9C7B4));
    }
    // The pillow is level with the covers, so nothing sticks up in her way.
    boxed(left + 10.0, top, 120.0, 46.0, 20.0, palette::PAPER);
    let covers = left + 150.0;
    let across = left + wide - covers;
    boxed(covers, top, across, 60.0, 14.0, fabric);
    let (folds, each) = parts(covers, across, 56.0);
    for x in folds {
        draw_circle(x + each / 2.0, top + 58.0, each / 2.0 + LINE, palette::INK);
        draw_circle(x + each / 2.0, top + 58.0, each / 2.0, fabric);
    }
    draw_rectangle(covers, top + 8.0, across, 50.0, fabric);
    for x in parts(covers, across, 90.0).0 {
        draw::heart(x + 45.0, top + 34.0, 11.0, palette::PAPER);
    }
}

pub fn drawers(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        ..
    } = spot;
    boxed(
        left + 8.0,
        top + 10.0,
        wide - 16.0,
        DOWN - top,
        0.0,
        palette::DARK_WOOD,
    );
    let (columns, each) = parts(left + 18.0, wide - 36.0, 180.0);
    for x in columns {
        for row in 0..4_u8 {
            let y = top + 40.0 + f32::from(row) * 72.0;
            boxed(x + 8.0, y, each - 16.0, 56.0, 6.0, palette::WOOD);
            draw_rectangle(x + 14.0, y + 5.0, each - 28.0, 4.0, SHINE);
            draw_circle(x + each / 2.0, y + 30.0, 10.0, palette::INK);
            draw_circle(x + each / 2.0, y + 30.0, 7.0, fabric);
        }
    }
    wooden_top(spot, 22.0);
}

pub fn piano(spot: Spot) {
    let Spot {
        left, top, wide, ..
    } = spot;
    let (body, sheen) = (Color::from_hex(0x5B3A4E), Color::from_hex(0x7A5069));
    boxed(left, top, wide, DOWN - top, 6.0, body);
    draw_rectangle(left + 6.0, top + 4.0, wide - 12.0, 6.0, sheen);
    let (panels, across) = parts(left + 24.0, wide - 48.0, 240.0);
    for x in panels {
        draw_rectangle(x + 8.0, top + 26.0, across - 16.0, 44.0, sheen);
        draw_rectangle(x + 13.0, top + 31.0, across - 26.0, 34.0, body);
    }
    boxed(
        left + 10.0,
        top + 84.0,
        wide - 20.0,
        44.0,
        0.0,
        palette::PAPER,
    );
    let (keys, each) = parts(left + 10.0, wide - 20.0, 22.0);
    for (i, x) in keys.enumerate() {
        if i > 0 {
            draw_rectangle(x - 1.5, top + 84.0, 3.0, 44.0, palette::INK);
        }
        // Black keys come in twos and threes.
        if matches!(i % 7, 1 | 2 | 4 | 5 | 6) {
            draw_rectangle(x - each * 0.3, top + 84.0, each * 0.6, 26.0, palette::INK);
        }
    }
    boxed(left, top + 130.0, wide, 16.0, 4.0, sheen);
}

pub fn low_bookcase(spot: Spot) {
    let Spot {
        left, top, wide, ..
    } = spot;
    boxed(
        left + 6.0,
        top + 10.0,
        wide - 12.0,
        DOWN - top,
        0.0,
        palette::DARK_WOOD,
    );
    let colours = [
        palette::LAVENDER,
        palette::CORAL,
        palette::TEAL,
        palette::MULBERRY,
        palette::GOLD,
    ];
    for row in 0..3_usize {
        let base = top + 128.0 + row as f32 * 108.0;
        draw_rectangle(
            left + 20.0,
            base - 92.0,
            wide - 40.0,
            92.0,
            Color::from_hex(0x4A2C22),
        );
        let (books, each) = parts(left + 24.0, wide - 48.0, 27.0);
        for (i, x) in books.enumerate() {
            // A fixed pattern that looks unplanned, with a gap now and then.
            let mix = (i * 5 + row * 3) % 11;
            if mix != 7 {
                let tall = 56.0 + (mix % 5) as f32 * 7.0;
                draw_rectangle(x, base - tall, each - 2.0, tall, palette::INK);
                draw_rectangle(
                    x + 2.0,
                    base - tall + 2.0,
                    each - 6.0,
                    tall - 2.0,
                    colours[mix % colours.len()],
                );
                draw_rectangle(x + 2.0, base - tall + 12.0, each - 6.0, 4.0, CREAM);
            }
        }
    }
    wooden_top(spot, 22.0);
}

/// A stone worktop, for the kitchen units.
fn worktop(spot: Spot) {
    let Spot {
        left, top, wide, ..
    } = spot;
    boxed(left, top, wide, 24.0, 4.0, CREAM);
    draw_rectangle(
        left + 2.0,
        top + 15.0,
        wide - 4.0,
        8.0,
        Color::from_hex(0xCDBBA7),
    );
}

pub fn counter(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        shade,
    } = spot;
    boxed(left + 6.0, top + 20.0, wide - 12.0, DOWN - top, 0.0, shade);
    let (doors, each) = parts(left + 12.0, wide - 24.0, 150.0);
    for (i, x) in doors.enumerate() {
        boxed(x + 8.0, top + 42.0, each - 16.0, 40.0, 6.0, fabric);
        boxed(x + each / 2.0 - 20.0, top + 56.0, 40.0, 7.0, 3.0, CREAM);
        boxed(x + 8.0, top + 98.0, each - 16.0, DOWN - top, 6.0, fabric);
        let handle = if i % 2 == 0 {
            x + each - 30.0
        } else {
            x + 22.0
        };
        boxed(handle, top + 116.0, 8.0, 40.0, 4.0, CREAM);
    }
    worktop(spot);
}

pub fn cooker(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        ..
    } = spot;
    boxed(left + 4.0, top + 6.0, wide - 8.0, DOWN - top, 6.0, STEEL);
    let (ovens, each) = parts(left + 10.0, wide - 20.0, 300.0);
    for x in ovens {
        for knob in 0..4_u8 {
            let at = x + each * (f32::from(knob) + 1.0) / 5.0;
            draw_circle(at, top + 48.0, 14.0, palette::INK);
            draw_circle(at, top + 48.0, 10.0, fabric);
            draw_rectangle(at - 2.0, top + 38.0, 4.0, 11.0, palette::PAPER);
        }
        boxed(x + 22.0, top + 88.0, each - 44.0, 10.0, 5.0, DARK_STEEL);
        boxed(
            x + 22.0,
            top + 116.0,
            each - 44.0,
            120.0,
            14.0,
            Color::from_hex(0x4A3040),
        );
        // Something is baking.
        draw::panel(
            Rect::new(x + 36.0, top + 130.0, each - 72.0, 92.0),
            10.0,
            Color::from_hex(0xE88A4A),
        );
        draw_circle(x + each / 2.0, top + 190.0, 26.0, Color::from_hex(0xF7C98A));
        draw_rectangle(
            x + 36.0,
            top + 194.0,
            each - 72.0,
            6.0,
            Color::from_hex(0x4A3040),
        );
    }
    boxed(left, top, wide, 14.0, 3.0, DARK_STEEL);
}

pub fn washer(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        ..
    } = spot;
    let (machines, each) = parts(left, wide, 210.0);
    for x in machines {
        boxed(
            x + 4.0,
            top + 20.0,
            each - 8.0,
            DOWN - top,
            8.0,
            palette::PAPER,
        );
        boxed(x + 18.0, top + 40.0, 64.0, 20.0, 4.0, STEEL);
        for light in 0..3_u8 {
            draw_circle(
                x + each - 34.0 - f32::from(light) * 20.0,
                top + 50.0,
                6.0,
                fabric,
            );
        }
        let middle = vec2(x + each / 2.0, top + 142.0);
        draw_circle(middle.x, middle.y, 66.0, palette::INK);
        draw_circle(middle.x, middle.y, 61.0, STEEL);
        draw_circle(middle.x, middle.y, 46.0, palette::INK);
        draw_circle(middle.x, middle.y, 42.0, Color::from_hex(0x8FD0E8));
        let turn = get_time() as f32 * 3.0;
        for (i, colour) in [palette::CORAL, palette::MULBERRY, palette::GOLD]
            .into_iter()
            .enumerate()
        {
            let at = middle + Vec2::from_angle(turn + i as f32 * 2.1) * 20.0;
            draw_circle(at.x, at.y, 14.0, colour);
        }
    }
    worktop(spot);
}

pub fn workbench(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        ..
    } = spot;
    for x in [left + 16.0, left + wide - 46.0] {
        boxed(x, top + 20.0, 30.0, DOWN, 0.0, DARK_STEEL);
    }
    // Bits and pieces on the shelf below.
    let (tubs, each) = parts(left + 60.0, wide - 120.0, 110.0);
    for (i, x) in tubs.enumerate() {
        let colour = [fabric, palette::CORAL, palette::GOLD][i % 3];
        boxed(x + 10.0, top + 86.0, each - 20.0, 56.0, 6.0, colour);
        boxed(
            x + each / 2.0 - 18.0,
            top + 100.0,
            36.0,
            16.0,
            3.0,
            palette::PAPER,
        );
    }
    boxed(left + 30.0, top + 142.0, wide - 60.0, 16.0, 0.0, STEEL);
    wooden_top(spot, 40.0);
    for x in parts(left, wide, 130.0).0.skip(1) {
        draw_circle(x, top + 28.0, 4.0, palette::INK);
    }
}

pub fn flight_case(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        shade,
    } = spot;
    boxed(left, top, wide, DOWN - top, 8.0, fabric);
    let (cases, each) = parts(left, wide, 260.0);
    for x in cases {
        draw_rectangle(x + 14.0, top + 58.0, each - 28.0, DOWN - top, shade);
        boxed(x + 1.0, top, 14.0, DOWN - top, 0.0, STEEL);
        boxed(x + each - 15.0, top, 14.0, DOWN - top, 0.0, STEEL);
        boxed(
            x + each / 2.0 - 44.0,
            top + 86.0,
            88.0,
            34.0,
            8.0,
            palette::INK,
        );
        boxed(x + each / 2.0 - 30.0, top + 98.0, 60.0, 10.0, 5.0, STEEL);
        for latch in [0.25, 0.75] {
            boxed(x + each * latch - 12.0, top + 34.0, 24.0, 36.0, 4.0, STEEL);
        }
    }
    boxed(left, top, wide, 14.0, 4.0, STEEL);
    draw_rectangle(left, top + 44.0, wide, 5.0, palette::INK);
}

pub fn garden_bench(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        shade,
    } = spot;
    for x in [left + 24.0, left + wide - 50.0] {
        boxed(x, top + 10.0, 26.0, DOWN, 0.0, shade);
    }
    for row in 0..3_u8 {
        let y = top + f32::from(row) * 38.0;
        boxed(left, y, wide, 24.0, 8.0, fabric);
        draw_rectangle(
            left + 8.0,
            y + 4.0,
            wide - 16.0,
            4.0,
            mix(fabric, CREAM, 0.5),
        );
    }
    boxed(left - 2.0, top + 128.0, wide + 4.0, 26.0, 8.0, fabric);
}

/// Greenhouse staging, with pots kept underneath.
pub fn staging(spot: Spot) {
    let Spot {
        left, top, wide, ..
    } = spot;
    for x in [left + 14.0, left + wide - 34.0] {
        boxed(x, top + 16.0, 20.0, DOWN, 0.0, STEEL);
    }
    let shelf = top + 150.0;
    for (i, x) in parts(left + 50.0, wide - 100.0, 96.0).0.enumerate() {
        let x = x + 48.0;
        for (dx, dy) in [(-24.0, -76.0), (24.0, -76.0), (0.0, -92.0)] {
            props::leaf(vec2(x, shelf - 34.0), vec2(x + dx, shelf + dy), 10.0);
        }
        let colour = if i % 2 == 0 {
            palette::CORAL
        } else {
            palette::TEAL
        };
        props::pot(x, shelf, 25.0, 42.0, palette::INK);
        props::pot(x, shelf - 3.0, 21.0, 36.0, colour);
    }
    boxed(left + 6.0, shelf, wide - 12.0, 14.0, 0.0, STEEL);
    boxed(left, top, wide, 24.0, 2.0, palette::WOOD);
    for x in parts(left, wide, 34.0).0.skip(1) {
        draw_rectangle(x - 2.0, top, 4.0, 24.0, palette::DARK_WOOD);
    }
    draw_rectangle(left, top, wide, 4.0, SHINE);
}

pub fn cardboard_boxes(spot: Spot) {
    let Spot {
        left, top, wide, ..
    } = spot;
    let (card, dark) = (Color::from_hex(0xC98F5E), Color::from_hex(0xA87247));
    let (boxes, each) = parts(left, wide, 230.0);
    for (i, x) in boxes.enumerate() {
        boxed(x + 2.0, top, each - 4.0, 136.0, 3.0, card);
        draw_rectangle(
            x + 2.0,
            top + 2.0,
            each - 4.0,
            12.0,
            Color::from_hex(0xDDA878),
        );
        draw_rectangle(x + each / 2.0 - 16.0, top, 32.0, 54.0, CREAM);
        if i % 2 == 0 {
            draw::heart(x + each * 0.24, top + 92.0, 11.0, palette::PAPER);
        } else {
            for bar in 0..3_u8 {
                draw_rectangle(
                    x + 24.0,
                    top + 82.0 + f32::from(bar) * 13.0,
                    56.0,
                    5.0,
                    dark,
                );
            }
        }
        boxed(x + 2.0, top + 144.0, each - 4.0, DOWN - top, 3.0, dark);
        draw_rectangle(x + each / 2.0 - 16.0, top + 144.0, 32.0, 40.0, CREAM);
    }
}

pub fn trunk(spot: Spot) {
    let Spot {
        left,
        top,
        wide,
        fabric,
        shade,
    } = spot;
    boxed(left, top, wide, DOWN - top, 16.0, fabric);
    draw_rectangle(left, top + 62.0, wide, 6.0, palette::INK);
    draw_rectangle(left, top + 68.0, wide, DOWN - top, shade);
    let (trunks, each) = parts(left, wide, 320.0);
    for x in trunks {
        for strap in [0.18, 0.82] {
            boxed(
                x + each * strap - 13.0,
                top,
                26.0,
                DOWN - top,
                0.0,
                palette::DARK_WOOD,
            );
            boxed(
                x + each * strap - 10.0,
                top + 52.0,
                20.0,
                26.0,
                3.0,
                palette::GOLD,
            );
        }
        boxed(
            x + each / 2.0 - 24.0,
            top + 46.0,
            48.0,
            46.0,
            6.0,
            palette::GOLD,
        );
        draw_circle(x + each / 2.0, top + 66.0, 7.0, palette::INK);
        draw_rectangle(x + each / 2.0 - 3.0, top + 66.0, 6.0, 16.0, palette::INK);
    }
}
