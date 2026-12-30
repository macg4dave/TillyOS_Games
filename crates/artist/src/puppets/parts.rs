//! Takes painted sheets to pieces, and puts the parts straight, at the same scale,
//! where `kit::puppet` looks for them.

use crate::Failure;
use crate::canvas::place;
use crate::cut::{bounds, clear, shrink};
use kit::puppet::{CELL, FINE, GRID, Part, Puppet};
use resvg::tiny_skia::{
    FilterQuality, IntRect, Pixmap, PixmapPaint, PremultipliedColorU8, Transform,
};
use std::collections::BTreeMap;

/// Darker than any fur, so it must be outline.
const DARK: u32 = 28;

/// Finds everything on the sheet that hangs together: its pixels, and its place.
fn islands(sheet: &Pixmap) -> Vec<(Vec<usize>, usize)> {
    let (wide, tall) = (sheet.width() as usize, sheet.height() as usize);
    let mut left: Vec<bool> = sheet.pixels().iter().map(|at| at.alpha() > 40).collect();
    let mut islands = Vec::new();
    for start in 0..left.len() {
        if !std::mem::take(&mut left[start]) {
            continue;
        }
        let mut island = vec![start];
        let mut done = 0;
        let (mut low, mut high) = ((wide, tall), (0, 0));
        while let Some(at) = island.get(done).copied() {
            done += 1;
            let (x, y) = (at % wide, at / wide);
            low = (low.0.min(x), low.1.min(y));
            high = (high.0.max(x), high.1.max(y));
            for y in y.saturating_sub(1)..(y + 2).min(tall) {
                for x in x.saturating_sub(1)..(x + 2).min(wide) {
                    if std::mem::take(&mut left[y * wide + x]) {
                        island.push(y * wide + x);
                    }
                }
            }
        }
        let column = (low.0 + high.0) / 2 * GRID / wide;
        let row = (low.1 + high.1) / 2 * GRID / tall;
        islands.push((island, row * GRID + column));
    }
    islands
}

/// Cuts out what is in one place on the sheet.
fn cut(sheet: &Pixmap, islands: &[(Vec<usize>, usize)], spot: usize) -> Result<Pixmap, Failure> {
    let mine = || {
        let here = islands.iter().filter(|(_, at)| *at == spot);
        here.map(|(island, _)| island)
    };
    let mut sizes: Vec<usize> = mine().map(Vec::len).collect();
    sizes.sort_unstable();
    let largest = sizes.pop().ok_or("its place on the sheet is empty")?;
    // Loose whiskers are fine.
    if sizes.pop().is_some_and(|second| second * 5 > largest) {
        return Err("there are two things in its place on the sheet".into());
    }
    let mut alone = Pixmap::new(sheet.width(), sheet.height()).ok_or("an empty sheet")?;
    for at in mine().flatten() {
        alone.pixels_mut()[*at] = sheet.pixels()[*at];
    }
    let seen = bounds(&alone).ok_or("its place on the sheet is empty")?;
    let edge = IntRect::from_xywh(1, 1, sheet.width() - 2, sheet.height() - 2);
    if !edge.is_some_and(|edge| edge.contains(&seen)) {
        return Err("it is cut off at the edge of the sheet".into());
    }
    Ok(alone.clone_rect(seen).ok_or("an empty part")?)
}

/// How many units inside the outline a rim of light can be.
const RIM: f32 = 2.0;

/// Takes the outline off, from the outside in as far as it is dark, and then the
/// rim of light inside it, which is this many pixels wide.
fn peel(whole: &Pixmap, rim: usize) -> Pixmap {
    let (wide, tall) = (whole.width() as usize, whole.height() as usize);
    let mut open = whole.clone();
    let brightness = |pixel: PremultipliedColorU8| {
        let colour = pixel.demultiply();
        (u32::from(colour.red()) * 3 + u32::from(colour.green()) * 6 + u32::from(colour.blue()))
            / 10
    };
    let mut gone: Vec<bool> = whole.pixels().iter().map(|at| at.alpha() < 250).collect();
    let mut next: Vec<usize> = (0..gone.len()).filter(|at| gone[*at]).collect();
    let around = |at: usize| {
        let (x, y) = (at % wide, at / wide);
        let rows = y.saturating_sub(1)..(y + 2).min(tall);
        rows.flat_map(move |y| (x.saturating_sub(1)..(x + 2).min(wide)).map(move |x| y * wide + x))
    };
    while let Some(at) = next.pop() {
        for near in around(at) {
            // The first pixel that is not dark is still mixed with outline.
            if !gone[near] {
                gone[near] = true;
                if brightness(whole.pixels()[near]) < DARK {
                    next.push(near);
                }
            }
        }
    }
    for _ in 0..rim {
        gone = (0..gone.len())
            .map(|at| around(at).any(|near| gone[near]))
            .collect();
    }
    for (pixel, gone) in open.pixels_mut().iter_mut().zip(gone) {
        if gone {
            *pixel = PremultipliedColorU8::TRANSPARENT;
        }
    }
    open
}

