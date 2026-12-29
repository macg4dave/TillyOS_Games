//! Drawing helpers on top of macroquad's shapes.

use crate::palette;
use macroquad::prelude::*;

/// Loads an embedded PNG for smooth scaling.
pub fn picture(png: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Linear);
    texture
}

/// How to bend a picture, to give a still pose some life.
#[derive(Clone, Copy)]
pub struct Bend {
    /// Above 1 is wide and flat; below 1 is tall and thin.
    pub squash: f32,
    /// Radians, clockwise.
    pub tilt: f32,
    /// Mirror horizontally so one sprite can face left or right.
    pub flip_x: bool,
    pub tint: Color,
}

impl Default for Bend {
    fn default() -> Bend {
        Bend {
            squash: 1.0,
            tilt: 0.0,
            flip_x: false,
            tint: WHITE,
        }
    }
}

/// The squash of someone sitting still, who only breathes.
pub fn breath(clock: f32) -> f32 {
    1.0 + (clock * 2.5).sin() * 0.012
}

/// Draws a picture standing on `feet`.
pub fn standing(texture: &Texture2D, feet: Vec2, width: f32, bend: Bend) {
    let height = width * texture.height() / texture.width() / bend.squash;
    let width = width * bend.squash;
    draw_texture_ex(
        texture,
        feet.x - width / 2.0,
        feet.y - height,
        bend.tint,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            rotation: bend.tilt,
            flip_x: bend.flip_x,
            ..Default::default()
        },
    );
}

/// Something that spins: a sheet of grey frames of one turn, coloured as drawn.
/// The artist draws them all with the same number of frames.
pub struct Spinner {
    sheet: Texture2D,
}

impl Spinner {
    const FRAMES: usize = 24;
    const COLUMNS: usize = 8;

    pub fn wool() -> Spinner {
        Spinner {
            sheet: picture(include_bytes!("../../../assets/pictures/wool.png")),
        }
    }

    /// A glossy, bouncy ball.
    pub fn ball() -> Spinner {
        Spinner {
            sheet: picture(include_bytes!("../../../assets/pictures/ball.png")),
        }
    }

    /// Draws it around `middle`, `turn` whole turns into its spin.
    pub fn draw(&self, turn: f32, middle: Vec2, width: f32, colour: Color) {
        let frame = (turn.rem_euclid(1.0) * Self::FRAMES as f32) as usize % Self::FRAMES;
        let rows = Self::FRAMES / Self::COLUMNS;
        let size = self.sheet.size() / vec2(Self::COLUMNS as f32, rows as f32);
        let place = vec2(
            (frame % Self::COLUMNS) as f32,
            (frame / Self::COLUMNS) as f32,
        );
        let corner = place * size;
        draw_texture_ex(
            &self.sheet,
            middle.x - width / 2.0,
            middle.y - width / 2.0,
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(width)),
                source: Some(Rect::new(corner.x, corner.y, size.x, size.y)),
                ..Default::default()
            },
        );
    }
}

/// A heart about twice `size` wide.
pub fn heart(x: f32, y: f32, size: f32, colour: Color) {
    let bump = size * 0.5;
    for side in [-1.0, 1.0] {
        draw_circle(x + side * bump * 0.9, y - bump * 0.4, bump * 1.05, colour);
    }
    let low = std::f32::consts::FRAC_PI_4.sin() * size;
    draw_triangle(
        vec2(x - size * 0.92, y),
        vec2(x + size * 0.92, y),
        vec2(x, y + low * 1.25),
        colour,
    );
}

/// A speech bubble. Its tail points `way`: right, or down.
pub fn bubble(area: Rect, way: Vec2) {
    let root = area.center() + way * (area.size() / 2.0 - 2.0);
    for (grow, colour) in [(5.0, palette::INK), (0.0, palette::PAPER)] {
        let outline = Rect::new(
            area.x - grow,
            area.y - grow,
            area.w + grow * 2.0,
            area.h + grow * 2.0,
        );
        panel(outline, 24.0 + grow, colour);
        let side = way.perp() * (14.0 + grow);
        let tip = root + way * (24.0 + grow * 1.6);
        draw_triangle(root - side, root + side, tip, colour);
    }
}

/// A solid rectangle with rounded corners.
pub fn panel(area: Rect, radius: f32, colour: Color) {
    let Rect { x, y, w, h } = area;
    if radius <= 0.0 {
        draw_rectangle(x, y, w, h, colour);
        return;
    }
    draw_rectangle(x + radius, y, w - radius * 2.0, h, colour);
    draw_rectangle(x, y + radius, radius, h - radius * 2.0, colour);
    draw_rectangle(x + w - radius, y + radius, radius, h - radius * 2.0, colour);
    for (x, y) in [
        (x + radius, y + radius),
        (x + w - radius, y + radius),
        (x + radius, y + h - radius),
        (x + w - radius, y + h - radius),
    ] {
        draw_poly(x, y, 12, radius, 0.0, colour);
    }
}
