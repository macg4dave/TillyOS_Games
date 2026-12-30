//! Cuts painted parts out, makes cards of them, and gets cards ready for the
//! games.

use super::CARD;
use crate::Failure;
use crate::canvas::place;
use crate::cut::{bounds, clear};
use kit::puppet::{CELL, FINE, GRID, Kind, Part};
use resvg::tiny_skia::{
    ColorU8, FilterQuality, IntRect, Pixmap, PixmapPaint, PremultipliedColorU8, Transform,
};

/// Darker than any fur, so it must be outline.
const DARK: u32 = 28;

/// Something on a picture that hangs together.
struct Island {
    pixels: Vec<usize>,
    /// The left, top, right and bottom of the box around it.
    low: (usize, usize),
    high: (usize, usize),
}

impl Island {
    fn size(&self) -> usize {
        (self.high.0 - self.low.0 + 1) * (self.high.1 - self.low.1 + 1)
    }

    fn middle(&self) -> (usize, usize) {
        let [x, y] = [(self.low.0, self.high.0), (self.low.1, self.high.1)]
            .map(|(low, high)| low.midpoint(high));
        (x, y)
    }
}

fn islands(sheet: &Pixmap) -> Vec<Island> {
    let (wide, tall) = (sheet.width() as usize, sheet.height() as usize);
    let mut left: Vec<bool> = sheet.pixels().iter().map(|at| at.alpha() > 40).collect();
    let mut islands = Vec::new();
    for start in 0..left.len() {
        if !std::mem::take(&mut left[start]) {
            continue;
        }
        let mut pixels = vec![start];
        let mut done = 0;
        let (mut low, mut high) = ((wide, tall), (0, 0));
        while let Some(at) = pixels.get(done).copied() {
            done += 1;
            let (x, y) = (at % wide, at / wide);
            low = (low.0.min(x), low.1.min(y));
            high = (high.0.max(x), high.1.max(y));
            for y in y.saturating_sub(1)..(y + 2).min(tall) {
                for x in x.saturating_sub(1)..(x + 2).min(wide) {
                    if std::mem::take(&mut left[y * wide + x]) {
                        pixels.push(y * wide + x);
                    }
                }
            }
        }
        islands.push(Island { pixels, low, high });
    }
    islands
}

/// Cuts this many parts out of a painted picture, in reading order.
pub fn cut(picture: &Pixmap, count: usize) -> Result<Vec<Pixmap>, Failure> {
    let picture = clear(picture)?;
    let mut parts = islands(&picture);
    parts.sort_by_key(|island| std::cmp::Reverse(island.size()));
    if parts.len() < count {
        return Err(format!("the picture has {} parts, but {count} named", parts.len()).into());
    }
    // Loose whiskers and lashes belong to whatever is nearest.
    let loose = parts.split_off(count);
    let least = parts.last().map_or(0, Island::size);
    if loose.first().is_some_and(|next| next.size() * 2 > least) {
        return Err(format!("the picture has more parts than the {count} named").into());
    }
    for loose in loose {
        let (x, y) = loose.middle();
        let away = |part: &&mut Island| {
            let outside = |at: usize, low: usize, high: usize| at.abs_diff(at.clamp(low, high));
            outside(x, part.low.0, part.high.0) + outside(y, part.low.1, part.high.1)
        };
        if let Some(nearest) = parts.iter_mut().min_by_key(away) {
            nearest.pixels.extend(loose.pixels);
        }
    }
    // Rows from top to bottom, and each from left to right.
    parts.sort_by_key(|island| island.middle().1);
    let (mut row, mut last) = (0, 0);
    let mut placed = Vec::new();
    for island in parts {
        let (x, y) = island.middle();
        if y - last > picture.height() as usize / 8 {
            row += 1;
        }
        last = y;
        placed.push((row, x, island));
    }
    placed.sort_by_key(|(row, x, _)| (*row, *x));

    let mut cut = Vec::new();
    for (_, _, island) in placed {
        let mut alone = Pixmap::new(picture.width(), picture.height()).ok_or("empty picture")?;
        for at in island.pixels {
            alone.pixels_mut()[at] = picture.pixels()[at];
        }
        let seen = bounds(&alone).ok_or("an empty part")?;
        let edge = IntRect::from_xywh(1, 1, picture.width() - 2, picture.height() - 2);
        if !edge.is_some_and(|edge| edge.contains(&seen)) {
            return Err("a part is cut off at the edge of the picture".into());
        }
        cut.push(alone.clone_rect(seen).ok_or("an empty part")?);
    }
    Ok(cut)
}

