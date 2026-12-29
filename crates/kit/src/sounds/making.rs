//! Makes every version of every sound, from its notes and the recordings.

use super::notes::{KEYS, PICK_VOICES, notes, quiet, without_cat};
use super::recordings::{at_speed, recorded, recordings, wav};
use super::synth::mix_all;
use super::{Sound, every_sound};
use macroquad::rand::RandGenerator;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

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

/// How many versions there are of a sound without the cat.
pub const QUIET: usize = 5;

/// One version of one sound that is to be made.
#[derive(Clone, Copy)]
struct Job {
    sound: Sound,
    number: usize,
    /// Whether it is for while the cat rests her voice.
    quiet: bool,
    seed: u64,
}

impl Job {
    fn samples(self) -> Option<Vec<f32>> {
        let rng = RandGenerator::new();
        rng.srand(self.seed);
        if self.quiet {
            quiet_version(self.sound, self.number, &rng)
        } else {
            Some(version(self.sound, self.number, &rng))
        }
    }
}

/// The sound files of one sound.
#[derive(Default)]
pub struct Made {
    pub versions: Vec<Vec<u8>>,
    /// Without the cat, for while she rests. Most sounds have none.
    pub quiet: Vec<Vec<u8>>,
}

/// Makes them all, in the order of [`every_sound`]. This takes most of a second,
/// so every core helps, or the player would wait for it each time.
pub fn make_all(rng: &RandGenerator) -> Vec<(Sound, Made)> {
    let mut jobs = Vec::new();
    for sound in every_sound() {
        let loud = (0..versions(sound)).map(|number| (number, false));
        for (number, quiet) in loud.chain((0..QUIET).map(|number| (number, true))) {
            jobs.push(Job {
                sound,
                number,
                quiet,
                seed: u64::from(rng.rand()),
            });
        }
    }

    let next = AtomicUsize::new(0);
    let (send, finished) = mpsc::channel();
    let work = |send: mpsc::Sender<_>| {
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(job) = jobs.get(at) else {
                return;
            };
            if let Some(samples) = job.samples() {
                // It only fails if nobody wants the sounds any more.
                let _ = send.send((at, wav(&samples)));
            }
        }
    };
    thread::scope(|scope| {
        let cores = thread::available_parallelism().map_or(1, usize::from);
        for _ in 1..cores {
            let send = send.clone();
            // This thread does the work of any that cannot start.
            let _ = thread::Builder::new().spawn_scoped(scope, || work(send));
        }
        work(send);
    });
    let mut finished: Vec<_> = finished.into_iter().collect();
    finished.sort_unstable_by_key(|(at, _)| *at);

    let mut all: Vec<_> = every_sound()
        .map(|sound| (sound, Made::default()))
        .collect();
    for (at, file) in finished {
        let job = jobs[at];
        if let Some((_, made)) = all.iter_mut().find(|(sound, _)| *sound == job.sound) {
            if job.quiet {
                made.quiet.push(file);
            } else {
                made.versions.push(file);
            }
        }
    }
    all
}

fn quiet_version(sound: Sound, number: usize, rng: &RandGenerator) -> Option<Vec<f32>> {
    Some(mix_all(&quiet(sound, number, rng)?))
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

#[cfg(test)]
mod tests {
    use super::super::PICKS;
    use super::*;

    fn quiet_versions(sound: Sound, rng: &RandGenerator) -> impl Iterator<Item = Vec<f32>> {
        (0..QUIET).filter_map(move |number| quiet_version(sound, number, rng))
    }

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
    fn every_sound_is_made_whole_whichever_core_makes_it() {
        let make = || {
            let rng = RandGenerator::new();
            rng.srand(3);
            make_all(&rng)
        };
        let (once, again) = (make(), make());
        assert!(once.iter().map(|(sound, _)| *sound).eq(every_sound()));
        for ((sound, made), (_, same)) in once.iter().zip(&again) {
            assert_eq!(made.versions.len(), versions(*sound), "{sound:?}");
            let everyday = matches!(sound, Sound::Jump | Sound::AirJump | Sound::Power);
            assert_eq!(made.quiet.len(), if everyday { QUIET } else { 0 });
            assert!(made.versions == same.versions && made.quiet == same.quiet);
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
