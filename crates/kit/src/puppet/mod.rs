//! Mascots put together from parts while the game runs, so that a new action or
//! a new face needs no new frames.
//!
//! A mascot has a picture of all her parts: blank heads, eyes, irises, mouths,
//! bodies, one limb of each kind
//! and a tail. A [`face::Face`] says what is on her head and where she looks. An
//! [`Action`] says where her paws, hips and tail go over time. Any
//! face goes with any action, and any pose can blend into any other.
//!
//! `cargo run --release -p kit --example puppets` shows them all. The artist
//! makes the pictures of the parts: see `crates/artist/src/puppets`.

mod bones;
pub mod cats;
pub mod face;
mod paint;
pub mod ruby;
mod tween;

pub use paint::Doll;

/// Parts across a sheet of parts, and down it.
pub const GRID: usize = 3;
/// Every part has a square this many units wide in the picture. The middle of
/// its line, from root to tip, is in the middle of the square.
pub const CELL: f32 = 140.0;
/// Pixels to a unit in the picture.
pub const FINE: f32 = 1.5;

pub const ALL: [&Puppet; 3] = [&cats::DUSTY, &cats::PATCHES, &ruby::RUBY];

/// A mascot: her parts, how they fit together, and what she can do.
pub struct Puppet {
    pub name: &'static str,
    /// Her parts, as made by the artist: whole in the left half, and without
    /// their outlines in the right half.
    picture: &'static [u8],
    /// In the order they are in the picture.
    pub parts: &'static [Part],
    bodies: &'static [Body],
    /// The front one, or arm, then the back one, or leg.
    limbs: [Limb; 2],
    tail: Tail,
    features: Features,
    /// How bright the limbs on the far side are.
    far_tone: f32,
    pub actions: &'static [&'static Action],
}

/// What sort of part it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Without eyes or a mouth, as those go on it.
    Head,
    /// One eye, or an iris. In the right half of the picture it has a hole for a
    /// white, so that its lids and lashes can go over an iris.
    Eye,
    Mouth,
    Body,
    Limb,
    Tail,
}

impl Kind {
    /// Where its originals are, in `art/parts/<mascot>`.
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Head => "heads",
            Kind::Eye => "eyes",
            Kind::Mouth => "mouths",
            Kind::Body => "bodies",
            Kind::Limb => "limbs",
            Kind::Tail => "tails",
        }
    }

    /// How much larger its originals are than those of a body.
    pub fn zoom(self) -> f32 {
        match self {
            Kind::Eye | Kind::Mouth => 3.0,
            Kind::Head | Kind::Body | Kind::Limb | Kind::Tail => 1.0,
        }
    }
}

/// A picture that is painted straight, then bent along a line that goes from its
/// root, where it joins the rest, to its tip.
pub struct Part {
    pub name: &'static str,
    pub kind: Kind,
    /// Which way it is painted, from root to tip, in degrees: 0 is right, 90 up.
    pub way: f32,
    /// How many units it is from root to tip.
    pub long: f32,
    /// How many units it reaches to either side of its line, at most.
    pub wide: f32,
}

/// Where everything joins a body: how far along the spine from hips to chest,
/// from 0 to 1, and how many units above it.
struct Body {
    part: &'static str,
    neck: (f32, f32),
    tail: (f32, f32),
    near: [(f32, f32); 2],
    far: [(f32, f32); 2],
}

struct Limb {
    part: &'static str,
    /// How far down it the knee and ankle are, from 0 to 1. The foot, all of it
    /// below the ankle, stays stiff.
    knee: f32,
    ankle: f32,
    /// 1 if the knee points forward, -1 if it points back: near, then far.
    bend: [f32; 2],
    /// How many units of it blend into the body, without an outline between.
    merge: f32,
}

struct Tail {
    part: &'static str,
    /// On the head, for a ponytail.
    on_head: bool,
    merge: f32,
}

/// Where eyes and mouths go on a head, in units to the right of its chin and
/// above it. This is their middle, with the lashes.
struct Features {
    /// The left one, then the right one.
    eyes: [(f32, f32); 2],
    /// How far to the right of the middle of each eye its iris is, when she
    /// looks straight ahead.
    irises: [f32; 2],
    /// How far they move from there, at most.
    roam: (f32, f32),
    /// Scale of the eyes and irises on this head.
    eye_scale: f32,
    mouth: (f32, f32),
}

const fn head(name: &'static str, long: f32, wide: f32) -> Part {
    Part {
        name,
        kind: Kind::Head,
        way: 90.0,
        long,
        wide,
    }
}

/// These do not bend, so all that matters is the middle of their picture.
const fn feature(name: &'static str, kind: Kind) -> Part {
    Part {
        name,
        kind,
        way: 0.0,
        long: 30.0,
        wide: 23.0,
    }
}

const fn eye(name: &'static str) -> Part {
    feature(name, Kind::Eye)
}

const fn mouth(name: &'static str) -> Part {
    feature(name, Kind::Mouth)
}

/// Where everything is at one moment, in units: a cat's head is about 100 wide.
/// `x` goes right, `y` goes up, and (0, 0) is on the ground below her middle.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub body: &'static str,
    /// Where the back end of the spine is.
    pub hips: (f32, f32),
    /// How far the chest is raised, in degrees.
    pub lean: f32,
    /// How many units the middle of the back is raised.
    pub arch: f32,
    /// How far the nose is raised, in degrees.
    pub nod: f32,
    /// Where the sole of the front paw is, then the back one. `None` if the
    /// body's picture has that leg already.
    pub near: [Option<(f32, f32)>; 2],
    pub far: [Option<(f32, f32)>; 2],
    /// Which way the tail points at its root, middle and tip, in degrees: 0 is
    /// straight behind her, 90 is up.
    pub tail: [f32; 3],
}

pub struct Action {
    pub name: &'static str,
    /// Whether the end leads into the start.
    pub looping: bool,
    /// How many units the ground moves back in each beat. A game must move her
    /// forward by as much, or her paws slide.
    pub stride: f32,
    /// Each key pose, and how many beats it is until the next.
    pub keys: &'static [(u8, Pose)],
}

impl Puppet {
    /// The place of a part, by its name.
    pub fn place(&self, name: &str) -> Option<usize> {
        self.parts.iter().position(|part| part.name == name)
    }

    /// A part and its place. A wrong name gives the first, rather than stop a
    /// game; tests see to it that the names are right.
    fn part(&self, name: &str) -> (usize, &Part) {
        let place = self.place(name).unwrap_or(0);
        (place, &self.parts[place])
    }
}
