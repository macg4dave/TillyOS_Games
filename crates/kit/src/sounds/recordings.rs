//! Recordings of real cats, and the sound files they and the games' own sounds
//! are kept in.

use super::Sound;
use super::synth::RATE;

/// The recordings with these names, from `assets/sounds`. Each is one channel
/// at `RATE`, 16 bits, with nothing but the plain header before the samples.
macro_rules! recordings {
    ($($name:literal)*) => {
        &[$(include_bytes!(concat!("../../../../assets/sounds/", $name, ".wav"))),*]
    };
}

/// Real cats that can take the place of the made-up kitten in a sound.
pub fn recordings(sound: Sound) -> &'static [&'static [u8]] {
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

/// The samples of a file like those from [`wav`].
pub fn recorded(file: &[u8]) -> Vec<f32> {
    let (samples, _) = file.get(HEADER..).unwrap_or_default().as_chunks();
    samples
        .iter()
        .map(|sample| f32::from(i16::from_le_bytes(*sample)) / f32::from(i16::MAX))
        .collect()
}

/// Plays samples faster and higher, or slower and lower.
pub fn at_speed(samples: &[f32], speed: f32) -> Vec<f32> {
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

pub fn wav(samples: &[f32]) -> Vec<u8> {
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

#[cfg(test)]
mod tests {
    use super::super::every_sound;
    use super::*;

    #[test]
    fn recordings_have_the_plain_header_the_games_expect() {
        for sound in every_sound() {
            for file in recordings(sound) {
                assert_eq!(file[..HEADER], wav(&recorded(file))[..HEADER], "{sound:?}");
            }
        }
    }
}
