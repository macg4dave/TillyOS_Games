//! Drawing helpers on top of macroquad's shapes.

use macroquad::prelude::*;

/// Loads an embedded PNG for smooth scaling.
pub fn picture(png: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Linear);
    texture
}

/// How to bend a picture, to give a single pose some life.
#[derive(Clone, Copy)]
pub struct Pose {
    /// Above 1 is wide and flat; below 1 is tall and thin.
    pub squash: f32,
    /// Radians, clockwise.
    pub tilt: f32,
    pub tint: Color,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            squash: 1.0,
            tilt: 0.0,
            tint: WHITE,
        }
    }
}

/// Draws a picture standing on `feet`.
pub fn standing(texture: &Texture2D, feet: Vec2, width: f32, pose: Pose) {
    let height = width * texture.height() / texture.width() / pose.squash;
    let width = width * pose.squash;
    draw_texture_ex(
        texture,
        feet.x - width / 2.0,
        feet.y - height,
        pose.tint,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            rotation: pose.tilt,
            ..Default::default()
        },
    );
}

/// Draws one frame from a horizontal strip standing on `feet`.
pub fn standing_frame(
    texture: &Texture2D,
    frame: usize,
    frames: usize,
    feet: Vec2,
    width: f32,
    pose: Pose,
) {
    let frame_w = texture.width() / frames as f32;
    let frame_h = texture.height();
    let height = width * frame_h / frame_w / pose.squash;
    let width = width * pose.squash;
    draw_texture_ex(
        texture,
        feet.x - width / 2.0,
        feet.y - height,
        pose.tint,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            source: Some(Rect::new(frame as f32 * frame_w, 0.0, frame_w, frame_h)),
            rotation: pose.tilt,
            ..Default::default()
        },
    );
}

/// Pictures of one size in a grid, numbered along the rows.
pub struct Sheet {
    texture: Texture2D,
    columns: usize,
    size: Vec2,
}

impl Sheet {
    pub fn new(png: &[u8], columns: usize, rows: usize) -> Sheet {
        let texture = picture(png);
        let size = texture.size() / vec2(columns as f32, rows as f32);
        Sheet {
            texture,
            columns,
            size,
        }
    }

    /// Draws a frame around `middle`. A grey picture takes on the tint.
    pub fn draw(&self, frame: usize, middle: Vec2, width: f32, tint: Color) {
        let place = vec2((frame % self.columns) as f32, (frame / self.columns) as f32);
        let corner = place * self.size;
        let size = vec2(width, width * self.size.y / self.size.x);
        draw_texture_ex(
            &self.texture,
            middle.x - size.x / 2.0,
            middle.y - size.y / 2.0,
            tint,
            DrawTextureParams {
                dest_size: Some(size),
                source: Some(Rect::new(corner.x, corner.y, self.size.x, self.size.y)),
                ..Default::default()
            },
        );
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
