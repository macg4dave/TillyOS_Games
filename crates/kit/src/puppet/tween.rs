//! Finds the pose at any moment of an action, between its key poses.

use super::{Action, Pose};

/// The numbers in a pose. A limb that is part of the body has none.
type Numbers = [Option<f32>; 16];
/// From here on, they are where the soles are: across, then up, for each paw.
const SOLES: usize = 8;

fn numbers(pose: &Pose) -> Numbers {
    let sole = |at: Option<(f32, f32)>| [at.map(|at| at.0), at.map(|at| at.1)];
    let [[a, b], [c, d]] = pose.near.map(sole);
    let [[e, f], [g, h]] = pose.far.map(sole);
    let [root, middle, tip] = pose.tail.map(Some);
    let (x, y) = pose.hips;
    let [x, y, lean, arch, nod] = [x, y, pose.lean, pose.arch, pose.nod].map(Some);
    [
        x, y, lean, arch, nod, root, middle, tip, a, b, c, d, e, f, g, h,
    ]
}

/// A pose with other numbers. Its body stays.
fn with(pose: &Pose, all: &Numbers) -> Pose {
    let plain = |at: usize| all[at].unwrap_or_default();
    let sole = |at: usize| all[at].zip(all[at + 1]);
    Pose {
        body: pose.body,
        hips: (plain(0), plain(1)),
        lean: plain(2),
        arch: plain(3),
        nod: plain(4),
        tail: [plain(5), plain(6), plain(7)],
        near: [sole(8), sole(10)],
        far: [sole(12), sole(14)],
    }
}

/// How fast to pass through a key, from the speeds before and after it. It is
/// never so fast as to go past a key and come back, so a paw cannot dip into
/// the ground, and one that moves steadily keeps its speed.
fn passing(before: f32, after: f32) -> f32 {
    if before * after <= 0.0 {
        0.0
    } else {
        2.0 * before * after / (before + after)
    }
}

impl Pose {
    /// Itself blended into another, `share` of the way there. If their bodies
    /// differ, it has the body of the other from the start.
    pub fn towards(&self, other: &Pose, share: f32) -> Pose {
        let from = numbers(self);
        let mut now = numbers(other);
        for (number, from) in now.iter_mut().zip(from) {
            if let (Some(to), Some(from)) = (number.as_mut(), from) {
                *to = from + (*to - from) * share;
            }
        }
        with(other, &now)
    }
}

impl Action {
    /// How many beats it lasts.
    pub fn beats(&self) -> f32 {
        self.keys.iter().map(|(beats, _)| f32::from(*beats)).sum()
    }

    /// The pose this many beats into it. One that does not loop stops in its last
    /// key pose.
    pub fn at(&self, beat: f32) -> Pose {
        let count = self.keys.len();
        let mut left = if self.looping {
            beat.rem_euclid(self.beats())
        } else {
            beat.max(0.0)
        };
        let mut at = 0;
        while at + 1 < count && left >= f32::from(self.keys[at].0) {
            left -= f32::from(self.keys[at].0);
            at += 1;
        }
        let near = |step: isize| {
            let to = at as isize + step;
            let to = if self.looping {
                to.rem_euclid(count as isize)
            } else {
                to.clamp(0, count as isize - 1)
            };
            let (beats, pose) = &self.keys[to as usize];
            (f32::from(*beats), numbers(pose))
        };
        let around = [near(-1), near(0), near(1), near(2)];
        let beats = around[1].0;
        let share = (left / beats).min(1.0);
        let mut now = around[1].1;
        for (place, number) in now.iter_mut().enumerate() {
            let Some(own) = *number else { continue };
            let speed = |from: usize| {
                let ends = around[from].1[place].zip(around[from + 1].1[place]);
                ends.map_or(0.0, |(a, b)| (b - a) / around[from].0)
            };
            let to = around[2].1[place].unwrap_or(own);
            // A paw that stays on the ground keeps to the speed of the ground.
            let down = |key: usize| around[key].1.get(place + 1) == Some(&Some(0.0));
            if place >= SOLES && place % 2 == 0 && down(1) && down(2) {
                *number = Some(own + (to - own) * share);
                continue;
            }
            let start = passing(speed(0), speed(1)) * beats;
            let end = passing(speed(1), speed(2)) * beats;
            let (two, three) = (share * share, share * share * share);
            *number = Some(
                own * (2.0 * three - 3.0 * two + 1.0)
                    + start * (three - 2.0 * two + share)
                    + to * (3.0 * two - 2.0 * three)
                    + end * (three - two),
            );
        }
        with(&self.keys[at].1, &now)
    }
}

#[cfg(test)]
mod tests {
    use super::super::bones::solve;
    use super::super::cats::STAND;
    use super::super::{ALL, Puppet};
    use super::*;

    const fn at(x: f32, y: f32) -> Pose {
        Pose {
            near: [Some((x, y)), Some((-40.0, 0.0))],
            ..STAND
        }
    }

