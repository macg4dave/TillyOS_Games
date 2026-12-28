//! A ball of wool spinning on the spot, wound from strands in 3D.
//!
//! It is drawn in greys: the game multiplies them by any colour.

use std::f32::consts::TAU;
use std::fmt::Write;

/// The size a frame is designed at.
pub const FRAME: f32 = 100.0;
pub const FRAMES: usize = 24;

const LINE: &str = "#0E0810";
const MIDDLE: f32 = 50.0;
const RADIUS: f32 = 43.0;
/// Radians we look down on it, so the strands curve.
const LOOK_DOWN: f32 = 0.3;
const STRAND: f32 = 0.2;

/// Windings from the inside out: the axis each goes around, and its strands.
const WINDINGS: [([f32; 3], i8); 7] = [
    ([0.1, 1.0, 0.1], 5),
    ([1.0, 0.1, 0.3], 5),
    ([-0.3, 0.2, 1.0], 5),
    ([0.7, 0.8, -0.2], 3),
    ([-0.7, 0.5, 0.6], 3),
    ([-0.2, 0.75, -0.8], 2),
    ([0.75, -0.6, 0.55], 2),
];

type Point = [f32; 3];

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: Point) -> Point {
    let length = a.iter().map(|part| part * part).sum::<f32>().sqrt();
    a.map(|part| part / length)
}

/// Turns a point on the ball and tips it towards us. The last part is depth.
fn seen([x, y, z]: Point, turn: f32) -> Point {
    let (sin, cos) = turn.sin_cos();
    let (x, z) = (x * cos + z * sin, z * cos - x * sin);
    let (sin, cos) = LOOK_DOWN.sin_cos();
    [
        MIDDLE + x * RADIUS,
        MIDDLE + (y * cos + z * sin) * RADIUS,
        z * cos - y * sin,
    ]
}

fn line(points: &[Point]) -> String {
    let mut path = String::new();
    for (i, [x, y, _]) in points.iter().enumerate() {
        let _ = write!(path, "{}{x:.2} {y:.2}", if i == 0 { "M" } else { "L" });
    }
    path
}

/// The part of one strand that faces us.
fn strand(axis: Point, offset: f32, turn: f32) -> String {
    const POINTS: usize = 90;
    let side = unit(cross(axis, [0.31, 0.17, 0.93]));
    let up = cross(axis, side);
    let radius = (1.0 - offset * offset).max(0.0).sqrt();
    let circle: Vec<Point> = (0..POINTS)
        .map(|i| {
            let (sin, cos) = (i as f32 / POINTS as f32 * TAU).sin_cos();
            let at = [0, 1, 2].map(|k| axis[k] * offset + (side[k] * cos + up[k] * sin) * radius);
            seen(at, turn)
        })
        .collect();
    // Start just after a hidden point, so the visible part stays in one piece.
    let start = circle.iter().position(|at| at[2] < 0.0).unwrap_or(0);
    let visible: Vec<Point> = (0..=POINTS)
        .map(|i| circle[(start + i) % POINTS])
        .filter(|at| at[2] > 0.0)
        .collect();
    line(&visible)
}

/// Writes the SVG for one frame.
pub fn draw(frame: usize) -> String {
    let turn = frame as f32 / FRAMES as f32 * TAU;
    let mut svg =
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{FRAME}" height="{FRAME}">"##);
    let stroke = |svg: &mut String, path: &str, colour: &str, width: f32| {
        svg.push_str(&format!(
            r##"<path d="{path}" fill="none" stroke="{colour}" stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round"/>"##
        ));
    };
    svg.push_str(&format!(
        r##"<clipPath id="ball"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}"/></clipPath>
<radialGradient id="shade" cx="0.36" cy="0.3" r="0.76"><stop offset="0.45" stop-color="#1A0A1E" stop-opacity="0"/><stop offset="0.8" stop-color="#1A0A1E" stop-opacity="0.28"/><stop offset="1" stop-color="#1A0A1E" stop-opacity="0.6"/></radialGradient>
<radialGradient id="shine" cx="0.33" cy="0.25" r="0.32"><stop offset="0" stop-color="#FFF" stop-opacity="0.6"/><stop offset="1" stop-color="#FFF" stop-opacity="0"/></radialGradient>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="#555" stroke="{LINE}" stroke-width="8"/><g clip-path="url(#ball)">"##
    ));
    for (axis, strands) in WINDINGS {
        let axis = unit(axis);
        let paths: Vec<String> = (-strands..=strands)
            .step_by(2)
            .map(|i| strand(axis, f32::from(i) * STRAND / 2.0, turn))
            .collect();
        for path in &paths {
            stroke(&mut svg, path, "#3A3040", 11.2);
        }
        for path in &paths {
            stroke(&mut svg, path, "#CFCFCF", 6.8);
        }
        svg.push_str(r##"<g transform="translate(-0.7 -0.9)">"##);
        for path in &paths {
            stroke(&mut svg, path, "#FFFFFF", 2.6);
        }
        svg.push_str("</g>");
    }
    svg.push_str(&format!(
        r##"<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="url(#shade)"/><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="url(#shine)"/></g></svg>"##
    ));
    svg
}
