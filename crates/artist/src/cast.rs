//! Makes the poses in `assets/pictures` from the originals in My_Mascots.
//!
//! Every pose of a cat has the same size of head and stands on the same line,
//! so a game can change from one to another without the cat growing or jumping.

use crate::Failure;
use crate::canvas::{place, sheet, wall};
use crate::cut::{shrink, trim};
use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};
use std::path::Path;

/// Every pose is a square this wide and high.
const CELL: u32 = 256;
/// Where the ground is, and the middle of the cat.
const GROUND: f32 = 252.0;
const MIDDLE: f32 = 128.0;
/// How far Dusty's old strip has to move down to stand on the ground.
const STRIP_DROP: i32 = 32;
/// Pose width in the picture of the whole cast.
const SMALL: u32 = 128;

/// Where a pose comes from.
enum Source {
    /// An original in My_Mascots. In its pixels: how wide the head is from
    /// cheek to cheek, and how far across the middle of the body is.
    Original {
        path: &'static str,
        head: f32,
        middle: f32,
    },
    /// A place in Dusty's strip, which already has the right size.
    Strip(i32),
}

use Source::{Original, Strip};

struct Cat {
    name: &'static str,
    /// How wide her head is in every pose. The widest pose must still fit.
    head: f32,
    poses: &'static [(&'static str, Source)],
}

const CATS: [Cat; 2] = [
    Cat {
        name: "dusty",
        head: 100.0,
        poses: &[
            ("run-1", Strip(0)),
            ("run-2", Strip(1)),
            ("run-3", Strip(2)),
            ("run-4", Strip(3)),
            ("run-5", Strip(4)),
            ("run-6", Strip(5)),
            ("leap", Strip(7)),
            ("glide", Strip(8)),
            (
                "sit",
                Original {
                    path: "dusty/sitting2.png",
                    head: 700.0,
                    middle: 620.0,
                },
            ),
            (
                "lick",
                Original {
                    path: "dusty/lick.png",
                    head: 710.0,
                    middle: 700.0,
                },
            ),
        ],
    },
    Cat {
        name: "patches",
        head: 112.0,
        poses: &[
            (
                "sit",
                Original {
                    path: "games/sprites/patches-sit.png",
                    head: 436.0,
                    middle: 466.0,
                },
            ),
            (
                "blink",
                Original {
                    path: "games/sprites/patches-blink.png",
                    head: 410.0,
                    middle: 500.0,
                },
            ),
            (
                "windup",
                Original {
                    path: "games/sprites/patches-windup.png",
                    head: 436.0,
                    middle: 466.0,
                },
            ),
            (
                "bat",
                Original {
                    path: "games/sprites/patches-bat.png",
                    head: 436.0,
                    middle: 466.0,
                },
            ),
            (
                "follow",
                Original {
                    path: "games/sprites/patches-follow.png",
                    head: 436.0,
                    middle: 466.0,
                },
            ),
            (
                "run-1",
                Original {
                    path: "games/sprites/patches-run-1.png",
                    head: 385.0,
                    middle: 495.0,
                },
            ),
            (
                "run-2",
                Original {
                    path: "games/sprites/patches-run-2.png",
                    head: 395.0,
                    middle: 485.0,
                },
            ),
            (
                "chase",
                Original {
                    path: "games/sprites/patches-chase.png",
                    head: 365.0,
                    middle: 508.0,
                },
            ),
            (
                "run-4",
                Original {
                    path: "games/sprites/patches-run-4.png",
                    head: 385.0,
                    middle: 515.0,
                },
            ),
            (
                "pounce",
                Original {
                    path: "games/sprites/patches-pounce.png",
                    head: 370.0,
                    middle: 505.0,
                },
            ),
            (
                "worried",
                Original {
                    path: "games/sprites/patches-worried.png",
                    head: 410.0,
                    middle: 470.0,
                },
            ),
        ],
    },
];

fn smooth() -> PixmapPaint {
    PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    }
}

fn cell() -> Result<Pixmap, Failure> {
    Ok(Pixmap::new(CELL, CELL).ok_or("empty pose")?)
}

