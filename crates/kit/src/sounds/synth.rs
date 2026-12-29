//! Turns notes into samples.

use super::notes::{Note, Voice};
use std::f32::consts::{PI, TAU};

/// Samples in a second.
pub const RATE: f32 = 44_100.0;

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

/// Mixes notes into samples just long enough for them.
pub fn mix_all(notes: &[Note]) -> Vec<f32> {
    let ends = notes.iter().map(|note| note.start + note.length);
    // Room at the end for rounding.
    mix(notes, ends.fold(0.0, f32::max) + 0.02)
}
