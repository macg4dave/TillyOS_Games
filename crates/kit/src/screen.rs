//! The 1280×720 virtual screen that every game draws in.
//!
//! Drawing goes to a picture of at most 1080p, which is then stretched over the
//! window. With GNOME's display scaling the window can have far more pixels
//! than the laptop's screen, and drawing all of them drops frames. Adapted from
//! macroquad's `letterbox` example.

use macroquad::prelude::*;
use std::cell::Cell;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;
/// Every letter is prepared in these sizes when the canvas changes, because
/// macroquad re-sends its whole font picture (20 to 70 ms here) whenever a new
/// letter or size turns up. Text is drawn from the next size up.
const LETTERING: [f32; 3] = [34.0, 56.0, 84.0];
/// Full HD, as a multiple of the virtual screen.
const SHARPEST: f32 = 1.5;

const BLIT_VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}";

const BLIT_FRAGMENT: &str = "#version 100
varying lowp vec2 uv;
varying lowp vec4 color;
uniform sampler2D Texture;
void main() {
    // Always solid, or the desktop could show through the window.
    gl_FragColor = vec4(color.rgb * texture2D(Texture, uv).rgb, 1.0);
}";

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Centre,
}

pub struct Screen {
    font: Font,
    canvas: RenderTarget,
    blit: Material,
    /// Canvas pixels in one virtual pixel.
    scale: f32,
    /// Where the canvas goes in the window.
    place: Rect,
    /// Never shakes, as the player asked for calm motion.
    pub(crate) calm: bool,
    shake: f32,
    /// How far the shake moves this frame.
    jolt: Vec2,
    /// How tall the world is drawn: 1 is normal and -1 is upside down.
    tall: Cell<f32>,
}

fn canvas(scale: f32) -> RenderTarget {
    let size = vec2(WIDTH, HEIGHT) * scale;
    let canvas = render_target(size.x as u32, size.y as u32);
    canvas.texture.set_filter(FilterMode::Linear);
    canvas
}

