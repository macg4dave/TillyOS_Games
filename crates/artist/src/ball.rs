//! A glossy bouncy ball spinning on the spot, for Patches Pop.
//!
//! It is drawn in neutral greys and whites so the game can recolour it.

use std::f32::consts::TAU;
use std::fmt::Write;

/// The size a frame is designed at.
pub const FRAME: f32 = 100.0;
pub const FRAMES: usize = 24;

const LINE: &str = "#0E0810";
const MIDDLE: f32 = 50.0;
const RADIUS: f32 = 43.0;
/// Slight tilt so the spinning band curves nicely.
const TILT: f32 = 0.35;

type Point = [f32; 3];

fn seen([x, y, z]: Point, turn: f32) -> Point {
    let (sin, cos) = turn.sin_cos();
    let (x, z) = (x * cos + z * sin, z * cos - x * sin);
    let (sin, cos) = TILT.sin_cos();
    [
        MIDDLE + x * RADIUS,
        MIDDLE + (y * cos + z * sin) * RADIUS,
        z * cos - y * sin,
    ]
}

fn meridian(offset: f32, turn: f32) -> String {
    const POINTS: usize = 64;
    let mut path = String::new();
    let mut started = false;
    for i in 0..=POINTS {
        let theta = i as f32 / POINTS as f32 * TAU;
        let (sin, cos) = theta.sin_cos();
        let pt = seen([cos * (1.0 - offset * offset).sqrt(), sin, offset], turn);
        if pt[2] > 0.0 {
            let cmd = if started { "L" } else { "M" };
            let _ = write!(path, "{cmd}{:.2} {:.2}", pt[0], pt[1]);
            started = true;
        } else {
            started = false;
        }
    }
    path
}

/// Writes the SVG for one frame of the glossy ball.
pub fn draw(frame: usize) -> String {
    let turn = frame as f32 / FRAMES as f32 * TAU;
    let mut svg =
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{FRAME}" height="{FRAME}">"##);
    svg.push_str(&format!(
        r##"<defs>
<clipPath id="ball"><circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}"/></clipPath>
<radialGradient id="body" cx="0.34" cy="0.30" r="0.72">
  <stop offset="0" stop-color="#FFFFFF"/>
  <stop offset="0.55" stop-color="#EAEAEA"/>
  <stop offset="0.85" stop-color="#B8B8B8"/>
  <stop offset="1" stop-color="#8A8A8A"/>
</radialGradient>
<radialGradient id="rim" cx="0.72" cy="0.76" r="0.45">
  <stop offset="0" stop-color="#FFFFFF" stop-opacity="0.32"/>
  <stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/>
</radialGradient>
</defs>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="url(#body)" stroke="{LINE}" stroke-width="7.5"/>
<g clip-path="url(#ball)">"##
    ));

    // Two subtle curved bands so spin is visible without cluttering the badge.
    for (angle, width, opacity) in [(0.0, 7.0, 0.16), (TAU / 4.0, 4.0, 0.12)] {
        let p = meridian(0.0, turn + angle);
        if !p.is_empty() {
            let _ = write!(
                svg,
                r##"<path d="{p}" fill="none" stroke="#FFFFFF" stroke-width="{width}" stroke-opacity="{opacity}" stroke-linecap="round"/>"##
            );
        }
    }

    // Cel-shaded lower-right crescent shadow and soft bounce rim.
    svg.push_str(&format!(
        r##"<path d="M 16 74 A 43 43 0 0 0 82 22 A 40 40 0 0 1 16 74 Z" fill="#1A0A1E" fill-opacity="0.22"/>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="url(#rim)"/>
<ellipse cx="34" cy="30" rx="13" ry="8" transform="rotate(-32 34 30)" fill="#FFFFFF" fill-opacity="0.82"/>
<circle cx="24" cy="43" r="3.6" fill="#FFFFFF" fill-opacity="0.72"/>
</g>
<circle cx="{MIDDLE}" cy="{MIDDLE}" r="{RADIUS}" fill="none" stroke="{LINE}" stroke-width="7.5"/>
</svg>"##
    ));
    svg
}
