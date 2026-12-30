//! What each room looks like: its colours, its walls and what stands in it.
//!
//! Rooms stay softer than what she runs on and into: middling wall colours that
//! a black cat stands out from, and no dark outlines.
//!
//! To add a room, add it to [`ROOMS`] and to `rooms/mod.rs` in the artist, which
//! paints its far wall. What moves there goes in `scenery.rs`.

use super::super::furniture::{self, Piece, on};
use super::scenery;
use kit::{Ground, WIDTH, draw};
use macroquad::prelude::*;

/// How far each layer moves for each step Dusty takes.
/// Slowly, as a whole wall that rushes by makes some players feel sick.
const DISTANT: f32 = 0.12;
const NEARER: f32 = 0.24;
/// How much of a window's own movement what is behind it keeps up with. At 1 it
/// would be endlessly far off.
const LAND: f32 = 0.82;
const SKY: f32 = 0.94;
/// How fast the clouds go by.
const WIND: f32 = 5.0;
/// The painted wall: its width, after which it repeats, and where it goes.
const SPAN: f32 = 1200.0;
const TOP: f32 = -40.0;
const TALL: f32 = 800.0;
/// The painted views: after how much they repeat, and how high each half is.
const REPEATS: f32 = 420.0;
const HIGH: f32 = 300.0;
/// Between things that hang from the ceiling, and their size.
const APART: f32 = 940.0;
const HANGS: Vec2 = vec2(220.0, 260.0);

/// Pictures are this many times as large as they are drawn.
const DENSE: f32 = 1.5;

/// Names a picture that the artist made for the rooms.
macro_rules! painted {
    ($file:literal) => {
        include_bytes!(concat!("../../../../../../assets/pictures/", $file, ".png"))
    };
}

pub struct Room {
    /// Its painted wall, with holes for the glass of its windows.
    wall: &'static [u8],
    /// The glass, in the painted wall, and what is behind it.
    windows: &'static [Rect],
    view: Option<&'static [u8]>,
    hanging: &'static [u8],
    pub low: Color,
    pub trim: Color,
    /// Draws what moves along one span of the wall, from its left edge.
    moving: fn(x: f32, clock: f32),
    /// What there is to run along, in the order it is set out.
    pub pieces: &'static [Piece],
    pub fabric: Color,
    pub shade: Color,
}

pub const ROOMS: &[Room] = &[
    // The study at night.
    Room {
        wall: painted!("rooms/study"),
        windows: &[Rect::new(130.0, 90.0, 240.0, 300.0)],
        view: Some(painted!("views/town")),
        hanging: painted!("hanging/lantern"),
        low: Color::from_hex(0x7F66A3),
        trim: Color::from_hex(0xE9DDF3),
        moving: scenery::study,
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
        wall: painted!("rooms/kitchen"),
        windows: &[Rect::new(98.0, 104.0, 240.0, 300.0)],
        view: Some(painted!("views/hills")),
        hanging: painted!("hanging/enamel"),
        low: Color::from_hex(0x6BA596),
        trim: Color::from_hex(0xF6EBDD),
        moving: scenery::kitchen,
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
        wall: painted!("rooms/bedroom"),
        windows: &[Rect::new(114.0, 140.0, 240.0, 300.0)],
        view: Some(painted!("views/sea")),
        hanging: painted!("hanging/mobile"),
        low: Color::from_hex(0xB56F8B),
        trim: Color::from_hex(0xFBE6EC),
        moving: scenery::bedroom,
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
        wall: painted!("rooms/workshop"),
        windows: &[],
        view: None,
        hanging: painted!("hanging/work-light"),
        low: Color::from_hex(0x647CA3),
        trim: Color::from_hex(0xDCE6F4),
        moving: scenery::workshop,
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
        wall: painted!("rooms/plant-room"),
        windows: &[
            Rect::new(60.0, 90.0, 240.0, 300.0),
            Rect::new(400.0, 90.0, 240.0, 300.0),
        ],
        view: Some(painted!("views/garden")),
        hanging: painted!("hanging/basket"),
        low: Color::from_hex(0x8BAA66),
        trim: Color::from_hex(0xF7F6E4),
        moving: scenery::plant_room,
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
        wall: painted!("rooms/attic"),
        windows: &[Rect::new(134.0, 114.0, 232.0, 232.0)],
        view: Some(painted!("views/roofs")),
        hanging: painted!("hanging/bulb"),
        low: Color::from_hex(0xAB7A4E),
        trim: Color::from_hex(0xF3DDBE),
        moving: scenery::attic,
        pieces: &[
            on(Ground::Card, furniture::cardboard_boxes),
            on(Ground::Wood, furniture::trunk),
            on(Ground::Soft, furniture::bed),
        ],
        fabric: Color::from_hex(0x5E8FA8),
        shade: Color::from_hex(0x48748B),
    },
];

/// The pictures of a room, ready to draw.
pub struct Scene {
    wall: Texture2D,
    hanging: Texture2D,
    view: Option<Texture2D>,
}

