//! Works out where each part of a puppet goes in a pose.

use super::{Limb, Pose, Puppet};
use macroquad::prelude::*;

/// A paw lies flat on the ground, and hangs from the leg at this height.
const HANGING: f32 = 14.0;

/// The line a part lies along, as short straight pieces.
pub type Curve = Vec<Vec2>;

pub struct Bones {
    pub body: Curve,
    pub head: Curve,
    pub tail: Curve,
    /// The front limb, then the back one. There is none if the body has it.
    pub near: [Option<Curve>; 2],
    pub far: [Option<Curve>; 2],
}

fn turned(degrees: f32) -> Vec2 {
    Vec2::from_angle(degrees.to_radians())
}

/// Where along a curve, from 0 to 1, moved to its left by some units.
fn along(curve: &Curve, (share, left): (f32, f32)) -> Vec2 {
    let at = share * (curve.len() - 1) as f32;
    let first = (at as usize).min(curve.len() - 2);
    let step = curve[first + 1] - curve[first];
    curve[first] + step * (at - first as f32) + step.normalize_or_zero().perp() * left
}

/// Rounds the corners, but keeps the ends where they are.
fn rounded(mut curve: Curve) -> Curve {
    for _ in 0..3 {
        let corners = curve.windows(2).flat_map(|pair| {
            let step = pair[1] - pair[0];
            [pair[0] + step * 0.25, pair[0] + step * 0.75]
        });
        let mut next: Curve = corners.collect();
        if let [start, .., end] = next.as_mut_slice() {
            *start = curve[0];
            *end = curve[curve.len() - 1];
        }
        curve = next;
    }
    curve
}

/// Bends a limb so that it starts at `root` and its sole is at `sole`. Also gives
/// how much it has to stretch for that.
fn limb(limb: &Limb, bend: f32, long: f32, root: Vec2, sole: Vec2) -> (Curve, f32) {
    let flat = (1.0 - sole.y / HANGING).clamp(0.0, 1.0);
    let hanging = (sole - root).normalize_or(Vec2::NEG_Y);
    let paw = hanging.lerp(Vec2::NEG_Y, flat).normalize_or(Vec2::NEG_Y);
    let ankle = sole - paw * (long * (1.0 - limb.ankle));

    let upper = long * limb.knee;
    let lower = long * (limb.ankle - limb.knee);
    let apart = ankle.distance(root);
    let stretch = (apart / (upper + lower)).max(1.0);
    let (upper, lower) = (upper * stretch, lower * stretch);
    // How far along the line from root to ankle the knee is, and how far off it.
    let apart = apart.max((upper - lower).abs()).max(1.0);
    let down = (upper * upper - lower * lower + apart * apart) / (2.0 * apart);
    let off = (upper * upper - down * down).max(0.0).sqrt();
    let way = (ankle - root).normalize_or(Vec2::NEG_Y);
    let knee = root + way * down + way.perp() * (off * bend);
    // The ankle stays a corner, as the foot below it is stiff.
    let mut curve = rounded(vec![root, knee, ankle]);
    curve.push(sole);
    (curve, stretch)
}

/// Works out the curve of every part, and the most that any limb must stretch.
pub fn solve(puppet: &Puppet, pose: &Pose, head: &str) -> (Bones, f32) {
    let long = |name: &str| puppet.part(name).1.long;
    let mut bodies = puppet.bodies.iter();
    let body = bodies
        .find(|body| body.part == pose.body)
        .unwrap_or(&puppet.bodies[0]);

    let hips = Vec2::from(pose.hips);
    let chest = hips + turned(pose.lean) * long(body.part);
    let middle = (hips + chest) / 2.0 + turned(pose.lean).perp() * (pose.arch * 2.0);
    let parts = 12;
    let shares = (0..=parts).map(|part| part as f32 / parts as f32);
    let back: Curve = shares
        .map(|share| {
            let (one, two) = (hips.lerp(middle, share), middle.lerp(chest, share));
            one.lerp(two, share)
        })
        .collect();

    let neck = along(&back, body.neck);
    let face = vec![neck, neck + turned(90.0 + pose.nod) * long(head)];

    let from = if puppet.tail.on_head { &face } else { &back };
    let mut at = along(from, body.tail);
    let mut tail = vec![at];
    let step = long(puppet.tail.part) / parts as f32;
    let [root, middle, tip] = pose.tail;
    for part in 0..parts {
        let share = (part as f32 + 0.5) / parts as f32 * 2.0;
        let up = if share < 1.0 {
            root + (middle - root) * share
        } else {
            middle + (tip - middle) * (share - 1.0)
        };
        at += turned(180.0 - up) * step;
        tail.push(at);
    }

    let mut most = 1.0_f32;
    let mut limbs = |soles: [Option<(f32, f32)>; 2], roots: [(f32, f32); 2], side: usize| {
        std::array::from_fn(|at| {
            let kind = &puppet.limbs[at];
            let root = along(&back, roots[at]);
            let sole = Vec2::from(soles[at]?);
            let (curve, stretch) = limb(kind, kind.bend[side], long(kind.part), root, sole);
            most = most.max(stretch);
            Some(curve)
        })
    };
    let near = limbs(pose.near, body.near, 0);
    let far = limbs(pose.far, body.far, 1);
    let bones = Bones {
        body: back,
        head: face,
        tail,
        near,
        far,
    };
    (bones, most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paw_goes_exactly_where_it_is_asked_to_and_lies_flat_on_the_ground() {
        let leg = Limb {
            part: "leg",
            knee: 0.33,
            ankle: 0.62,
            bend: [1.0, 1.0],
            merge: 0.0,
        };
        let root = vec2(0.0, 45.0);
        for sole in [(0.0, 0.0), (20.0, 0.0), (-15.0, 12.0), (30.0, 40.0)] {
            let (curve, stretch) = limb(&leg, 1.0, 50.0, root, sole.into());
            assert_eq!(curve.first(), Some(&root));
            assert_eq!(curve.last(), Some(&sole.into()));
            assert!(stretch < 1.2);
            if sole.1 == 0.0 {
                let foot = curve[curve.len() - 1] - curve[curve.len() - 2];
                assert!(foot.x.abs() < 0.01 && foot.y < 0.0);
            }
        }
        let (_, stretch) = limb(&leg, 1.0, 50.0, root, vec2(80.0, 0.0));
        assert!(stretch > 1.5);
    }
}
