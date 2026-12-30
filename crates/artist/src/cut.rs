//! Cuts a character out of a picture with a plain background.

use crate::Failure;
use resvg::tiny_skia::{
    FilterQuality, IntRect, Pixmap, PixmapPaint, PremultipliedColorU8, Transform,
};

/// The colour of outlines in the house style.
const LINE: [f32; 3] = [14.0, 8.0, 16.0];
/// Half the widest gap in an outline that still holds the background back.
const GAP: usize = 4;

/// Removes the background, trims the edges and shrinks to a width.
pub fn cut(picture: &Pixmap, width: u32) -> Result<Pixmap, Failure> {
    shrink(trim(picture)?.0, width)
}

/// Removes the background, unless it is gone already, and trims the edges. Also
/// gives how much went from the left.
pub fn trim(picture: &Pixmap) -> Result<(Pixmap, i32), Failure> {
    let clear = clear(picture)?;
    let seen = bounds(&clear).ok_or("nothing but background")?;
    let trimmed = clear.clone_rect(seen).ok_or("nothing but background")?;
    Ok((trimmed, seen.left()))
}

/// How bright a pixel is compared with the background, and how far its colour
/// is from a lighter or darker shade of it.
fn compare(pixel: PremultipliedColorU8, back: [f32; 3]) -> (f32, f32) {
    let pixel = [pixel.red(), pixel.green(), pixel.blue()].map(f32::from);
    let along: f32 = pixel.iter().zip(back).map(|(a, b)| a * b).sum();
    let shade = along / back.iter().map(|part| part * part).sum::<f32>();
    let off: f32 = pixel
        .iter()
        .zip(back)
        .map(|(a, b)| (a - b * shade).powi(2))
        .sum();
    (shade, off.sqrt())
}

/// Spreads in from the edges as far as the dark outline, so pale fur inside it
/// stays, and a soft shadow on the ground goes. A background that is gone already
/// is left as it is.
pub fn clear(picture: &Pixmap) -> Result<Pixmap, Failure> {
    let (wide, tall) = (picture.width() as usize, picture.height() as usize);
    let corner = picture.pixel(0, 0).ok_or("an empty picture")?;
    if corner.alpha() == 0 {
        return Ok(picture.clone());
    }
    let back = [corner.red(), corner.green(), corner.blue()].map(f32::from);
    let brightest = back.iter().copied().fold(0.0, f32::max);
    let dullest = back.iter().copied().fold(255.0, f32::min);
    if brightest < 128.0 {
        return Err("the background must be bright".into());
    }
    // Nobody is bright green, so gaps between legs can go too. White gaps
    // cannot be told from the whites of the eyes.
    let screen = brightest - dullest > 128.0;
    let pixels = picture.pixels();
    let compared: Vec<_> = pixels.iter().map(|pixel| compare(*pixel, back)).collect();
    let around = |at: usize| {
        let (x, y) = (at % wide, at / wide);
        let columns = x.saturating_sub(1)..(x + 2).min(wide);
        let rows = y.saturating_sub(1)..(y + 2).min(tall);
        rows.flat_map(move |y| columns.clone().map(move |x| y * wide + x))
    };

    let open: Vec<bool> = compared
        .iter()
        .map(|(shade, off)| *shade > 0.5 && *off < 45.0)
        .collect();
    // Spread only where there is room, as outlines can have small gaps.
    let mut roomy = open.clone();
    for _ in 0..GAP {
        roomy = (0..roomy.len())
            .map(|at| around(at).all(|near| roomy[near]))
            .collect();
    }
    let mut gone = vec![false; pixels.len()];
    let mut next: Vec<usize> = (0..pixels.len())
        .filter(|at| {
            let (x, y) = (at % wide, at / wide);
            let edge = x == 0 || y == 0 || x == wide - 1 || y == tall - 1;
            let (shade, off) = compared[*at];
            edge || (screen && (shade - 1.0).abs() < 0.1 && off < 30.0)
        })
        .collect();
    while let Some(at) = next.pop() {
        if !gone[at] && roomy[at] {
            gone[at] = true;
            next.extend(around(at));
        }
    }
    // Then fill the corners that were too narrow, but go no further.
    for _ in 0..=GAP {
        gone = (0..gone.len())
            .map(|at| gone[at] || (open[at] && around(at).any(|near| gone[near])))
            .collect();
    }
    // On a bright green screen, any remaining enclosed green pocket is also background.
    if screen {
        for (at, pixel) in pixels.iter().enumerate() {
            let (r, g, b) = (
                pixel.red() as i16,
                pixel.green() as i16,
                pixel.blue() as i16,
            );
            if g > r + 45 && g > b + 45 {
                gone[at] = true;
            }
        }
    }

    let mut result = picture.clone();
    for (at, pixel) in result.pixels_mut().iter_mut().enumerate() {
        let edge = around(at).any(|near| gone[near] != gone[at]);
        let (shade, off) = compared[at];
        // The edge is outline mixed with background, so it becomes outline
        // that is partly see-through. Pale details such as white whiskers on a
        // green screen keep their colour with any green spill removed.
        let solid = match (gone[at], edge) {
            (_, true) if off < 45.0 => ((0.85 - shade) / 0.7).clamp(0.0, 1.0),
            (true, _) => 0.0,
            (false, true) if screen && pixel.green() > pixel.red().max(pixel.blue()) => {
                let green = pixel.red().max(pixel.blue());
                *pixel = PremultipliedColorU8::from_rgba(
                    pixel.red(),
                    green,
                    pixel.blue(),
                    pixel.alpha(),
                )
                .ok_or("a bad colour")?;
                continue;
            }
            (false, _) => continue,
        };
        let [red, green, blue] = LINE.map(|part| (part * solid) as u8);
        let alpha = (solid * 255.0) as u8;
        *pixel = PremultipliedColorU8::from_rgba(red, green, blue, alpha).ok_or("a bad colour")?;
    }
    Ok(result)
}

