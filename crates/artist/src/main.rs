//! Draws props for the games.
//!
//! `cargo run -p artist -- target/art` writes the wool, the trophy, the big fish and
//! the app icon to `assets`, and larger check pictures to the folder given.
//!
//! `cargo run -p artist -- cut IN.png OUT.png WIDTH` cuts a character out of a
//! generated picture. The background must be plain white or bright green.

mod ball;
mod cut;
mod icon;
mod prizes;
mod wool;

use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use std::error::Error;
use std::path::Path;

/// Frame width in the game's sheet: 1.5 times how wide it is drawn.
const WOOL_FRAME: u32 = 75;
const CHECK_FRAME: u32 = 400;
const COLUMNS: usize = 8;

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

fn wool_frames(width: u32) -> Result<Vec<Vec<Pixmap>>, Failure> {
    let size = (wool::FRAME, wool::FRAME);
    let frames = (0..wool::FRAMES)
        .map(|frame| paint(&wool::draw(frame), size, width))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(frames.chunks(COLUMNS).map(<[Pixmap]>::to_vec).collect())
}

fn ball_frames(width: u32) -> Result<Vec<Vec<Pixmap>>, Failure> {
    let size = (ball::FRAME, ball::FRAME);
    let frames = (0..ball::FRAMES)
        .map(|frame| paint(&ball::draw(frame), size, width))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(frames.chunks(COLUMNS).map(<[Pixmap]>::to_vec).collect())
}

/// Packs cut-out PNGs into a horizontal strip of square `frame x frame` cells,
/// aligned on the same baseline with a clear margin on every edge.
fn strip(inputs: &[&str], out: &str, frame: u32) -> Result<(), Failure> {
    let mut sheet = Pixmap::new(frame * inputs.len() as u32, frame).ok_or("empty strip")?;
    let margin = 4_i32;
    let max_dim = (frame as i32 - margin * 2) as f32;
    for (i, path) in inputs.iter().enumerate() {
        let pic = Pixmap::load_png(path)?;
        let scale = (max_dim / pic.width().max(pic.height()) as f32).min(1.0);
        let draw_w = pic.width() as f32 * scale;
        let draw_h = pic.height() as f32 * scale;
        let x = i as f32 * frame as f32 + (frame as f32 - draw_w) / 2.0;
        let y = frame as f32 - margin as f32 - draw_h;
        sheet.draw_pixmap(
            0,
            0,
            pic.as_ref(),
            &PixmapPaint {
                quality: resvg::tiny_skia::FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_row(scale, 0.0, 0.0, scale, x, y),
            None,
        );
    }
    sheet.save_png(out)?;
    println!("{out}: {} x {}", sheet.width(), sheet.height());
    Ok(())
}

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let folder = match args.as_slice() {
        ["cut", from, to, width] => {
            let picture = cut::cut(&Pixmap::load_png(from)?, width.parse()?)?;
            println!("{to}: {} x {}", picture.width(), picture.height());
            return Ok(picture.save_png(to)?);
        }
        ["strip", out, frame, rest @ ..] if !rest.is_empty() => {
            return strip(rest, out, frame.parse()?);
        }
        [folder] => Path::new(folder),
        _ => {
            return Err(
                "usage: artist CHECK-FOLDER, artist cut IN OUT WIDTH, or artist strip OUT FRAME IN..."
                    .into(),
            );
        }
    };
    std::fs::create_dir_all(folder)?;
    let light = Color::from_rgba8(0xA5, 0x8C, 0xC4, 0xFF);
    let check = |rows: &[Vec<Pixmap>], back, name: &str| -> Result<(), Failure> {
        Ok(sheet(rows, back)?.save_png(folder.join(name))?)
    };
    check(&wool_frames(CHECK_FRAME / 2)?, light, "wool-light.png")?;
    check(&ball_frames(CHECK_FRAME / 2)?, light, "ball-light.png")?;

    let pictures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pictures");
    sheet(&wool_frames(WOOL_FRAME)?, Color::TRANSPARENT)?.save_png(pictures.join("wool.png"))?;
    sheet(&ball_frames(WOOL_FRAME)?, Color::TRANSPARENT)?.save_png(pictures.join("ball.png"))?;
    std::fs::write(pictures.join("../icon/tillyos-games.svg"), icon::draw())?;
    for (name, svg, size) in [
        ("you-win.png", prizes::trophy(), prizes::TROPHY),
        ("big-fish.png", prizes::fish(), prizes::FISH),
    ] {
        paint(&svg, size, size.0 as u32)?.save_png(pictures.join(name))?;
    }
    paint(&icon::draw(), (128.0, 128.0), 512)?.save_png(folder.join("icon.png"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_touches_the_edge_of_a_frame() {
        let prize =
            |svg: String, size: (f32, f32)| vec![vec![paint(&svg, size, size.0 as u32).unwrap()]];
        for (name, rows) in [
            ("wool", wool_frames(100).unwrap()),
            ("ball", ball_frames(100).unwrap()),
            ("trophy", prize(prizes::trophy(), prizes::TROPHY)),
            ("fish", prize(prizes::fish(), prizes::FISH)),
        ] {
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
