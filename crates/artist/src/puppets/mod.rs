//! Makes the pictures that `kit::puppet` puts mascots together from.
//!
//! Every part is a picture of its own: `art/parts/<mascot>/<kind>/<name>.png`,
//! or a card for short. All cards are [`CARD`] pixels wide and high, with a clear
//! background, and the middle of the part's line in the middle. So a part can be
//! painted again without changing any code.
//!
//! `cargo run -p artist -- puppets` puts the cards on one picture for each mascot.
//!
//! `cargo run -p artist -- part IN.png dusty "ears up"` first makes a card from a
//! painted picture, as large as the card it replaces. With several names, the
//! picture has as many parts, in reading order.

mod parts;

use crate::{Failure, repository};
use kit::puppet::{ALL, Part, Puppet};
use resvg::tiny_skia::Pixmap;
use std::path::PathBuf;

/// How many pixels every card is wide and high.
const CARD: u32 = 512;

fn card(puppet: &Puppet, part: &Part) -> PathBuf {
    let file = part.name.replace(' ', "-");
    let folder = repository("art/parts").join(puppet.name);
    folder.join(part.kind.folder()).join(file + ".png")
}

fn picture(puppet: &Puppet) -> PathBuf {
    repository("assets/pictures/parts").join(format!("{}.png", puppet.name))
}

/// Puts all the cards of a mascot on one picture.
fn arrange(puppet: &Puppet) -> Result<Pixmap, Failure> {
    let mut cards = Vec::new();
    for part in puppet.parts {
        let file = card(puppet, part);
        let wrong = |problem: Failure| format!("{}: {problem}", file.display());
        let picture = Pixmap::load_png(&file).map_err(|problem| wrong(problem.into()))?;
        cards.push(parts::ready(&picture, part).map_err(wrong)?);
    }
    parts::arrange(&cards)
}

/// Makes the picture of every mascot from her cards.
pub fn make() -> Result<(), Failure> {
    std::fs::create_dir_all(repository("assets/pictures/parts"))?;
    for puppet in ALL {
        arrange(puppet)?.save_png(picture(puppet))?;
        println!("{}: {} parts", puppet.name, puppet.parts.len());
    }
    Ok(())
}

/// Makes cards from a painted picture that has these parts in it.
pub fn add(from: &str, mascot: &str, names: &[&str]) -> Result<(), Failure> {
    let puppet = ALL.into_iter().find(|puppet| puppet.name == mascot);
    let puppet = puppet.ok_or_else(|| format!("there is no mascot called {mascot}"))?;
    let mut wanted = Vec::new();
    for name in names {
        let part = puppet.parts.iter().find(|part| part.name == *name);
        wanted.push(part.ok_or_else(|| {
            format!("{mascot} has no part called {name}: list it in crates/kit/src/puppet first")
        })?);
    }
    let painted = parts::cut(&Pixmap::load_png(from)?, names.len())?;
    for (picture, part) in painted.into_iter().zip(wanted) {
        // A new part is as large as another of its kind.
        let kin = puppet.parts.iter().filter(|other| other.kind == part.kind);
        let mut models = std::iter::once(part).chain(kin);
        let model = models.find(|other| card(puppet, other).exists());
        let model = model.ok_or("there is no card of its kind to take the size from")?;
        let model = Pixmap::load_png(card(puppet, model))?;
        let file = card(puppet, part);
        std::fs::create_dir_all(file.with_file_name(""))?;
        parts::fit(picture, &model, part)?.save_png(&file)?;
        println!("{}: made", part.name);
    }
    make()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::puppet::Kind;
    use std::collections::BTreeSet;
    use std::path::Path;

    #[test]
    fn the_games_have_the_parts_as_they_are_on_the_cards() {
        for puppet in ALL {
            let new = arrange(puppet).unwrap();
            let used = Pixmap::load_png(picture(puppet)).unwrap();
            assert_eq!((new.width(), new.height()), (used.width(), used.height()));
            // Another processor may round differently, but not by this much.
            let bytes = new.data().iter().zip(used.data());
            let changed = bytes
                .filter(|(new, used)| new.abs_diff(**used) > 12)
                .count();
            let name = puppet.name;
            assert!(changed < 50, "{name}: run `cargo run -p artist -- puppets`");
        }
    }

    #[test]
    fn every_card_belongs_to_a_part() {
        fn files(folder: &Path, found: &mut BTreeSet<PathBuf>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    files(&path, found);
                } else if path.extension().is_some_and(|end| end == "png") {
                    found.insert(path);
                }
            }
        }
        let mut found = BTreeSet::new();
        files(&repository("art/parts"), &mut found);
        let of = |puppet: &'static Puppet| puppet.parts.iter().map(|part| card(puppet, part));
        let used: BTreeSet<_> = ALL.into_iter().flat_map(of).collect();
        assert_eq!(found, used);
    }

    #[test]
    fn dusty_shows_no_teeth_when_she_smiles() {
        let dusty = &kit::puppet::cats::DUSTY;
        let mouths = dusty.parts.iter().filter(|part| part.kind == Kind::Mouth);
        for part in mouths {
            let picture = Pixmap::load_png(card(dusty, part)).unwrap();
            let teeth = picture.pixels().iter().filter(|pixel| {
                let colour = pixel.demultiply();
                let [red, green, blue] = [colour.red(), colour.green(), colour.blue()];
                colour.alpha() > 200 && red.min(green).min(blue) > 225
            });
            let seen = teeth.count();
            assert!(seen < 20, "{}: {seen} pixels of tooth", part.name);
        }
    }
}