/// The smallest box around everything that can be seen.
pub fn bounds(picture: &Pixmap) -> Option<IntRect> {
    let wide = picture.width() as usize;
    let seen = || {
        let pixels = picture.pixels().iter().enumerate();
        pixels
            .filter(|(_, pixel)| pixel.alpha() > 40)
            .map(|(at, _)| ((at % wide) as i32, (at / wide) as i32))
    };
    let (left, right) = (seen().map(|at| at.0).min()?, seen().map(|at| at.0).max()?);
    let (top, bottom) = (seen().map(|at| at.1).min()?, seen().map(|at| at.1).max()?);
    IntRect::from_ltrb(left, top, right + 1, bottom + 1)
}

/// Halves the picture until one last, smaller step is left, so no detail is
/// skipped. Leaves a clear pixel all round.
pub fn shrink(mut picture: Pixmap, width: u32) -> Result<Pixmap, Failure> {
    if width >= picture.width() {
        return Err(format!("the original is only {} wide", picture.width()).into());
    }
    loop {
        let inside = (width - 2) as f32;
        let scale = (inside / picture.width() as f32).max(0.5);
        let last = scale > 0.5;
        let margin = if last { 1.0 } else { 0.0 };
        let size = |length: u32| (length as f32 * scale + margin * 2.0).ceil() as u32;
        let mut smaller =
            Pixmap::new(size(picture.width()), size(picture.height())).ok_or("too small")?;
        smaller.draw_pixmap(
            0,
            0,
            picture.as_ref(),
            &PixmapPaint {
                quality: FilterQuality::Bilinear,
                ..Default::default()
            },
            Transform::from_row(scale, 0.0, 0.0, scale, margin, margin),
            None,
        );
        picture = smaller;
        if last {
            return Ok(picture);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::paint;

    #[test]
    fn keeps_pale_fur_behind_a_gap_and_loses_the_background_and_shadow() {
        for back in ["#ffffff", "#00ff00"] {
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
                <rect width="100" height="100" fill="{back}"/>
                <ellipse cx="50" cy="80" rx="40" ry="8" fill="#000" fill-opacity="0.12"/>
                <circle cx="50" cy="50" r="30" fill="#fff3e6" stroke="#0e0810" stroke-width="4"/>
                <rect x="49" y="17" width="1.5" height="6" fill="{back}"/>
                </svg>"##
            );
            let picture = cut(&paint(&svg, (100.0, 100.0), 400).unwrap(), 100).unwrap();
            let alpha = |x, y| picture.pixel(x, y).unwrap().alpha();
            assert_eq!(picture.width(), 100, "{back}");
            assert!(
                picture.height().abs_diff(100) <= 1,
                "{back}: the shadow stayed"
            );
            assert_eq!((alpha(50, 50), alpha(3, 3)), (255, 0), "{back}");
            let fur = picture.pixel(50, 50).unwrap();
            assert!(
                fur.red() > 250 && fur.green() > 235,
                "{back}: the fur changed"
            );
        }
    }

    #[test]
    fn removes_green_fringe_from_pale_whiskers_on_green_screen() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <rect width="100" height="100" fill="#00ff00"/>
            <line x1="15" y1="50" x2="85" y2="50" stroke="#ffffff" stroke-width="4"/>
            </svg>"##;
        let cleared = clear(&paint(svg, (100.0, 100.0), 100).unwrap()).unwrap();
        let kept: Vec<_> = cleared
            .pixels()
            .iter()
            .filter(|pixel| pixel.alpha() > 0)
            .collect();
        assert!(!kept.is_empty());
        assert!(
            kept.iter()
                .all(|pixel| pixel.green() <= pixel.red().max(pixel.blue())),
            "green spill left on a white whisker"
        );
    }
}
