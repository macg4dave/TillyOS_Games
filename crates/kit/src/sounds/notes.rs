//! What each sound is made of: notes, with chance in how they are played.

use super::{Ground, Sound};
use macroquad::rand::RandGenerator;

/// How many things can play each pitch of `Sound::Pick`.
pub const PICK_VOICES: usize = 7;
/// How many piano keys `Sound::Key` can play: two octaves around middle C.
pub const KEYS: usize = 24;

#[derive(Clone, Copy)]
pub enum Voice {
    Tone,
    /// A tone with this share of hiss in it.
    Thud(f32),
    /// Struck glass or china.
    Bell,
    /// Leaves.
    Rustle,
    /// A kitten. The pitch passes through `peak` on its way, and `purr` is how
    /// strongly it flutters, from 0 to 1.
    Mew {
        peak: f32,
        purr: f32,
    },
}

/// One note that slides between two pitches and fades away.
pub struct Note {
    pub start: f32,
    pub length: f32,
    pub from: f32,
    pub to: f32,
    pub loudness: f32,
    pub voice: Voice,
}

const fn slide(start: f32, length: f32, from: f32, to: f32, loudness: f32) -> Note {
    Note {
        start,
        length,
        from,
        to,
        loudness,
        voice: Voice::Tone,
    }
}

/// Semitones above middle C, as a frequency.
fn pitch(semitones: i32) -> f32 {
    261.63 * (semitones as f32 / 12.0).exp2()
}

/// A note with another voice.
fn with(voice: Voice, note: Note) -> Note {
    Note { voice, ..note }
}

/// A kitten's cry. The pitches are where it begins, its peak and where it ends.
fn mew(start: f32, length: f32, [from, peak, to]: [f32; 3], purr: f32, loudness: f32) -> Note {
    with(
        Voice::Mew { peak, purr },
        slide(start, length, from, to, loudness),
    )
}

/// Makes up one version of a sound.
pub fn notes(sound: Sound, version: usize, rng: &RandGenerator) -> Vec<Note> {
    // Makes a whole version a little higher or lower.
    let key = rng.gen_range(0.88, 1.14);
    match sound {
        Sound::Jump => jump(version, key, rng),
        Sound::AirJump => air_jump(key, rng),
        Sound::Land => land(version, key, rng),
        Sound::Step(ground) => step(ground, key, rng),
        Sound::Key => piano_key(version),
        Sound::Spring => spring(key, rng),
        Sound::Pick(step) => pick(step, version),
        Sound::Hurt => hurt(version, key, rng),
        Sound::Fall => fall(version, key, rng),
        Sound::Yuck => yuck(version, key, rng),
        Sound::Clink => clink(rng),
        Sound::Thump => thump(version, rng),
        Sound::Rustle => rustle(rng),
        Sound::Tick => vec![with(
            Voice::Thud(0.2),
            slide(0.0, 0.06, 1100.0 * key, 700.0 * key, 0.4),
        )],
        Sound::Zap => zap(key, rng),
        Sound::Power => power(version, key, rng),
        Sound::Skill => skill(version, rng),
        Sound::Over => over(version, key, rng),
        Sound::Select => vec![slide(0.0, 0.07, 520.0 * key, 640.0 * key, 0.2)],
    }
}

/// A chirp, a rolled "prrp" or a springy boing.
fn jump(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    match version % 3 {
        0 => vec![mew(
            0.0,
            rng.gen_range(0.13, 0.19),
            [620.0 * key, 1020.0 * key, 900.0 * key],
            0.0,
            0.42,
        )],
        1 => vec![mew(
            0.0,
            rng.gen_range(0.18, 0.26),
            [430.0 * key, 640.0 * key, 860.0 * key],
            0.8,
            0.45,
        )],
        _ => vec![
            slide(0.0, 0.16, 300.0 * key, 620.0 * key, 0.26),
            mew(
                0.03,
                0.13,
                [700.0 * key, 960.0 * key, 1050.0 * key],
                0.0,
                0.26,
            ),
        ],
    }
}

/// Two quick chirps, the second one higher.
fn air_jump(key: f32, rng: &RandGenerator) -> Vec<Note> {
    let gap = rng.gen_range(0.07, 0.11);
    vec![
        mew(0.0, 0.1, [640.0 * key, 820.0 * key, 800.0 * key], 0.0, 0.36),
        mew(
            gap,
            rng.gen_range(0.14, 0.2),
            [820.0 * key, 1250.0 * key, 1150.0 * key],
            0.3,
            0.42,
        ),
    ]
}

