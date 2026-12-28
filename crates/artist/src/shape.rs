//! Points, smooth outlines and the fur shading every part shares.

use std::fmt::Write;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct V(pub f32, pub f32);

impl Add for V {
    type Output = V;
    fn add(self, other: V) -> V {
        V(self.0 + other.0, self.1 + other.1)
    }
}

impl Sub for V {
    type Output = V;
    fn sub(self, other: V) -> V {
        V(self.0 - other.0, self.1 - other.1)
    }
}

impl Mul<f32> for V {
    type Output = V;
    fn mul(self, by: f32) -> V {
        V(self.0 * by, self.1 * by)
    }
}

impl V {
    pub fn length(self) -> f32 {
        self.0.hypot(self.1)
    }

    pub fn unit(self) -> V {
        self * (1.0 / self.length().max(0.001))
    }

    /// A quarter turn: to the left of the direction of travel on screen.
    pub fn left(self) -> V {
        V(self.1, -self.0)
    }

    pub fn turn(self, degrees: f32) -> V {
        let (sin, cos) = degrees.to_radians().sin_cos();
        V(self.0 * cos - self.1 * sin, self.0 * sin + self.1 * cos)
    }
}

/// A point on an outline: rounded, or the tip of a tuft of fur.
#[derive(Clone, Copy)]
pub enum P {
    Round(f32, f32),
    Tip(f32, f32),
}

impl P {
    pub fn at(self) -> V {
        match self {
            P::Round(x, y) | P::Tip(x, y) => V(x, y),
        }
    }

    pub fn map(self, change: impl Fn(V) -> V) -> P {
        let V(x, y) = change(self.at());
        match self {
            P::Round(..) => P::Round(x, y),
            P::Tip(..) => P::Tip(x, y),
        }
    }
}

/// A closed outline that runs smoothly through round points (Catmull-Rom).
pub fn closed(points: &[P]) -> String {
    let count = points.len();
    let handle = |from: usize, to: usize, other: usize| {
        let (here, there) = (points[from], points[to].at());
        match here {
            P::Tip(..) => here.at() + (there - here.at()) * (1.0 / 3.0),
            P::Round(..) => here.at() + (there - points[other].at()) * (1.0 / 6.0),
        }
    };
    let V(x, y) = points[0].at();
    let mut path = format!("M{x:.1} {y:.1}");
    for i in 0..count {
        let next = (i + 1) % count;
        let (a, b) = (
            handle(i, next, (i + count - 1) % count),
            handle(next, i, (i + 2) % count),
        );
        let end = points[next].at();
        let _ = write!(
            path,
            "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
            a.0, a.1, b.0, b.1, end.0, end.1
        );
    }
    path + "Z"
}

/// A point part of the way along a smooth line through `points`.
fn along(points: &[V], part: f32) -> V {
    let last = points.len() - 1;
    let place = part.clamp(0.0, 1.0) * last as f32;
    let i = (place as usize).min(last - 1);
    let t = place - i as f32;
    let get = |j: isize| points[j.clamp(0, last as isize) as usize];
    let i = i as isize;
    let (a, b, c, d) = (get(i - 1), get(i), get(i + 1), get(i + 2));
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (t * t)
        + (b * 3.0 - a - c * 3.0 + d) * (t * t * t))
        * 0.5
}

/// Thickness part of the way along.
fn thickness(radii: &[f32], part: f32) -> f32 {
    let place = part.clamp(0.0, 1.0) * (radii.len() - 1) as f32;
    let i = (place as usize).min(radii.len() - 2);
    let t = place - i as f32;
    let ease = t * t * (3.0 - 2.0 * t);
    radii[i] + (radii[i + 1] - radii[i]) * ease
}

/// A tuft on a tube: how far along, on which side, and how long.
pub struct Tuft {
    pub part: f32,
    pub left: bool,
    pub length: f32,
}

/// The outline of a bent tube with a changing radius, round at both ends
/// unless its last radius is 0.
pub fn tube(spine: &[V], radii: &[f32], tufts: &[Tuft]) -> Vec<P> {
    const STEPS: usize = 14;
    let direction = |part: f32| (along(spine, part + 0.02) - along(spine, part - 0.02)).unit();
    let side = |left: bool| {
        let sign = if left { 1.0 } else { -1.0 };
        let mut points = Vec::new();
        for step in 0..=STEPS {
            let part = step as f32 / STEPS as f32;
            let centre = along(spine, part);
            let out = direction(part).left() * sign;
            let V(x, y) = centre + out * thickness(radii, part);
            points.push(P::Round(x, y));
            for tuft in tufts {
                let next = part + 1.0 / STEPS as f32;
                if tuft.left == left && (part..next).contains(&tuft.part) {
                    let out = direction(tuft.part).left() * sign;
                    let back = direction(tuft.part);
                    let V(x, y) = along(spine, tuft.part)
                        + out * (thickness(radii, tuft.part) + tuft.length * 0.55)
                        + back * tuft.length;
                    points.push(P::Tip(x, y));
                }
            }
        }
        points
    };
    let cap = |part: f32, sign: f32| {
        let radius = thickness(radii, part);
        let V(x, y) = along(spine, part) + direction(part) * (radius * sign);
        if radius < 1.0 {
            P::Tip(x, y)
        } else {
            P::Round(x, y)
        }
    };
    let mut outline = side(true);
    outline.push(cap(1.0, 1.0));
    let mut right = side(false);
    right.reverse();
    outline.extend(right);
    outline.push(cap(0.0, -1.0));
    if thickness(radii, 1.0) < 1.0 {
        // Both sides meet in the tip, so drop their own last points.
        let tip = STEPS + 1 + tufts.iter().filter(|tuft| tuft.left).count();
        outline.remove(tip + 1);
        outline.remove(tip - 1);
    }
    outline
}

/// Where the middle joint of a two-part limb goes.
pub fn joint(from: V, to: V, upper: f32, lower: f32, bend_left: bool) -> V {
    let reach = (to - from).length().clamp(1.0, upper + lower - 0.5);
    let along = (upper * upper - lower * lower + reach * reach) / (2.0 * reach);
    let out = (upper * upper - along * along).max(0.0).sqrt();
    let forward = (to - from).unit();
    let sign = if bend_left { 1.0 } else { -1.0 };
    from + forward * along + forward.left() * (out * sign)
}
