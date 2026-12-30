//! Drawing helpers on top of macroquad's shapes.

use crate::palette;
use macroquad::prelude::*;

/// Loads an embedded PNG for smooth scaling.
pub fn picture(png: &[u8]) -> Texture2D {
    let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Linear);
    texture
}

/// Loads several embedded PNGs at once, on as many processors as there are.
/// Large ones take long enough to notice one after another.
pub fn pictures(pngs: &[&[u8]]) -> Vec<Texture2D> {
    let read = |png| Image::from_file_with_format(png, Some(ImageFormat::Png)).ok();
    let images = std::thread::scope(|scope| {
        let readers: Vec<_> = pngs.iter().map(|png| scope.spawn(|| read(png))).collect();
        let images = readers
            .into_iter()
            .map(|reader| reader.join().ok().flatten());
        images.collect::<Vec<_>>()
    });
    let textures = images.into_iter().map(|image| {
        let texture = image.map_or_else(Texture2D::empty, |image| Texture2D::from_image(&image));
        texture.set_filter(FilterMode::Linear);
        texture
    });
    textures.collect()
}

/// How to bend a picture, to give a still pose some life.
#[derive(Clone, Copy)]
pub struct Bend {
    /// Above 1 is wide and flat; below 1 is tall and thin.
    pub squash: f32,
    /// Radians, clockwise.
    pub tilt: f32,
    /// Mirror horizontally so one sprite can face left or right.
    pub flip_x: bool,
    pub tint: Color,
}

impl Default for Bend {
    fn default() -> Bend {
        Bend {
            squash: 1.0,
            tilt: 0.0,
            flip_x: false,
            tint: WHITE,
        }
    }
}

/// The squash of someone sitting still, who only breathes.
pub fn breath(clock: f32) -> f32 {
    1.0 + (clock * 2.5).sin() * 0.012
}

/// Draws a picture standing on `feet`.
pub fn standing(texture: &Texture2D, feet: Vec2, width: f32, bend: Bend) {
    let height = width * texture.height() / texture.width() / bend.squash;
    let width = width * bend.squash;
    draw_texture_ex(
        texture,
        feet.x - width / 2.0,
        feet.y - height,
        bend.tint,
        DrawTextureParams {
            dest_size: Some(vec2(width, height)),
            rotation: bend.tilt,
            flip_x: bend.flip_x,
            ..Default::default()
        },
    );
}

/// Something that spins: a sheet of grey frames of one turn, coloured as drawn.
/// The artist draws them all with the same number of frames.
pub struct Spinner {
    sheet: Texture2D,
}

impl Spinner {
    const FRAMES: usize = 24;
    const COLUMNS: usize = 8;

    pub fn wool() -> Spinner {
        Spinner {
            sheet: picture(include_bytes!("../../../assets/pictures/wool.png")),
        }
    }

    /// A glossy, bouncy ball.
    pub fn ball() -> Spinner {
        Spinner {
            sheet: picture(include_bytes!("../../../assets/pictures/ball.png")),
        }
    }

    /// Draws it around `middle`, `turn` whole turns into its spin.
    pub fn draw(&self, turn: f32, middle: Vec2, width: f32, colour: Color) {
        let frame = (turn.rem_euclid(1.0) * Self::FRAMES as f32) as usize % Self::FRAMES;
        let rows = Self::FRAMES / Self::COLUMNS;
        let size = self.sheet.size() / vec2(Self::COLUMNS as f32, rows as f32);
        let place = vec2(
            (frame % Self::COLUMNS) as f32,
            (frame / Self::COLUMNS) as f32,
        );
        let corner = place * size;
        draw_texture_ex(
            &self.sheet,
            middle.x - width / 2.0,
            middle.y - width / 2.0,
            colour,
            DrawTextureParams {
                dest_size: Some(Vec2::splat(width)),
                source: Some(Rect::new(corner.x, corner.y, size.x, size.y)),
                ..Default::default()
            },
        );
    }
}

/// How wide the edge of a shape fades out: about one pixel of the canvas. The
/// graphics chip could smooth edges itself, but takes four times as long over
/// a frame on the laptop.
const FADE: f32 = 0.8;

