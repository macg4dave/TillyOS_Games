//! Every sound, made when the program starts from notes and recordings of cats,
//! and the music.
//!
//! Each sound comes in several versions with chance in their making, so they
//! differ from one game to the next, and all are heard before any comes back.
//!
//! A cat who meows at every jump soon grates, so after each cry she rests, and
//! everyday sounds play without her until she is ready again.

use crate::Saves;
use macroquad::audio::{self, PlaySoundParams, load_sound_from_bytes};
use macroquad::rand::RandGenerator;
use macroquad::time::get_time;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

const RATE: f32 = 44_100.0;
/// How loud the music is at its usual level.
const MUSIC_VOLUME: f32 = 0.18;
/// Seconds between unpacking music and starting it. The sound thread copies it
/// first, which can take longer than the sound it has ready, and the opening
/// notes would be lost.
const MUSIC_WAIT: f64 = 0.3;
/// The fewest and most seconds a cat rests her voice after using it.
const REST: [f64; 2] = [8.0, 15.0];
/// Levels go from 0, which is off, to this.
pub(crate) const LOUDEST: u32 = 5;
const USUAL_MUSIC: u32 = 3;
/// What the levels are saved as.
const MUSIC: &str = "music";
const EFFECTS: &str = "effects";

/// What a cat runs along, for the sound of her paws.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ground {
    Wood,
    /// Cushions and covers.
    Soft,
    Stone,
    Metal,
    Card,
    /// The lid of a piano, with the strings humming inside.
    Piano,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sound {
    Jump,
    AirJump,
    Land,
    /// Paws coming down as she runs.
    Step(Ground),
    /// A piano key, any of `KEYS`.
    Key,
    /// A bed or sofa, bouncing.
    Spring,
    /// Something collected. Higher numbers, up to `PICKS`, sound higher.
    Pick(u8),
    /// A cross little mew.
    Hurt,
    /// A long mew, going down.
    Fall,
    /// "Bleurgh!"
    Yuck,
    /// Things she can knock into.
    Clink,
    Thump,
    Rustle,
    /// A clock: tick or tock.
    Tick,
    /// A fuse blowing.
    Zap,
    Power,
    /// A clever shot: a quick run of bells.
    Skill,
    /// A sleepy purr.
    Over,
    Select,
}

/// How many pitches `Sound::Pick` has.
const PICKS: u8 = 6;
/// How many things can play each of them.
const PICK_VOICES: usize = 7;

/// How many piano keys `Sound::Key` can play: two octaves around middle C.
const KEYS: usize = 24;

const SINGLE: [Sound; 23] = [
    Sound::Jump,
    Sound::AirJump,
    Sound::Land,
    Sound::Step(Ground::Wood),
    Sound::Step(Ground::Soft),
    Sound::Step(Ground::Stone),
    Sound::Step(Ground::Metal),
    Sound::Step(Ground::Card),
    Sound::Step(Ground::Piano),
    Sound::Key,
    Sound::Spring,
    Sound::Hurt,
    Sound::Fall,
    Sound::Yuck,
    Sound::Clink,
    Sound::Thump,
    Sound::Rustle,
    Sound::Tick,
    Sound::Zap,
    Sound::Power,
    Sound::Skill,
    Sound::Over,
    Sound::Select,
];

fn every_sound() -> impl Iterator<Item = Sound> {
    SINGLE.into_iter().chain((0..PICKS).map(Sound::Pick))
}

/// The recordings with these names, from `assets/sounds`. Each is one channel
/// at `RATE`, 16 bits, with nothing but the plain header before the samples.
macro_rules! recordings {
    ($($name:literal)*) => {
        &[$(include_bytes!(concat!("../../../assets/sounds/", $name, ".wav"))),*]
    };
}

/// Real cats that can take the place of the made-up kitten in a sound.
fn recordings(sound: Sound) -> &'static [&'static [u8]] {
    match sound {
        Sound::Jump => recordings!(
            "chirp-1" "chirp-2" "chirp-3" "chirp-4" "chirp-5" "chirp-6" "chirp-7" "chirp-8"
            "trill-2" "trill-4"
        ),
        Sound::AirJump => recordings!(
            "trill-1" "trill-2" "trill-3" "trill-4" "trill-5" "trill-6"
        ),
        Sound::Hurt => recordings!(
            "mew-1" "mew-2" "mew-3" "mew-4" "mew-5" "mew-6" "mew-7" "mew-8"
        ),
        Sound::Fall => recordings!(
            "wail-1" "wail-2" "wail-3" "wail-4" "wail-5" "wail-6" "wail-7"
        ),
        Sound::Yuck => recordings!("grumble-1" "grumble-2"),
        Sound::Power => recordings!(
            "happy-1" "happy-2" "happy-3" "happy-4" "happy-5" "happy-6" "trill-3" "trill-5"
        ),
        Sound::Over => recordings!("purr-1" "purr-2" "purr-3" "purr-4"),
        _ => &[],
    }
}

