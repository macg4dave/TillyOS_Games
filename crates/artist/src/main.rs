//! Draws sprite sheets for the games.
//!
//! `cargo run -p artist -- target/art` writes `assets/pictures/wool.png`, and
//! larger check pictures to the folder given. The Dusty puppet only goes to that
//! folder: the game's `dusty.png` is made from the pictures in `art/dusty`.

mod dusty;
mod moves;
mod shape;
mod svg;
mod wool;

use dusty::FRAME;
use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use std::error::Error;
use std::path::Path;

/// Frame width in the game's sheet: 1.5 times how wide it is drawn.
const WOOL_FRAME: u32 = 75;
const CHECK_FRAME: u32 = 400;
const COLUMNS: usize = moves::COLUMNS;

type Failure = Box<dyn Error>;

/// Draws an SVG whose design is `size` wide and high at a width in pixels.
fn paint(svg: &str, size: (f32, f32), width: u32) -> Result<Pixmap, Failure> {
    let tree = Tree::from_str(svg, &Options::default(), &Resolvers::default())?;
    let scale = width as f32 / size.0;
    let mut picture = Pixmap::new(width, (size.1 * scale) as u32).ok_or("empty frame")?;
    let scale = Transform::from_scale(scale, scale);
    resvg::render(&tree, scale, &mut picture.as_mut());
    Ok(picture)
}

/// Puts rows of equal frames in a grid.
fn sheet(rows: &[Vec<Pixmap>], back: Color) -> Result<Pixmap, Failure> {
    let first = rows.iter().flatten().next().ok_or("no frames")?;
    let (width, height) = (first.width(), first.height());
    let mut sheet =
        Pixmap::new(width * COLUMNS as u32, height * rows.len() as u32).ok_or("empty sheet")?;
    sheet.fill(back);
    for (row, frames) in rows.iter().enumerate() {
        for (column, frame) in frames.iter().enumerate() {
            sheet.draw_pixmap(
                (column as u32 * width) as i32,
                (row as u32 * height) as i32,
                frame.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
    Ok(sheet)
}

fn dusty_frames(width: u32) -> Result<Vec<Vec<Pixmap>>, Failure> {
    let size = (FRAME.0, FRAME.1);
    moves::all()
        .iter()
        .map(|poses| {
            poses
                .iter()
                .map(|pose| paint(&dusty::draw(pose).finish(size.0, size.1), size, width))
                .collect()
        })
        .collect()
}

fn wool_frames(width: u32) -> Result<Vec<Vec<Pixmap>>, Failure> {
    let size = (wool::FRAME, wool::FRAME);
    let frames = (0..wool::FRAMES)
        .map(|frame| paint(&wool::draw(frame).finish(size.0, size.1), size, width))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(frames.chunks(COLUMNS).map(<[Pixmap]>::to_vec).collect())
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("usage: artist CHECK-FOLDER")?;
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder)?;
    let light = Color::from_rgba8(0xA5, 0x8C, 0xC4, 0xFF);
    let dark = Color::from_rgba8(0x2B, 0x23, 0x50, 0xFF);
    let check = |rows: &[Vec<Pixmap>], back, name: &str| -> Result<(), Failure> {
        Ok(sheet(rows, back)?.save_png(folder.join(name))?)
    };
    check(&dusty_frames(CHECK_FRAME)?, light, "dusty-light.png")?;
    check(&dusty_frames(CHECK_FRAME / 2)?, dark, "dusty-dark.png")?;
    check(&wool_frames(CHECK_FRAME / 2)?, light, "wool-light.png")?;

    let pictures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pictures");
    sheet(&wool_frames(WOOL_FRAME)?, Color::TRANSPARENT)?.save_png(pictures.join("wool.png"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_touches_the_edge_of_a_frame() {
        for (name, rows) in [("wool", wool_frames(100).unwrap())] {
            for (row, frames) in rows.iter().enumerate() {
                assert!(frames.len() <= COLUMNS);
                for (column, picture) in frames.iter().enumerate() {
                    let (wide, tall) = (picture.width(), picture.height());
                    let clear = |x, y| picture.pixel(x, y).is_some_and(|pixel| pixel.alpha() == 0);
                    let clean = (0..wide).all(|x| clear(x, 0) && clear(x, tall - 1))
                        && (0..tall).all(|y| clear(0, y) && clear(wide - 1, y));
                    assert!(clean, "{name} row {row}, frame {column} is cut off");
                }
            }
        }
    }
}