/// Soft paws: pat, or pit-pat.
fn land(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let pat = |start: f32, loudness: f32| {
        with(
            Voice::Thud(0.35),
            slide(start, 0.07, 190.0 * key, 95.0 * key, loudness),
        )
    };
    if version.is_multiple_of(2) {
        vec![pat(0.0, 0.3)]
    } else {
        vec![pat(0.0, 0.22), pat(rng.gen_range(0.04, 0.06), 0.26)]
    }
}

/// Two paws, one just after the other. Quiet, as they are heard all the time.
fn step(ground: Ground, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let thud = |hiss: f32, length: f32, from: f32, to: f32, loudness: f32| {
        with(
            Voice::Thud(hiss),
            slide(0.0, length, from * key, to * key, loudness),
        )
    };
    let paw = || match ground {
        Ground::Wood => vec![thud(0.3, 0.05, 420.0, 210.0, 0.2)],
        Ground::Soft => vec![thud(0.08, 0.08, 130.0, 60.0, 0.24)],
        // Claws tick on anything hard.
        Ground::Stone => vec![
            thud(0.5, 0.025, 1700.0, 1200.0, 0.16),
            thud(0.2, 0.04, 280.0, 170.0, 0.1),
        ],
        Ground::Metal => vec![
            thud(0.5, 0.03, 900.0, 600.0, 0.1),
            with(
                Voice::Bell,
                slide(0.0, 0.18, 640.0 * key, 640.0 * key, 0.09),
            ),
        ],
        Ground::Card => vec![
            thud(0.5, 0.07, 230.0, 120.0, 0.2),
            with(Voice::Rustle, slide(0.0, 0.08, 40.0, 30.0, 0.2)),
        ],
        Ground::Piano => {
            // Any of these sound well together.
            let strings = [-12, -10, -8, -5, -3];
            let note = pitch(strings[rng.gen_range(0, strings.len() as u32) as usize]);
            vec![
                thud(0.3, 0.05, 330.0, 170.0, 0.16),
                slide(0.0, 0.35, note, note, 0.06),
            ]
        }
    };
    let mut notes = paw();
    let gap = rng.gen_range(0.03, 0.05);
    notes.extend(paw().into_iter().map(|note| Note {
        start: gap,
        loudness: note.loudness * 0.7,
        ..note
    }));
    notes
}

/// A hammer on a string, whose higher tones die away first. Always in tune.
fn piano_key(version: usize) -> Vec<Note> {
    let note = pitch(version as i32 - 12);
    vec![
        with(Voice::Thud(0.3), slide(0.0, 0.04, 330.0, 170.0, 0.12)),
        slide(0.0, 1.0, note, note, 0.24),
        slide(0.0, 0.6, note * 2.0, note * 2.0, 0.08),
        slide(0.0, 0.35, note * 3.0, note * 3.0, 0.05),
    ]
}

/// Something soft gives, then a low boing on the way up.
fn spring(key: f32, rng: &RandGenerator) -> Vec<Note> {
    let low = 130.0 * key;
    vec![
        with(Voice::Thud(0.25), slide(0.0, 0.1, low, 70.0, 0.3)),
        slide(
            0.04,
            rng.gen_range(0.18, 0.26),
            low,
            low * rng.gen_range(1.9, 2.4),
            0.3,
        ),
        slide(0.2, 0.16, low * 2.0, low * 1.5, 0.12),
    ]
}