/// Which way is out at each corner of a shape, and how far to go there for its
/// sides to move out by one.
fn outward(points: &[Vec2]) -> Vec<Vec2> {
    let count = points.len();
    let next = |at: usize| points[(at + 1) % count];
    let area: f32 = (0..count).map(|at| points[at].perp_dot(next(at))).sum();
    let side = |at: usize| (next(at) - points[at]).normalize_or_zero().perp() * -area.signum();
    (0..count)
        .map(|at| {
            let (before, after) = (side((at + count - 1) % count), side(at));
            let middle = (before + after).normalize_or_zero();
            // Sharp tips would otherwise reach far out.
            middle / middle.dot(after).max(0.4)
        })
        .collect()
}

fn faded(colour: Color, solid: f32) -> Color {
    colour.with_alpha(colour.a * solid)
}

/// Draws triangles between points, each in its own colour.
fn mesh(points: impl Iterator<Item = (Vec2, Color)>, indices: Vec<u16>) {
    let vertices = points
        .map(|(at, colour)| Vertex::new(at.x, at.y, 0.0, 0.0, 0.0, colour))
        .collect();
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// Draws a shape without dents and with smooth edges, from the points around
/// it. The edges are only smooth outside `Screen::opaque`.
pub fn shape(points: &[Vec2], colour: Color) {
    fill(points, |_| colour);
}

/// Draws a shape in the colour given for each of its points.
fn fill(points: &[Vec2], colour: impl Fn(Vec2) -> Color) {
    let out = outward(points);
    let colour = &colour;
    let edge = |far: f32, solid: f32| {
        let pairs = points.iter().zip(&out);
        pairs.map(move |(point, out)| (*point + *out * far, faded(colour(*point), solid)))
    };
    let count = points.len() as u16;
    let fan = (2..count).flat_map(|at| [0, at - 1, at]);
    let rim = (0..count).flat_map(|at| {
        let next = (at + 1) % count;
        [at, next, at + count, next, next + count, at + count]
    });
    let indices = fan.chain(rim).collect();
    mesh(edge(-FADE / 2.0, 1.0).chain(edge(FADE / 2.0, 0.0)), indices);
}

/// Draws a band from its left and right edge at each point along it. Its sides
/// are smooth, and its ends are cut off square, to meet the next band.
pub fn band(edges: &[(Vec2, Vec2)], colour: Color) {
    let points = edges.iter().flat_map(|(left, right)| {
        let out = (*right - *left).normalize_or_zero() * FADE / 2.0;
        [
            (*left - out, 0.0),
            (*left + out, 1.0),
            (*right - out, 1.0),
            (*right + out, 0.0),
        ]
    });
    let parts = 0..(edges.len() as u16).saturating_sub(1);
    let indices = parts.flat_map(|part| {
        (0..3).flat_map(move |across| {
            let at = part * 4 + across;
            [at, at + 1, at + 4, at + 1, at + 5, at + 4]
        })
    });
    let points = points.map(|(at, solid)| (at, faded(colour, solid)));
    mesh(points, indices.collect());
}

/// A straight line with smooth sides.
pub fn line(x1: f32, y1: f32, x2: f32, y2: f32, thick: f32, colour: Color) {
    let (from, to) = (vec2(x1, y1), vec2(x2, y2));
    let side = (to - from).normalize_or_zero().perp() * thick / 2.0;
    band(
        &[(from - side, from + side), (to - side, to + side)],
        colour,
    );
}

fn around(sides: u16, turn: f32) -> impl Iterator<Item = Vec2> {
    let each = std::f32::consts::TAU / f32::from(sides);
    (0..sides).map(move |side| Vec2::from_angle(turn + f32::from(side) * each))
}

/// Enough sides to look round at this size.
fn round(radius: f32) -> u16 {
    (radius * 1.2).clamp(12.0, 72.0) as u16
}

/// A shape with equal sides. `rotation` is in degrees.
pub fn poly(x: f32, y: f32, sides: u16, radius: f32, rotation: f32, colour: Color) {
    let points = around(sides, rotation.to_radians()).map(|way| vec2(x, y) + way * radius);
    shape(&points.collect::<Vec<_>>(), colour);
}

pub fn disc(x: f32, y: f32, radius: f32, colour: Color) {
    poly(x, y, round(radius), radius, 0.0, colour);
}

/// An oval, `wide` and `tall` from its middle. `rotation` is in degrees.
pub fn oval(x: f32, y: f32, wide: f32, tall: f32, rotation: f32, colour: Color) {
    let turn = Vec2::from_angle(rotation.to_radians());
    let points = around(round(wide.max(tall)), 0.0);
    let points = points.map(|way| vec2(x, y) + turn.rotate(way * vec2(wide, tall)));
    shape(&points.collect::<Vec<_>>(), colour);
}

/// A ring `thick` wide around a hole of this `radius`.
pub fn ring(x: f32, y: f32, radius: f32, thick: f32, colour: Color) {
    let ways: Vec<_> = around(round(radius + thick), 0.0).collect();
    let all = ways.iter().chain(ways.first());
    let edges = all.map(|way| {
        let middle = vec2(x, y);
        (middle + *way * radius, middle + *way * (radius + thick))
    });
    band(&edges.collect::<Vec<_>>(), colour);
}

/// A solid mix of two colours, `amount` of the way from the first.
pub fn mix(a: Color, b: Color, amount: f32) -> Color {
    let part = |a: f32, b: f32| a + (b - a) * amount;
    Color::new(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b), 1.0)
}

