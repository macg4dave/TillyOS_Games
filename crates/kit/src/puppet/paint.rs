//! Draws a pose: bends each part along its curve, and hides the joins.

use super::bones::{Bones, Curve, solve};
use super::face::{Face, IRISES};
use super::{CELL, FINE, GRID, Limb, Part, Pose, Puppet};
use crate::draw::Bend;
use macroquad::prelude::*;

/// A join fades out over this many units.
const SOFT: f32 = 4.0;
/// Pieces a part is bent in, and strips it has from side to side.
const PIECES: usize = 12;
const STRIPS: usize = 6;

/// A place on a part: how far along it, where that is now, which way its left
/// is, and how far it can go to its left and right without folding over.
#[derive(Clone, Copy)]
struct Rib {
    along: f32,
    at: Vec2,
    left: Vec2,
    room: [f32; 2],
}

/// Places evenly along a curve, for a part that goes `from` there `to` there.
fn ribs(curve: &[Vec2], (from, to): (f32, f32)) -> Vec<Rib> {
    if let [root, tip] = *curve {
        // It is straight, so there is nothing to bend.
        let left = (tip - root).normalize_or(Vec2::NEG_Y).perp();
        let room = [f32::MAX; 2];
        return [(from, root), (to, tip)]
            .map(|(along, at)| Rib {
                along,
                at,
                left,
                room,
            })
            .to_vec();
    }
    let whole: f32 = curve.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let each = whole / PIECES as f32;
    let mut places = Vec::with_capacity(PIECES + 1);
    let (mut piece, mut before) = (0, 0.0);
    for place in 0..=PIECES {
        let along = each * place as f32;
        let mut long = curve[piece].distance(curve[piece + 1]);
        while along > before + long && piece + 2 < curve.len() {
            before += long;
            piece += 1;
            long = curve[piece].distance(curve[piece + 1]);
        }
        let share = ((along - before) / long.max(0.001)).min(1.0);
        places.push(curve[piece].lerp(curve[piece + 1], share));
    }
    let way = |at: usize| (places[at + 1] - places[at]).normalize_or(Vec2::NEG_Y);
    let mut ribs: Vec<Rib> = (0..=PIECES)
        .map(|at| {
            let (before, after) = (way(at.max(1) - 1), way(at.min(PIECES - 1)));
            let turn = before.angle_between(after);
            // On the inside of a bend, no farther than the middle of its circle.
            let room = (each / turn.abs().max(0.001)).max(1.0);
            let (left, right) = if turn > 0.0 {
                (room, f32::MAX)
            } else {
                (f32::MAX, room)
            };
            Rib {
                along: from + (to - from) * at as f32 / PIECES as f32,
                at: places[at],
                left: (before + after).normalize_or(after).perp(),
                room: [left, right],
            }
        })
        .collect();
    // No sudden steps in the outline.
    for at in 0..PIECES {
        for side in 0..2 {
            let next = ribs[at + 1].room[side];
            ribs[at].room[side] = ribs[at].room[side].min(next + each);
        }
    }
    for at in (0..PIECES).rev() {
        for side in 0..2 {
            let last = ribs[at].room[side];
            ribs[at + 1].room[side] = ribs[at + 1].room[side].min(last + each);
        }
    }
    ribs
}

/// Adds the round end of a part, before the first rib or after the last.
fn capped(mut ribs: Vec<Rib>, long: f32, ends: [bool; 2]) -> Vec<Rib> {
    let beyond = (CELL - long) / 2.0;
    let off = |rib: Rib, by: f32| Rib {
        along: rib.along + by,
        at: rib.at - rib.left.perp() * by,
        ..rib
    };
    if ends[0] {
        ribs.insert(0, off(ribs[0], -beyond));
    }
    if ends[1] {
        ribs.push(off(ribs[ribs.len() - 1], beyond));
    }
    ribs
}

/// The ribs of a whole limb. Its foot is stiff.
fn limb_ribs(limb: &Limb, long: f32, curve: &Curve) -> Vec<Rib> {
    let ankle = limb.ankle * long;
    let (leg, foot) = (&curve[..curve.len() - 1], &curve[curve.len() - 2..]);
    let mut ribs = capped(ribs(leg, (0.0, ankle)), long, [true, false]);
    let last = ribs[ribs.len() - 1];
    let foot_left = (foot[1] - foot[0]).normalize_or(Vec2::NEG_Y).perp();
    let rib = |along: f32, at: Vec2, left: Vec2| Rib {
        along,
        at,
        left,
        room: [f32::MAX; 2],
    };
    // Turns round the ankle, so that the heel is round and has no gap.
    for turn in 1..=4 {
        let left = last.left.lerp(foot_left, turn as f32 / 4.0);
        ribs.push(rib(ankle, foot[0], left.normalize_or(foot_left)));
    }
    ribs.push(rib(long, foot[1], foot_left));
    capped(ribs, long, [false, true])
}

