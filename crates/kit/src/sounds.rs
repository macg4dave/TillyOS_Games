//! Every sound and the music, made from notes when the program starts.

use macroquad::audio::{self, PlaySoundParams, load_sound_from_bytes};
use std::collections::HashMap;
use std::f32::consts::TAU;

const RATE: f32 = 44_100.0;
const MUSIC_VOLUME: f32 = 0.35;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sound {
    Jump,
    AirJump,
    Land,
    /// Something collected. Higher numbers, up to `PICKS`, sound higher.
    Pick(u8),
    Hurt,
    Smash,
    Power,
    Over,
    Select,
}

/// How many pitches `Sound::Pick` has.
const PICKS: u8 = 6;

/// One note that slides between two pitches and fades away.
struct Note {
    start: f32,
    length: f32,
    from: f32,
    to: f32,
    loudness: f32,
    /// 0 is a clear tone, 1 is hiss.
    noise: f32,
}

const fn slide(start: f32, length: f32, from: f32, to: f32, loudness: f32) -> Note {
    Note {
        start,
        length,
        from,
        to,
        loudness,
        noise: 0.0,
    }
}

const fn thud(length: f32, from: f32, to: f32, loudness: f32) -> Note {
    Note {
        noise: 0.5,
        ..slide(0.0, length, from, to, loudness)
    }
}

/// Semitones above middle C, as a frequency.
fn pitch(semitones: i32) -> f32 {
    261.63 * (semitones as f32 / 12.0).exp2()
}

fn notes(sound: Sound) -> Vec<Note> {
    match sound {
        Sound::Jump => vec![slide(0.0, 0.16, 300.0, 560.0, 0.35)],
        Sound::AirJump => vec![slide(0.0, 0.18, 440.0, 880.0, 0.32)],
        Sound::Land => vec![thud(0.08, 150.0, 80.0, 0.25)],
        Sound::Pick(step) => {
            let scale = [12, 14, 16, 19, 21, 24];
            let note = pitch(scale[usize::from(step) % scale.len()]);
            vec![
                slide(0.0, 0.08, note, note, 0.25),
                slide(0.05, 0.16, note * 1.5, note * 1.5, 0.22),
            ]
        }
        Sound::Hurt => vec![
            slide(0.0, 0.35, 620.0, 170.0, 0.4),
            thud(0.2, 200.0, 90.0, 0.3),
        ],
        Sound::Smash => vec![thud(0.25, 320.0, 60.0, 0.5)],
        Sound::Power => [0, 4, 7, 12, 16]
            .iter()
            .enumerate()
            .map(|(i, step)| slide(i as f32 * 0.07, 0.25, pitch(*step), pitch(*step), 0.25))
            .collect(),
        Sound::Over => [7, 4, 0, -5]
            .iter()
            .enumerate()
            .map(|(i, step)| slide(i as f32 * 0.18, 0.45, pitch(*step), pitch(*step), 0.3))
            .collect(),
        Sound::Select => vec![slide(0.0, 0.07, 520.0, 620.0, 0.2)],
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

/// Mixes notes into samples. A note that runs past the end carries on from the
/// start, so music loops without a gap.
fn mix(notes: &[Note], seconds: f32) -> Vec<f32> {
    let mut samples = vec![0.0; (seconds * RATE) as usize];
    let total = samples.len().max(1);
    let mut hiss = 0x2545_F491_u32;
    for note in notes {
        let first = (note.start * RATE) as usize;
        let count = (note.length * RATE) as usize;
        let mut turn = 0.0_f32;
        for i in 0..count {
            let part = i as f32 / count as f32;
            turn = (turn + (note.from + (note.to - note.from) * part) / RATE).fract();
            let tone = (turn * TAU).sin() + 0.3 * (turn * TAU * 2.0).sin();
            // xorshift: plenty for hiss.
            hiss ^= hiss << 13;
            hiss ^= hiss >> 17;
            hiss ^= hiss << 5;
            let noise = hiss as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let attack = (i as f32 / 200.0).min(1.0);
            let fade = attack * (1.0 - part) * (1.0 - part);
            samples[(first + i) % total] +=
                (tone * (1.0 - note.noise) + noise * note.noise) * fade * note.loudness;
        }
    }
    samples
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

pub struct Sounds {
    effects: HashMap<Sound, audio::Sound>,
    music: audio::Sound,
    muted: bool,
}

impl Sounds {
    pub(crate) async fn load(muted: bool) -> Result<Sounds, macroquad::Error> {
        let mut effects = HashMap::new();
        let single = [
            Sound::Jump,
            Sound::AirJump,
            Sound::Land,
            Sound::Hurt,
            Sound::Smash,
            Sound::Power,
            Sound::Over,
            Sound::Select,
        ];
        for sound in single.into_iter().chain((0..PICKS).map(Sound::Pick)) {
            let notes = notes(sound);
            let seconds = notes
                .iter()
                .map(|note| note.start + note.length)
                .fold(0.0, f32::max);
            let file = wav(&mix(&notes, seconds));
            effects.insert(sound, load_sound_from_bytes(&file).await?);
        }
        let (notes, seconds) = music();
        let music = load_sound_from_bytes(&wav(&mix(&notes, seconds))).await?;
        audio::play_sound(
            &music,
            PlaySoundParams {
                looped: true,
                volume: if muted { 0.0 } else { MUSIC_VOLUME },
            },
        );
        Ok(Sounds {
            effects,
            music,
            muted,
        })
    }

    pub fn play(&self, sound: Sound) {
        let sound = match sound {
            Sound::Pick(step) => Sound::Pick(step.min(PICKS - 1)),
            other => other,
        };
        if let Some(effect) = self.effects.get(&sound).filter(|_| !self.muted) {
            audio::play_sound_once(effect);
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub(crate) fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        let volume = if muted { 0.0 } else { MUSIC_VOLUME };
        audio::set_sound_volume(&self.music, volume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_is_never_loud_enough_to_distort() {
        let (notes, seconds) = music();
        let peak = mix(&notes, seconds)
            .iter()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        assert!((0.1..1.0).contains(&peak), "peak {peak}");
    }
}
