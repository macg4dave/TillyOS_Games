//! The rooms Dusty runs through, and when she reaches the next one.

mod scenery;
mod walls;

use super::furniture::{Piece, Spot};
use kit::{Ground, HEIGHT, Kit, WIDTH, draw, palette};
use macroquad::prelude::*;
use macroquad::rand::RandGenerator;
use walls::{ROOMS, Room};
pub use walls::{Scene, scenes};

/// Seconds in one room before the way into the next appears.
const SHORTEST: f32 = 30.0;
const LONGEST: f32 = 90.0;
/// The wall between two rooms.
const WALL_WIDTH: f32 = 90.0;
/// About how wide one piece of furniture is.
const PIECE: f32 = 620.0;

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
    pub fn draw(&self, kit: &Kit, scenes: &[Scene], start: f32, clock: f32) {
        // With calm motion the walls stand still, for the eye to rest on.
        let moved = if kit.calm() { 0.0 } else { start };
        let show = |room: usize| {
            if let Some(scene) = scenes.get(room) {
                ROOMS[room].draw(scene, moved, clock);
            }
        };
        let here = self.index_at(start);
        let in_sight = -WALL_WIDTH..WIDTH + WALL_WIDTH;
        let doorway = self
            .doorways
            .iter()
            .find(|doorway| in_sight.contains(&(doorway.x - start)));
        let Some(doorway) = doorway else {
            show(here);
            return;
        };
        let (old, next) = (&ROOMS[here], &ROOMS[doorway.room]);
        let x = doorway.x - start;
        kit.screen.between(0.0, x, || show(here));
        kit.screen.between(x, WIDTH, || show(doorway.room));

        // The end of the wall, trimmed in the colours of the rooms it parts, with
        // light from the left and a shadow on the room beyond.
        let half = WALL_WIDTH / 2.0;
        let post = |x: f32, wide: f32, from: Color, to: Color| {
            let (top, low) = (-40.0, HEIGHT + 40.0);
            let (right, low_right) = (vec2(x + wide, top), vec2(x + wide, low));
            draw::blend([vec2(x, low), vec2(x, top), right, low_right], from, to);
        };
        let shade = |colour: Color, dark: f32| draw::mix(colour, palette::INK, dark);
        post(
            x + half,
            46.0,
            palette::INK.with_alpha(0.34),
            palette::INK.with_alpha(0.0),
        );
        post(x - half, 14.0, old.trim, shade(old.trim, 0.12));
        post(x - half + 14.0, half - 14.0, old.low, shade(old.low, 0.12));
        post(x, half - 14.0, shade(next.low, 0.12), shade(next.low, 0.3));
        post(
            x + half - 14.0,
            14.0,
            shade(next.trim, 0.12),
            shade(next.trim, 0.3),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
