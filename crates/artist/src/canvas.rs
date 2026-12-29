//! Turns drawings into pictures, and puts pictures together.

use crate::Failure;
use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Resolvers, Tree};

/// A picture that is drawn from code and has only one frame.
pub struct Still {
    /// Where it goes in `assets/pictures`.
    pub file: &'static str,
    /// The size it is designed at.
    pub size: (f32, f32),
    /// Its width in pixels.
    pub width: u32,
    pub svg: fn() -> String,
}

impl Still {
    pub fn paint(&self) -> Result<Pixmap, Failure> {
        paint(&(self.svg)(), self.size, self.width)
    }
}

/// Frames side by side in a sheet.
pub const COLUMNS: usize = 8;
/// Behind pictures that are only for looking at, like a wall in the games.
pub fn wall() -> Color {
    Color::from_rgba8(0xA5, 0x8C, 0xC4, 0xFF)
}

/// Draws an SVG whose design is `size` wide and high at a width in pixels.
pub fn paint(svg: &str, size: (f32, f32), width: u32) -> Result<Pixmap, Failure> {
    let tree = Tree::from_str(svg, &Options::default(), &Resolvers::default())?;
    let scale = width as f32 / size.0;
    let mut picture = Pixmap::new(width, (size.1 * scale) as u32).ok_or("empty frame")?;
    let scale = Transform::from_scale(scale, scale);
    resvg::render(&tree, scale, &mut picture.as_mut());
    Ok(picture)
}

/// Puts a picture on another as it is, with its top left corner here.
pub fn place(on: &mut Pixmap, picture: &Pixmap, x: i32, y: i32) {
    let plain = PixmapPaint::default();
    on.draw_pixmap(x, y, picture.as_ref(), &plain, Transform::identity(), None);
}

/// Puts equal frames in a grid, starting a new row for each list.
pub fn sheet(lists: &[Vec<Pixmap>], back: Color) -> Result<Pixmap, Failure> {
    let first = lists.iter().flatten().next().ok_or("no frames")?;
    let (width, height) = (first.width(), first.height());
    let rows: Vec<&[Pixmap]> = lists.iter().flat_map(|list| list.chunks(COLUMNS)).collect();
    let mut sheet =
        Pixmap::new(width * COLUMNS as u32, height * rows.len() as u32).ok_or("empty sheet")?;
    sheet.fill(back);
    for (y, frames) in (0..).step_by(height as usize).zip(rows) {
        for (x, frame) in (0..).step_by(width as usize).zip(frames) {
            place(&mut sheet, frame, x, y);
        }
    }
    Ok(sheet)
}
