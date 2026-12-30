//! Mascots put together from parts while the game runs, so that a new action or
//! a new face needs no new frames.
//!
//! A mascot has a picture of all her parts: heads, bodies, one limb of each kind
//! and a tail. An [`Action`] says where her paws, hips and tail go over time. Any
//! head goes with any action, and any pose can blend into any other.
//!
//! `cargo run --release -p kit --example puppets` shows them all. The artist
//! makes the pictures of the parts: see `crates/artist/src/puppets`.

mod bones;
pub mod cats;
mod paint;
pub mod ruby;
mod tween;

pub use paint::{Doll, blinking};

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
    /// In the order they are on the sheets, row by row, nine to a sheet.
    pub parts: &'static [Part],
    bodies: &'static [Body],
    /// The front one, or arm, then the back one, or leg.
    limbs: [Limb; 2],
    tail: Tail,
    /// How bright the limbs on the far side are.
    far_tone: f32,
    pub actions: &'static [&'static Action],
}

/// A picture on a sheet. It is painted straight, then bent along a line that goes
/// from its root, where it joins the rest, to its tip.
pub struct Part {
    pub name: &'static str,
    /// Both as shares of its width and height on the sheet, from the top left.
    pub root: (f32, f32),
    pub tip: (f32, f32),
    /// Which way it is painted, from root to tip, in degrees: 0 is right, 90 up.
    pub way: f32,
    /// How many units it is from root to tip, however large it was painted.
    pub long: f32,
    /// How many units it reaches to either side of its line, at most.
    pub wide: f32,
    /// Takes its size from an earlier part instead, painted at the same scale.
    pub sized_as: Option<&'static str>,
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

    /// The names of all her heads: every part that is nothing else.
    pub fn heads(&self) -> impl Iterator<Item = &'static str> {
        let limbs = self.limbs.iter().map(|limb| limb.part);
        let bodies = self.bodies.iter().map(|body| body.part);
        let rest: Vec<_> = limbs.chain(bodies).chain([self.tail.part]).collect();
        let names = self.parts.iter().map(|part| part.name);
        names.filter(move |name| !rest.contains(name))
    }

    /// A part and its place. A wrong name gives the first, rather than stop a
    /// game; tests see to it that the names are right.
    fn part(&self, name: &str) -> (usize, &Part) {
        let place = self.place(name).unwrap_or(0);
        (place, &self.parts[place])
    }
}