impl Screen {
    pub(crate) fn new(calm: bool) -> Result<Screen, macroquad::Error> {
        let font = include_bytes!("../../../assets/fonts/LilitaOne-Regular.ttf");
        let blit = load_material(
            ShaderSource::Glsl {
                vertex: BLIT_VERTEX,
                fragment: BLIT_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: None,
                    ..Default::default()
                },
                ..Default::default()
            },
        )?;
        Ok(Screen {
            font: load_ttf_font_from_bytes(font)?,
            canvas: canvas(1.0),
            blit,
            // Not a real size, so the first frame prepares everything.
            scale: 0.0,
            place: Rect::new(0.0, 0.0, WIDTH, HEIGHT),
            calm,
            shake: 0.0,
            jolt: Vec2::ZERO,
            tall: Cell::new(1.0),
        })
    }

    /// Fits the virtual screen to the window and points drawing at it.
    pub(crate) fn begin(&mut self, frame_time: f32) {
        let window = vec2(screen_width(), screen_height());
        let fit = (window.x / WIDTH).min(window.y / HEIGHT);
        let size = vec2(WIDTH, HEIGHT) * fit;
        let corner = (window - size) / 2.0;
        self.place = Rect::new(corner.x, corner.y, size.x, size.y);

        let scale = (fit * screen_dpi_scale()).clamp(0.25, SHARPEST);
        if scale != self.scale {
            self.scale = scale;
            self.canvas = canvas(scale);
            for size in LETTERING {
                let letters = Font::ascii_character_list();
                // macroquad draws letters at the display scale times the size asked.
                let drawn = f32::from(self.pixels(size)) * screen_dpi_scale();
                self.font.populate_font_cache(&letters, drawn.ceil() as u16);
            }
        }

        self.shake = (self.shake - frame_time * 40.0).max(0.0);
        let time = get_time() as f32;
        self.jolt = vec2((time * 91.0).sin(), (time * 77.0).cos()) * self.shake;
        self.aim(0.0, WIDTH);
        clear_background(crate::palette::INK);
    }

    /// Points drawing at the part of the canvas from `left` to `right`.
    fn aim(&self, left: f32, right: f32) {
        let whole = Camera2D::from_display_rect(Rect::new(left, 0.0, right - left, HEIGHT));
        let pixels = |x: f32| (x * self.scale).round() as i32;
        set_camera(&Camera2D {
            target: whole.target + self.jolt,
            zoom: whole.zoom * vec2(1.0, self.tall.get()),
            render_target: Some(self.canvas.clone()),
            viewport: Some((
                pixels(left),
                0,
                pixels(right) - pixels(left),
                pixels(HEIGHT),
            )),
            ..whole
        });
    }

    /// Runs `draw` with everything outside `left` to `right` cut off.
    pub fn between(&self, left: f32, right: f32, draw: impl FnOnce()) {
        // Whole canvas pixels, so nothing shifts as the cut moves.
        let snap = |x: f32| (x.clamp(0.0, WIDTH) * self.scale).round() / self.scale;
        let (left, right) = (snap(left), snap(right));
        if right - left >= 1.0 {
            self.aim(left, right);
            draw();
            self.aim(0.0, WIDTH);
        }
    }

    /// Runs `draw` with the picture turned head over heels: `tall` is 1 for the
    /// right way up, -1 for upside down, and in between while turning.
    pub fn tumble(&self, tall: f32, draw: impl FnOnce()) {
        if (tall - 1.0).abs() < 1e-4 {
            draw();
            return;
        }
        // Never quite flat, as nothing can be drawn with no height.
        let tall = if tall.abs() < 0.02 { 0.02 } else { tall };
        self.tall.set(tall);
        self.aim(0.0, WIDTH);
        draw();
        self.tall.set(1.0);
        self.aim(0.0, WIDTH);
    }

    /// Runs `draw` with alpha blending turned off, for opaque shapes.
    pub fn opaque(&self, draw: impl FnOnce()) {
        gl_use_material(&self.blit);
        draw();
        gl_use_default_material();
    }

    /// Puts the finished canvas in the window.
    pub(crate) fn present(&self) {
        set_default_camera();
        // Skip clearing the backbuffer when the canvas fills it, since the
        // opaque blit below overwrites every pixel.
        if self.place.x > 0.5 || self.place.y > 0.5 {
            clear_background(crate::palette::INK);
        }
        self.opaque(|| {
            draw_texture_ex(
                &self.canvas.texture,
                self.place.x,
                self.place.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(self.place.size()),
                    flip_y: true,
                    ..Default::default()
                },
            );
        });
    }

    /// The canvas as last presented, which is solid whatever was drawn on it.
    pub(crate) fn picture(&self) -> Image {
        let mut picture = self.canvas.texture.get_texture_data();
        for pixel in picture.get_image_data_mut() {
            pixel[3] = 255;
        }
        picture
    }

    /// Shakes the picture by up to this many pixels, fading quickly.
    pub fn shake(&mut self, pixels: f32) {
        if !self.calm {
            self.shake = self.shake.max(pixels);
        }
    }

    pub fn mouse(&self) -> Vec2 {
        (Vec2::from(mouse_position()) - self.place.point()) * WIDTH / self.place.w
    }

    /// The letter height to ask macroquad for, to get a prepared one.
    fn pixels(&self, size: f32) -> u16 {
        let largest = LETTERING[LETTERING.len() - 1];
        let prepared = LETTERING.into_iter().find(|height| *height >= size);
        let pixels = prepared.unwrap_or(largest) * self.scale;
        (pixels / screen_dpi_scale()).round().max(1.0) as u16
    }

    /// Width of `text` in virtual pixels at `size`.
    pub fn text_width(&self, text: &str, size: f32) -> f32 {
        let font_size = self.pixels(size);
        let font_scale = size / f32::from(font_size);
        measure_text(text, Some(&self.font), font_size, font_scale).width
    }

    /// Writes one line with its baseline at `y`, sharp at any window size.
    pub fn text(&self, text: &str, x: f32, y: f32, size: f32, colour: Color, align: Align) {
        self.text_angled(text, x, y, size, colour, align, 0.0);
    }

    /// Writes one line rotated by `rotation` radians around its anchor.
    #[allow(clippy::too_many_arguments)]
    pub fn text_angled(
        &self,
        text: &str,
        x: f32,
        y: f32,
        size: f32,
        colour: Color,
        align: Align,
        rotation: f32,
    ) {
        let font_size = self.pixels(size);
        let font_scale = size / f32::from(font_size);
        // It turns around where it starts, so a centred line starts further back
        // along its own slope.
        let start = match align {
            Align::Left => vec2(x, y),
            Align::Centre => {
                let half = self.text_width(text, size) / 2.0;
                vec2(x, y) - Vec2::from_angle(rotation) * half
            }
        };
        draw_text_ex(
            text,
            start.x,
            start.y,
            TextParams {
                font: Some(&self.font),
                font_size,
                font_scale,
                rotation,
                color: colour,
                ..Default::default()
            },
        );
    }
}