/// The ribs of a part that has no foot.
fn plain_ribs(long: f32, curve: &Curve) -> Vec<Rib> {
    capped(ribs(curve, (0.0, long)), long, [true, true])
}

/// The ribs of a part that is painted level and does not bend, with its middle
/// here. Its size changes with how long `up` is.
fn flat_ribs(long: f32, middle: Vec2, up: Vec2) -> [Rib; 2] {
    [-CELL / 2.0, CELL / 2.0].map(|off| Rib {
        along: long / 2.0 + off,
        at: middle - up.perp() * off,
        left: up,
        room: [f32::MAX; 2],
    })
}

/// How solid a limb's peeled join is along it: clear above the root so it never
/// paints over the body's back or rump outline, solid across the body's edge,
/// and fading out where the limb's own outline begins.
fn limb_join(along: f32, merge: f32) -> f32 {
    let past = ((along - merge) / SOFT).clamp(0.0, 1.0);
    (along / SOFT).clamp(0.0, 1.0) * (1.0 - past)
}

/// How solid a tail's peeled join is along it: fading out inside the body before
/// the root, solid over the rump outline, and fading out past `merge`.
fn tail_join(along: f32, merge: f32) -> f32 {
    let past = ((along - merge) / SOFT).clamp(0.0, 1.0);
    ((along + SOFT) / SOFT).clamp(0.0, 1.0) * (1.0 - past)
}

/// Which picture of a part to use, and how solid it is at a place along it.
type Look<'a> = &'a dyn Fn(f32) -> f32;

/// Everything of one mascot, put together from her parts each time.
pub struct Doll {
    puppet: &'static Puppet,
    parts: Texture2D,
}

/// Gives clear pixels beside solid ones the same colour. Otherwise the edges of
/// a join would have a dark line, from the black that clear pixels are saved as.
fn bleed(picture: &mut Image) {
    let (wide, tall) = (picture.width(), picture.height());
    let pixels = picture.get_image_data_mut();
    let before = pixels.to_vec();
    for at in 0..before.len() {
        if before[at][3] > 0 {
            continue;
        }
        let (x, y) = (at % wide, at / wide);
        let rows = y.saturating_sub(1)..(y + 2).min(tall);
        let near = rows.flat_map(|y| (x.saturating_sub(1)..(x + 2).min(wide)).map(move |x| (x, y)));
        let near = near.map(|(x, y)| before[y * wide + x]);
        if let Some([red, green, blue, _]) = near.max_by_key(|pixel| pixel[3]) {
            pixels[at] = [red, green, blue, 0];
        }
    }
}

impl Doll {
    pub fn load(puppet: &'static Puppet) -> Doll {
        let picture = Image::from_file_with_format(puppet.picture, Some(ImageFormat::Png));
        let parts = picture.map_or_else(
            |_| Texture2D::empty(),
            |mut picture| {
                bleed(&mut picture);
                Texture2D::from_image(&picture)
            },
        );
        parts.set_filter(FilterMode::Linear);
        Doll { puppet, parts }
    }

    /// Draws her in a pose, with any face, standing on `feet`. `size` is
    /// how many virtual pixels a unit is.
    ///
    /// What joins the body goes behind it whole, and then in front of it without
    /// the outline of the join. So the outline runs around both as if they were
    /// drawn together, wherever the limb is.
    pub fn draw(&self, pose: &Pose, face: &Face, feet: Vec2, size: f32, bend: Bend) {
        let puppet = self.puppet;
        let (bones, _) = solve(puppet, pose, face.head);
        let Bones {
            body,
            head,
            tail,
            near,
            far,
        } = &bones;
        let brush = Brush {
            doll: self,
            feet,
            size,
            bend,
        };
        let past = |along: f32, merge: f32| ((along - merge) / SOFT).clamp(0.0, 1.0);
        let whole: Look = &|_| 1.0;

        let tail_ribs = plain_ribs(puppet.part(puppet.tail.part).1.long, tail);
        brush.draw(puppet.tail.part, &tail_ribs, 1.0, false, whole);
        let limbs = |curves: &[Option<Curve>; 2]| {
            let both = puppet.limbs.iter().zip(curves);
            let ribs = both.filter_map(|(limb, curve)| {
                let long = puppet.part(limb.part).1.long;
                Some((limb, limb_ribs(limb, long, curve.as_ref()?)))
            });
            ribs.collect::<Vec<_>>()
        };
        for (limb, ribs) in limbs(far) {
            brush.draw(limb.part, &ribs, puppet.far_tone, false, whole);
        }
        let near = limbs(near);
        for (limb, ribs) in &near {
            brush.draw(limb.part, ribs, 1.0, false, whole);
        }
        let spine = plain_ribs(puppet.part(pose.body).1.long, body);
        brush.draw(pose.body, &spine, 1.0, false, whole);
        let merge = puppet.tail.merge;
        if merge > 0.0 {
            let join = |along: f32| tail_join(along, merge);
            brush.draw(puppet.tail.part, &tail_ribs, 1.0, true, &join);
        }
        for (limb, ribs) in &near {
            if limb.merge > 0.0 {
                let join = |along: f32| limb_join(along, limb.merge);
                brush.draw(limb.part, ribs, 1.0, true, &join);
                brush.draw(limb.part, ribs, 1.0, false, &|along| {
                    past(along, limb.merge)
                });
            } else {
                brush.draw(limb.part, ribs, 1.0, false, whole);
            }
        }
        let head_ribs = plain_ribs(puppet.part(face.head).1.long, head);
        brush.draw(face.head, &head_ribs, 1.0, false, whole);
        brush.draw_face(face, head);
    }
}

