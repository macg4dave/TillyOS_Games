//! Ruby. Her arms are the front limbs, her legs the back ones, and her ponytail
//! is a tail that hangs from her head.

use super::{Action, Body, Features, Kind, Limb, Part, Pose, Puppet, Tail, eye, head, mouth};

pub const RUBY: Puppet = Puppet {
    name: "ruby",
    picture: include_bytes!("../../../../assets/pictures/parts/ruby.png"),
    parts: &[
        head("ears up", 88.0, 50.0),
        // Her ears do not move, but it could have a frown.
        head("ears back", 88.0, 50.0),
        eye("open left"),
        eye("open right"),
        eye("iris left"),
        eye("iris right"),
        eye("shut left"),
        eye("shut right"),
        eye("laughing left"),
        eye("laughing right"),
        mouth("open mouth"),
        mouth("smile"),
        mouth("worried mouth"),
        Part {
            name: "standing",
            kind: Kind::Body,
            way: 90.0,
            long: 62.0,
            wide: 40.0,
        },
        Part {
            name: "arm",
            kind: Kind::Limb,
            way: -90.0,
            long: 72.0,
            wide: 24.0,
        },
        Part {
            name: "leg",
            kind: Kind::Limb,
            way: -90.0,
            long: 88.0,
            wide: 34.0,
        },
        Part {
            name: "ponytail",
            kind: Kind::Tail,
            way: -96.0,
            long: 78.0,
            wide: 40.0,
        },
    ],
    bodies: &[Body {
        part: "standing",
        neck: (0.94, 0.0),
        tail: (0.8, 20.0),
        near: [(0.84, 19.0), (0.0, 10.0)],
        far: [(0.84, -19.0), (0.0, -10.0)],
    }],
    limbs: [
        Limb {
            part: "arm",
            knee: 0.33,
            ankle: 0.62,
            bend: [1.0, -1.0],
            merge: 0.0,
        },
        Limb {
            part: "leg",
            knee: 0.43,
            ankle: 0.83,
            bend: [1.0, 1.0],
            merge: 12.0,
        },
    ],
    tail: Tail {
        part: "ponytail",
        on_head: true,
        merge: 0.0,
    },
    features: Features {
        eyes: [(-8.0, 38.0), (13.0, 38.5)],
        irises: [0.5, 0.0],
        roam: (2.5, 2.0),
        eye_scale: 1.0,
        mouth: (3.0, 18.0),
    },
    far_tone: 0.9,
    actions: &[&STANDING, &WAVE, &CHEER],
};

/// Start other poses from this.
const STAND: Pose = Pose {
    body: "standing",
    hips: (0.0, 86.0),
    lean: 90.0,
    arch: 0.0,
    nod: 0.0,
    near: [Some((-30.0, 72.0)), Some((-12.0, 0.0))],
    far: [Some((32.0, 72.0)), Some((14.0, 0.0))],
    tail: [-50.0, -80.0, -60.0],
};

pub const STANDING: Action = Action {
    name: "stand",
    looping: false,
    stride: 0.0,
    keys: &[(1, STAND)],
};

pub const WAVE: Action = Action {
    name: "wave",
    looping: true,
    stride: 0.0,
    keys: &[
        (
            3,
            Pose {
                far: [Some((66.0, 182.0)), Some((14.0, 0.0))],
                ..STAND
            },
        ),
        (
            3,
            Pose {
                nod: -4.0,
                far: [Some((80.0, 166.0)), Some((14.0, 0.0))],
                tail: [-60.0, -78.0, -50.0],
                ..STAND
            },
        ),
    ],
};

/// Down, up with both arms in the air, and down again.
pub const CHEER: Action = Action {
    name: "cheer",
    looping: true,
    stride: 0.0,
    keys: &[
        (
            3,
            Pose {
                hips: (0.0, 78.0),
                near: [Some((-58.0, 96.0)), Some((-12.0, 0.0))],
                far: [Some((58.0, 96.0)), Some((14.0, 0.0))],
                tail: [-40.0, -60.0, -30.0],
                ..STAND
            },
        ),
        (
            3,
            Pose {
                hips: (0.0, 100.0),
                nod: 3.0,
                near: [Some((-66.0, 190.0)), Some((-18.0, 12.0))],
                far: [Some((66.0, 190.0)), Some((20.0, 12.0))],
                tail: [-75.0, -95.0, -110.0],
                ..STAND
            },
        ),
    ],
};
