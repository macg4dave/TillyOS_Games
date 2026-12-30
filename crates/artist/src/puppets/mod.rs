//! Makes the pictures of the parts that `kit::puppet` puts mascots together from.
//!
//! The finished sheets are `games/parts/<name>.png` in My_Mascots, and
//! `<name>-2.png` and so on once she has more than nine parts. Until there is
//! one, `drafts.rs` draws a simple one with everything in the same places.
//!
//! `cargo run -p artist -- puppets ../My_Mascots` makes them all, and the layouts
//! to show to an image generator, in `target/art/puppets`.

mod drafts;
mod parts;

use crate::Failure;
use kit::puppet::{ALL, GRID, Puppet};
use resvg::tiny_skia::Pixmap;
use std::path::Path;

/// Parts on a sheet.
const SHEET: usize = GRID * GRID;

/// A sheet of simple parts, by its number from 0.
fn draft(puppet: &Puppet, number: usize) -> Result<Pixmap, Failure> {
    let parts = drafts::parts(puppet.name);
    let parts = parts.chunks(SHEET).nth(number);
    let parts = parts.ok_or_else(|| format!("{} has parts without a draft", puppet.name))?;
    let size = drafts::SIZE;
    crate::canvas::paint(&drafts::sheet(parts), (size, size), size as u32)
}

/// Makes the parts of every mascot.
pub fn make(mascots: &Path, pictures: &Path, layouts: &Path) -> Result<(), Failure> {
    std::fs::create_dir_all(pictures)?;
    std::fs::create_dir_all(layouts)?;
    for puppet in ALL {
        let mut sheets = Vec::new();
        for number in 0..puppet.parts.len().div_ceil(SHEET) {
            let file = match number {
                0 => format!("{}.png", puppet.name),
                _ => format!("{}-{}.png", puppet.name, number + 1),
            };
            let layout = draft(puppet, number)?;
            layout.save_png(layouts.join(&file))?;
            let finished = mascots.join("games/parts").join(&file);
            sheets.push(if finished.exists() {
                println!("{file}: finished");
                Pixmap::load_png(finished)?
            } else {
                println!("{file}: a draft, as My_Mascots has none");
                layout
            });
        }
        let parts = parts::arrange(puppet, &sheets)?;
        parts.save_png(pictures.join(puppet.name).with_extension("png"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::puppet::cats::DUSTY;

    #[test]
    fn every_mascot_can_be_made_from_drafts() {
        for puppet in ALL {
            parts::arrange(puppet, &[draft(puppet, 0).unwrap()]).unwrap();
        }
    }

    #[test]
    fn parts_painted_at_another_size_come_out_the_same() {
        let size = drafts::SIZE;
        let svg = drafts::sheet(&drafts::parts("dusty"));
        let seen = |width| {
            let sheet = crate::canvas::paint(&svg, (size, size), width).unwrap();
            let parts = parts::arrange(&DUSTY, &[sheet]).unwrap();
            let solid = parts.pixels().iter().filter(|pixel| pixel.alpha() > 128);
            solid.count() as f32
        };
        let share = seen(1600) / seen(900);
        assert!((share - 1.0).abs() < 0.02, "{share} of the size");
    }

    #[test]
    fn a_missing_part_is_named() {
        let mut sheet = draft(&DUSTY, 0).unwrap();
        // Paints over the first place on the sheet.
        let green = sheet.pixels()[0];
        let wide = sheet.width() as usize;
        for (at, pixel) in sheet.pixels_mut().iter_mut().enumerate() {
            if at % wide < wide / 3 && at / wide < wide / 3 {
                *pixel = green;
            }
        }
        let problem = parts::arrange(&DUSTY, &[sheet]).err().unwrap();
        assert!(problem.to_string().contains("dusty happy"), "{problem}");
    }
}