/// Puts a part in the middle of a square of its own, with its line straight.
/// `scale` is how many of its pixels there are to a unit.
fn straighten(mut picture: Pixmap, part: &Part, mut scale: f32) -> Result<Pixmap, Failure> {
    // Large steps would skip detail.
    while scale > FINE * 2.0 {
        let width = picture.width();
        let smaller = shrink(picture, width / 2 + 2)?;
        scale *= (smaller.width() - 2) as f32 / width as f32;
        picture = smaller;
    }
    let (wide, tall) = (picture.width() as f32, picture.height() as f32);
    let (root, tip) = (part.root, part.tip);
    let line = ((tip.0 - root.0) * wide, (root.1 - tip.1) * tall);
    let turn = line.1.atan2(line.0).to_degrees() - part.way;
    let long = part.long * scale / 2.0;
    let way = line.0.hypot(line.1).max(1.0);
    let middle = (
        root.0 * wide + line.0 / way * long,
        root.1 * tall - line.1 / way * long,
    );

    let size = (CELL * FINE) as u32;
    let mut square = Pixmap::new(size, size).ok_or("an empty square")?;
    let zoom = FINE / scale;
    let half = size as f32 / 2.0;
    let smooth = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..Default::default()
    };
    let transform = Transform::from_translate(-middle.0, -middle.1)
        .post_scale(zoom, zoom)
        .post_rotate(turn)
        .post_translate(half, half);
    square.draw_pixmap(0, 0, picture.as_ref(), &smooth, transform, None);

    // The game only looks this far to either side of the line.
    let (sin, cos) = part.way.to_radians().sin_cos();
    for (at, pixel) in square.pixels().iter().enumerate() {
        if pixel.alpha() > 100 {
            let x = (at as u32 % size) as f32 + 0.5 - half;
            let y = half - (at as u32 / size) as f32 - 0.5;
            let aside = (y * cos - x * sin).abs() / FINE;
            if aside > part.wide || x.abs().max(y.abs()) > half - 1.0 {
                return Err(format!("it reaches {aside:.0} to the side: too wide or long").into());
            }
        }
    }
    Ok(square)
}

/// Makes the picture of all the parts of a mascot from her sheets: whole in the
/// left half, and without outlines in the right half.
pub fn arrange(puppet: &Puppet, sheets: &[Pixmap]) -> Result<Pixmap, Failure> {
    let size = (CELL * FINE) as u32;
    let rows = puppet.parts.len().div_ceil(GRID) as u32;
    let mut all = Pixmap::new(size * 2 * GRID as u32, size * rows).ok_or("no parts")?;
    let on_sheets = puppet.parts.chunks(GRID * GRID).zip(sheets);
    // Pixels on the sheet to a unit.
    let mut scales = BTreeMap::new();
    for (number, (parts, sheet)) in on_sheets.enumerate() {
        let sheet = clear(sheet)?;
        let islands = islands(&sheet);
        for (spot, part) in parts.iter().enumerate() {
            let wrong = |problem: Failure| format!("{} {}: {problem}", puppet.name, part.name);
            let picture = cut(&sheet, &islands, spot).map_err(wrong)?;
            // Heads share the size of the first, as ears and mouths move.
            let scale = match part.sized_as {
                Some(other) => *scales.get(other).ok_or("a part is sized as a later one")?,
                None => {
                    let across = (part.tip.0 - part.root.0) * picture.width() as f32;
                    let down = (part.tip.1 - part.root.1) * picture.height() as f32;
                    across.hypot(down) / part.long
                }
            };
            scales.insert(part.name, scale);
            let whole = straighten(picture, part, scale).map_err(wrong)?;
            let open = peel(&whole, (RIM * FINE).ceil() as usize);
            let spot = (number * GRID * GRID + spot) as u32;
            let (x, y) = (spot % GRID as u32 * size, spot / GRID as u32 * size);
            place(&mut all, &whole, x as i32, y as i32);
            place(&mut all, &open, (x + size * GRID as u32) as i32, y as i32);
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_join_shows_neither_the_outline_nor_the_light_inside_it() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <circle cx="50" cy="50" r="40" fill="#0E0810"/>
            <circle cx="50" cy="50" r="36" fill="#BF82B8"/>
            <circle cx="50" cy="50" r="33" fill="#3D2A38"/></svg>"##;
        let whole = crate::canvas::paint(svg, (100.0, 100.0), 100).unwrap();
        let open = peel(&whole, 4);
        let seen: Vec<_> = open.pixels().iter().filter(|at| at.alpha() > 0).collect();
        assert!(seen.len() > 2000, "too much is gone");
        assert!(seen.iter().all(|at| (55..70).contains(&at.red())));
    }
}
