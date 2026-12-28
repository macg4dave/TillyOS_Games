//! Dusty the cat, as a jointed puppet facing right.
//!
//! Follow `.agents/skills/make-art/SKILL.md` when changing her.

use crate::shape::P::{Round, Tip};
use crate::shape::{P, Tuft, V, joint, tube};
use crate::svg::{Fur, LINE, Svg};

/// The size every frame is designed at, and the ground in it.
pub const FRAME: V = V(540.0, 470.0);
pub const GROUND: f32 = 446.0;

const LINE_WIDTH: f32 = 6.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Eyes {
    Open,
    /// Wide, with small irises.
    Startled,
    Half,
    Closed,
    /// Squeezed shut.
    Ouch,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mouth {
    Smile,
    Closed,
    Ouch,
}

#[derive(Clone, Copy)]
pub struct Paw {
    /// The middle of the sole.
    pub at: V,
    /// Degrees; positive points the toes down.
    pub tilt: f32,
}

#[derive(Clone)]
pub struct Pose {
    pub hip: V,
    pub chest: V,
    /// How far the middle of the back is pushed up.
    pub arch: f32,
    pub head: V,
    pub head_tilt: f32,
    /// Degrees the ears are laid back.
    pub ears: f32,
    pub eyes: Eyes,
    pub mouth: Mouth,
    pub hind: Paw,
    pub far_hind: Paw,
    pub fore: Paw,
    pub far_fore: Paw,
    /// From the root to the point.
    pub tail: [V; 5],
    /// Lying down, with the tail around the front.
    pub curled: bool,
}

pub fn draw(pose: &Pose) -> Svg {
    let mut svg = Svg::default();
    if !pose.curled {
        tail(&mut svg, pose);
    }
    let away = V(34.0, -6.0);
    leg(
        &mut svg,
        pose.chest + V(4.0, 22.0) + away * 0.6,
        pose.far_fore,
        false,
        false,
    );
    leg(
        &mut svg,
        pose.hip + V(4.0, 18.0) + away,
        pose.far_hind,
        true,
        false,
    );
    body(&mut svg, pose);
    leg(&mut svg, pose.hip + V(-2.0, 18.0), pose.hind, true, true);
    leg(&mut svg, pose.chest + V(-8.0, 22.0), pose.fore, false, true);
    ruff(&mut svg, pose);
    if pose.curled {
        tail(&mut svg, pose);
    }
    svg.placed(pose.head, pose.head_tilt, V(1.0, 1.0), |svg| {
        head(svg, pose)
    });
    svg
}

fn tail(svg: &mut Svg, pose: &Pose) {
    let tuft = |part, left, length| Tuft { part, left, length };
    let outline = tube(
        &pose.tail,
        &[17.0, 25.0, 38.0, 34.0, 0.0],
        &[
            tuft(0.2, true, 20.0),
            tuft(0.62, false, 24.0),
            tuft(0.7, true, 24.0),
            tuft(0.8, false, 18.0),
        ],
    );
    svg.fur(
        &outline,
        Fur {
            near: true,
            rim: 11.0,
            line: LINE_WIDTH,
        },
    );
}

fn body(svg: &mut Svg, pose: &Pose) {
    let middle = (pose.hip + pose.chest) * 0.5 + V(0.0, 4.0 - pose.arch);
    let tuft = |part, left, length| Tuft { part, left, length };
    let outline = tube(
        &[pose.hip, middle, pose.chest],
        &[56.0, 48.0, 52.0],
        &[tuft(0.5, false, 14.0), tuft(0.62, false, 14.0)],
    );
    svg.fur(
        &outline,
        Fur {
            near: true,
            rim: 12.0,
            line: LINE_WIDTH,
        },
    );
}

fn leg(svg: &mut Svg, root: V, paw: Paw, hind: bool, near: bool) {
    let ankle = paw.at + V(-6.0, -17.0).turn(paw.tilt);
    let (upper, lower) = if hind { (58.0, 52.0) } else { (50.0, 48.0) };
    let bend = joint(root, ankle, upper, lower, false);
    let radii: &[f32] = if hind {
        &[44.0, 27.0, 16.0]
    } else {
        &[31.0, 21.0, 15.0]
    };
    let tufts: &[Tuft] = if hind {
        &[Tuft {
            part: 0.5,
            left: false,
            length: 13.0,
        }]
    } else {
        &[]
    };
    let limb = tube(&[root, bend, ankle], radii, tufts);
    let fur = Fur {
        near,
        rim: 7.0,
        line: LINE_WIDTH,
    };
    if near {
        svg.fading(root.1 - 36.0, root.1 + 12.0, |svg| svg.fur(&limb, fur));
    } else {
        svg.fur(&limb, fur);
    }
    foot(svg, paw, near);
}

fn foot(svg: &mut Svg, paw: Paw, near: bool) {
    let place = |point: P| point.map(|at| at.turn(paw.tilt) + paw.at);
    let outline = [
        Round(-27.0, -10.0),
        Round(-20.0, -27.0),
        Round(4.0, -34.0),
        Round(26.0, -25.0),
        Round(33.0, -11.0),
        Round(26.0, 0.0),
        Round(0.0, 2.0),
        Round(-20.0, 0.0),
    ]
    .map(place);
    svg.fur(
        &outline,
        Fur {
            near,
            rim: 7.0,
            line: LINE_WIDTH * 0.85,
        },
    );
    for x in [6.0, 19.0] {
        let line = |x: f32, y: f32| V(x, y).turn(paw.tilt) + paw.at;
        svg.tapered(
            line(x - 3.0, -20.0),
            line(x + 6.0, -12.0),
            line(x, 0.0),
            4.0,
            LINE,
        );
    }
}

/// The fluff on her chest, over the top of the near front leg.
fn ruff(svg: &mut Svg, pose: &Pose) {
    let at = |point: P| point.map(|at| at + pose.chest);
    let outline = [
        Round(-14.0, -34.0),
        Round(-30.0, -4.0),
        Tip(-40.0, 26.0),
        Round(-20.0, 20.0),
        Tip(-18.0, 48.0),
        Round(0.0, 32.0),
        Tip(8.0, 58.0),
        Round(20.0, 34.0),
        Tip(36.0, 48.0),
        Round(40.0, 20.0),
        Tip(58.0, 24.0),
        Round(52.0, -10.0),
        Round(30.0, -36.0),
    ]
    .map(at);
    svg.fading(pose.chest.1 - 6.0, pose.chest.1 + 20.0, |svg| {
        svg.fur(
            &outline,
            Fur {
                near: true,
                rim: 5.0,
                line: LINE_WIDTH * 0.6,
            },
        );
    });
}

fn head(svg: &mut Svg, pose: &Pose) {
    let line = LINE_WIDTH;
    ear(svg, V(-54.0, -52.0), -12.0 - pose.ears, V(1.0, 1.0));
    ear(svg, V(58.0, -54.0), 20.0 - pose.ears * 0.7, V(-0.94, 1.0));

    let skull = [
        Round(0.0, -84.0),
        Round(48.0, -74.0),
        Round(84.0, -42.0),
        Round(98.0, -6.0),
        Tip(121.0, -10.0),
        Round(108.0, 14.0),
        Tip(126.0, 24.0),
        Round(102.0, 36.0),
        Tip(110.0, 53.0),
        Round(80.0, 60.0),
        Round(40.0, 77.0),
        Round(-8.0, 80.0),
        Round(-58.0, 68.0),
        Tip(-94.0, 66.0),
        Round(-86.0, 47.0),
        Tip(-122.0, 38.0),
        Round(-100.0, 20.0),
        Tip(-124.0, -6.0),
        Round(-96.0, -10.0),
        Round(-82.0, -46.0),
        Round(-48.0, -76.0),
    ];
    svg.fur(
        &skull,
        Fur {
            near: true,
            rim: 9.0,
            line,
        },
    );

    eye(svg, pose.eyes, V(-32.0, 2.0), V(35.0, 37.0), -1.0);
    eye(svg, pose.eyes, V(56.0, 0.0), V(26.0, 36.0), 1.0);
    muzzle(svg, pose.mouth);
    whiskers(svg);
    forelock(svg);
}

/// An ear standing on `root`, drawn as her right ear; the other is mirrored.
fn ear(svg: &mut Svg, root: V, degrees: f32, scale: V) {
    svg.placed(root, degrees, scale, |svg| {
        let outer = [
            Round(-38.0, 24.0),
            Round(-39.0, -20.0),
            Round(-28.0, -70.0),
            Round(-14.0, -80.0),
            Round(4.0, -68.0),
            Round(30.0, -34.0),
            Round(46.0, 4.0),
            Round(20.0, 34.0),
        ];
        // The mirrored ear is lit on its other edge.
        let rim = if scale.0 > 0.0 { 9.0 } else { 5.0 };
        svg.fur(
            &outer,
            Fur {
                near: true,
                rim,
                line: LINE_WIDTH,
            },
        );
        let inner = [
            Round(-25.0, 16.0),
            Round(-27.0, -18.0),
            Round(-20.0, -54.0),
            Round(-12.0, -60.0),
            Round(0.0, -48.0),
            Round(20.0, -20.0),
            Round(26.0, 10.0),
            Round(4.0, 26.0),
        ];
        svg.shape(&inner, "#FB8694", 5.0);
        let shade = [
            Round(-20.0, -52.0),
            Round(-11.0, -57.0),
            Round(0.0, -46.0),
            Round(20.0, -18.0),
            Round(6.0, -22.0),
            Round(-10.0, -38.0),
        ];
        svg.shape(&shade, "#D9657B", 0.0);
        let fluff = [
            Tip(-14.0, -14.0),
            Round(6.0, -16.0),
            Round(30.0, 2.0),
            Round(28.0, 34.0),
            Round(-6.0, 38.0),
            Tip(-20.0, 24.0),
            Round(-8.0, 18.0),
            Tip(-19.0, 6.0),
            Round(-4.0, 2.0),
        ];
        svg.fur(
            &fluff,
            Fur {
                near: true,
                rim: 2.0,
                line: 2.5,
            },
        );
    });
}

/// One eye. `side` is -1 for the left of the picture and 1 for the right.
fn eye(svg: &mut Svg, eyes: Eyes, at: V, size: V, side: f32) {
    let V(x, y) = at;
    let V(wide, tall) = size;
    let lash = |svg: &mut Svg, from: V, bend: V, to: V| {
        svg.tapered(at + from, at + bend, at + to, 8.0, LINE);
    };
    // Her brow.
    let lift = if eyes == Eyes::Startled { 10.0 } else { 0.0 };
    svg.tapered(
        V(x - wide * 0.65, y - tall - 9.0 - lift + side * 3.0),
        V(x, y - tall - 24.0 - lift),
        V(x + wide * 0.65, y - tall - 9.0 - lift - side * 3.0),
        7.0,
        LINE,
    );
    match eyes {
        Eyes::Closed => {
            lash(svg, V(-wide * 0.9, 6.0), V(0.0, 38.0), V(wide * 0.9, 6.0));
            let outer = side * wide * 0.85;
            lash(
                svg,
                V(outer, 8.0),
                V(outer + side * 9.0, 16.0),
                V(outer + side * 17.0, 12.0),
            );
            return;
        }
        Eyes::Ouch => {
            let (inner, outer) = (-side * wide * 0.7, side * wide * 0.75);
            lash(svg, V(outer, -16.0), V(0.0, -4.0), V(inner, 6.0));
            lash(svg, V(outer, 24.0), V(0.0, 16.0), V(inner, 6.0));
            return;
        }
        Eyes::Open | Eyes::Startled | Eyes::Half => {}
    }

    let outer = side * wide * 0.8;
    lash(
        svg,
        V(outer, -tall * 0.62),
        V(outer + side * 14.0, -tall * 0.62),
        V(outer + side * 20.0, -tall * 0.98),
    );
    lash(
        svg,
        V(outer + side * 3.0, -tall * 0.3),
        V(outer + side * 18.0, -tall * 0.22),
        V(outer + side * 27.0, -tall * 0.5),
    );

    let small = if eyes == Eyes::Startled { 0.68 } else { 1.0 };
    let (iris_wide, iris_tall) = (wide * 0.62 * small, tall * 0.7 * small);
    let (iris_x, iris_y) = (x + 9.0 - side * 3.0, y + 8.0);
    let name = if side < 0.0 { "a" } else { "b" };
    let lid = if eyes == Eyes::Half {
        y - tall * 0.1
    } else {
        y - tall * 1.2
    };
    svg.add(&format!(
        r##"<clipPath id="e{name}"><ellipse cx="{x}" cy="{y}" rx="{wide}" ry="{tall}"/></clipPath>
<linearGradient id="i{name}" x1="0" y1="0" x2="0" y2="1"><stop offset="0.1" stop-color="#4A0C66"/><stop offset="0.5" stop-color="#8E22A8"/><stop offset="1" stop-color="#F06CEA"/></linearGradient>
<ellipse cx="{x}" cy="{}" rx="{}" ry="{}" fill="{LINE}"/>
<g clip-path="url(#e{name})"><rect x="{}" y="{}" width="{}" height="{}" fill="#D8C2CC"/>
<ellipse cx="{}" cy="{}" rx="{wide}" ry="{tall}" fill="#FAEAEE"/>
<ellipse cx="{iris_x}" cy="{iris_y}" rx="{iris_wide}" ry="{iris_tall}" fill="url(#i{name})" stroke="{LINE}" stroke-width="4"/>
<ellipse cx="{}" cy="{iris_y}" rx="{}" ry="{}" fill="{LINE}"/>
<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#FFF"/>
<rect x="{}" y="{}" width="{}" height="{}" fill="#4A3344" stroke="{LINE}" stroke-width="7"/></g>
<ellipse cx="{x}" cy="{y}" rx="{wide}" ry="{tall}" fill="none" stroke="{LINE}" stroke-width="4"/>"##,
        y - 2.5,
        wide + 3.0,
        tall + 3.5,
        x - wide,
        y - tall,
        wide * 2.0,
        tall * 2.0,
        x + 3.0,
        y + 10.0,
        iris_x + 2.0,
        iris_wide * 0.5,
        iris_tall * 0.66,
        iris_x - iris_wide * 0.25,
        iris_y - iris_tall * 0.42,
        iris_wide * 0.36,
        iris_tall * 0.32,
        x - wide - 10.0,
        lid - tall * 2.0,
        wide * 2.0 + 20.0,
        tall * 2.0,
    ));
}

fn muzzle(svg: &mut Svg, mouth: Mouth) {
    let middle = V(20.0, 44.0);
    match mouth {
        Mouth::Smile => {
            svg.add(&format!(
                r##"<clipPath id="mouth"><path d="M2 53Q20 60 40 51Q40 82 23 84Q8 84 2 53Z"/></clipPath>
<path d="M2 53Q20 60 40 51Q40 82 23 84Q8 84 2 53Z" fill="#972A33" stroke="{LINE}" stroke-width="5" stroke-linejoin="round"/>
<g clip-path="url(#mouth)"><ellipse cx="23" cy="81" rx="15" ry="14" fill="#FB7F8B"/><path d="M5 52L15 54L10 65Z" fill="#FFF"/></g>"##
            ));
        }
        Mouth::Ouch => svg.add(&format!(
            r##"<ellipse cx="21" cy="64" rx="9" ry="10" fill="#972A33" stroke="{LINE}" stroke-width="5"/>"##
        )),
        Mouth::Closed => {}
    }
    // Both halves of the upper lip.
    let droop = if mouth == Mouth::Ouch { -8.0 } else { 0.0 };
    svg.tapered(
        middle + V(0.0, 6.0),
        V(8.0, 65.0 + droop),
        V(-13.0, 50.0 - droop),
        6.0,
        LINE,
    );
    svg.tapered(
        middle + V(0.0, 6.0),
        V(36.0, 63.0 + droop),
        V(50.0, 47.0 - droop),
        6.0,
        LINE,
    );
    let nose = [
        Round(9.0, 35.0),
        Round(20.0, 31.0),
        Round(32.0, 34.0),
        Round(28.0, 42.0),
        Round(21.0, 47.0),
        Round(13.0, 43.0),
    ];
    svg.shape(&nose, "#FC7C92", 4.0);
    svg.tapered(V(13.0, 35.0), V(20.0, 33.0), V(27.0, 35.0), 3.0, "#FFE3EA");
}

fn whiskers(svg: &mut Svg) {
    for (from, bend, to) in [
        (V(-34.0, 48.0), V(-78.0, 36.0), V(-128.0, 52.0)),
        (V(-32.0, 55.0), V(-76.0, 50.0), V(-120.0, 74.0)),
        (V(-28.0, 62.0), V(-66.0, 64.0), V(-100.0, 94.0)),
        (V(70.0, 44.0), V(102.0, 28.0), V(140.0, 34.0)),
        (V(70.0, 51.0), V(104.0, 42.0), V(138.0, 56.0)),
        (V(68.0, 57.0), V(98.0, 56.0), V(126.0, 76.0)),
    ] {
        svg.tapered(from, bend, to, 5.0, "#FFFFFF");
    }
}

fn forelock(svg: &mut Svg) {
    let fur = Fur {
        near: true,
        rim: 6.0,
        line: 4.5,
    };
    let fringe = [
        Tip(-44.0, -30.0),
        Round(-46.0, -58.0),
        Round(-24.0, -84.0),
        Round(12.0, -86.0),
        Round(30.0, -66.0),
        Tip(26.0, -26.0),
        Round(10.0, -46.0),
        Tip(-6.0, -24.0),
        Round(-18.0, -48.0),
    ];
    svg.fur(&fringe, fur);
    let side = [
        Tip(-62.0, -56.0),
        Round(-48.0, -82.0),
        Round(-20.0, -94.0),
        Round(4.0, -86.0),
        Round(-24.0, -76.0),
    ];
    svg.fur(&side, fur);
    let flick = [
        Tip(-52.0, -118.0),
        Round(-14.0, -120.0),
        Round(20.0, -100.0),
        Round(36.0, -74.0),
        Tip(34.0, -46.0),
        Round(14.0, -72.0),
        Round(-12.0, -90.0),
        Round(-26.0, -108.0),
    ];
    svg.fur(&flick, fur);
}
