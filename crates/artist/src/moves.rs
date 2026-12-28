//! Dusty's moves, one row of the sheet each. `pack` reads them by row, so new
//! rows go at the end.

use crate::dusty::{Eyes, GROUND, Mouth, Paw, Pose};
use crate::shape::V;
use std::f32::consts::TAU;

pub const COLUMNS: usize = 8;

fn paw(x: f32, y: f32, tilt: f32) -> Paw {
    Paw { at: V(x, y), tilt }
}

/// Standing still; the other moves start from here.
fn standing() -> Pose {
    Pose {
        hip: V(188.0, 334.0),
        chest: V(304.0, 330.0),
        arch: 2.0,
        head: V(374.0, 226.0),
        head_tilt: 0.0,
        ears: 0.0,
        eyes: Eyes::Open,
        mouth: Mouth::Smile,
        hind: paw(168.0, GROUND, 0.0),
        far_hind: paw(222.0, GROUND - 8.0, 0.0),
        fore: paw(300.0, GROUND, 0.0),
        far_fore: paw(350.0, GROUND - 8.0, 0.0),
        tail: [
            V(146.0, 306.0),
            V(88.0, 270.0),
            V(80.0, 190.0),
            V(116.0, 126.0),
            V(70.0, 104.0),
        ],
        curled: false,
    }
}

/// A foot going round: steadily back along the ground, then up and forward.
fn stride(centre: f32, ground: f32, turn: f32) -> Paw {
    let turn = turn.rem_euclid(1.0);
    const REACH: f32 = 74.0;
    const ON_GROUND: f32 = 0.42;
    if turn < ON_GROUND {
        let part = turn / ON_GROUND;
        paw(centre + REACH * (1.0 - 2.0 * part), ground, 0.0)
    } else {
        let part = (turn - ON_GROUND) / (1.0 - ON_GROUND);
        let forward = (1.0 - (part * TAU / 2.0).cos()) / 2.0;
        let lift = (part * TAU / 2.0).sin();
        let tilt = 62.0 * (part * TAU / 2.0).sin() * (1.0 - part) * 1.4 - 18.0 * part * lift;
        paw(
            centre + REACH * (2.0 * forward - 1.0),
            ground - 58.0 * lift,
            tilt,
        )
    }
}

fn run() -> Vec<Pose> {
    (0..8)
        .map(|i| {
            let turn = i as f32 / 8.0;
            let wave = |late: f32| ((turn - late) * TAU).sin();
            // The back closes as the hind feet come forward, then opens.
            let gather = wave(0.62);
            let bob = -9.0 * ((turn - 0.1) * TAU).cos();
            let mut pose = standing();
            pose.hip = V(178.0 + 9.0 * gather, 326.0 + bob + 7.0 * gather);
            pose.chest = V(312.0 - 7.0 * gather, 322.0 + bob - 7.0 * gather);
            pose.arch = 4.0 + 11.0 * gather;
            pose.head = V(388.0, 224.0 + bob * 0.8 - 4.0 * gather);
            pose.head_tilt = 2.0 + 3.0 * wave(0.7);
            pose.ears = 14.0 + 5.0 * wave(0.8);
            pose.hind = stride(174.0, GROUND, turn);
            pose.far_hind = stride(208.0, GROUND - 8.0, turn - 0.12);
            pose.fore = stride(310.0, GROUND, turn - 0.5);
            pose.far_fore = stride(342.0, GROUND - 8.0, turn - 0.62);
            let root = pose.hip + V(-44.0, -22.0);
            pose.tail = [
                root,
                root + V(-44.0, -22.0 + 8.0 * wave(0.1)),
                V(76.0, 214.0 + 13.0 * wave(0.25)),
                V(94.0, 146.0 + 13.0 * wave(0.4)),
                V(44.0, 112.0 + 18.0 * wave(0.5)),
            ];
            pose
        })
        .collect()
}

