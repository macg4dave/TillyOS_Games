//! Every sound, made when the program starts from notes and recordings of cats,
//! and the music.
//!
//! Each sound comes in several versions with chance in their making, so they
//! differ from one game to the next, and all are heard before any comes back.
//!
//! A cat who meows at every jump soon grates, so after each cry she rests, and
//! everyday sounds play without her until she is ready again.
//!
//! To add a sound, name it in [`Sound`] and `SINGLE`, and write its notes in
//! `notes.rs`.

mod making;
mod notes;
mod recordings;
mod synth;

use crate::Saves;
use macroquad::audio::{self, PlaySoundParams, load_sound_from_bytes};
use macroquad::rand::RandGenerator;
use macroquad::time::get_time;
use recordings::recordings;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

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
    async fn load(files: &[Vec<u8>]) -> Result<Bank, macroquad::Error> {
        let mut versions = Vec::new();
        for file in files {
            versions.push(load_sound_from_bytes(file).await?);
        }
        Ok(Bank {
            versions,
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
        for (sound, made) in making::make_all(&rng) {
            banks.insert(sound, Bank::load(&made.versions).await?);
            if !made.quiet.is_empty() {
                quiet.insert(sound, Bank::load(&made.quiet).await?);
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
}