/// Makes one pose.
fn pose(source: &Source, head: f32, mascots: &Path) -> Result<Pixmap, Failure> {
    let mut result = cell()?;
    match source {
        Original {
            path,
            head: original,
            middle,
        } => {
            let (picture, left) = trim(&Pixmap::load_png(mascots.join(path))?)?;
            let scale = head / original;
            // A clear pixel on each side.
            let width = (picture.width() as f32 * scale) as u32 + 2;
            let picture = shrink(picture, width)?;
            let x = MIDDLE - (middle - left as f32) * scale - 1.0;
            let y = GROUND + 1.0 - picture.height() as f32;
            place(&mut result, &picture, x.round() as i32, y.round() as i32);
        }
        Strip(number) => {
            let strip = Pixmap::load_png(mascots.join("games/pictures/dusty.png"))?;
            let left = -number * CELL as i32;
            place(&mut result, &strip, left, STRIP_DROP);
        }
    }
    Ok(result)
}

/// Whether nothing reaches the edge, which would mean that some is cut off. The
/// old strip has specks too faint to see.
fn clear_edge(picture: &Pixmap) -> bool {
    let end = CELL - 1;
    (0..CELL).all(|i| {
        [(i, 0), (i, end), (0, i), (end, i)]
            .into_iter()
            .all(|(x, y)| picture.pixel(x, y).is_some_and(|pixel| pixel.alpha() < 40))
    })
}

/// A small copy for the picture of the whole cast.
fn small(picture: &Pixmap) -> Result<Pixmap, Failure> {
    let mut result = Pixmap::new(SMALL, SMALL).ok_or("empty small pose")?;
    let half = Transform::from_scale(0.5, 0.5);
    result.draw_pixmap(0, 0, picture.as_ref(), &smooth(), half, None);
    Ok(result)
}

/// Writes every pose to `pictures`, and a picture of them all to `overview`.
pub fn make(mascots: &Path, pictures: &Path, overview: &Path) -> Result<(), Failure> {
    let mut all = Vec::new();
    for cat in &CATS {
        let folder = pictures.join(cat.name);
        std::fs::create_dir_all(&folder)?;
        let mut shown = Vec::new();
        for (name, source) in cat.poses {
            let picture = pose(source, cat.head, mascots)
                .map_err(|problem| format!("{} {name}: {problem}", cat.name))?;
            if !clear_edge(&picture) {
                return Err(format!("{} {name} is cut off at the edge", cat.name).into());
            }
            picture.save_png(folder.join(name).with_extension("png"))?;
            shown.push(small(&picture)?);
        }
        all.push(shown);
    }
    Ok(sheet(&all, wall())?.save_png(overview)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_games_have_every_pose_in_its_place_and_no_others() {
        let pictures = Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/pictures"
        ));
        for cat in &CATS {
            let folder = pictures.join(cat.name);
            let made: BTreeSet<String> = std::fs::read_dir(&folder)
                .unwrap()
                .map(|file| file.unwrap().file_name().into_string().unwrap())
                .collect();
            let listed = cat.poses.iter().map(|(name, _)| format!("{name}.png"));
            assert_eq!(made, listed.collect(), "{}", cat.name);

            for (name, source) in cat.poses {
                let pose = Pixmap::load_png(folder.join(name).with_extension("png")).unwrap();
                assert_eq!((pose.width(), pose.height()), (CELL, CELL), "{name}");
                assert!(clear_edge(&pose), "{} {name} is cut off", cat.name);
                let seen = |y| (0..CELL).any(|x| pose.pixel(x, y).unwrap().alpha() > 128);
                let feet = (0..CELL).rev().find(|y| seen(*y)).unwrap() as f32;
                // Dusty's strip has her in the air in some of its poses.
                let in_the_air = matches!(source, Strip(_)) && feet < GROUND;
                assert!(
                    in_the_air || (feet - GROUND).abs() <= 3.0,
                    "{} {name} stands at {feet}",
                    cat.name
                );
            }
        }
    }
}