/// Halves a picture until it is no more than twice too large, so that no detail
/// is skipped. Also gives how much is left to do.
fn halved(mut picture: Pixmap, mut zoom: f32) -> Result<(Pixmap, f32), Failure> {
    let smooth = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    };
    while zoom <= 0.5 {
        let half = |length: u32| length.div_ceil(2);
        let mut smaller =
            Pixmap::new(half(picture.width()), half(picture.height())).ok_or("too small")?;
        let scale = Transform::from_scale(0.5, 0.5);
        smaller.draw_pixmap(0, 0, picture.as_ref(), &smooth, scale, None);
        picture = smaller;
        zoom *= 2.0;
    }
    Ok((picture, zoom))
}

/// Draws a picture on a clear square so that `from` in it, in shares of its width
/// and height, is at `to` in the square, in pixels.
fn squared(
    picture: Pixmap,
    size: u32,
    zoom: f32,
    from: (f32, f32),
    to: (f32, f32),
) -> Result<Pixmap, Failure> {
    let (picture, zoom) = halved(picture, zoom)?;
    let mut square = Pixmap::new(size, size).ok_or("an empty square")?;
    let smooth = PixmapPaint {
        quality: FilterQuality::Bicubic,
        ..Default::default()
    };
    let (x, y) = (
        from.0 * picture.width() as f32,
        from.1 * picture.height() as f32,
    );
    let transform = Transform::from_translate(-x, -y)
        .post_scale(zoom, zoom)
        .post_translate(to.0, to.1);
    square.draw_pixmap(0, 0, picture.as_ref(), &smooth, transform, None);
    Ok(square)
}

/// Makes a card of a painted part, in the same place as the one it replaces and
/// as large. The end where it joins the rest stays where it is.
pub fn fit(picture: Pixmap, model: &Pixmap, part: &Part) -> Result<Pixmap, Failure> {
    let old = bounds(model).ok_or("the old card is empty")?;
    let joint = match part.kind {
        Kind::Eye | Kind::Mouth | Kind::Body => (0.5, 0.5),
        Kind::Head | Kind::Limb | Kind::Tail => {
            let (sin, cos) = part.way.to_radians().sin_cos();
            (0.5 - cos / 2.0, 0.5 + sin / 2.0)
        }
    };
    let to = (
        old.left() as f32 + old.width() as f32 * joint.0,
        old.top() as f32 + old.height() as f32 * joint.1,
    );
    let longest = picture.width().max(picture.height()) as f32;
    let zoom = old.width().max(old.height()) as f32 / longest;
    squared(picture, CARD, zoom, joint, to)
}

fn brightness(pixel: PremultipliedColorU8) -> u32 {
    let colour = pixel.demultiply();
    (u32::from(colour.red()) * 3 + u32::from(colour.green()) * 6 + u32::from(colour.blue())) / 10
}

/// How many units inside the outline a rim of light can be.
const RIM: f32 = 2.0;