/// How to put parts on the screen.
struct Brush<'a> {
    doll: &'a Doll,
    feet: Vec2,
    size: f32,
    bend: Bend,
}

impl Brush<'_> {
    /// From units to the screen.
    fn place(&self, at: Vec2) -> Vec2 {
        let Bend {
            squash,
            tilt,
            flip_x,
            ..
        } = self.bend;
        let mirror = if flip_x { -1.0 } else { 1.0 };
        let at = vec2(at.x * squash * mirror, -at.y / squash) * self.size;
        self.feet + Vec2::from_angle(tilt).rotate(at)
    }

    /// Puts eyes and a mouth on a head, which lies along this curve.
    fn draw_face(&self, face: &Face, head: &Curve) {
        let up = (head[1] - head[0]).normalize_or(Vec2::Y);
        let features = &self.doll.puppet.features;
        let put = |name: &str, (right, above): (f32, f32), size: f32, open: bool| {
            let at = head[0] - up.perp() * right + up * above;
            let long = self.doll.puppet.part(name).1.long;
            self.draw(name, &flat_ribs(long, at, up * size), 1.0, open, &|_| 1.0);
        };
        for (side, iris_name) in IRISES.into_iter().enumerate() {
            let at = features.eyes[side];
            put(face.eyes[side], at, 1.0, false);
            if face.iris > 0.0 {
                let (right, above) = face.gaze;
                let right = features.irises[side] + features.roam.0 * right.clamp(-1.0, 1.0);
                let above = features.roam.1 * above.clamp(-1.0, 1.0);
                let iris = (at.0 + right, at.1 + above);
                put(iris_name, iris, face.iris, false);
                // Her lids and lashes go over it.
                put(face.eyes[side], at, 1.0, true);
            }
        }
        put(face.mouth, features.mouth, 1.0, false);
    }

    /// Draws a part, whole or without its outline. macroquad puts parts together
    /// for the graphics chip, but takes no more than 5000 indices at a time.
    fn draw(&self, name: &str, ribs: &[Rib], tone: f32, open: bool, look: Look) {
        let (place, part) = self.doll.puppet.part(name);
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        let row = STRIPS as u16 + 1;
        for rib in ribs {
            let tint = self.bend.tint;
            let tint = Color::new(
                tint.r * tone,
                tint.g * tone,
                tint.b * tone,
                tint.a * look(rib.along),
            );
            for strip in 0..=STRIPS {
                let left = part.wide * (1.0 - 2.0 * strip as f32 / STRIPS as f32);
                let room = rib.room[usize::from(left < 0.0)];
                let near = left.clamp(-room, room);
                let at = self.place(rib.at + rib.left * near);
                let uv = on_picture(self.doll.puppet, place, part, open, (rib.along, left));
                vertices.push(Vertex::new(at.x, at.y, 0.0, uv.x, uv.y, tint));
            }
        }
        for down in 0..ribs.len() as u16 - 1 {
            // Nothing to see here, so nothing for the graphics chip to do.
            let clear = |at: u16| look(ribs[usize::from(at)].along) <= 0.0;
            if clear(down) && clear(down + 1) {
                continue;
            }
            for across in 0..STRIPS as u16 {
                let at = down * row + across;
                indices.extend([at, at + 1, at + row, at + 1, at + row + 1, at + row]);
            }
        }
        draw_mesh(&Mesh {
            vertices,
            indices,
            texture: Some(self.doll.parts.clone()),
        });
    }
}