/// Push off, stretch upwards, then tuck at the top.
fn jump() -> Vec<Pose> {
    let mut push = standing();
    push.hip = V(176.0, 336.0);
    push.chest = V(300.0, 292.0);
    push.head = V(376.0, 196.0);
    push.head_tilt = -12.0;
    push.ears = 16.0;
    push.hind = paw(132.0, GROUND - 2.0, 24.0);
    push.far_hind = paw(170.0, GROUND - 8.0, 20.0);
    push.fore = paw(356.0, 366.0, 12.0);
    push.far_fore = paw(394.0, 344.0, 4.0);
    push.tail = [
        V(132.0, 322.0),
        V(84.0, 320.0),
        V(50.0, 270.0),
        V(72.0, 208.0),
        V(34.0, 176.0),
    ];

    let mut stretch = push.clone();
    stretch.hip = V(180.0, 322.0);
    stretch.chest = V(304.0, 282.0);
    stretch.head = V(382.0, 190.0);
    stretch.hind = paw(98.0, 412.0, 58.0);
    stretch.far_hind = paw(132.0, 420.0, 56.0);
    stretch.fore = paw(384.0, 336.0, -14.0);
    stretch.far_fore = paw(416.0, 312.0, -20.0);
    stretch.tail = [
        V(136.0, 312.0),
        V(86.0, 330.0),
        V(44.0, 300.0),
        V(48.0, 234.0),
        V(24.0, 196.0),
    ];

    let mut tuck = standing();
    tuck.hip = V(186.0, 312.0);
    tuck.chest = V(302.0, 304.0);
    tuck.arch = 12.0;
    tuck.head = V(378.0, 206.0);
    tuck.head_tilt = -3.0;
    tuck.ears = 6.0;
    tuck.hind = paw(204.0, 404.0, 24.0);
    tuck.far_hind = paw(240.0, 394.0, 20.0);
    tuck.fore = paw(346.0, 384.0, 34.0);
    tuck.far_fore = paw(380.0, 370.0, 30.0);
    tuck.tail = [
        V(144.0, 290.0),
        V(92.0, 270.0),
        V(62.0, 212.0),
        V(86.0, 146.0),
        V(40.0, 118.0),
    ];
    vec![push, stretch, tuck]
}

/// Reaching for the ground with the tail thrown up.
fn fall() -> Vec<Pose> {
    [0.0, 1.0]
        .map(|sway: f32| {
            let mut pose = standing();
            pose.hip = V(186.0, 296.0);
            pose.chest = V(300.0, 318.0);
            pose.arch = 6.0;
            pose.head = V(380.0, 228.0 + sway * 3.0);
            pose.head_tilt = 9.0;
            pose.ears = -8.0 - sway * 5.0;
            pose.hind = paw(134.0, 384.0 - sway * 5.0, 38.0);
            pose.far_hind = paw(182.0, 392.0 - sway * 4.0, 34.0);
            pose.fore = paw(338.0, 422.0 + sway * 4.0, 16.0);
            pose.far_fore = paw(382.0, 404.0 + sway * 4.0, 8.0);
            pose.tail = [
                V(148.0, 268.0),
                V(112.0, 226.0),
                V(98.0 - sway * 8.0, 158.0),
                V(128.0 - sway * 8.0, 98.0),
                V(86.0 - sway * 14.0, 64.0),
            ];
            pose
        })
        .to_vec()
}