/// How many times each recording is used, each at its own pitch.
const TAKES: usize = 2;
/// How loud recordings are beside the made-up sounds.
const RECORDED: f32 = 0.7;

/// How many versions of a sound to make up from notes alone.
fn made_up(sound: Sound) -> usize {
    match sound {
        Sound::Pick(_) => PICK_VOICES,
        Sound::Select => 3,
        Sound::Key => KEYS,
        _ if !recordings(sound).is_empty() => 3,
        _ => 5,
    }
}

fn versions(sound: Sound) -> usize {
    made_up(sound) + recordings(sound).len() * TAKES
}

#[derive(Clone, Copy)]
enum Voice {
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
struct Note {
    start: f32,
    length: f32,
    from: f32,
    to: f32,
    loudness: f32,
    voice: Voice,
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
fn notes(sound: Sound, version: usize, rng: &RandGenerator) -> Vec<Note> {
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

/// The throat and mouth of a kitten: how loud each overtone of the voice is.
/// `open` is how wide the mouth is, from 0 to 1, which turns "m" into "ow".
fn mouth(pitch: f32, open: f32) -> [f32; 9] {
    let near = |tone: f32, middle: f32, width: f32| (-((tone - middle) / width).powi(2)).exp();
    let mut overtones = [0.0; 9];
    for (i, loudness) in overtones.iter_mut().enumerate() {
        let number = i as f32 + 1.0;
        let tone = pitch * number;
        let shape = near(tone, 750.0 + 850.0 * open, 480.0) * (0.45 + 0.55 * open)
            + near(tone, 2300.0 + 700.0 * open, 650.0) * 0.5 * open;
        // The deepest tone always comes through, for softness.
        let base = if i == 0 { 0.55 } else { 0.0 };
        *loudness = (base + shape) / number.sqrt();
    }
    let all: f32 = overtones.iter().sum();
    overtones.map(|loudness| loudness / all.max(1.0))
}

/// Mixes notes into samples. There must be room for them all.
fn mix(notes: &[Note], seconds: f32) -> Vec<f32> {
    let mut samples = vec![0.0; (seconds * RATE).ceil() as usize];
    let mut hiss = 0x2545_F491_u32;
    for note in notes {
        let first = (note.start * RATE) as usize;
        let count = (note.length * RATE) as usize;
        let (mut turn, mut last) = (0.0_f32, 0.0);
        let mut overtones = [0.0; 9];
        for i in 0..count {
            let part = i as f32 / count as f32;
            let time = i as f32 / RATE;
            let mut tone = note.from + (note.to - note.from) * part;
            if let Voice::Mew { peak, .. } = note.voice {
                // Up to the peak a third of the way in, then away again.
                let bend = |from: f32, to: f32, part: f32| {
                    from + (to - from) * (1.0 - (part * PI).cos()) / 2.0
                };
                tone = if part < 0.33 {
                    bend(note.from, peak, part / 0.33)
                } else {
                    bend(peak, note.to, (part - 0.33) / 0.67)
                };
                tone *= 1.0 + 0.012 * (time * 6.5 * TAU).sin();
                if i % 64 == 0 {
                    overtones = mouth(tone, (part.powf(0.7) * PI).sin());
                }
            }
            turn = (turn + tone / RATE).fract();
            let wave = |times: f32| (turn * times * TAU).sin();
            // xorshift: plenty for hiss.
            hiss ^= hiss << 13;
            hiss ^= hiss >> 17;
            hiss ^= hiss << 5;
            let noise = hiss as f32 / u32::MAX as f32 * 2.0 - 1.0;

            let attack = (i as f32 / 200.0).min(1.0);
            let fade = attack * (1.0 - part) * (1.0 - part);
            let sound = match note.voice {
                Voice::Tone => (wave(1.0) + 0.3 * wave(2.0)) * fade,
                Voice::Thud(share) => (wave(1.0) * (1.0 - share) + noise * share) * fade,
                Voice::Bell => {
                    // The overtones of struck china die away first.
                    let ring = |times: f32, dying: f32| {
                        (time * note.from * times * TAU).sin() * (-part * dying).exp()
                    };
                    (ring(1.0, 3.0) + 0.45 * ring(2.76, 6.0) + 0.2 * ring(5.4, 10.0)) * fade.sqrt()
                }
                Voice::Rustle => {
                    // Only the fizz of the hiss, in quick flutters.
                    let fizz = (noise - last) * 0.5;
                    last = noise;
                    fizz * (0.4 + 0.6 * (time * tone * TAU).sin().abs()) * fade
                }
                Voice::Mew { purr, .. } => {
                    let voice: f32 = overtones
                        .iter()
                        .zip(1_u8..)
                        .map(|(loudness, number)| loudness * wave(f32::from(number)))
                        .sum();
                    let flutter = 1.0 - purr * 0.5 * (1.0 + (time * 26.0 * TAU).sin());
                    let shape = (time / 0.025).min(1.0) * ((1.0 - part) / 0.4).min(1.0);
                    (voice + noise * 0.02) * flutter * shape
                }
            };
            samples[first + i] += sound * note.loudness;
        }
    }
    samples
}

/// How many versions there are of a sound without the cat.
const QUIET: usize = 5;

/// An everyday sound as it is while the cat rests her voice. The others are
/// rare or bad news, so she always cries out, and they have no notes here.
fn quiet(sound: Sound, version: usize, rng: &RandGenerator) -> Option<Vec<Note>> {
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

/// Every finished version of a sound without the cat, if it has any.
fn quiet_versions(sound: Sound, rng: &RandGenerator) -> impl Iterator<Item = Vec<f32>> {
    (0..QUIET).filter_map(move |number| Some(mix_all(&quiet(sound, number, rng)?)))
}

fn without_cat(mut notes: Vec<Note>) -> Vec<Note> {
    notes.retain(|note| !matches!(note.voice, Voice::Mew { .. }));
    notes
}

/// Mixes notes into samples just long enough for them.
fn mix_all(notes: &[Note]) -> Vec<f32> {
    let ends = notes.iter().map(|note| note.start + note.length);
    // Room at the end for rounding.
    mix(notes, ends.fold(0.0, f32::max) + 0.02)
}

/// One finished version of a sound. After the made-up ones come the recordings,
/// which replace the kitten but keep any bells, whistles or springs around it.
fn version(sound: Sound, number: usize, rng: &RandGenerator) -> Vec<f32> {
    let mut notes = notes(sound, number, rng);
    let recording = number
        .checked_sub(made_up(sound))
        .and_then(|take| recordings(sound).get(take / TAKES));
    if recording.is_some() {
        notes = without_cat(notes);
    }
    let mut samples = mix_all(&notes);
    if let Some(recording) = recording {
        let cat = at_speed(&recorded(recording), rng.gen_range(0.88, 1.16));
        samples.resize(samples.len().max(cat.len()), 0.0);
        for (sample, cat) in samples.iter_mut().zip(cat) {
            *sample += cat * RECORDED;
        }
    }
    samples
}

/// The samples of a file like those from [`wav`].
fn recorded(file: &[u8]) -> Vec<f32> {
    let (samples, _) = file.get(HEADER..).unwrap_or_default().as_chunks();
    samples
        .iter()
        .map(|sample| f32::from(i16::from_le_bytes(*sample)) / f32::from(i16::MAX))
        .collect()
}

/// Plays samples faster and higher, or slower and lower.
fn at_speed(samples: &[f32], speed: f32) -> Vec<f32> {
    let count = (samples.len() as f32 / speed) as usize;
    let at = |index: usize| samples.get(index).copied().unwrap_or_default();
    (0..count)
        .map(|i| {
            let place = i as f32 * speed;
            let index = place as usize;
            at(index) + (at(index + 1) - at(index)) * place.fract()
        })
        .collect()
}

/// Bytes before the samples in a sound file.
const HEADER: usize = 44;

fn wav(samples: &[f32]) -> Vec<u8> {
    let rate = RATE as u32;
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(HEADER + samples.len() * 2);
    file.extend(b"RIFF");
    file.extend((36 + size).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    // Uncompressed, one channel, 16 bits.
    file.extend([1, 0, 1, 0]);
    file.extend(rate.to_le_bytes());
    file.extend((rate * 2).to_le_bytes());
    file.extend([2, 0, 16, 0]);
    file.extend(b"data");
    file.extend(size.to_le_bytes());
    for sample in samples {
        file.extend(((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    file
}

/// Deals out the versions of a sound in any order. All of them are heard before
/// any comes back, and never the same one twice running.
#[derive(Default)]
struct Bag {
    left: Vec<usize>,
    last: Option<usize>,
}

impl Bag {
    fn next(&mut self, count: usize, chance: u32) -> usize {
        if self.left.is_empty() {
            let last = self.last;
            self.left.extend((0..count).filter(|i| Some(*i) != last));
        }
        if self.left.is_empty() {
            return 0;
        }
        let next = self.left.swap_remove(chance as usize % self.left.len());
        self.last = Some(next);
        next
    }
}

/// When the cat may next use her voice for an everyday sound.
#[derive(Default)]
struct Rest {
    until: Cell<f64>,
}

impl Rest {
    /// Whether she is heard now. If so, she then rests for `pause` seconds.
    fn speaks(&self, now: f64, everyday: bool, pause: f64) -> bool {
        let speaks = !everyday || now >= self.until.get();
        if speaks {
            self.until.set(now + pause);
        }
        speaks
    }
}

struct Bank {
    versions: Vec<audio::Sound>,
    bag: RefCell<Bag>,
}

impl Bank {
    async fn load(versions: impl Iterator<Item = Vec<f32>>) -> Result<Bank, macroquad::Error> {
        let mut loaded = Vec::new();
        for samples in versions {
            loaded.push(load_sound_from_bytes(&wav(&samples)).await?);
        }
        Ok(Bank {
            versions: loaded,
            bag: RefCell::default(),
        })
    }
}

pub struct Sounds {
    banks: HashMap<Sound, Bank>,
    /// Everyday sounds without the cat, for while she rests.
    quiet: HashMap<Sound, Bank>,
    rest: Rest,
    music: Option<audio::Sound>,
    /// When to start the music, if it is still waiting.
    music_at: Option<f64>,
    music_level: u32,
    effects_level: u32,
    muted: bool,
    rng: RandGenerator,
}

impl Sounds {
    pub(crate) async fn load(saves: &Saves, muted: bool) -> Result<Sounds, macroquad::Error> {
        let rng = RandGenerator::new();
        rng.srand(macroquad::miniquad::date::now() as u64);
        let mut banks = HashMap::new();
        let mut quiet = HashMap::new();
        for sound in every_sound() {
            let versions = (0..versions(sound)).map(|number| version(sound, number, &rng));
            banks.insert(sound, Bank::load(versions).await?);
            let without: Vec<_> = quiet_versions(sound, &rng).collect();
            if !without.is_empty() {
                quiet.insert(sound, Bank::load(without.into_iter()).await?);
            }
        }
        Ok(Sounds {
            banks,
            quiet,
            rest: Rest::default(),
            music: None,
            music_at: None,
            music_level: saves.number(MUSIC).unwrap_or(USUAL_MUSIC).min(LOUDEST),
            effects_level: saves.number(EFFECTS).unwrap_or(LOUDEST).min(LOUDEST),
            muted,
            rng,
        })
    }

    /// Changes the music to this Ogg file, which goes round and round.
    pub async fn play_music(&mut self, file: &[u8]) {
        // Unpacked music is big, so the last tune makes room for the next.
        self.music = None;
        // Without music, the games still play.
        self.music = load_sound_from_bytes(file).await.ok();
        self.music_at = Some(get_time() + MUSIC_WAIT);
    }

    /// Starts new music once it is ready. Called every frame.
    pub(crate) fn start_music(&mut self) {
        if self.music_at.is_some_and(|start| get_time() >= start) {
            self.music_at = None;
            if let Some(music) = &self.music {
                let volume = self.music_volume();
                let looped = true;
                audio::play_sound(music, PlaySoundParams { looped, volume });
            }
        }
    }

    pub fn play(&self, sound: Sound) {
        let sound = match sound {
            Sound::Pick(step) => Sound::Pick(step.min(PICKS - 1)),
            other => other,
        };
        if self.muted {
            return;
        }
        let quiet = self.quiet.get(&sound);
        let pause = self.rng.gen_range(REST[0], REST[1]);
        let cat =
            !recordings(sound).is_empty() && self.rest.speaks(get_time(), quiet.is_some(), pause);
        let bank = quiet.filter(|_| !cat).or_else(|| self.banks.get(&sound));
        if let Some(bank) = bank {
            let count = bank.versions.len();
            let next = bank.bag.borrow_mut().next(count, self.rng.rand());
            if let Some(version) = bank.versions.get(next) {
                // Cats are not always as loud, either.
                let mood = if cat {
                    self.rng.gen_range(0.7, 1.0)
                } else {
                    1.0
                };
                let volume = mood * self.effects_level as f32 / LOUDEST as f32;
                let looped = false;
                audio::play_sound(version, PlaySoundParams { looped, volume });
            }
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub(crate) fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.set_music_volume();
    }

    pub(crate) fn music_level(&self) -> u32 {
        self.music_level
    }

    pub(crate) fn effects_level(&self) -> u32 {
        self.effects_level
    }

    pub(crate) fn set_levels(&mut self, music: u32, effects: u32, saves: &mut Saves) {
        self.music_level = music;
        self.effects_level = effects;
        self.set_music_volume();
        saves.set_all(&[(MUSIC, music), (EFFECTS, effects)]);
    }

    fn music_volume(&self) -> f32 {
        let level = if self.muted { 0 } else { self.music_level };
        MUSIC_VOLUME * level as f32 / USUAL_MUSIC as f32
    }

    fn set_music_volume(&self) {
        if let Some(music) = &self.music {
            audio::set_sound_volume(music, self.music_volume());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0, |peak, sample| peak.max(sample.abs()))
    }

    #[test]
    fn nothing_is_silent_or_loud_enough_to_distort() {
        let rng = RandGenerator::new();
        for seed in 0..4 {
            rng.srand(seed);
            for sound in every_sound() {
                let versions = (0..versions(sound)).map(|number| version(sound, number, &rng));
                for (number, samples) in versions.chain(quiet_versions(sound, &rng)).enumerate() {
                    let loudest = peak(&samples);
                    assert!(
                        (0.08..0.95).contains(&loudest),
                        "{sound:?} {number} peaks at {loudest}"
                    );
                }
            }
        }
    }

    #[test]
    fn collecting_wool_is_varied_and_never_loud() {
        let rng = RandGenerator::new();
        for step in 0..PICKS {
            let sound = Sound::Pick(step);
            let all: Vec<_> = (0..versions(sound))
                .map(|number| version(sound, number, &rng))
                .collect();
            for (number, samples) in all.iter().enumerate() {
                assert!(peak(samples) < 0.2, "{sound:?} {number}");
                assert!(!all[..number].contains(samples), "{sound:?} {number}");
            }
        }
    }

    #[test]
    fn the_cat_does_not_meow_at_every_jump() {
        let rest = Rest::default();
        // A jump every half second for a minute.
        let meows = (0..120)
            .filter(|jump| rest.speaks(f64::from(*jump) * 0.5, true, REST[0]))
            .count();
        assert_eq!(meows, 8);
    }

    #[test]
    fn the_cat_always_cries_when_hurt_and_then_rests() {
        let rest = Rest::default();
        assert!(rest.speaks(1.0, true, 10.0));
        assert!(rest.speaks(2.0, false, 10.0));
        assert!(!rest.speaks(11.5, true, 10.0));
        assert!(rest.speaks(12.0, true, 10.0));
    }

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

    #[test]
    fn recordings_have_the_plain_header_the_games_expect() {
        for sound in every_sound() {
            for file in recordings(sound) {
                assert_eq!(file[..HEADER], wav(&recorded(file))[..HEADER], "{sound:?}");
            }
        }
    }

    #[test]
    fn every_version_is_heard_before_any_comes_back() {
        let rng = RandGenerator::new();
        for count in 2..30 {
            let mut bag = Bag::default();
            let mut deal = |cards: usize| -> Vec<usize> {
                (0..cards).map(|_| bag.next(count, rng.rand())).collect()
            };
            let mut first = deal(count);
            let mut before = first[count - 1];
            first.sort_unstable();
            assert!(first.into_iter().eq(0..count));
            for next in deal(count * 5) {
                assert!(next < count && next != before);
                before = next;
            }
        }
    }

    /// `target/sounds`.
    #[test]
    #[ignore = "writes files to listen to"]
    fn write_sounds_to_files() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/sounds");
        std::fs::create_dir_all(&folder).unwrap();
        let rng = RandGenerator::new();
        for sound in every_sound() {
            let versions = (0..versions(sound)).map(|number| version(sound, number, &rng));
            for (number, samples) in versions.chain(quiet_versions(sound, &rng)).enumerate() {
                let name = format!("{sound:?}-{}.wav", number + 1).replace(['(', ')'], "");
                std::fs::write(folder.join(name), wav(&samples)).unwrap();
            }
        }
    }
}