/// Loads the pictures of every room, in the order of [`ROOMS`].
pub fn scenes() -> Vec<Scene> {
    let files = |room: &Room| [room.wall, room.hanging].into_iter().chain(room.view);
    let files: Vec<&[u8]> = ROOMS.iter().flat_map(files).collect();
    let mut loaded = draw::pictures(&files).into_iter();
    let mut next = || loaded.next().unwrap_or_else(Texture2D::empty);
    let scene = |room: &Room| Scene {
        wall: next(),
        hanging: next(),
        view: room.view.map(|_| next()),
    };
    ROOMS.iter().map(scene).collect()
}

impl Room {
    pub fn draw(&self, scene: &Scene, start: f32, clock: f32) {
        for x in places(start * DISTANT, SPAN) {
            if let Some(view) = &scene.view {
                for glass in self.windows {
                    look_out(view, glass.offset(vec2(x, 0.0)), clock);
                }
            }
            let size = DrawTextureParams {
                dest_size: Some(vec2(SPAN, TALL)),
                ..Default::default()
            };
            draw_texture_ex(&scene.wall, x, TOP, WHITE, size);
            (self.moving)(x, clock);
        }
        scenery::dust(start, clock, self.trim);
        for x in places(start * NEARER, APART) {
            let swing = scenery::swing(clock, (x + start * NEARER) / APART);
            let top = vec2(x + APART / 2.0, TOP - 10.0);
            let hangs = DrawTextureParams {
                dest_size: Some(HANGS),
                rotation: swing,
                pivot: Some(top),
                ..Default::default()
            };
            draw_texture_ex(&scene.hanging, top.x - HANGS.x / 2.0, top.y, WHITE, hangs);
        }
    }
}

/// Shows the sky, and the land in front of it, through a window.
fn look_out(view: &Texture2D, glass: Rect, clock: f32) {
    if glass.right() < 0.0 || glass.x > WIDTH {
        return;
    }
    let bottom = HIGH - glass.h;
    for (from, half) in [(glass.x * SKY - clock * WIND, 0.0), (glass.x * LAND, HIGH)] {
        let part = Rect::new(from.rem_euclid(REPEATS), half + bottom, glass.w, glass.h);
        let shown = DrawTextureParams {
            dest_size: Some(glass.size()),
            source: Some(Rect::new(
                part.x * DENSE,
                part.y * DENSE,
                part.w * DENSE,
                part.h * DENSE,
            )),
            ..Default::default()
        };
        draw_texture_ex(view, glass.x, glass.y, WHITE, shown);
    }
}

/// Left edges of the copies of something `wide` that are in sight, once the
/// layer they are in has moved this far.
fn places(scroll: f32, wide: f32) -> impl Iterator<Item = f32> {
    // The screen can shake.
    const SPARE: f32 = 40.0;
    let first = ((scroll - SPARE) / wide).floor() * wide - scroll;
    let count = ((WIDTH + SPARE - first) / wide).ceil() as u32;
    (0..count).map(move |i| first + i as f32 * wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(png: &[u8]) -> Image {
        Image::from_file_with_format(png, Some(ImageFormat::Png)).unwrap()
    }

    fn solid(picture: &Image, x: f32, y: f32) -> f32 {
        picture.get_pixel((x * DENSE) as u32, (y * DENSE) as u32).a
    }

    #[test]
    fn the_walls_fill_the_screen_wherever_she_is() {
        for scroll in [0.0, 39.9, 40.1, 640.0, 1199.9, 1200.0, 123_456.7] {
            let places: Vec<f32> = places(scroll, SPAN).collect();
            assert!(places[0] <= -40.0 && places[0] > -40.0 - SPAN - 0.1);
            assert!(places[places.len() - 1] + SPAN >= WIDTH + 40.0);
            for (left, right) in places.iter().zip(&places[1..]) {
                assert!((right - left - SPAN).abs() < 0.1);
            }
        }
    }

    #[test]
    fn every_window_can_be_seen_through_and_nothing_else_can() {
        for room in ROOMS {
            let wall = read(room.wall);
            assert_eq!(f32::from(wall.width), SPAN * DENSE);
            assert_eq!(f32::from(wall.height), TALL * DENSE);
            for glass in room.windows {
                // The middle of the upper left pane, clear of curtains and pots.
                let pane = glass.point() + glass.size() * vec2(0.3, 0.35);
                assert!(solid(&wall, pane.x, pane.y - TOP) < 0.5);
            }
            for x in (0..SPAN as u32).step_by(6).map(|x| x as f32) {
                for y in (0..TALL as u32).step_by(6).map(|y| y as f32) {
                    let at = vec2(x, y + TOP);
                    let glass = room.windows.iter().any(|glass| glass.contains(at));
                    assert!(glass || solid(&wall, x, y) > 0.99, "a hole at {at}");
                }
            }
        }
    }

    #[test]
    fn a_view_meets_itself_again_and_is_wide_enough_for_every_window() {
        for room in ROOMS {
            let Some(view) = room.view.map(read) else {
                assert!(room.windows.is_empty());
                continue;
            };
            let wide = f32::from(view.width) / DENSE;
            assert!(room.windows.iter().all(|glass| wide >= REPEATS + glass.w));
            assert!(room.windows.iter().all(|glass| glass.h <= HIGH));
            for y in 0..u32::from(view.height) {
                let here = view.get_pixel(20, y).to_vec();
                let again = view.get_pixel(20 + (REPEATS * DENSE) as u32, y).to_vec();
                assert!((here - again).abs().max_element() < 0.05, "at {y}");
            }
        }
    }
}