/// Quiet, as wool comes in long rows.
fn pick(step: u8, version: usize) -> Vec<Note> {
    let scale = [12, 14, 16, 19, 21, 24];
    let note = pitch(scale[usize::from(step) % scale.len()]);
    // The tune stays; what plays it changes.
    match version % PICK_VOICES {
        // Two quick notes.
        0 => vec![
            slide(0.0, 0.08, note, note, 0.13),
            slide(0.05, 0.16, note * 1.5, note * 1.5, 0.11),
        ],
        // A bell.
        1 => vec![with(Voice::Bell, slide(0.0, 0.32, note, note, 0.11))],
        // A swoop into a small bell.
        2 => vec![
            slide(0.0, 0.07, note * 0.6, note * 1.1, 0.14),
            with(Voice::Bell, slide(0.04, 0.2, note * 2.0, note * 2.0, 0.06)),
        ],
        // A plucked string.
        3 => vec![
            slide(0.0, 0.24, note, note, 0.12),
            slide(0.0, 0.06, note * 3.0, note * 3.0, 0.04),
        ],
        // A wooden bar.
        4 => vec![
            with(Voice::Thud(0.04), slide(0.0, 0.14, note, note, 0.15)),
            slide(0.0, 0.03, note * 4.0, note * 4.0, 0.04),
        ],
        // A bubble.
        5 => vec![slide(0.0, 0.09, note * 0.5, note * 1.5, 0.15)],
        // A twinkle: the note, then the one an octave up.
        _ => vec![
            with(Voice::Bell, slide(0.0, 0.14, note, note, 0.09)),
            with(Voice::Bell, slide(0.07, 0.2, note * 2.0, note * 2.0, 0.07)),
        ],
    }
}

/// "Mew!", "mrow!" or "eek!"
fn hurt(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    match version % 3 {
        0 => vec![mew(
            0.0,
            rng.gen_range(0.24, 0.32),
            [760.0 * key, 1080.0 * key, 560.0 * key],
            0.0,
            0.55,
        )],
        1 => vec![mew(
            0.0,
            rng.gen_range(0.3, 0.38),
            [480.0 * key, 820.0 * key, 420.0 * key],
            0.35,
            0.58,
        )],
        _ => vec![
            mew(
                0.0,
                0.11,
                [1000.0 * key, 1350.0 * key, 1200.0 * key],
                0.0,
                0.45,
            ),
            mew(0.13, 0.2, [900.0 * key, 980.0 * key, 600.0 * key], 0.0, 0.5),
        ],
    }
}

/// "Meeeow" on the way down, sometimes with a whistle.
fn fall(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let length = rng.gen_range(0.5, 0.7);
    let mut notes = vec![mew(
        0.0,
        length,
        [820.0 * key, 1120.0 * key, 330.0 * key],
        0.0,
        0.52,
    )];
    if version % 2 == 1 {
        notes.push(slide(0.05, length, 1500.0 * key, 380.0 * key, 0.12));
    }
    notes
}

/// A gurgling grumble, a spit, and a wobbly slide as the world turns.
fn yuck(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let length = rng.gen_range(0.3, 0.42);
    let mut notes = vec![
        mew(
            0.0,
            length,
            [420.0 * key, 560.0 * key, 260.0 * key],
            0.9,
            0.5,
        ),
        with(Voice::Rustle, slide(length, 0.14, 30.0, 30.0, 0.4)),
    ];
    let (from, to) = if version.is_multiple_of(2) {
        (700.0, 180.0)
    } else {
        (200.0, 760.0)
    };
    for i in 0..4 {
        let part = i as f32 / 4.0;
        let note = (from + (to - from) * part) * key;
        notes.push(slide(0.1 + part * 0.45, 0.13, note, note * 0.75, 0.16));
    }
    notes
}

fn clink(rng: &RandGenerator) -> Vec<Note> {
    let note = rng.gen_range(1500.0, 2100.0);
    let again = rng.gen_range(0.06, 0.11);
    vec![
        with(Voice::Bell, slide(0.0, 0.35, note, note, 0.3)),
        with(
            Voice::Bell,
            slide(again, 0.3, note * rng.gen_range(1.1, 1.3), note * 1.2, 0.2),
        ),
    ]
}

/// A pile of books: up to three thuds.
fn thump(version: usize, rng: &RandGenerator) -> Vec<Note> {
    (0..=version % 3)
        .map(|i| {
            let i = i as f32;
            let from = rng.gen_range(170.0, 240.0);
            let loudness = 0.5 - i * 0.12;
            with(
                Voice::Thud(0.4),
                slide(i * rng.gen_range(0.06, 0.09), 0.16, from, 60.0, loudness),
            )
        })
        .collect()
}