/// Where in the picture, from 0 to 1, a place on a part is: how far along it, and
/// how far to its left.
fn on_picture(
    puppet: &Puppet,
    place: usize,
    part: &Part,
    open: bool,
    (along, left): (f32, f32),
) -> Vec2 {
    let way = Vec2::from_angle(part.way.to_radians());
    let off = way * (along - part.long / 2.0) + way.perp() * left;
    // Stays inside its own square.
    let edge = CELL / 2.0 - 1.0 / FINE;
    let off = vec2(off.x, -off.y).clamp(Vec2::splat(-edge), Vec2::splat(edge));
    let column = place % GRID + if open { GRID } else { 0 };
    let corner = vec2(column as f32, (place / GRID) as f32);
    let size = vec2(2.0 * GRID as f32, puppet.parts.len().div_ceil(GRID) as f32);
    (corner + 0.5 + off / CELL) / size
}

#[cfg(test)]
mod tests {
    use super::super::ALL;
    use super::super::cats::{DUSTY, STAND};
    use super::*;

    #[test]
    fn the_pictures_have_a_square_for_every_part() {
        for puppet in ALL {
            let picture = Image::from_file_with_format(puppet.picture, Some(ImageFormat::Png));
            let picture = picture.unwrap();
            let size = |squares: usize| (squares as f32 * CELL * FINE) as usize;
            assert_eq!(picture.width(), size(2 * GRID), "{}", puppet.name);
            let rows = puppet.parts.len().div_ceil(GRID);
            assert_eq!(picture.height(), size(rows), "{}", puppet.name);
        }
    }

    #[test]
    fn a_bent_leg_does_not_fold_over_itself_and_its_foot_keeps_its_shape() {
        let pose = Pose {
            near: [Some((4.0, 10.0)), Some((-60.0, 0.0))],
            ..STAND
        };
        let (bones, _) = solve(&DUSTY, &pose, "ears up");
        for (limb, curve) in DUSTY.limbs.iter().zip(&bones.near) {
            let part = DUSTY.part(limb.part).1;
            let ribs = limb_ribs(limb, part.long, curve.as_ref().unwrap());
            for pair in ribs.windows(2) {
                let ankle = limb.ankle * part.long;
                if pair[1].along > ankle - 0.01 {
                    continue;
                }
                let edge = |rib: &Rib, side: f32| {
                    let room = rib.room[usize::from(side < 0.0)];
                    rib.at + rib.left * (part.wide.min(room) * side)
                };
                let way = pair[0].left.perp() * -1.0;
                for side in [-1.0, 1.0] {
                    let step = edge(&pair[1], side) - edge(&pair[0], side);
                    assert!(step.dot(way) > -1.5, "{} folds by {step}", limb.part);
                }
            }
            let [.., ankle, sole, _] = ribs.as_slice() else {
                panic!("no foot");
            };
            let long = part.long * (1.0 - limb.ankle);
            assert!((ankle.at.distance(sole.at) - long).abs() < 0.01);
        }
    }

    #[test]
    fn a_limb_join_does_not_paint_above_its_root() {
        assert_eq!(limb_join(-12.0, 14.0), 0.0);
        assert_eq!(limb_join(0.0, 14.0), 0.0);
        assert_eq!(limb_join(10.0, 14.0), 1.0);
        assert_eq!(limb_join(14.0 + SOFT, 14.0), 0.0);
        assert_eq!(tail_join(-SOFT, 8.0), 0.0);
        assert_eq!(tail_join(0.0, 8.0), 1.0);
        assert_eq!(tail_join(8.0 + SOFT, 8.0), 0.0);
    }

    #[test]
    fn irises_stay_in_the_eyes_wherever_she_looks() {
        for puppet in ALL {
            let picture = Image::from_file_with_format(puppet.picture, Some(ImageFormat::Png));
            let picture = picture.unwrap();
            // How far from the middle of its square there is anything, in units.
            let reach = |name: &str| {
                let place = puppet.place(name).unwrap();
                let size = (CELL * FINE) as u32;
                let (left, top) = (place % GRID, place / GRID);
                let (left, top) = (left as u32 * size, top as u32 * size);
                let seen = (0..size * size).filter(|at| {
                    let (x, y) = (left + at % size, top + at / size);
                    picture.get_pixel(x, y).a > 0.5
                });
                let off = seen.map(|at| (at % size).abs_diff(size / 2));
                off.max().unwrap() as f32 / FINE
            };
            for (side, iris) in IRISES.into_iter().enumerate() {
                let features = &puppet.features;
                let iris = reach(iris) + features.irises[side].abs() + features.roam.0;
                let eye = reach(super::super::face::OPEN[side]);
                assert!(iris <= eye, "{}: {iris} is over {eye}", puppet.name);
            }
        }
    }
}
