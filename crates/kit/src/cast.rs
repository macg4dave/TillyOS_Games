//! The mascots: every pose there is a picture of, by name, and the moves made
//! from them. `art/cast.png` shows the poses of the cats side by side.
//!
//! To add a pose, add it to the list in `crates/artist/src/cast.rs`, make the
//! pictures, and add a line here. Until there is art for it, the artist makes a
//! placeholder, so games can use the pose from the start.

use crate::draw::{self, Bend};
use macroquad::prelude::*;
use std::marker::PhantomData;

/// A list of poses with a picture for each.
pub trait Poses: Copy {
    const PICTURES: &'static [&'static [u8]];
    fn place(self) -> usize;
}

/// Names the poses in a folder of `assets/pictures`.
macro_rules! poses {
    ($(#[$about:meta])* $name:ident in $folder:literal: $($pose:ident $file:literal,)*) => {
        $(#[$about])*
        #[derive(Clone, Copy)]
        pub enum $name {
            $($pose),*
        }

        impl Poses for $name {
            const PICTURES: &'static [&'static [u8]] = &[$(include_bytes!(concat!(
                "../../../assets/pictures/", $folder, "/", $file, ".png"
            ))),*];

            fn place(self) -> usize {
                self as usize
            }
        }
    };
}

poses! {
    Dusty in "dusty":
    Run1 "run-1",
    Run2 "run-2",
    Run3 "run-3",
    Run4 "run-4",
    Run5 "run-5",
    Run6 "run-6",
    Leap "leap",
    Glide "glide",
    Sit "sit",
    Lick "lick",
}

poses! {
    Patches in "patches":
    Sit "sit",
    Blink "blink",
    Windup "windup",
    Bat "bat",
    Follow "follow",
    Run1 "run-1",
    Run2 "run-2",
    Chase "chase",
    Run4 "run-4",
    Pounce "pounce",
    Worried "worried",
}

poses! {
    /// Ruby, who is not always seen whole, so each picture has its own size.
    Ruby in "ruby":
    Treats "treats",
    Cheer "cheer",
}

poses! {
    /// What a winner gets.
    Trophy in "trophy":
    Dusty "dusty",
    Patches "patches",
}

poses! {
    /// Things that stand about. Draw them with `props::Props`.
    Prop in "props":
    Plant "plant",
    Mug "mug",
    Books "books",
}

poses! {
    /// How the cat clock looks.
    ClockFace in "clock":
    Calm "calm",
    Hurry "hurry",
}

impl Dusty {
    /// Her stride, `along` whole poses into it.
    pub fn running(along: f32) -> Dusty {
        const STRIDE: [Dusty; 6] = [
            Dusty::Run1,
            Dusty::Run2,
            Dusty::Run3,
            Dusty::Run4,
            Dusty::Run5,
            Dusty::Run6,
        ];
        STRIDE[along as usize % STRIDE.len()]
    }

    /// Sitting about, with a wash now and then.
    pub fn resting(clock: f32) -> Dusty {
        if clock.rem_euclid(9.0) > 6.5 {
            Dusty::Lick
        } else {
            Dusty::Sit
        }
    }
}

impl Patches {
    /// One swat of a paw.
    pub const SWAT: &[(Patches, f32)] = &[
        (Patches::Windup, 0.05),
        (Patches::Bat, 0.17),
        (Patches::Follow, 0.14),
    ];
    /// Bounding along, again and again.
    pub const SCAMPER: &[(Patches, f32)] = &[
        (Patches::Run1, 0.09),
        (Patches::Run2, 0.09),
        (Patches::Chase, 0.11),
        (Patches::Run4, 0.09),
    ];

    /// Sitting and watching, with a happy blink now and then.
    pub fn resting(clock: f32) -> Patches {
        if clock.rem_euclid(4.2) > 4.04 {
            Patches::Blink
        } else {
            Patches::Sit
        }
    }
}

/// The pictures of one list of poses, ready to draw.
pub struct Actor<P> {
    pictures: Vec<Texture2D>,
    poses: PhantomData<P>,
}

impl<P: Poses> Actor<P> {
    pub fn load() -> Actor<P> {
        Actor {
            pictures: P::PICTURES.iter().map(|png| draw::picture(png)).collect(),
            poses: PhantomData,
        }
    }

    /// Draws a pose standing on `feet`. Every pose of a cat has the same size
    /// of head at the same `width`.
    pub fn draw(&self, pose: P, feet: Vec2, width: f32, bend: Bend) {
        draw::standing(&self.pictures[pose.place()], feet, width, bend);
    }
}

/// Steps through a few poses, each for some seconds.
#[derive(Clone, Copy)]
pub struct Clip<P: 'static> {
    poses: &'static [(P, f32)],
    elapsed: f32,
    looping: bool,
}

impl<P: Poses> Clip<P> {
    pub fn once(poses: &'static [(P, f32)]) -> Clip<P> {
        Clip {
            poses,
            elapsed: 0.0,
            looping: false,
        }
    }

    pub fn looping(poses: &'static [(P, f32)]) -> Clip<P> {
        Clip {
            looping: true,
            ..Clip::once(poses)
        }
    }

    fn length(&self) -> f32 {
        self.poses.iter().map(|(_, seconds)| seconds).sum()
    }

    pub fn step(&mut self, seconds: f32) {
        self.elapsed += seconds;
        if self.looping {
            self.elapsed %= self.length();
        }
    }

    /// How far through all of it she is, from 0 to 1.
    pub fn through(&self) -> f32 {
        (self.elapsed / self.length()).min(1.0)
    }

    /// The pose to show now. There is none once a clip that plays once is over.
    pub fn pose(&self) -> Option<P> {
        let mut left = self.elapsed;
        let now = self.poses.iter().find(|(_, seconds)| {
            left -= seconds;
            left < 0.0
        });
        // Rounding can take a loop a hair past its end.
        let last = self.poses.last().filter(|_| self.looping);
        now.or(last).map(|(pose, _)| *pose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swat_goes_through_its_poses_and_is_then_over() {
        let mut swat = Clip::once(Patches::SWAT);
        assert!(matches!(swat.pose(), Some(Patches::Windup)));
        swat.step(0.1);
        assert!(matches!(swat.pose(), Some(Patches::Bat)));
        swat.step(0.2);
        assert!(matches!(swat.pose(), Some(Patches::Follow)) && swat.through() < 1.0);
        swat.step(0.1);
        assert!(swat.pose().is_none() && swat.through() == 1.0);
    }

    #[test]
    fn a_scamper_starts_again() {
        let mut scamper = Clip::looping(Patches::SCAMPER);
        assert!(matches!(scamper.pose(), Some(Patches::Run1)));
        scamper.step(0.10);
        assert!(matches!(scamper.pose(), Some(Patches::Run2)));
        scamper.step(0.10);
        assert!(matches!(scamper.pose(), Some(Patches::Chase)));
        scamper.step(0.10);
        assert!(matches!(scamper.pose(), Some(Patches::Run4)));
        scamper.step(0.10);
        assert!(matches!(scamper.pose(), Some(Patches::Run1)));
    }

    #[test]
    fn a_scamper_never_stops() {
        let mut scamper = Clip::looping(Patches::SCAMPER);
        for _ in 0..100_000 {
            scamper.step(crate::STEP);
            assert!(scamper.pose().is_some());
        }
    }
}
