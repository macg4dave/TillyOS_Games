//! The rooms Dusty runs through, and when she reaches the next one.
//!
//! Rooms stay softer than what she runs on and into: middling wall colours that
//! a black cat stands out from, and no dark outlines.

use super::furniture::{self, Piece, Spot, on};
use kit::{Ground, HEIGHT, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;
use macroquad::rand::RandGenerator;

/// Seconds in one room before the way into the next appears.
const SHORTEST: f32 = 30.0;
const LONGEST: f32 = 90.0;
/// The wall between two rooms.
const WALL_WIDTH: f32 = 90.0;
/// How far the far wall moves for each step Dusty takes.
const DISTANT: f32 = 0.2;
/// Furniture repeats after this many pixels.
const SPAN: f32 = 900.0;
const FLOOR: f32 = 610.0;
/// About how wide one piece of furniture is.
const PIECE: f32 = 620.0;

const NIGHT: Color = Color::from_hex(0x2B2350);
const CREAM: Color = Color::from_hex(0xF6EBDD);

struct Room {
    wall: Color,
    /// Stripes or tiles, a little different from the wall.
    pattern: Color,
    low: Color,
    trim: Color,
    /// Tiled walls instead of striped ones.
    tiled: bool,
    /// Draws one span of furniture from its left edge.
    furnish: fn(x: f32, clock: f32),
    /// What there is to run along, in the order it is set out.
    pieces: &'static [Piece],
    fabric: Color,
    shade: Color,
}

const ROOMS: &[Room] = &[
    // The study at night.
    Room {
        wall: Color::from_hex(0xA58CC4),
        pattern: Color::from_hex(0x9A80BB),
        low: Color::from_hex(0x7F66A3),
        trim: Color::from_hex(0xE9DDF3),
        tiled: false,
        furnish: study,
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
        furnish: kitchen,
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
        furnish: bedroom,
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
        furnish: workshop,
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
        furnish: plant_room,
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
        furnish: attic,
        pieces: &[
            on(Ground::Card, furniture::cardboard_boxes),
            on(Ground::Wood, furniture::trunk),
            on(Ground::Soft, furniture::bed),
        ],
        fabric: Color::from_hex(0x5E8FA8),
        shade: Color::from_hex(0x48748B),
    },
];

/// How many pieces fill a run of furniture, and how wide each one is.
fn split(from: f32, to: f32) -> (f32, f32) {
    let count = ((to - from) / PIECE).round().max(1.0);
    (count, (to - from) / count)
}

/// The start of a room: a wall, except for the first.
struct Doorway {
    /// Where it stands in the level.
    x: f32,
    room: usize,
}

pub struct Rooms {
    rng: RandGenerator,
    /// Seconds left before the next doorway comes into sight.
    left: f32,
    /// In order along the level. The first is where the oldest room began.
    doorways: Vec<Doorway>,
}

impl Rooms {
    pub fn new(seed: u64) -> Rooms {
        let rng = RandGenerator::new();
        rng.srand(seed);
        Rooms {
            left: rng.gen_range(SHORTEST, LONGEST),
            doorways: vec![Doorway {
                x: f32::NEG_INFINITY,
                room: rng.gen_range(0, ROOMS.len() as u32) as usize,
            }],
            rng,
        }
    }

    /// `start` and `end` are where the screen is in the level.
    pub fn step(&mut self, seconds: f32, start: f32, end: f32) {
        self.left -= seconds;
        if self.left <= 0.0 {
            // Any room but the one before it.
            let further = self.rng.gen_range(1, ROOMS.len() as u32) as usize;
            let room = (self.index_at(end) + further) % ROOMS.len();
            let x = end + WALL_WIDTH;
            self.doorways.push(Doorway { x, room });
            self.left = self.rng.gen_range(SHORTEST, LONGEST);
        }
        // Forget rooms that are well out of sight.
        while self
            .doorways
            .get(1)
            .is_some_and(|next| next.x < start - WIDTH)
        {
            self.doorways.remove(0);
        }
    }

    fn index_at(&self, x: f32) -> usize {
        let doorway = self.doorways.iter().rev().find(|doorway| doorway.x <= x);
        doorway
            .or(self.doorways.first())
            .map_or(0, |doorway| doorway.room)
    }

    /// The piece at `number` in a run of furniture from `from` in the level, and
    /// the room it is in. `x` is its left edge.
    fn piece(&self, from: f32, number: usize, x: f32) -> (&Room, &Piece) {
        let room = &ROOMS[self.index_at(x)];
        // Any fixed number will do to choose where in the list to begin.
        let piece = &room.pieces[(from.abs() as usize + number) % room.pieces.len()];
        (room, piece)
    }

    /// What is underfoot at `x` in a run of furniture.
    pub fn ground_at(&self, x: f32, from: f32, to: f32) -> Ground {
        let (count, wide) = split(from, to);
        // Her paws can hang over either end.
        let number = ((x - from) / wide).clamp(0.0, count - 1.0).floor();
        self.piece(from, number as usize, from + number * wide)
            .1
            .ground
    }

    /// Draws a run of furniture of the kind found in the room it stands in.
    /// `from` and `to` are where it is in the level.
    pub fn furnish(&self, start: f32, from: f32, to: f32, top: f32, clock: f32) {
        let (count, wide) = split(from, to);
        for i in 0..count as usize {
            let x = from + i as f32 * wide;
            let left = x - start;
            if left > WIDTH + 40.0 || left + wide < -40.0 {
                continue;
            }
            let (room, piece) = self.piece(from, i, x);
            (piece.draw)(Spot {
                left,
                top,
                wide,
                fabric: room.fabric,
                shade: room.shade,
                clock,
            });
        }
    }

    /// `start` is where the left of the screen is in the level.
    pub fn draw(&self, kit: &Kit, start: f32, clock: f32) {
        let here = &ROOMS[self.index_at(start)];
        let in_sight = -WALL_WIDTH..WIDTH + WALL_WIDTH;
        let doorway = self
            .doorways
            .iter()
            .find(|doorway| in_sight.contains(&(doorway.x - start)));
        let Some(doorway) = doorway else {
            here.draw(start, clock);
            return;
        };
        let next = &ROOMS[doorway.room];
        let x = doorway.x - start;
        kit.screen.between(0.0, x, || here.draw(start, clock));
        kit.screen.between(x, WIDTH, || next.draw(start, clock));

        // The end of the wall, trimmed in the colours of the rooms it parts.
        let half = WALL_WIDTH / 2.0;
        draw_rectangle(x - half, -40.0, WALL_WIDTH, HEIGHT + 80.0, here.trim);
        draw_rectangle(x, -40.0, half, HEIGHT + 80.0, next.trim);
        draw_rectangle(x - half + 14.0, -40.0, half - 14.0, HEIGHT + 80.0, here.low);
        draw_rectangle(x, -40.0, half - 14.0, HEIGHT + 80.0, next.low);
    }
}

impl Room {
    fn draw(&self, start: f32, clock: f32) {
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
                (self.furnish)(x, clock);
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

/// A solid box that goes from one colour at the top to another at the bottom.
fn slab(x: f32, y: f32, wide: f32, tall: f32, top: Color, bottom: Color) {
    let (right, low) = (x + wide, y + tall);
    let corners = [vec2(x, y), vec2(right, y), vec2(right, low), vec2(x, low)];
    draw::blend(corners, top, bottom);
}

/// How strongly light falls into the room from a window with this sky.
fn daylight(sky: Color) -> f32 {
    ((sky.r + sky.g + sky.b) / 3.0 - 0.4).max(0.0) * 0.7
}

/// A framed window with four panes, and its light on the wall below. `view`
/// draws what is outside.
fn window(x: f32, y: f32, sky: Color, trim: Color, view: impl FnOnce(f32, f32)) {
    let glow = draw::mix(sky, Color::from_hex(0xFFF6D8), 0.7);
    let light = daylight(sky);
    if light > 0.0 {
        let (top, low) = (y + 316.0, FLOOR);
        let corners = [
            vec2(x, top),
            vec2(x + 240.0, top),
            vec2(x + 330.0, low),
            vec2(x + 50.0, low),
        ];
        draw::blend(corners, glow.with_alpha(light), glow.with_alpha(0.0));
    }
    draw_rectangle(x - 14.0, y - 14.0, 268.0, 318.0, trim);
    slab(
        x,
        y,
        240.0,
        290.0,
        sky,
        // Paler near the ground by day.
        draw::mix(sky, palette::PAPER, light),
    );
    view(x, y);
    draw_rectangle(x + 115.0, y, 10.0, 290.0, trim);
    draw_rectangle(x, y + 140.0, 240.0, 10.0, trim);
    draw_rectangle(x - 26.0, y + 300.0, 292.0, 16.0, trim);
}

/// A low hill across the bottom of a window.
fn hill(x: f32, y: f32, colour: Color) {
    let heights = [0.0, 24.0, 44.0, 52.0, 46.0, 30.0, 10.0, 0.0];
    let across = [0.0, 40.0, 80.0, 120.0, 160.0, 200.0, 240.0, 240.0];
    let points = across.iter().zip(heights);
    let points = points.map(|(across, height)| vec2(x + across, y - height));
    draw::shape(&points.collect::<Vec<_>>(), colour);
}

fn cloud(x: f32, y: f32) {
    for (dx, dy, size) in [(0.0, 0.0, 16.0), (20.0, -8.0, 20.0), (42.0, 0.0, 15.0)] {
        draw::disc(x + dx, y + dy, size, palette::PAPER);
    }
}

fn study(x: f32, _clock: f32) {
    let trim = Color::from_hex(0xE9DDF3);
    window(x + 200.0, 90.0, NIGHT, trim, |x, y| {
        draw::disc(x + 172.0, y + 70.0, 34.0, palette::PAPER);
        draw::disc(x + 158.0, y + 62.0, 30.0, NIGHT);
        for (dx, dy) in [
            (40.0, 50.0),
            (90.0, 120.0),
            (36.0, 210.0),
            (200.0, 190.0),
            (150.0, 250.0),
        ] {
            draw::poly(x + dx, y + dy, 4, 5.0, 0.0, palette::PAPER);
        }
    });

    let (x, y) = (x + 590.0, 250.0);
    draw_rectangle(x, y, 250.0, 400.0, Color::from_hex(0x7F66A3));
    for row in 0..3_u8 {
        let base = y + 112.0 + f32::from(row) * 120.0;
        draw_rectangle(
            x + 12.0,
            base - 100.0,
            226.0,
            100.0,
            Color::from_hex(0x6A5290),
        );
        for book in 0..8_u8 {
            // A fixed pattern that looks unplanned.
            let mix = (row * 5 + book * 3) % 7;
            let tall = 56.0 + f32::from(mix) * 5.0;
            let shades = [0xA58CC4, 0x7F66A3, 0x8C6BB0];
            let shade = Color::from_hex(shades[usize::from(mix % 3)]);
            draw_rectangle(
                x + 20.0 + f32::from(book) * 25.0,
                base - tall,
                21.0,
                tall,
                shade,
            );
        }
    }
}

fn kitchen(x: f32, _clock: f32) {
    let door = Color::from_hex(0xD9EDE4);
    let edge = Color::from_hex(0x7DB5A6);

    window(x + 60.0, 130.0, Color::from_hex(0xBFE6F5), CREAM, |x, y| {
        draw::disc(x + 58.0, y + 64.0, 30.0, palette::GOLD);
        cloud(x + 150.0, y + 80.0);
        hill(x, y + 290.0, Color::from_hex(0x9BCB7C));
    });

    // Wall cupboards over a rail of pans.
    for i in 0..2_u8 {
        let left = x + 360.0 + f32::from(i) * 130.0;
        draw_rectangle(left, 90.0, 124.0, 150.0, edge);
        draw_rectangle(left + 8.0, 98.0, 108.0, 134.0, door);
        let handle = if i == 0 { left + 98.0 } else { left + 18.0 };
        draw_rectangle(handle, 180.0, 8.0, 34.0, edge);
    }
    draw_rectangle(x + 360.0, 290.0, 254.0, 8.0, CREAM);
    for (dx, size, colour, inside) in [
        (40.0, 30.0, 0xD98F77, 0xE3AA97),
        (125.0, 24.0, 0x6F9CB5, 0x93B7CA),
        (205.0, 34.0, 0xE0B25E, 0xEAC98A),
    ] {
        let middle = x + 360.0 + dx;
        let colour = Color::from_hex(colour);
        draw_rectangle(middle - 4.0, 294.0, 8.0, 60.0, colour);
        draw::disc(middle, 354.0 + size, size, colour);
        draw::disc(middle, 354.0 + size, size * 0.72, Color::from_hex(inside));
    }

    // The fridge, with magnets.
    draw::panel(Rect::new(x + 680.0, 200.0, 180.0, 440.0), 18.0, edge);
    draw::panel(Rect::new(x + 688.0, 208.0, 164.0, 140.0), 14.0, door);
    draw::panel(Rect::new(x + 688.0, 356.0, 164.0, 300.0), 14.0, door);
    draw_rectangle(x + 702.0, 270.0, 10.0, 56.0, edge);
    draw_rectangle(x + 702.0, 380.0, 10.0, 90.0, edge);
    draw::disc(x + 780.0, 260.0, 9.0, Color::from_hex(0xE08E9B));
    draw::disc(x + 812.0, 285.0, 9.0, Color::from_hex(0xE0B25E));
    draw_rectangle(x + 760.0, 400.0, 56.0, 68.0, CREAM);
    draw::disc(x + 788.0, 402.0, 6.0, Color::from_hex(0x8C7BC0));
}

fn bedroom(x: f32, clock: f32) {
    let trim = Color::from_hex(0xFBE6EC);
    let deep = Color::from_hex(0xB56F8B);

    // Fairy lights that take turns to glow.
    let mut last = vec2(x, 60.0);
    for i in 1..=18_u8 {
        let part = f32::from(i) / 6.0;
        let sag = (part.fract() * std::f32::consts::PI).sin() * 46.0;
        let at = vec2(x + f32::from(i) * SPAN / 18.0, 60.0 + sag);
        draw::line(last.x, last.y, at.x, at.y, 3.0, deep);
        let lit = (clock * 1.6) as u32 % 3 == u32::from(i) % 3;
        let glow = if lit { 0xFFE9A8 } else { 0xF0B888 };
        draw::disc(
            at.x,
            at.y + 7.0,
            if lit { 9.0 } else { 7.0 },
            Color::from_hex(glow),
        );
        last = at;
    }

    window(x + 70.0, 170.0, Color::from_hex(0x8D6BB0), trim, |x, y| {
        draw_rectangle(x, y + 150.0, 240.0, 80.0, Color::from_hex(0xC884B0));
        draw_rectangle(x, y + 220.0, 240.0, 70.0, Color::from_hex(0xF2AE9C));
        draw::disc(x + 70.0, y + 60.0, 22.0, palette::PAPER);
    });
    // Curtains.
    for left in [x + 40.0, x + 280.0] {
        draw_rectangle(left, 146.0, 60.0, 350.0, Color::from_hex(0xC97F9C));
        draw_rectangle(left + 14.0, 146.0, 10.0, 350.0, Color::from_hex(0xD793A9));
        draw_rectangle(left + 38.0, 146.0, 10.0, 350.0, Color::from_hex(0xD793A9));
    }
    draw_rectangle(x + 24.0, 138.0, 332.0, 12.0, trim);

    // A poster over the bed.
    draw_rectangle(x + 560.0, 180.0, 130.0, 160.0, trim);
    draw_rectangle(x + 568.0, 188.0, 114.0, 144.0, Color::from_hex(0x9C7CC2));
    let star = vec2(x + 625.0, 262.0);
    for i in 0..5_u8 {
        let point = Vec2::from_angle((f32::from(i) * 72.0 - 90.0).to_radians());
        let side = point.perp() * 15.0;
        let yellow = Color::from_hex(0xFFD98A);
        draw::shape(&[star + point * 42.0, star + side, star - side], yellow);
    }

    draw::panel(Rect::new(x + 430.0, 400.0, 60.0, 260.0), 24.0, deep);
    draw::panel(
        Rect::new(x + 470.0, 500.0, 390.0, 160.0),
        26.0,
        Color::from_hex(0x9C7CC2),
    );
    draw::panel(Rect::new(x + 480.0, 468.0, 120.0, 56.0), 24.0, trim);
    for i in 0..5_u8 {
        draw::disc(
            x + 640.0 + f32::from(i) * 46.0,
            552.0,
            9.0,
            Color::from_hex(0xB79BDA),
        );
    }
}

fn workshop(x: f32, clock: f32) {
    let trim = Color::from_hex(0xDCE6F4);
    let metal = Color::from_hex(0x566C93);
    let dark = Color::from_hex(0x3E5075);

    // A rack of machines with blinking lights.
    draw::panel(Rect::new(x + 60.0, 130.0, 220.0, 520.0), 12.0, metal);
    for shelf in 0..7_u8 {
        let top = 150.0 + f32::from(shelf) * 64.0;
        draw_rectangle(x + 76.0, top, 188.0, 50.0, dark);
        for light in 0..4_u8 {
            let beat = clock * (1.3 + f32::from(light) * 0.4) + f32::from(shelf) * 0.7;
            let colour = match (beat.fract() < 0.6, light % 2) {
                (false, _) => 0x5C719A,
                (true, 0) => 0x8BE0A4,
                (true, _) => 0xF2C46D,
            };
            draw::disc(
                x + 94.0 + f32::from(light) * 20.0,
                top + 25.0,
                5.0,
                Color::from_hex(colour),
            );
        }
        for vent in 0..5_u8 {
            draw_rectangle(
                x + 186.0 + f32::from(vent) * 14.0,
                top + 12.0,
                6.0,
                26.0,
                metal,
            );
        }
    }

    // Tools on a pegboard.
    draw_rectangle(x + 350.0, 100.0, 470.0, 170.0, trim);
    draw_rectangle(x + 360.0, 110.0, 450.0, 150.0, Color::from_hex(0xB9C8E0));
    draw_rectangle(x + 392.0, 130.0, 12.0, 100.0, Color::from_hex(0xD98F77));
    draw_rectangle(x + 394.0, 130.0, 8.0, 50.0, metal);
    draw::disc(x + 460.0, 150.0, 20.0, metal);
    draw::disc(x + 460.0, 146.0, 9.0, Color::from_hex(0xB9C8E0));
    draw_rectangle(x + 453.0, 160.0, 14.0, 78.0, metal);
    draw::ring(x + 550.0, 180.0, 38.0, 9.0, Color::from_hex(0x9C7CC2));
    draw_rectangle(x + 640.0, 134.0, 70.0, 26.0, metal);
    draw_rectangle(x + 668.0, 150.0, 14.0, 88.0, Color::from_hex(0xE0B25E));
    draw_rectangle(x + 750.0, 130.0, 14.0, 110.0, Color::from_hex(0x7DB5A6));

    // Two screens: scrolling code and a wandering line.
    for left in [x + 350.0, x + 600.0] {
        draw::panel(Rect::new(left, 340.0, 220.0, 150.0), 12.0, dark);
        draw_rectangle(left + 12.0, 352.0, 196.0, 120.0, NIGHT);
        draw_rectangle(left + 98.0, 490.0, 24.0, 40.0, dark);
        draw_rectangle(left + 60.0, 524.0, 100.0, 12.0, dark);
    }
    for line in 0..6_u8 {
        let number = f32::from(line) + (clock * 1.5).floor();
        let long = 50.0 + (number * 37.0) % 110.0;
        let shades = [0x8BE0A4, 0xC7A6F0, 0xF2C46D];
        let shade = Color::from_hex(shades[number as usize % shades.len()]);
        draw_rectangle(x + 374.0, 364.0 + f32::from(line) * 17.0, long, 7.0, shade);
    }
    for i in 0..16_u8 {
        let height = |i: f32| 412.0 + ((i * 0.7 + clock * 2.0).sin() + (i * 0.33).cos()) * 20.0;
        let (i, step) = (f32::from(i), 11.5);
        let left = x + 618.0 + i * step;
        draw::line(
            left,
            height(i),
            left + step,
            height(i + 1.0),
            4.0,
            Color::from_hex(0x7FD3E8),
        );
    }
}

fn plant_room(x: f32, clock: f32) {
    let trim = Color::from_hex(0xF7F6E4);
    // Pale, so that Dusty and the wool stand out.
    let leaf = Color::from_hex(0x9FC483);
    let deep = Color::from_hex(0x8DB574);
    let clay = Color::from_hex(0xD9AC8A);
    let shade = Color::from_hex(0xCB9A78);

    for left in [x + 40.0, x + 330.0] {
        window(left, 90.0, Color::from_hex(0xC4E8F7), trim, |x, y| {
            cloud(x + 40.0 + (clock * 3.0) % 110.0, y + 66.0);
            hill(x, y + 290.0, Color::from_hex(0xA2CF83));
        });
    }

    // Hanging baskets that sway a little.
    for (dx, drop) in [(300.0, 150.0), (680.0, 120.0), (840.0, 200.0)] {
        let sway = (clock * 1.1 + dx).sin() * 5.0;
        let at = vec2(x + dx + sway, drop);
        draw::line(x + dx, -40.0, at.x, at.y, 4.0, trim);
        for side in [-1.0, -0.4, 0.4, 1.0] {
            for i in 0..4_u8 {
                let down = f32::from(i);
                let out = side * (20.0 + down * 7.0);
                draw::disc(
                    at.x + out,
                    at.y + 12.0 + down * 20.0,
                    13.0 - down * 1.5,
                    leaf,
                );
            }
        }
        // A round bowl with a rim.
        draw::oval(at.x, at.y - 2.0, 32.0, 34.0, 0.0, shade);
        draw::oval(at.x - 3.0, at.y - 4.0, 27.0, 30.0, 0.0, clay);
        draw::panel(Rect::new(at.x - 36.0, at.y - 22.0, 72.0, 13.0), 6.0, clay);
    }

    // Tall plants in pots.
    for (dx, tall) in [(640.0, 210.0), (790.0, 150.0)] {
        let base = vec2(x + dx, 560.0);
        for i in -3..=3_i8 {
            let turn = f32::from(i) * 0.32 + (clock * 0.8 + dx).sin() * 0.02;
            let tip = base + vec2(turn.sin(), -turn.cos()) * tall;
            let side = (tip - base).normalize().perp() * 18.0;
            let middle = base.lerp(tip, 0.6);
            let colour = if i % 2 == 0 { leaf } else { deep };
            draw::shape(&[base, middle + side, tip, middle - side], colour);
        }
        draw_rectangle(base.x - 44.0, 540.0, 88.0, 22.0, clay);
        draw_rectangle(base.x - 34.0, 560.0, 68.0, 60.0, shade);
    }
}

fn attic(x: f32, clock: f32) {
    let trim = Color::from_hex(0xF3DDBE);
    let beam = Color::from_hex(0x9A6B43);

    // A round window with the sun going down.
    let middle = vec2(x + 230.0, 230.0);
    draw::poly(middle.x, middle.y, 48, 132.0, 0.0, trim);
    draw::poly(
        middle.x,
        middle.y,
        48,
        116.0,
        0.0,
        Color::from_hex(0xF58F6B),
    );
    draw::poly(
        middle.x,
        middle.y + 8.0,
        40,
        46.0,
        0.0,
        Color::from_hex(0xFFD98A),
    );
    let ground = (0..=24_u8).map(|i| {
        let turn = f32::from(i) / 24.0 * std::f32::consts::PI;
        middle + Vec2::from_angle(turn) * 116.0
    });
    let dusk = Color::from_hex(0xB9617A);
    draw::shape(&ground.collect::<Vec<_>>(), dusk);
    draw_rectangle(middle.x - 5.0, middle.y - 118.0, 10.0, 236.0, trim);
    draw_rectangle(middle.x - 118.0, middle.y - 5.0, 236.0, 10.0, trim);

    // Roof beams.
    draw_rectangle(x - 1.0, -40.0, SPAN + 2.0, 74.0, beam);
    for left in [x + 420.0, x + 850.0] {
        draw_rectangle(left, 0.0, 34.0, 620.0, beam);
        for side in [-1.0, 1.0] {
            let foot = vec2(left + 17.0, 150.0);
            draw::line(foot.x, foot.y, foot.x + side * 110.0, 30.0, 24.0, beam);
        }
    }

    // A bare bulb on a wire.
    let bulb = vec2(x + 640.0 + (clock * 0.9).sin() * 7.0, 150.0);
    draw::line(x + 640.0, 30.0, bulb.x, bulb.y, 4.0, beam);
    draw::disc(bulb.x, bulb.y + 14.0, 18.0, Color::from_hex(0xFFE9A8));

    // Boxes, stacked and labelled.
    for (dx, y, wide, tall) in [
        (500.0, 470.0, 170.0, 150.0),
        (690.0, 510.0, 140.0, 110.0),
        (535.0, 360.0, 120.0, 110.0),
    ] {
        draw_rectangle(x + dx, y, wide, tall, Color::from_hex(0xC08A5A));
        draw_rectangle(x + dx, y, wide, 14.0, Color::from_hex(0xAF7A4C));
        draw_rectangle(x + dx + wide / 2.0 - 12.0, y, 24.0, tall * 0.4, trim);
    }
    draw::heart(x + 595.0, 440.0, 11.0, palette::PAPER);

    // A trunk under the window.
    draw::panel(
        Rect::new(x + 110.0, 480.0, 240.0, 150.0),
        24.0,
        Color::from_hex(0x8C5E55),
    );
    draw_rectangle(x + 110.0, 530.0, 240.0, 12.0, Color::from_hex(0xE0B25E));
    draw_rectangle(x + 216.0, 520.0, 28.0, 34.0, Color::from_hex(0xE0B25E));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_falls_from_a_sunny_window_but_not_at_night() {
        assert!(daylight(Color::from_hex(0xC4E8F7)) > 0.2);
        assert_eq!(daylight(NIGHT), 0.0);
    }

    #[test]
    fn a_new_room_comes_every_30_to_90_seconds() {
        const STEP: f32 = 0.05;
        const SPEED: f32 = 420.0;
        for seed in 0..40 {
            let mut rooms = Rooms::new(seed);
            let (mut since, mut changes) = (0.0, 0);
            for i in 0..(1200.0 / STEP) as u32 {
                let start = i as f32 * STEP * SPEED;
                let (room, newest) = (
                    rooms.index_at(start + WIDTH),
                    rooms.doorways.last().unwrap().x,
                );
                rooms.step(STEP, start, start + WIDTH);
                since += STEP;
                let doorway = rooms.doorways.last().unwrap();
                if doorway.x != newest {
                    assert!((29.9..90.2).contains(&since), "{since} seconds");
                    assert_ne!(doorway.room, room);
                    since = 0.0;
                    changes += 1;
                }
            }
            assert!(changes >= 13, "only {changes} changes");
        }
    }
}
