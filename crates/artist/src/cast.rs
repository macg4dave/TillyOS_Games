//! Makes the poses in `assets/pictures` from the originals in My_Mascots.
//!
//! Every pose of a cat has the same size of head and stands on the same line,
//! so a game can change from one to another without the cat growing or jumping.

use crate::cut::{shrink, trim};
use crate::{Failure, paint, sheet};
use resvg::tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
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
    /// A placeholder, until there is an original: another pose, leaned and
    /// stretched from the ground up, with something painted over it.
    StandIn {
        like: &'static str,
        /// Degrees, clockwise.
        lean: f32,
        stretch: (f32, f32),
        over: &'static str,
    },
}

use Source::{Original, StandIn, Strip};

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
                "bat",
                Original {
                    path: "games/sprites/patches-bat.png",
                    head: 436.0,
                    middle: 466.0,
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
                "worried",
                Original {
                    path: "games/sprites/patches-worried.png",
                    head: 385.0,
                    middle: 534.0,
                },
            ),
            (
                "blink",
                StandIn {
                    like: "sit",
                    lean: 0.0,
                    stretch: (1.0, 1.0),
                    // Eyelids over both eyes, closed in happy curves.
                    over: r##"<ellipse cx="134" cy="98" rx="18" ry="17" fill="#FFF3E6"/><ellipse cx="175" cy="90" rx="15" ry="16" fill="#4A4041"/>
<g fill="none" stroke="#0E0810" stroke-width="4" stroke-linecap="round"><path d="M121 102Q134 86 147 100"/><path d="M164 93Q175 78 187 91"/></g>"##,
                },
            ),
            (
                "windup",
                StandIn {
                    like: "sit",
                    lean: -9.0,
                    stretch: (1.04, 0.92),
                    over: "",
                },
            ),
            (
                "follow",
                StandIn {
                    like: "bat",
                    lean: 3.0,
                    stretch: (1.0, 0.96),
                    over: "",
                },
            ),
            (
                "pounce",
                StandIn {
                    like: "chase",
                    lean: 5.0,
                    stretch: (0.88, 0.88),
                    over: "",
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

/// Makes one pose. `made` has those before it, for a placeholder to copy.
fn pose(
    source: &Source,
    head: f32,
    mascots: &Path,
    made: &[(&str, Pixmap)],
) -> Result<Pixmap, Failure> {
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
            result.draw_pixmap(
                x.round() as i32,
                y.round() as i32,
                picture.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        Strip(place) => {
            let strip = Pixmap::load_png(mascots.join("games/pictures/dusty.png"))?;
            let left = -place * CELL as i32;
            result.draw_pixmap(
                left,
                STRIP_DROP,
                strip.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
        StandIn {
            like,
            lean,
            stretch,
            over,
        } => {
            let (_, picture) = made
                .iter()
                .find(|(name, _)| name == like)
                .ok_or("a placeholder must come after the pose it copies")?;
            let bend = Transform::from_translate(-MIDDLE, -GROUND)
                .post_scale(stretch.0, stretch.1)
                .post_rotate(*lean)
                .post_translate(MIDDLE, GROUND);
            result.draw_pixmap(0, 0, picture.as_ref(), &smooth(), bend, None);
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{CELL}" height="{CELL}">{over}</svg>"##
            );
            let over = paint(&svg, (CELL as f32, CELL as f32), CELL)?;
            result.draw_pixmap(
                0,
                0,
                over.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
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

/// A small copy for the picture of the whole cast, framed if it is a placeholder.
fn small(picture: &Pixmap, placeholder: bool) -> Result<Pixmap, Failure> {
    let frame = if placeholder {
        r##"<rect x="3" y="3" width="122" height="122" rx="10" fill="none" stroke="#D87858" stroke-width="5" stroke-dasharray="12 7"/>"##
    } else {
        ""
    };
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SMALL}" height="{SMALL}">{frame}</svg>"##
    );
    let mut result = paint(&svg, (SMALL as f32, SMALL as f32), SMALL)?;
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
        let mut made: Vec<(&str, Pixmap)> = Vec::new();
        let mut shown = Vec::new();
        for (name, source) in cat.poses {
            let picture = pose(source, cat.head, mascots, &made)
                .map_err(|problem| format!("{} {name}: {problem}", cat.name))?;
            if !clear_edge(&picture) {
                return Err(format!("{} {name} is cut off at the edge", cat.name).into());
            }
            picture.save_png(folder.join(name).with_extension("png"))?;
            let placeholder = matches!(source, StandIn { .. });
            if placeholder {
                println!("{} {name} is still a placeholder", cat.name);
            }
            shown.push(small(&picture, placeholder)?);
            made.push((name, picture));
        }
        all.extend(shown.chunks(crate::COLUMNS).map(<[Pixmap]>::to_vec));
    }
    let back = Color::from_rgba8(0xA5, 0x8C, 0xC4, 0xFF);
    Ok(sheet(&all, back)?.save_png(overview)?)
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
