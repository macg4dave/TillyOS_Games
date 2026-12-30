//! Faces: which head, eyes and mouth go together, and where the eyes look.
//!
//! A new face is a new [`Face`] in [`FACES`]. It needs a picture only if it has
//! an ear, eye or mouth that no other face has yet.

/// The eye to the left as we see it, then the one to the right.
type Eyes = [&'static str; 2];

pub const OPEN: Eyes = ["open left", "open right"];
pub const SHUT: Eyes = ["shut left", "shut right"];
pub const LAUGHING: Eyes = ["laughing left", "laughing right"];
/// What goes in open eyes.
pub(super) const IRISES: Eyes = ["iris left", "iris right"];

/// Every part here is the name of a part that all mascots have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub name: &'static str,
    /// The ears are part of it.
    pub head: &'static str,
    pub eyes: Eyes,
    /// How large the irises are: 1 as painted, less when frightened, and 0 for
    /// eyes that are shut.
    pub iris: f32,
    /// Where she looks, from -1 to 1: right, then up.
    pub gaze: (f32, f32),
    pub mouth: &'static str,
}

pub const HAPPY: Face = Face {
    name: "happy",
    head: "ears up",
    eyes: OPEN,
    iris: 1.0,
    gaze: (0.0, 0.0),
    mouth: "smile",
};

pub const CONTENT: Face = Face {
    name: "content",
    eyes: SHUT,
    iris: 0.0,
    ..HAPPY
};

pub const WORRIED: Face = Face {
    name: "worried",
    head: "ears back",
    iris: 0.76,
    mouth: "worried mouth",
    ..HAPPY
};

pub const LAUGH: Face = Face {
    name: "laugh",
    eyes: LAUGHING,
    iris: 0.0,
    mouth: "open mouth",
    ..HAPPY
};

pub const FACES: [Face; 4] = [HAPPY, CONTENT, WORRIED, LAUGH];

impl Face {
    pub fn looking(self, gaze: (f32, f32)) -> Face {
        Face { gaze, ..self }
    }

    /// Opens a smile for a while, now and then. It keeps another time than her
    /// blinks, so that the two do not always come together.
    pub fn beaming(self, clock: f32) -> Face {
        if self.mouth == HAPPY.mouth && clock.rem_euclid(7.3) > 5.3 {
            return Face {
                mouth: LAUGH.mouth,
                ..self
            };
        }
        self
    }

    /// Shuts open eyes for a moment, now and then.
    pub fn blinking(self, clock: f32) -> Face {
        if self.iris > 0.0 && clock.rem_euclid(4.2) > 4.04 {
            return Face {
                eyes: SHUT,
                iris: 0.0,
                ..self
            };
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ALL, Kind};
    use super::*;

    #[test]
    fn every_mascot_has_all_that_the_faces_need() {
        for puppet in ALL {
            for face in FACES {
                let [left, right] = face.eyes;
                for name in [face.head, left, right, face.mouth, IRISES[0], IRISES[1]] {
                    let has = puppet.place(name).is_some();
                    assert!(has, "{} has no {name} for {}", puppet.name, face.name);
                }
            }
            for eye in [OPEN, SHUT, LAUGHING, IRISES].concat() {
                assert_eq!(puppet.part(eye).1.kind, Kind::Eye, "{eye}");
            }
        }
    }

    #[test]
    fn she_blinks_now_and_then_but_only_with_open_eyes() {
        let shut = |face: Face| {
            let moments = (0..420).map(|at| face.blinking(at as f32 / 100.0));
            moments.filter(|now| now.eyes == SHUT).count()
        };
        assert!((10..25).contains(&shut(HAPPY)));
        assert!((10..25).contains(&shut(WORRIED)));
        assert_eq!(shut(LAUGH), 0);
    }

    #[test]
    fn her_smile_opens_now_and_then_but_is_mostly_closed() {
        let open = |face: Face| {
            let moments = (0..7300).map(|at| face.beaming(at as f32 / 100.0));
            moments.filter(|now| now.mouth == LAUGH.mouth).count()
        };
        assert!((1000..3000).contains(&open(HAPPY)));
        assert_eq!(open(WORRIED), 0);
    }
}
