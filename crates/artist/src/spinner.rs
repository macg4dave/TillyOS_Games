//! Balls that spin on the spot. They are drawn in greys, which the games
//! multiply by any colour.

use crate::canvas::paint;
use crate::{Failure, ball, wool};
use resvg::tiny_skia::Pixmap;
use std::f32::consts::TAU;

/// Writes the SVG for one frame of a turn.
type DrawFrame = fn(usize) -> String;

/// Everything that spins.
pub const ALL: [(&str, DrawFrame); 2] = [("wool", wool::draw), ("ball", ball::draw)];

/// The size a frame is designed at.
pub const FRAME: f32 = 100.0;
/// Frames in one turn.
const FRAMES: usize = 24;

pub const LINE: &str = "#0E0810";
pub const MIDDLE: f32 = 50.0;
pub const RADIUS: f32 = 43.0;

pub type Point = [f32; 3];

/// How far round it is in a frame, in radians.
pub fn turn(frame: usize) -> f32 {
    frame as f32 / FRAMES as f32 * TAU
}

/// Turns a point on a ball and tips it `tilt` radians towards us. The last part
/// is depth.
pub fn seen([x, y, z]: Point, turn: f32, tilt: f32) -> Point {
    let (sin, cos) = turn.sin_cos();
    let (x, z) = (x * cos + z * sin, z * cos - x * sin);
    let (sin, cos) = tilt.sin_cos();
    [
        MIDDLE + x * RADIUS,
        MIDDLE + (y * cos + z * sin) * RADIUS,
        z * cos - y * sin,
    ]
}

/// Every frame of one turn, at a width in pixels.
pub fn frames(draw: DrawFrame, width: u32) -> Result<Vec<Pixmap>, Failure> {
    (0..FRAMES)
        .map(|frame| paint(&draw(frame), (FRAME, FRAME), width))
        .collect()
}
