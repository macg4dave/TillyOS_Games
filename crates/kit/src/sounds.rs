//! Every sound and the music, made from notes when the program starts.
//!
//! Each sound comes in several versions with chance in their making, so they
//! differ from one game to the next, and the same one never plays twice running.

use crate::Saves;
use macroquad::audio::{self, PlaySoundParams, load_sound_from_bytes};
use macroquad::rand::RandGenerator;
use std::cell::Cell;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

const RATE: f32 = 44_100.0;
/// How loud the music is at its usual level.
const MUSIC_VOLUME: f32 = 0.35;
/// Levels go from 0, which is off, to this.
pub(crate) const LOUDEST: u32 = 5;
const USUAL_MUSIC: u32 = 3;
/// What the levels are saved as.
const MUSIC: &str = "music";
const EFFECTS: &str = "effects";

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sound {
    Jump,
    AirJump,
    Land,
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
    /// A sleepy purr.
    Over,
    Select,
}

/// How many pitches `Sound::Pick` has.
const PICKS: u8 = 6;

const SINGLE: [Sound; 14] = [
    Sound::Jump,
    Sound::AirJump,
    Sound::Land,
    Sound::Hurt,
    Sound::Fall,
    Sound::Yuck,
    Sound::Clink,
    Sound::Thump,
    Sound::Rustle,
    Sound::Tick,
    Sound::Zap,
    Sound::Power,
    Sound::Over,
    Sound::Select,
];

fn every_sound() -> impl Iterator<Item = Sound> {
    SINGLE.into_iter().chain((0..PICKS).map(Sound::Pick))
}