/// Fills a shape with four corners, the first two in one colour and the others
/// in another, blending in between. Goes round from the top left.
pub fn blend(corners: [Vec2; 4], top: Color, bottom: Color) {
    let points = corners.into_iter().zip([top, top, bottom, bottom]);
    mesh(points, vec![0, 1, 2, 0, 2, 3]);
}

/// How big and dark a shadow still is, for someone this far above the ground.
fn nearness(height: f32) -> f32 {
    1.0 / (1.0 + height.max(0.0) / 130.0)
}

/// An oval that fades out towards its edge, `reach` wide and tall from its
/// middle. It is see-through, so it must stay small.
fn pool(middle: Vec2, reach: Vec2, colour: Color, inside: f32) {
    const SIDES: u16 = 28;
    let rim = |share: f32, solid: f32| {
        around(SIDES, 0.0).map(move |way| (middle + way * reach * share, solid))
    };
    let indices = (0..SIDES).flat_map(|at| {
        let next = (at + 1) % SIDES;
        let (inner, outer) = (at + 1, at + 1 + SIDES);
        let (inner_next, outer_next) = (next + 1, next + 1 + SIDES);
        [
            0, inner, inner_next, inner, outer, inner_next, inner_next, outer, outer_next,
        ]
    });
    let points = [(middle, 1.0)].into_iter();
    let points = points.chain(rim(0.6, inside)).chain(rim(1.0, 0.0));
    let points = points.map(|(at, solid)| (at, faded(colour, solid)));
    mesh(points, indices.collect());
}

/// A soft shadow on the ground at `feet`, for someone `height` above it. Draw
/// it first.
pub fn shadow(feet: Vec2, wide: f32, height: f32) {
    let near = nearness(height);
    let reach = vec2(wide / 2.0, wide * 0.075) * near;
    pool(feet, reach, palette::INK.with_alpha(0.42 * near), 0.8);
}

/// A soft round light.
pub fn glow(x: f32, y: f32, reach: f32, colour: Color) {
    pool(vec2(x, y), Vec2::splat(reach), colour, 0.3);
}

/// A heart about twice `size` wide: a square on its tip, and two discs as wide
/// as its sides.
pub fn heart(x: f32, y: f32, size: f32, colour: Color) {
    let (reach, y) = (size * 0.8, y + size * 0.1);
    for side in [-0.5, 0.5] {
        let round = reach * std::f32::consts::FRAC_1_SQRT_2;
        disc(x + side * reach, y - reach / 2.0, round, colour);
    }
    poly(x, y, 4, reach, 0.0, colour);
}

/// A star with five points, turned by `turn` radians.
pub fn star(x: f32, y: f32, size: f32, turn: f32, colour: Color) {
    let middle = vec2(x, y);
    let tips: Vec<Vec2> = around(5, turn).map(|way| way * size).collect();
    // Its middle, then a point on each side.
    let dents = |i: usize| -(tips[(i + 3) % 5]) * 0.5;
    let inner: Vec<Vec2> = (0..5).map(|i| middle + dents(i)).collect();
    shape(&inner, colour);
    for (i, tip) in tips.iter().enumerate() {
        shape(
            &[
                middle,
                middle + dents(i),
                middle + *tip,
                middle + dents((i + 4) % 5),
            ],
            colour,
        );
    }
}