/// Sinking into the landing, then coming up again.
fn land() -> Vec<Pose> {
    let mut low = standing();
    low.hip = V(178.0, 364.0);
    low.chest = V(306.0, 370.0);
    low.arch = -4.0;
    low.head = V(386.0, 284.0);
    low.head_tilt = 7.0;
    low.ears = 22.0;
    low.eyes = Eyes::Half;
    low.hind = paw(146.0, GROUND, 0.0);
    low.far_hind = paw(204.0, GROUND - 8.0, 0.0);
    low.fore = paw(336.0, GROUND, 0.0);
    low.far_fore = paw(386.0, GROUND - 8.0, 0.0);
    low.tail = [
        V(136.0, 344.0),
        V(86.0, 330.0),
        V(62.0, 262.0),
        V(92.0, 198.0),
        V(48.0, 170.0),
    ];
    let mut up = standing();
    up.hip.1 += 10.0;
    up.chest.1 += 12.0;
    up.head = V(380.0, 244.0);
    up.head_tilt = 3.0;
    up.ears = 10.0;
    vec![low, up]
}

/// A comic bump: eyes squeezed shut, legs everywhere.
fn bump() -> Vec<Pose> {
    [0.0, 1.0]
        .map(|shake: f32| {
            let mut pose = standing();
            pose.hip = V(192.0, 318.0);
            pose.chest = V(300.0, 300.0);
            pose.arch = 18.0;
            pose.head = V(364.0 - shake * 6.0, 206.0);
            pose.head_tilt = -14.0 + shake * 6.0;
            pose.ears = 34.0;
            pose.eyes = Eyes::Ouch;
            pose.mouth = Mouth::Ouch;
            pose.hind = paw(136.0 - shake * 6.0, 412.0, 26.0);
            pose.far_hind = paw(232.0 + shake * 4.0, 416.0, -16.0);
            pose.fore = paw(370.0 + shake * 6.0, 372.0, -26.0);
            pose.far_fore = paw(410.0, 334.0 - shake * 6.0, -34.0);
            pose.tail = [
                V(150.0, 296.0),
                V(98.0, 280.0),
                V(72.0, 210.0),
                V(62.0 + shake * 14.0, 142.0),
                V(72.0 + shake * 24.0, 70.0),
            ];
            pose
        })
        .to_vec()
}

/// Waiting: breathing, a swish of the tail and a blink.
fn idle() -> Vec<Pose> {
    (0..8)
        .map(|i| {
            let wave = |late: f32| ((i as f32 / 8.0 - late) * TAU).sin();
            let mut pose = standing();
            let breath = 2.5 * wave(0.0);
            pose.chest.1 += breath;
            pose.head.1 += breath * 1.4;
            pose.tail[2].0 += 7.0 * wave(0.1);
            pose.tail[3].0 += 13.0 * wave(0.2);
            pose.tail[4].0 += 20.0 * wave(0.3);
            pose.eyes = match i {
                5 | 7 => Eyes::Half,
                6 => Eyes::Closed,
                _ => Eyes::Open,
            };
            pose
        })
        .collect()
}

/// Asleep with the tail around the front, for the end of a game.
fn nap() -> Vec<Pose> {
    (0..4)
        .map(|i| {
            let breath = 3.0 * (i as f32 / 4.0 * TAU).sin();
            let mut pose = standing();
            pose.hip = V(182.0, 384.0 - breath);
            pose.chest = V(300.0, 392.0 - breath * 0.6);
            pose.arch = 14.0 + breath;
            pose.head = V(362.0, 344.0 - breath * 0.5);
            pose.head_tilt = 8.0;
            pose.ears = 10.0;
            pose.eyes = Eyes::Closed;
            pose.mouth = Mouth::Closed;
            pose.hind = paw(206.0, GROUND, 0.0);
            pose.far_hind = paw(232.0, GROUND - 4.0, 0.0);
            pose.fore = paw(350.0, GROUND, 0.0);
            pose.far_fore = paw(400.0, GROUND - 4.0, 0.0);
            pose.tail = [
                V(128.0, 376.0),
                V(86.0, 408.0),
                V(142.0, 424.0),
                V(222.0, 418.0),
                V(292.0, 432.0),
            ];
            pose.curled = true;
            pose
        })
        .collect()
}

pub fn all() -> Vec<Vec<Pose>> {
    vec![run(), jump(), fall(), land(), bump(), idle(), nap()]
}
