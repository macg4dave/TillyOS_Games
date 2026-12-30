//! Dusty and Patches. They have the same bones, so what one can do, both can.

use super::{Action, Body, Features, Kind, Limb, Part, Pose, Puppet, Tail, eye, head, mouth};

pub const DUSTY: Puppet = Puppet {
    name: "dusty",
    picture: include_bytes!("../../../../assets/pictures/parts/dusty.png"),
    features: Features {
        eyes: [(-10.0, 39.0), (26.5, 40.0)],
        irises: [2.0, 0.0],
        roam: (3.0, 2.5),
        eye_scale: 1.18,
        mouth: (14.5, 16.5),
    },
    far_tone: 0.72,
    ..CAT
};

/// Games draw her smaller than Dusty.
pub const PATCHES: Puppet = Puppet {
    name: "patches",
    picture: include_bytes!("../../../../assets/pictures/parts/patches.png"),
    far_tone: 0.88,
    ..CAT
};

const CAT: Puppet = Puppet {
    name: "cat",
    picture: &[],
    parts: &[
        // The root is the chin.
        head("ears up", 92.0, 67.0),
        head("ears back", 92.0, 67.0),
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
            name: "long",
            kind: Kind::Body,
            way: 0.0,
            long: 74.0,
            wide: 40.0,
        },
        Part {
            name: "sitting",
            kind: Kind::Body,
            way: 78.0,
            long: 68.0,
            wide: 56.0,
        },
        Part {
            name: "front leg",
            kind: Kind::Limb,
            way: -90.0,
            long: 54.0,
            wide: 32.0,
        },
        Part {
            name: "back leg",
            kind: Kind::Limb,
            way: -90.0,
            long: 54.0,
            wide: 32.0,
        },
        Part {
            name: "tail",
            kind: Kind::Tail,
            way: 180.0,
            long: 82.0,
            wide: 32.0,
        },
    ],
    bodies: &[
        Body {
            part: "long",
            neck: (1.0, 10.0),
            tail: (0.0, 10.0),
            near: [(0.92, -6.0), (0.06, -2.0)],
            far: [(1.0, -6.0), (0.2, -4.0)],
        },
        Body {
            part: "sitting",
            neck: (0.95, 0.0),
            tail: (0.0, 16.0),
            near: [(0.42, -14.0), (0.0, 0.0)],
            far: [(0.42, -26.0), (0.0, 0.0)],
        },
    ],
    limbs: [
        Limb {
            part: "front leg",
            knee: 0.33,
            ankle: 0.62,
            bend: [-1.0, -1.0],
            merge: 14.0,
        },
        Limb {
            part: "back leg",
            knee: 0.33,
            ankle: 0.62,
            bend: [1.0, 1.0],
            merge: 18.0,
        },
    ],
    tail: Tail {
        part: "tail",
        on_head: false,
        merge: 8.0,
    },
    features: Features {
        eyes: [(-12.0, 38.0), (26.0, 39.0)],
        irises: [2.0, 0.0],
        roam: (3.0, 2.5),
        eye_scale: 1.0,
        mouth: (16.0, 13.0),
    },
    far_tone: 1.0,
    actions: ACTIONS,
};

/// On all fours. Start other poses from this.
pub const STAND: Pose = Pose {
    body: "long",
    hips: (-36.0, 47.0),
    lean: 3.0,
    arch: 0.0,
    nod: 0.0,
    near: [Some((22.0, 0.0)), Some((-34.0, 0.0))],
    far: [Some((36.0, 0.0)), Some((-20.0, 0.0))],
    tail: [40.0, 90.0, 60.0],
};

/// On all fours with her front paws out, ready to stretch.
const REACH: Pose = Pose {
    near: [Some((40.0, 0.0)), Some((-34.0, 0.0))],
    far: [Some((52.0, 0.0)), Some((-20.0, 0.0))],
    ..STAND
};

/// Sitting up. The body has her back legs.
pub const SIT: Pose = Pose {
    body: "sitting",
    hips: (-14.0, 22.0),
    lean: 76.0,
    near: [Some((14.0, 0.0)), None],
    far: [Some((28.0, 0.0)), None],
    tail: [10.0, 70.0, 130.0],
    ..STAND
};