/// A speech bubble. Its tail points `way`: right, or down.
pub fn bubble(area: Rect, way: Vec2) {
    let root = area.center() + way * (area.size() / 2.0 - 2.0);
    for (grow, colour) in [(5.0, palette::INK), (0.0, palette::PAPER)] {
        let outline = Rect::new(
            area.x - grow,
            area.y - grow,
            area.w + grow * 2.0,
            area.h + grow * 2.0,
        );
        panel(outline, 24.0 + grow, colour);
        let side = way.perp() * (14.0 + grow);
        let tip = root + way * (24.0 + grow * 1.6);
        shape(&[root - side, root + side, tip], colour);
    }
}

/// A solid rectangle with rounded corners.
pub fn panel(area: Rect, radius: f32, colour: Color) {
    shaded(area, radius, colour, colour);
}

/// A solid rectangle with rounded corners that goes from one colour at the top to
/// another at the bottom.
pub fn shaded(area: Rect, radius: f32, top: Color, bottom: Color) {
    let Rect { x, y, w, h } = area;
    if radius <= 0.0 {
        let (right, low) = (x + w, y + h);
        let corners = [vec2(x, y), vec2(right, y), vec2(right, low), vec2(x, low)];
        blend(corners, top, bottom);
        return;
    }
    const PARTS: u8 = 8;
    let middle = area.center();
    let inside = area.size() / 2.0 - radius;
    let corners = [
        vec2(1.0, 1.0),
        vec2(-1.0, 1.0),
        vec2(-1.0, -1.0),
        vec2(1.0, -1.0),
    ];
    let points = (0_u8..).zip(corners).flat_map(|(corner, way)| {
        (0..=PARTS).map(move |part| {
            let turn = f32::from(corner) + f32::from(part) / f32::from(PARTS);
            let out = Vec2::from_angle(turn * std::f32::consts::FRAC_PI_2);
            middle + way * inside + out * radius
        })
    });
    let points = points.collect::<Vec<_>>();
    fill(&points, |at| {
        mix(top, bottom, ((at.y - y) / h).clamp(0.0, 1.0))
    });
}

/// A dark plate, so that what is on it can be read over any picture.
pub fn plate(area: Rect) {
    let edge = Rect::new(area.x - 3.0, area.y - 3.0, area.w + 6.0, area.h + 6.0);
    panel(edge, 23.0, Color::from_hex(0x6B4766));
    shaded(area, 20.0, Color::from_hex(0x3A2D48), palette::INK);
}

/// What is not filled yet, on a plate.
pub const EMPTY: Color = Color::from_hex(0x4D4159);

/// How far up a bar is, from 0 to 1, in the colour given.
pub fn bar(area: Rect, full: f32, colour: Color) {
    let round = area.h / 2.0;
    panel(area, round, EMPTY);
    if full > 0.0 {
        let filled = Rect {
            w: (area.w * full).max(area.h),
            ..area
        };
        shaded(filled, round, mix(colour, palette::PAPER, 0.35), colour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_fade_outward_whichever_way_round_the_points_go() {
        let square = [
            vec2(0.0, 0.0),
            vec2(9.0, 0.0),
            vec2(9.0, 9.0),
            vec2(0.0, 9.0),
        ];
        let mut other = square;
        other.reverse();
        for points in [square, other] {
            for (point, out) in points.iter().zip(outward(&points)) {
                let far = (*point - vec2(4.5, 4.5)).signum();
                assert!(out.distance(far) < 1e-4, "{point} goes {out}");
            }
        }
    }

    #[test]
    fn a_sharp_tip_does_not_grow_a_spike() {
        let thorn = [vec2(0.0, 0.0), vec2(2.0, 0.0), vec2(1.0, 60.0)];
        assert!(outward(&thorn).iter().all(|out| out.length() <= 2.51));
    }

    #[test]
    fn a_shadow_shrinks_as_she_jumps_and_never_grows_as_she_falls() {
        assert_eq!(nearness(0.0), 1.0);
        assert!(nearness(200.0) < nearness(100.0) && nearness(200.0) > 0.0);
        assert_eq!(nearness(-50.0), 1.0);
    }
}
