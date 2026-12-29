//! Draws props for the games, and makes the mascots' poses.
//!
//! `cargo run -p artist -- target/art` writes the wool, the ball, the trophies, the
//! big fish and the app icon to `assets`, and larger check pictures to the folder
//! given.
//!
//! `cargo run -p artist -- cast ../My_Mascots` makes every pose of the cats, listed
//! in `cast.rs`, from the originals, and `art/cast.png`, which shows them all.
//!
//! `cargo run -p artist -- cut IN.png OUT.png WIDTH` cuts a character out of a
//! generated picture. The background must be plain white or bright green.

mod ball;
mod cast;
mod cut;
mod icon;
mod prizes;
mod wool;

use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use std::error::Error;
use std::path::Path;

/// Frame width in the sheet of a spinner: 1.5 times how wide it is drawn.
const SPINNER_FRAME: u32 = 75;
const CHECK_FRAME: u32 = 400;
const COLUMNS: usize = 8;
/// Things that spin, drawn in grey for the games to colour.
const SPINNERS: [(&str, DrawFrame); 2] = [("wool", wool::draw), ("ball", ball::draw)];

type Failure = Box<dyn Error>;
/// Writes the SVG for one frame of a turn.
type DrawFrame = fn(usize) -> String;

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

/// One turn of something that spins. Every spinner has as many frames.
fn frames(draw: DrawFrame, width: u32) -> Result<Vec<Vec<Pixmap>>, Failure> {
    let size = (wool::FRAME, wool::FRAME);
    let frames = (0..wool::FRAMES)
        .map(|frame| paint(&draw(frame), size, width))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(frames.chunks(COLUMNS).map(<[Pixmap]>::to_vec).collect())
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
        ["cast", mascots] => {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
            let pictures = root.join("assets/pictures");
            return cast::make(Path::new(mascots), &pictures, &root.join("art/cast.png"));
        }
        [folder] => Path::new(folder),
        _ => {
            return Err(
                "usage: artist CHECK-FOLDER, artist cast MY_MASCOTS or artist cut IN OUT WIDTH"
                    .into(),
            );
        }
    };
    std::fs::create_dir_all(folder)?;
    let light = Color::from_rgba8(0xA5, 0x8C, 0xC4, 0xFF);
    let pictures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pictures");
    for (name, draw) in SPINNERS {
        let large = frames(draw, CHECK_FRAME / 2)?;
        sheet(&large, light)?.save_png(folder.join(format!("{name}-light.png")))?;
        let small = sheet(&frames(draw, SPINNER_FRAME)?, Color::TRANSPARENT)?;
        small.save_png(pictures.join(name).with_extension("png"))?;
    }
    std::fs::create_dir_all(pictures.join("trophy"))?;
    std::fs::write(pictures.join("../icon/tillyos-games.svg"), icon::draw())?;
    for (name, svg, size) in [
        (
            "trophy/dusty.png",
            prizes::trophy(&prizes::DUSTY),
            prizes::TROPHY,
        ),
        (
            "trophy/patches.png",
            prizes::trophy(&prizes::PATCHES),
            prizes::TROPHY,
        ),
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
            ("wool", frames(wool::draw, 100).unwrap()),
            ("ball", frames(ball::draw, 100).unwrap()),
            (
                "trophy",
                prize(prizes::trophy(&prizes::DUSTY), prizes::TROPHY),
            ),
            (
                "patches trophy",
                prize(prizes::trophy(&prizes::PATCHES), prizes::TROPHY),
            ),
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