/// One bound of a gallop: the hind paws push, she flies stretched out, the front
/// paws land, and she gathers herself up again. A paw on the ground moves back
/// by `STRIDE` in each beat.
const GALLOP: [(u8, Pose); 12] = [
    bound(
        [48.0, -4.0, 6.0],
        [(20.0, 12.0), (-14.0, 0.0)],
        [(34.0, 14.0), (2.0, 6.0)],
        45.0,
    ),
    bound(
        [47.0, 2.0, 4.0],
        [(30.0, 20.0), (-45.0, 0.0)],
        [(44.0, 24.0), (-10.0, 0.0)],
        38.0,
    ),
    bound(
        [48.0, 8.0, 1.0],
        [(46.0, 28.0), (-66.0, 6.0)],
        [(58.0, 32.0), (-41.0, 0.0)],
        30.0,
    ),
    bound(
        [52.0, 10.0, -1.0],
        [(60.0, 32.0), (-78.0, 16.0)],
        [(70.0, 36.0), (-61.0, 9.0)],
        22.0,
    ),
    bound(
        [56.0, 6.0, -3.0],
        [(68.0, 30.0), (-80.0, 24.0)],
        [(76.0, 32.0), (-70.0, 20.0)],
        18.0,
    ),
    bound(
        [57.0, 0.0, -3.0],
        [(66.0, 18.0), (-75.0, 28.0)],
        [(76.0, 22.0), (-74.0, 28.0)],
        20.0,
    ),
    bound(
        [56.0, -6.0, -1.0],
        [(56.0, 6.0), (-64.0, 28.0)],
        [(70.0, 12.0), (-68.0, 30.0)],
        28.0,
    ),
    bound(
        [55.0, -10.0, 2.0],
        [(42.0, 0.0), (-50.0, 26.0)],
        [(58.0, 4.0), (-56.0, 28.0)],
        38.0,
    ),
    bound(
        [54.0, -12.0, 5.0],
        [(11.0, 0.0), (-38.0, 22.0)],
        [(44.0, 0.0), (-44.0, 24.0)],
        48.0,
    ),
    bound(
        [54.0, -11.0, 8.0],
        [(-8.0, 6.0), (-28.0, 16.0)],
        [(13.0, 0.0), (-32.0, 20.0)],
        54.0,
    ),
    bound(
        [52.0, -9.0, 9.0],
        [(-4.0, 12.0), (-18.0, 10.0)],
        [(-4.0, 8.0), (-14.0, 14.0)],
        56.0,
    ),
    bound(
        [50.0, -7.0, 8.0],
        [(8.0, 12.0), (-4.0, 5.0)],
        [(14.0, 14.0), (0.0, 11.0)],
        52.0,
    ),
];

/// A beat of the gallop: how high her hips are, how far her chest is raised and
/// her back arched, where the soles of her paws are, front then back, and how
/// far her tail points up.
const fn bound(
    [high, lean, arch]: [f32; 3],
    near: [(f32, f32); 2],
    far: [(f32, f32); 2],
    tail: f32,
) -> (u8, Pose) {
    let pose = Pose {
        hips: (-36.0, high),
        lean,
        arch,
        // Her head stays steadier than her body.
        nod: lean * 0.3,
        near: [Some(near[0]), Some(near[1])],
        far: [Some(far[0]), Some(far[1])],
        tail: [tail, 50.0 - tail * 0.4, 60.0 - tail],
        ..STAND
    };
    (1, pose)
}

/// From springing up to reaching for the ground. A game picks the moment
/// by how fast she rises, as jumps differ.
const JUMP: [(u8, Pose); 3] = [
    (
        3,
        Pose {
            hips: (-27.0, 44.0),
            lean: 24.0,
            nod: 4.0,
            near: [Some((58.0, 62.0)), Some((-52.0, 4.0))],
            far: [Some((68.0, 68.0)), Some((-44.0, 3.0))],
            tail: [-55.0, -20.0, 60.0],
            ..STAND
        },
    ),
    (
        3,
        Pose {
            hips: (-27.0, 54.0),
            lean: 4.0,
            arch: 3.0,
            near: [Some((58.0, 28.0)), Some((-52.0, 18.0))],
            far: [Some((68.0, 32.0)), Some((-38.0, 16.0))],
            tail: [25.0, 40.0, 50.0],
            ..STAND
        },
    ),
    (
        1,
        Pose {
            hips: (-30.0, 66.0),
            lean: -18.0,
            arch: 1.0,
            nod: -2.0,
            near: [Some((46.0, 4.0)), Some((-62.0, 34.0))],
            far: [Some((58.0, 8.0)), Some((-52.0, 40.0))],
            tail: [60.0, 90.0, 70.0],
            ..STAND
        },
    ),
];