    fn action(looping: bool, stride: f32, keys: &'static [(u8, Pose)]) -> Action {
        Action {
            name: "test",
            looping,
            stride,
            keys,
        }
    }

    fn paw(pose: &Pose) -> (f32, f32) {
        pose.near[0].unwrap()
    }

    /// An action that plays once starts and stops gently, so not at its ends.
    #[test]
    fn a_steady_paw_stays_steady_between_keys_of_different_lengths() {
        const KEYS: &[(u8, Pose)] = &[
            (1, at(40.0, 0.0)),
            (1, at(30.0, 0.0)),
            (3, at(20.0, 0.0)),
            (1, at(-10.0, 0.0)),
            (1, at(-20.0, 0.0)),
        ];
        let steady = action(false, 10.0, KEYS);
        for quarter in 4..=16 {
            let beat = quarter as f32 / 4.0;
            let across = paw(&steady.at(beat)).0;
            assert!((across - (40.0 - beat * 10.0)).abs() < 0.01, "{across}");
        }
    }

    #[test]
    fn nothing_goes_past_a_key_and_back() {
        const KEYS: &[(u8, Pose)] = &[(4, at(0.0, 30.0)), (4, at(0.0, 0.0)), (4, at(0.0, 1.0))];
        let bouncing = action(true, 0.0, KEYS);
        for part in 0..120 {
            let up = paw(&bouncing.at(part as f32 / 10.0)).1;
            assert!((0.0..=30.0).contains(&up));
        }
    }

    #[test]
    fn a_loop_goes_round_and_an_ending_stays() {
        const KEYS: &[(u8, Pose)] = &[(2, at(0.0, 0.0)), (2, at(10.0, 0.0))];
        let round = action(true, 0.0, KEYS);
        assert_eq!(paw(&round.at(1.0)), paw(&round.at(5.0)));
        assert_eq!(paw(&action(false, 0.0, KEYS).at(50.0)).0, 10.0);
    }

    #[test]
    fn a_blend_goes_from_one_pose_to_the_other() {
        let (from, to) = (at(0.0, 0.0), at(10.0, 4.0));
        assert_eq!(paw(&from.towards(&to, 0.0)), (0.0, 0.0));
        assert_eq!(paw(&from.towards(&to, 0.5)), (5.0, 2.0));
        assert_eq!(paw(&from.towards(&to, 1.0)), (10.0, 4.0));
    }

    /// What would look broken in an action.
    fn problems(puppet: &Puppet, action: &Action) -> Vec<String> {
        const PARTS: usize = 4;
        let mut problems = Vec::new();
        let names = ["near front", "near back", "far front", "far back"];
        let soles = |pose: &Pose| [pose.near[0], pose.near[1], pose.far[0], pose.far[1]];
        for part in 0..action.beats() as usize * PARTS {
            let beat = part as f32 / PARTS as f32;
            let (now, next) = (action.at(beat), action.at(beat + 1.0 / PARTS as f32));
            let place = format!("{} {}, beat {beat}", puppet.name, action.name);
            for ((from, to), name) in soles(&now).into_iter().zip(soles(&next)).zip(names) {
                let (Some(from), Some(to)) = (from, to) else {
                    continue;
                };
                if from.1 < -0.01 {
                    problems.push(format!("{place}: the {name} paw is underground"));
                }
                let slide = to.0 - from.0 + action.stride / PARTS as f32;
                if from.1 <= 0.0 && to.1 <= 0.0 && slide.abs() > 0.3 {
                    problems.push(format!("{place}: the {name} paw slides by {slide:.1}"));
                }
            }
            let (_, stretch) = solve(puppet, &now, puppet.parts[0].name);
            if stretch > 1.25 {
                problems.push(format!("{place}: a limb is stretched to {stretch:.2}"));
            }
            if puppet.place(now.body).is_none() {
                problems.push(format!("{place}: there is no body called {}", now.body));
            }
        }
        problems
    }

    #[test]
    fn no_action_has_paws_that_slide_or_sink_or_limbs_that_are_too_long() {
        let all = ALL.into_iter().flat_map(|puppet| {
            let actions = puppet.actions.iter();
            actions.flat_map(|action| problems(puppet, action))
        });
        let all: Vec<_> = all.collect();
        assert!(all.is_empty(), "\n{}", all.join("\n"));
    }

    #[test]
    fn a_sliding_or_sunken_paw_is_noticed() {
        const SLIDING: &[(u8, Pose)] = &[(1, at(10.0, 0.0)), (1, at(0.0, 0.0))];
        const SUNKEN: &[(u8, Pose)] = &[(1, at(10.0, -4.0))];
        for keys in [SLIDING, SUNKEN] {
            assert!(!problems(ALL[0], &action(false, 0.0, keys)).is_empty());
        }
    }
}