fn rustle(rng: &RandGenerator) -> Vec<Note> {
    (0..3)
        .map(|i| {
            let start = i as f32 * rng.gen_range(0.05, 0.08);
            with(
                Voice::Rustle,
                slide(
                    start,
                    rng.gen_range(0.12, 0.2),
                    rng.gen_range(14.0, 26.0),
                    20.0,
                    0.4,
                ),
            )
        })
        .collect()
}

/// A blown fuse: a crackle over a buzz that dies away.
fn zap(key: f32, rng: &RandGenerator) -> Vec<Note> {
    vec![
        with(
            Voice::Rustle,
            slide(0.0, rng.gen_range(0.16, 0.24), 60.0, 30.0, 0.4),
        ),
        with(
            Voice::Thud(0.5),
            slide(
                0.0,
                rng.gen_range(0.35, 0.45),
                130.0 * key,
                55.0 * key,
                0.45,
            ),
        ),
        slide(0.02, 0.3, 240.0 * key, 70.0 * key, 0.2),
    ]
}

/// A delighted trill, over a run of bells.
fn power(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let mut notes = vec![mew(
        0.0,
        rng.gen_range(0.5, 0.65),
        [520.0 * key, 900.0 * key, 1250.0 * key],
        0.9,
        0.42,
    )];
    let runs = [[0, 4, 7, 12, 16], [0, 5, 9, 12, 17], [4, 7, 12, 16, 19]];
    for (i, step) in runs[version % runs.len()].into_iter().enumerate() {
        let note = pitch(step + 12);
        notes.push(with(
            Voice::Bell,
            slide(i as f32 * 0.07, 0.3, note, note, 0.13),
        ));
    }
    notes
}

fn skill(version: usize, rng: &RandGenerator) -> Vec<Note> {
    let runs = [[12, 19, 24], [16, 19, 28], [12, 16, 24]];
    let run = runs[version % runs.len()].into_iter().enumerate();
    run.map(|(i, step)| {
        let note = pitch(step);
        let start = i as f32 * rng.gen_range(0.05, 0.07);
        with(Voice::Bell, slide(start, 0.35, note, note, 0.2))
    })
    .collect()
}

/// A yawn, a purr and a falling lullaby.
fn over(version: usize, key: f32, rng: &RandGenerator) -> Vec<Note> {
    let mut notes = vec![
        mew(
            0.0,
            rng.gen_range(0.7, 0.9),
            [520.0 * key, 760.0 * key, 300.0 * key],
            0.0,
            0.34,
        ),
        mew(0.8, 1.1, [120.0, 135.0, 110.0], 1.0, 0.5),
    ];
    let tunes = [[7, 4, 0, -5], [9, 7, 4, 0], [12, 7, 5, 0]];
    for (i, step) in tunes[version % tunes.len()].into_iter().enumerate() {
        notes.push(slide(i as f32 * 0.24, 0.5, pitch(step), pitch(step), 0.16));
    }
    notes
}

/// An everyday sound as it is while the cat rests her voice. The others are
/// rare or bad news, so she always cries out, and they have no notes here.
pub fn quiet(sound: Sound, version: usize, rng: &RandGenerator) -> Option<Vec<Note>> {
    let key = rng.gen_range(0.88, 1.14);
    match sound {
        Sound::Jump => Some(vec![slide(0.0, 0.16, 300.0 * key, 620.0 * key, 0.26)]),
        Sound::AirJump => Some(vec![
            slide(0.0, 0.1, 420.0 * key, 640.0 * key, 0.2),
            slide(0.08, 0.16, 560.0 * key, 980.0 * key, 0.24),
        ]),
        Sound::Power => Some(without_cat(power(version, key, rng))),
        _ => None,
    }
}

pub fn without_cat(mut notes: Vec<Note>) -> Vec<Note> {
    notes.retain(|note| !matches!(note.voice, Voice::Mew { .. }));
    notes
}

#[cfg(test)]
mod tests {
    use super::super::making::QUIET;
    use super::*;

    #[test]
    fn everyday_sounds_have_no_cat_in_them_while_she_rests() {
        let rng = RandGenerator::new();
        for sound in [Sound::Jump, Sound::AirJump, Sound::Power] {
            for number in 0..QUIET {
                let notes = quiet(sound, number, &rng).unwrap();
                assert!(!notes.is_empty());
                assert!(
                    notes
                        .iter()
                        .all(|note| !matches!(note.voice, Voice::Mew { .. }))
                );
            }
        }
    }
}