pub const STANDING: Action = Action {
    name: "stand",
    looping: false,
    stride: 0.0,
    keys: &[(1, STAND)],
};

/// Each paw is down for six frames of eight, and in the air for two.
pub const WALK: Action = Action {
    name: "walk",
    looping: true,
    stride: 7.0,
    keys: &[
        (
            1,
            step(0.0, [36.0, -50.0], [14.0, -16.0], [0.0, 6.0, 0.0, 0.0]),
        ),
        (
            1,
            step(1.0, [29.0, -32.0], [7.0, -23.0], [0.0, 10.0, 0.0, 0.0]),
        ),
        (
            1,
            step(1.5, [22.0, -20.0], [10.0, -30.0], [0.0, 0.0, 6.0, 0.0]),
        ),
        (
            1,
            step(1.0, [15.0, -27.0], [28.0, -37.0], [0.0, 0.0, 10.0, 0.0]),
        ),
        (
            1,
            step(0.0, [8.0, -34.0], [42.0, -32.0], [0.0, 0.0, 0.0, 6.0]),
        ),
        (
            1,
            step(1.0, [1.0, -41.0], [35.0, -14.0], [0.0, 0.0, 0.0, 10.0]),
        ),
        (
            1,
            step(1.5, [4.0, -48.0], [28.0, -2.0], [6.0, 0.0, 0.0, 0.0]),
        ),
        (
            1,
            step(1.0, [22.0, -55.0], [21.0, -9.0], [10.0, 0.0, 0.0, 0.0]),
        ),
    ],
};

/// Watching, with a blink and a swish of the tail.
pub const SITTING: Action = Action {
    name: "sit",
    looping: true,
    stride: 0.0,
    keys: &[
        (8, SIT),
        (
            7,
            Pose {
                nod: 3.0,
                tail: [5.0, 50.0, 80.0],
                ..SIT
            },
        ),
        (
            1,
            Pose {
                nod: 1.0,
                tail: [9.0, 66.0, 120.0],
                ..SIT
            },
        ),
    ],
};

pub const WAVE: Action = Action {
    name: "wave",
    looping: true,
    stride: 0.0,
    keys: &[
        (
            3,
            Pose {
                nod: 4.0,
                near: [Some((52.0, 62.0)), None],
                ..SIT
            },
        ),
        (
            3,
            Pose {
                nod: -2.0,
                near: [Some((58.0, 42.0)), None],
                tail: [5.0, 50.0, 90.0],
                ..SIT
            },
        ),
    ],
};

/// Front down, back up, and a good long yawn of a stretch.
pub const STRETCH: Action = Action {
    name: "stretch",
    looping: false,
    stride: 0.0,
    keys: &[
        (4, REACH),
        (
            6,
            Pose {
                hips: (-36.0, 56.0),
                lean: -22.0,
                arch: -5.0,
                nod: 6.0,
                tail: [70.0, 110.0, 70.0],
                ..REACH
            },
        ),
        (1, REACH),
    ],
};

pub const COWER: Action = Action {
    name: "cower",
    looping: true,
    stride: 0.0,
    keys: &[
        (
            2,
            Pose {
                nod: -6.0,
                tail: [0.0, 20.0, 70.0],
                ..SIT
            },
        ),
        (
            2,
            Pose {
                nod: -8.0,
                hips: (-13.0, 22.0),
                tail: [0.0, 30.0, 85.0],
                ..SIT
            },
        ),
    ],
};

pub const RUN: Action = Action {
    name: "run",
    looping: true,
    stride: 31.0,
    keys: &GALLOP,
};

pub const LEAP: Action = Action {
    name: "leap",
    looping: false,
    stride: 0.0,
    keys: &JUMP,
};

const ACTIONS: &[&Action] = &[
    &STANDING, &WALK, &SITTING, &WAVE, &STRETCH, &COWER, &RUN, &LEAP,
];

/// A beat of the walk: how far she has risen, where the near and far paws are
/// (front, then back), and how high each of them is.
const fn step(rise: f32, near: [f32; 2], far: [f32; 2], up: [f32; 4]) -> Pose {
    Pose {
        hips: (-36.0, 46.0 + rise),
        nod: rise,
        near: [Some((near[0], up[0])), Some((near[1], up[1]))],
        far: [Some((far[0], up[2])), Some((far[1], up[3]))],
        tail: [40.0 + rise * 6.0, 90.0, 60.0 - rise * 12.0],
        ..STAND
    }
}