/// How many versions of a sound to make: more for those heard most.
fn versions(sound: Sound) -> usize {
    match sound {
        Sound::Jump | Sound::Hurt | Sound::Fall => 7,
        Sound::Pick(_) | Sound::Over | Sound::Select => 3,
        _ => 5,
    }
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

/// Makes up one version of a sound.
fn notes(sound: Sound, version: usize, rng: &RandGenerator) -> Vec<Note> {
    let any = |low: f32, high: f32| rng.gen_range(low, high);
    let mew =
        |start: f32, length: f32, [from, peak, to]: [f32; 3], purr: f32, loudness: f32| Note {
            voice: Voice::Mew { peak, purr },
            ..slide(start, length, from, to, loudness)
        };
    let with = |voice: Voice, note: Note| Note { voice, ..note };
    // Makes a whole version a little higher or lower.
    let key = any(0.88, 1.14);
    match sound {
        // A chirp, a rolled "prrp" or a springy boing.
        Sound::Jump => match version % 3 {
            0 => vec![mew(
                0.0,
                any(0.13, 0.19),
                [620.0 * key, 1020.0 * key, 900.0 * key],
                0.0,
                0.42,
            )],
            1 => vec![mew(
                0.0,
                any(0.18, 0.26),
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
        },
        // Two quick chirps, the second one higher.
        Sound::AirJump => {
            let gap = any(0.07, 0.11);
            vec![
                mew(0.0, 0.1, [640.0 * key, 820.0 * key, 800.0 * key], 0.0, 0.36),
                mew(
                    gap,
                    any(0.14, 0.2),
                    [820.0 * key, 1250.0 * key, 1150.0 * key],
                    0.3,
                    0.42,
                ),
            ]
        }
        // Soft paws: pat, or pit-pat.
        Sound::Land => {
            let pat = |start: f32, loudness: f32| {
                with(
                    Voice::Thud(0.35),
                    slide(start, 0.07, 190.0 * key, 95.0 * key, loudness),
                )
            };
            if version.is_multiple_of(2) {
                vec![pat(0.0, 0.3)]
            } else {
                vec![pat(0.0, 0.22), pat(any(0.04, 0.06), 0.26)]
            }
        }
        Sound::Pick(step) => {
            let scale = [12, 14, 16, 19, 21, 24];
            let note = pitch(scale[usize::from(step) % scale.len()]);
            // The tune stays; what plays it changes.
            match version % 3 {
                0 => vec![
                    slide(0.0, 0.08, note, note, 0.25),
                    slide(0.05, 0.16, note * 1.5, note * 1.5, 0.22),
                ],
                1 => vec![with(Voice::Bell, slide(0.0, 0.32, note, note, 0.26))],
                _ => vec![
                    slide(0.0, 0.07, note * 0.6, note * 1.1, 0.28),
                    with(Voice::Bell, slide(0.04, 0.2, note * 2.0, note * 2.0, 0.12)),
                ],
            }
        }
        // "Mew!", "mrow!" or "eek!"
        Sound::Hurt => match version % 3 {
            0 => vec![mew(
                0.0,
                any(0.24, 0.32),
                [760.0 * key, 1080.0 * key, 560.0 * key],
                0.0,
                0.55,
            )],
            1 => vec![mew(
                0.0,
                any(0.3, 0.38),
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
        },
        // "Meeeow" on the way down, sometimes with a whistle.
        Sound::Fall => {
            let length = any(0.5, 0.7);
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
        // A gurgling grumble, a spit, and a wobbly slide as the world turns.
        Sound::Yuck => {
            let length = any(0.3, 0.42);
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
        Sound::Clink => {
            let note = any(1500.0, 2100.0);
            let again = any(0.06, 0.11);
            vec![
                with(Voice::Bell, slide(0.0, 0.35, note, note, 0.3)),
                with(
                    Voice::Bell,
                    slide(again, 0.3, note * any(1.1, 1.3), note * 1.2, 0.2),
                ),
            ]
        }
        // A pile of books: up to three thuds.
        Sound::Thump => (0..=version % 3)
            .map(|i| {
                let i = i as f32;
                let from = any(170.0, 240.0);
                let loudness = 0.5 - i * 0.12;
                with(
                    Voice::Thud(0.4),
                    slide(i * any(0.06, 0.09), 0.16, from, 60.0, loudness),
                )
            })
            .collect(),
        Sound::Rustle => (0..3)
            .map(|i| {
                let start = i as f32 * any(0.05, 0.08);
                with(
                    Voice::Rustle,
                    slide(start, any(0.12, 0.2), any(14.0, 26.0), 20.0, 0.4),
                )
            })
            .collect(),
        Sound::Tick => vec![with(
            Voice::Thud(0.2),
            slide(0.0, 0.06, 1100.0 * key, 700.0 * key, 0.4),
        )],
        // A blown fuse: a crackle over a buzz that dies away.
        Sound::Zap => vec![
            with(Voice::Rustle, slide(0.0, any(0.16, 0.24), 60.0, 30.0, 0.4)),
            with(
                Voice::Thud(0.5),
                slide(0.0, any(0.35, 0.45), 130.0 * key, 55.0 * key, 0.45),
            ),
            slide(0.02, 0.3, 240.0 * key, 70.0 * key, 0.2),
        ],
        // A delighted trill, over a run of bells.
        Sound::Power => {
            let mut notes = vec![mew(
                0.0,
                any(0.5, 0.65),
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
        // A yawn, a purr and a falling lullaby.
        Sound::Over => {
            let mut notes = vec![
                mew(
                    0.0,
                    any(0.7, 0.9),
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
        Sound::Select => vec![slide(0.0, 0.07, 520.0 * key, 640.0 * key, 0.2)],
    }
}

/// Eight gentle bars: a bass note under a broken chord. Returns their length.
fn music() -> (Vec<Note>, f32) {
    const BEAT: f32 = 0.56;
    let chords: [[i32; 4]; 8] = [
        [-24, 0, 4, 11],
        [-27, -3, 4, 7],
        [-19, 0, 5, 9],
        [-17, 2, 5, 11],
        [-24, 0, 7, 11],
        [-20, -1, 4, 7],
        [-19, 0, 4, 9],
        [-17, -1, 5, 9],
    ];
    let mut notes = Vec::new();
    for (bar, [bass, low, middle, high]) in chords.into_iter().enumerate() {
        let start = bar as f32 * BEAT * 4.0;
        for beat in [0.0, 2.5] {
            let note = pitch(bass);
            notes.push(slide(start + beat * BEAT, BEAT * 2.0, note, note, 0.3));
        }
        for (i, step) in [low, middle, high, middle, low, high, middle]
            .iter()
            .enumerate()
        {
            let at = start + (i as f32 + 0.5) * BEAT / 2.0;
            notes.push(slide(at, BEAT * 1.6, pitch(*step), pitch(*step), 0.12));
        }
    }
    (notes, BEAT * 4.0 * chords.len() as f32)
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

/// Mixes notes into samples. A note that runs past the end carries on from the
/// start, so music loops without a gap.
fn mix(notes: &[Note], seconds: f32) -> Vec<f32> {
    let mut samples = vec![0.0; (seconds * RATE).ceil() as usize];
    let total = samples.len().max(1);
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
            samples[(first + i) % total] += sound * note.loudness;
        }
    }
    samples
}

/// One finished version of a sound, as a file.
fn version(sound: Sound, number: usize, rng: &RandGenerator) -> Vec<f32> {
    let notes = notes(sound, number, rng);
    let ends = notes.iter().map(|note| note.start + note.length);
    let seconds = ends.fold(0.0, f32::max);
    // Room at the end, so nothing wraps round to the start.
    mix(&notes, seconds + 0.02)
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let rate = RATE as u32;
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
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

/// The versions of one sound, and which was played last.
struct Bank {
    versions: Vec<audio::Sound>,
    last: Cell<usize>,
}

/// Picks any version but the last one.
fn another(last: usize, count: usize, chance: u32) -> usize {
    if count < 2 {
        return 0;
    }
    (last + 1 + chance as usize % (count - 1)) % count
}

pub struct Sounds {
    banks: HashMap<Sound, Bank>,
    music: audio::Sound,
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
        for sound in every_sound() {
            let mut made = Vec::new();
            for number in 0..versions(sound) {
                made.push(load_sound_from_bytes(&wav(&version(sound, number, &rng))).await?);
            }
            let last = Cell::new(0);
            let versions = made;
            banks.insert(sound, Bank { versions, last });
        }
        let (notes, seconds) = music();
        let music = load_sound_from_bytes(&wav(&mix(&notes, seconds))).await?;
        audio::play_sound(
            &music,
            PlaySoundParams {
                looped: true,
                volume: 0.0,
            },
        );
        let sounds = Sounds {
            banks,
            music,
            music_level: saves.number(MUSIC).unwrap_or(USUAL_MUSIC).min(LOUDEST),
            effects_level: saves.number(EFFECTS).unwrap_or(LOUDEST).min(LOUDEST),
            muted,
            rng,
        };
        sounds.set_music_volume();
        Ok(sounds)
    }

    pub fn play(&self, sound: Sound) {
        let sound = match sound {
            Sound::Pick(step) => Sound::Pick(step.min(PICKS - 1)),
            other => other,
        };
        if let Some(bank) = self.banks.get(&sound).filter(|_| !self.muted) {
            let next = another(bank.last.get(), bank.versions.len(), self.rng.rand());
            bank.last.set(next);
            if let Some(version) = bank.versions.get(next) {
                let volume = self.effects_level as f32 / LOUDEST as f32;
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
        saves.set(MUSIC, music);
        saves.set(EFFECTS, effects);
    }

    fn set_music_volume(&self) {
        let level = if self.muted { 0 } else { self.music_level };
        let volume = MUSIC_VOLUME * level as f32 / USUAL_MUSIC as f32;
        audio::set_sound_volume(&self.music, volume);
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
        let (notes, seconds) = music();
        let loudest = peak(&mix(&notes, seconds));
        assert!((0.1..1.0).contains(&loudest), "music peaks at {loudest}");
        let rng = RandGenerator::new();
        for seed in 0..4 {
            rng.srand(seed);
            for sound in every_sound() {
                for number in 0..versions(sound) {
                    let loudest = peak(&version(sound, number, &rng));
                    assert!(
                        (0.08..0.95).contains(&loudest),
                        "{sound:?} peaks at {loudest}"
                    );
                }
            }
        }
    }

    #[test]
    fn never_the_same_version_twice_running() {
        for count in 2..8 {
            for last in 0..count {
                for chance in 0..50 {
                    let next = another(last, count, chance);
                    assert!(next < count && next != last);
                }
            }
        }
    }

    /// For listening: `cargo test -p kit -- --ignored`, then open the files in
    /// `target/sounds`.
    #[test]
    #[ignore = "writes files to listen to"]
    fn write_sounds_to_files() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/sounds");
        std::fs::create_dir_all(&folder).unwrap();
        let rng = RandGenerator::new();
        for sound in every_sound() {
            for number in 0..versions(sound) {
                let name = format!("{sound:?}-{}.wav", number + 1).replace(['(', ')'], "");
                std::fs::write(folder.join(name), wav(&version(sound, number, &rng))).unwrap();
            }
        }
    }
}
