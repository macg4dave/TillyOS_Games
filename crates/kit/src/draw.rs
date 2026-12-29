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
    /// Mirror horizontally so one sprite can face left or right.
    pub flip_x: bool,
    pub tint: Color,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            squash: 1.0,
            tilt: 0.0,
            flip_x: false,
            tint: WHITE,
        }
    }
}

/// Steps through a short sequence of frames in software, with optional looping,
/// so a handful of drawn poses can be combined into smooth animations.
#[derive(Clone, Copy)]
pub struct Clip {
    frames: &'static [(usize, f32)],
    elapsed: f32,
    looping: bool,
}

impl Clip {
    pub fn once(frames: &'static [(usize, f32)]) -> Clip {
        Clip {
            frames,
            elapsed: 0.0,
            looping: false,
        }
    }

    pub fn looping(frames: &'static [(usize, f32)]) -> Clip {
        Clip {
            frames,
            elapsed: 0.0,
            looping: true,
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.elapsed += dt;
        if self.looping {
            let total: f32 = self.frames.iter().map(|(_, d)| *d).sum();
            if total > 0.0 {
                self.elapsed = self.elapsed.rem_euclid(total);
            }
        }
    }

    pub fn done(&self) -> bool {
        if self.looping {
            return false;
        }
        let total: f32 = self.frames.iter().map(|(_, d)| *d).sum();
        self.elapsed >= total
    }

    pub fn frame(&self) -> usize {
        let mut left = self.elapsed;
        for &(frame, duration) in self.frames {
            if left < duration {
                return frame;
            }
            left -= duration;
        }
        self.frames.last().map_or(0, |&(frame, _)| frame)
    }
}

/// Draws a picture standing on `feet`.
pub fn standing(texture: &Texture2D, feet: Vec2, width: f32, pose: Pose) {
    standing_frame(texture, 0, 1, feet, width, pose);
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
            flip_x: pose.flip_x,
            ..Default::default()
        },
    );
}

/// The ball of wool: a sheet of grey frames of one turn, coloured as drawn.
pub struct Wool {
    sheet: Texture2D,
}

impl Wool {
    const FRAMES: usize = 24;
    const COLUMNS: usize = 8;

    pub fn load() -> Wool {
        Wool {
            sheet: picture(include_bytes!("../../../assets/pictures/wool.png")),
        }
    }

    /// Glossy bouncy ball for games that do not use wool.
    pub fn ball() -> Wool {
        Wool {
            sheet: picture(include_bytes!("../../../assets/pictures/ball.png")),
        }
    }

    /// Draws a ball around `middle`, `turn` whole turns into its spin.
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
