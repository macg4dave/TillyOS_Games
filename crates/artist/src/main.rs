//! Draws props for the games, and makes the mascots' poses.
//!
//! `cargo run -p artist -- target/art` writes the rooms, evenings and benches, the wool, the ball, Dusty's trophy, the
//! big fish, the cat clock, the props and the app icon to `assets`, and larger check
//! pictures to the folder given.
//!
//! `cargo run -p artist -- cast ../My_Mascots` makes every pose of the cats, listed
//! in `cast.rs`, from the originals, and `art/cast.png`, which shows them all.
//!
//! `cargo run -p artist -- puppets` makes the parts that the games put
//! mascots together from, and `-- part` adds one. See `puppets/mod.rs`.
//!
//! `cargo run -p artist -- cut IN.png OUT.png WIDTH` cuts a character out of a
//! generated picture. The background must be plain white or bright green.
//!
//! `cargo run -p artist -- flatpak target/flatpak` makes what a Flatpak test build of
//! the last commit needs. See `flatpak/SUBMISSION.md`.

mod ball;
mod canvas;
mod cast;
mod cut;
mod flatpak;
mod household;
mod icon;
mod prizes;
mod puppets;
mod rooms;
mod spinner;
mod wool;

use canvas::{paint, sheet, wall};
use resvg::tiny_skia::{Color, Pixmap};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// Frame width in the sheet of a spinner: 1.5 times how wide it is drawn.
const SPINNER_FRAME: u32 = 75;
/// Frame width in the check pictures.
const CHECK_FRAME: u32 = 200;

type Failure = Box<dyn Error>;

/// A path from the top of the repository.
fn repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn stills() -> impl Iterator<Item = canvas::Still> {
    let prizes = prizes::ALL.into_iter().chain(household::ALL);
    prizes.chain(rooms::HANGING)
}

/// Every picture drawn from code, with where it goes in `assets/pictures`.
fn props() -> Result<Vec<(String, Pixmap)>, Failure> {
    let mut props = Vec::new();
    for (name, draw) in spinner::ALL {
        let frames = spinner::frames(draw, SPINNER_FRAME)?;
        props.push((format!("{name}.png"), sheet(&[frames], Color::TRANSPARENT)?));
    }
    // The rooms are large and full of soft shadows, so all are painted at once.
    let painted = std::thread::scope(|scope| {
        let stills = stills().chain(rooms::SCENES).map(|still| {
            scope.spawn(move || {
                let picture = still.paint().map_err(|error| error.to_string());
                (still.file.to_owned(), picture)
            })
        });
        let painters: Vec<_> = stills.collect();
        let painted = painters.into_iter().map(|painter| painter.join());
        painted.collect::<Result<Vec<_>, _>>()
    });
    for (file, picture) in painted.map_err(|_| "a painter gave up")? {
        props.push((file, picture?));
    }
    Ok(props)
}

/// Writes all that is drawn from code to `assets`, and check pictures to `folder`.
fn draw(folder: &Path) -> Result<(), Failure> {
    fs::create_dir_all(folder)?;
    for (name, draw) in spinner::ALL {
        let large = sheet(&[spinner::frames(draw, CHECK_FRAME)?], wall())?;
        large.save_png(folder.join(format!("{name}-light.png")))?;
    }
    for (file, picture) in props()? {
        picture.save_png(repository("assets/pictures").join(file))?;
    }
    fs::write(repository(ICON), icon::draw())?;
    paint(&icon::draw(), (128.0, 128.0), 512)?.save_png(folder.join("icon.png"))?;
    Ok(())
}

const ICON: &str = "assets/icon/tillyos-games.svg";

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["cut", from, to, width] => {
            let picture = cut::cut(&Pixmap::load_png(from)?, width.parse()?)?;
            println!("{to}: {} x {}", picture.width(), picture.height());
            Ok(picture.save_png(to)?)
        }
        ["puppets"] => puppets::make(),
        ["flatpak", folder] => flatpak::make(Path::new(folder)),
        ["part", from, mascot, names @ ..] if !names.is_empty() => {
            puppets::add(from, mascot, names)
        }
        ["cast", mascots] => cast::make(
            Path::new(mascots),
            &repository("assets/pictures"),
            &repository("art/cast.png"),
        ),
        [folder] => draw(Path::new(folder)),
        _ => Err(
            "usage: artist CHECK-FOLDER, artist cast MY_MASCOTS, artist puppets, \
             artist part IN MASCOT NAME..., artist flatpak FOLDER or artist cut IN OUT WIDTH"
                .into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_touches_the_edge_of_a_frame() {
        let spinners = spinner::ALL.map(|(name, draw)| (name, spinner::frames(draw, 100).unwrap()));
        let stills = stills().map(|still| (still.file, vec![still.paint().unwrap()]));
        for (name, frames) in spinners.into_iter().chain(stills) {
            for (i, picture) in frames.iter().enumerate() {
                let (wide, tall) = (picture.width(), picture.height());
                let clear = |x, y| picture.pixel(x, y).is_some_and(|pixel| pixel.alpha() == 0);
                let clean = (0..wide).all(|x| clear(x, 0) && clear(x, tall - 1))
                    && (0..tall).all(|y| clear(0, y) && clear(wide - 1, y));
                assert!(clean, "{name} frame {i} is cut off");
            }
        }
    }

    #[test]
    fn the_games_have_what_the_code_draws_now() {
        let again = "run `cargo run -p artist -- target/art`";
        for (file, drawn) in props().unwrap() {
            let kept = Pixmap::load_png(repository("assets/pictures").join(&file)).unwrap();
            let size = |picture: &Pixmap| (picture.width(), picture.height());
            assert_eq!(size(&kept), size(&drawn), "{file} is old: {again}");
            // Processors round a little differently.
            let pairs = kept.data().iter().zip(drawn.data());
            let most = pairs.map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(most <= 8, "{file} is old, by {most}: {again}");
        }
        let kept = fs::read_to_string(repository(ICON)).unwrap();
        assert_eq!(kept, icon::draw(), "the icon is old: {again}");
    }
}