/// Takes the outline off, from the outside in as far as it is dark, and then the
/// rim of light inside it, which is this many pixels wide.
fn peel(whole: &Pixmap, rim: usize) -> Pixmap {
    let (wide, tall) = (whole.width() as usize, whole.height() as usize);
    let mut open = whole.clone();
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

/// Makes a hole where the white of an eye is, and leaves its lids and lashes. A
/// shadow on the white stays, as a shadow on the iris.
fn hollow(whole: &Pixmap) -> Pixmap {
    let mut rim = whole.clone();
    for pixel in rim.pixels_mut() {
        let colour = pixel.demultiply();
        let light = (200.0 - brightness(*pixel) as f32) / 150.0;
        let alpha = f32::from(colour.alpha()) * light.clamp(0.0, 1.0);
        // What is left of a mix of outline and white is outline.
        let dark = |part: u8| part.min(DARK as u8);
        let [red, green, blue] = [colour.red(), colour.green(), colour.blue()].map(dark);
        *pixel = ColorU8::from_rgba(red, green, blue, alpha as u8).premultiply();
    }
    rim
}

/// Makes a card as large as the games need it: whole, and as it goes over a join
/// or an iris.
pub fn ready(card: &Pixmap, part: &Part) -> Result<[Pixmap; 2], Failure> {
    if (card.width(), card.height()) != (CARD, CARD) {
        let (wide, tall) = (card.width(), card.height());
        return Err(format!("it is {wide} x {tall}, not {CARD} x {CARD}").into());
    }
    if card.pixel(0, 0).is_none_or(|corner| corner.alpha() > 0) {
        return Err("its background is not clear".into());
    }
    let size = (CELL * FINE) as u32;
    let half = size as f32 / 2.0;
    let zoom = size as f32 / CARD as f32 / part.kind.zoom();
    let whole = squared(card.clone(), size, zoom, (0.5, 0.5), (half, half))?;

    // The game only looks this far to either side of the line.
    let (sin, cos) = part.way.to_radians().sin_cos();
    for (at, pixel) in whole.pixels().iter().enumerate() {
        if pixel.alpha() > 100 {
            let x = (at as u32 % size) as f32 + 0.5 - half;
            let y = half - (at as u32 / size) as f32 - 0.5;
            let aside = (y * cos - x * sin).abs() / FINE;
            if aside > part.wide || x.abs().max(y.abs()) > half - 1.0 {
                return Err(format!("it reaches {aside:.0} to the side: too wide or long").into());
            }
        }
    }
    let over = match part.kind {
        Kind::Eye => hollow(&whole),
        _ => peel(&whole, (RIM * FINE).ceil() as usize),
    };
    Ok([whole, over])
}

/// Puts parts on one picture: whole in the left half, and as they go over
/// something else in the right half.
pub fn arrange(parts: &[[Pixmap; 2]]) -> Result<Pixmap, Failure> {
    let (size, grid) = ((CELL * FINE) as u32, GRID as u32);
    let rows = parts.len().div_ceil(GRID) as u32;
    let mut all = Pixmap::new(size * 2 * grid, size * rows).ok_or("no parts")?;
    for (at, [whole, over]) in (0..).zip(parts) {
        let (x, y) = (at % grid * size, at / grid * size);
        place(&mut all, whole, x as i32, y as i32);
        place(&mut all, over, (x + size * grid) as i32, y as i32);
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kit::puppet::cats::DUSTY;

    fn paint(shapes: &str, back: &str) -> Pixmap {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><rect width="512" height="512" fill="{back}"/>{shapes}</svg>"##
        );
        crate::canvas::paint(&svg, (512.0, 512.0), CARD).unwrap()
    }

    /// Two rows, with a loose lash beside the second part.
    const FOUR: &str = r##"<g fill="#0E0810"><rect x="30" y="60" width="100" height="100"/>
        <rect x="300" y="50" width="60" height="90"/><rect x="370" y="80" width="12" height="4"/>
        <rect x="40" y="300" width="80" height="70"/><rect x="300" y="310" width="140" height="80"/></g>"##;

    #[test]
    fn parts_come_out_in_reading_order_with_what_is_loose_beside_them() {
        let parts = cut(&paint(FOUR, "#00FF00"), 4).unwrap();
        let widths: Vec<_> = parts.iter().map(Pixmap::width).collect();
        for (width, wanted) in widths.iter().zip([100, 82, 80, 140]) {
            assert!(width.abs_diff(wanted) <= 2, "{widths:?}");
        }
    }

    #[test]
    fn a_picture_with_another_number_of_parts_is_refused() {
        let picture = paint(FOUR, "#00FF00");
        assert!(cut(&picture, 3).is_err());
        assert!(cut(&picture, 9).is_err());
    }

    #[test]
    fn a_new_leg_hangs_from_the_same_place_and_is_as_long() {
        let leg = DUSTY.parts.iter().find(|part| part.name == "front leg");
        let old = paint(
            r##"<rect x="200" y="100" width="80" height="240"/>"##,
            "none",
        );
        // Painted much larger, and wider for its length.
        let new = paint(
            r##"<rect x="60" y="20" width="200" height="480"/>"##,
            "none",
        );
        let new = new.clone_rect(bounds(&new).unwrap()).unwrap();
        let card = bounds(&fit(new, &old, leg.unwrap()).unwrap()).unwrap();
        assert!(card.top().abs_diff(100) <= 1 && card.height().abs_diff(240) <= 2);
        assert!((card.left() + card.right()).abs_diff(480) <= 2);
    }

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
