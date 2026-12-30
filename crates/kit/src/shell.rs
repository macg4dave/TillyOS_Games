//! Runs a game, with the parts that all of them share.

use crate::cast::{Actor, Trophy};
use crate::demo::{Demo, Run};
use crate::input::{self, Action, Keys, pressed};
use crate::mode::Mode;
use crate::pace::{Beat, Pace};
use crate::pages::{Next, Stage};
use crate::{Align, Bursts, CatClock, STEP, Saves, Screen, Sound, Sounds, WIDTH, draw, palette};
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::time::Duration;

/// The shared parts, handed to whatever is on screen.
pub struct Kit {
    pub screen: Screen,
    pub sounds: Sounds,
    pub saves: Saves,
    pub bursts: Bursts,
    /// For a lost game.
    pub(crate) nap: Texture2D,
    pub(crate) trophies: Actor<Trophy>,
    pub clock: CatClock,
    /// What the score of this game is saved under.
    pub(crate) playing: String,
    /// Badges just won, shown one after another, and seconds left to show each.
    news: VecDeque<(&'static str, f32)>,
    /// Badges earned so far in this game. Each counts once, or resetting them
    /// during a game would bring them straight back.
    pub(crate) counted: Vec<&'static str>,
    beat: Beat,
    demo: Option<Run>,
    full_screen: bool,
}

pub trait Game {
    /// Reads the controls, once a frame. In a demo the game plays itself.
    fn input(&mut self, kit: &Kit, demo: bool);
    /// Advances by [`STEP`] seconds.
    fn step(&mut self, kit: &mut Kit);
    fn draw(&self, kit: &Kit);
    fn score(&self) -> u32;
    /// For a game with boards: the one being played, from 0, and the score.
    fn reached(&self) -> Option<(usize, u32)>;
    /// Whether the player has now earned the badge with this [`Badge::id`].
    fn earned(&self, badge: &str) -> bool;
    /// How the game ended, once it has.
    fn end(&self) -> Option<End>;
}

#[derive(Clone, Copy)]
pub enum End {
    Lost,
    Won(Trophy),
}

pub struct GameInfo {
    /// Used on the command line and for saved scores, so it never changes.
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    /// With the names of keys as in `{main}`: see `input.rs`.
    pub controls: &'static [&'static str],
    /// What is different in a relaxed game.
    pub relaxed: &'static str,
    pub badges: &'static [Badge],
    /// How many boards the launcher lets the player choose from, if any.
    pub boards: usize,
    /// An Ogg file that plays round and round.
    pub music: &'static [u8],
    pub start: fn(Start) -> Box<dyn Game>,
}

/// Something to aim for besides the score. Relaxed games earn none.
pub struct Badge {
    /// Used for saving, so it never changes.
    pub id: &'static str,
    pub name: &'static str,
    pub how: &'static str,
}

/// How a game begins.
#[derive(Clone, Copy, Default)]
pub struct Start {
    pub seed: u64,
    /// The board to begin at, from 0, and the score carried there.
    pub board: usize,
    pub score: u32,
    pub relaxed: bool,
}

/// Why a game ended.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Launcher,
    Quit,
}

impl Kit {
    pub async fn new(mut saves: Saves, demo: Option<Demo>) -> Result<Kit, macroquad::Error> {
        if demo.is_some() {
            saves.detach();
            // Its window may open while the owner types in another one.
            input::ignore_player();
        }
        // Closing the window ends the frame, so that a score can be saved first.
        prevent_quit();
        // Otherwise Ruby says the same things in the same order every time.
        rand::srand(macroquad::miniquad::date::now() as u64);
        input::set_keys(Keys::load(&saves));
        let muted = demo.is_some() || saves.flag("muted", false);
        Ok(Kit {
            screen: Screen::new(saves.flag(CALM, false))?,
            sounds: Sounds::load(&saves, muted).await?,
            full_screen: saves.flag("full-screen", true),
            saves,
            bursts: Bursts::default(),
            nap: draw::picture(include_bytes!("../../../assets/pictures/nap-time.png")),
            trophies: Actor::load(),
            clock: CatClock::load(),
            playing: String::new(),
            news: VecDeque::new(),
            counted: Vec::new(),
            beat: Beat::default(),
            demo: demo.map(Run::new),
        })
    }

    pub fn full_screen(&self) -> bool {
        self.full_screen
    }

    pub fn toggle_full_screen(&mut self) {
        self.full_screen = !self.full_screen;
        set_fullscreen(self.full_screen);
        self.saves.set_flag("full-screen", self.full_screen);
    }

    /// Whether the player wants nothing but what must move to do so. Then the
    /// screen never shakes, and games leave out what else can make people sick.
    pub fn calm(&self) -> bool {
        self.screen.calm
    }

    pub fn toggle_calm(&mut self) {
        self.screen.calm = !self.screen.calm;
        self.saves.set_flag(CALM, self.screen.calm);
    }

    /// Changes the keys, in every game.
    pub(crate) fn set_keys(&mut self, keys: Keys) {
        input::set_keys(keys);
        keys.save(&mut self.saves);
    }

    pub fn toggle_mute(&mut self) {
        let muted = !self.sounds.muted();
        self.sounds.set_muted(muted);
        self.saves.set_flag("muted", muted);
    }

    /// The best score for the game being played, which may be this one.
    pub fn best(&self, score: u32) -> u32 {
        self.saves.best(&self.playing).max(score)
    }

    pub fn has_badge(&self, info: &GameInfo, badge: &Badge) -> bool {
        self.saves.has_badge(info.id, badge.id)
    }

    /// Gives any badges just earned.
    fn award(&mut self, info: &GameInfo, game: &dyn Game) {
        for badge in newly_earned(info.badges, &mut self.counted, |id| game.earned(id)) {
            if !self.has_badge(info, badge) {
                self.saves.give_badge(info.id, badge.id);
                self.sounds.play(Sound::Power);
                self.news.push_back((badge.name, NEWS));
            }
        }
    }

    /// Takes every badge away, in every game.
    pub fn reset_badges(&mut self) {
        self.saves.forget_badges();
        self.news.clear();
    }

    fn draw_news(&mut self) {
        let Some((name, left)) = self.news.front_mut() else {
            return;
        };
        *left -= get_frame_time();
        let middle = WIDTH / 2.0;
        draw::panel(
            Rect::new(middle - 240.0, 632.0, 480.0, 68.0),
            20.0,
            palette::GOLD,
        );
        let text = format!("Badge: {name}");
        let ink = palette::INK;
        self.screen
            .text(&text, middle, 677.0, 34.0, ink, Align::Centre);
        if *left <= 0.0 {
            self.news.pop_front();
        }
    }

    /// Starts a frame and handles the keys that work everywhere.
    pub fn begin(&mut self) {
        self.sounds.start_music();
        self.screen.begin(get_frame_time());
        if pressed(Action::Mute) {
            self.toggle_mute();
        }
        if pressed(Action::FullScreen) {
            self.toggle_full_screen();
        }
    }

    /// Shows the frame. Returns whether to quit: the window was closed, or a
    /// demo has run its course.
    pub async fn end(&mut self) -> bool {
        self.draw_news();
        self.screen.present();
        let done = self.demo.as_ref().filter(|demo| demo.done());
        if let Some(demo) = done {
            demo.report(&self.screen);
        }
        let done = done.is_some();
        let wait = self.beat.wait(get_time());
        std::thread::sleep(Duration::from_secs_f64(wait));
        next_frame().await;
        if let Some(demo) = &mut self.demo {
            demo.frame(get_frame_time());
        }
        done || is_quit_requested()
    }
}

/// The badges earned since the last look, which `counted` then remembers.
fn newly_earned(
    badges: &'static [Badge],
    counted: &mut Vec<&'static str>,
    earned: impl Fn(&str) -> bool,
) -> Vec<&'static Badge> {
    let new = badges
        .iter()
        .filter(|badge| !counted.contains(&badge.id) && earned(badge.id))
        .collect::<Vec<_>>();
    counted.extend(new.iter().map(|badge| badge.id));
    new
}

/// What calm motion is saved under.
const CALM: &str = "calm-motion";

/// Seconds to show a new badge.
const NEWS: f32 = 3.0;

/// Plays a game until the player leaves it. With a `chosen` board, counted from
/// 0, it begins there at once.
pub async fn play(kit: &mut Kit, info: &GameInfo, chosen: Option<usize>) -> Exit {
    kit.sounds.play_music(info.music).await;
    let demo = kit.demo.is_some();
    let relaxed = !demo && kit.saves.flag("relaxed", false);
    let mut mode = chosen.map_or(Mode::relaxed(relaxed), Mode::Chosen);
    let mut game = mode.start(kit, info, None);
    let begun = demo || chosen.is_some();
    let mut stage = if begun {
        Stage::Playing
    } else {
        Stage::first()
    };
    let mut waiting = 0.0;
    let mut pace = Pace::default();

    loop {
        kit.begin();
        if let Stage::Playing = stage {
            game.input(kit, demo);
            waiting += pace.next(get_frame_time());
            // Half a step of slack keeps rounding from dropping a step.
            while waiting >= STEP * 0.5 {
                waiting -= STEP;
                game.step(kit);
            }
            if let Some(reached) = game.reached().filter(|_| mode.keeps_progress()) {
                kit.saves.reach(&kit.playing, reached);
            }
            if mode.gives_badges() && !demo {
                kit.award(info, &*game);
            }
        }
        game.draw(kit);

        let next = stage.show(kit, info, &*game, &mut mode);
        let closed = kit.end().await;
        // However a game is left, its score counts.
        if closed || matches!(next, Next::Start(_) | Next::Leave) {
            kit.saves.finish(&kit.playing, game.score());
        }
        if closed {
            return Exit::Quit;
        }
        match next {
            Next::Stay => {}
            Next::Show(page) => stage = Stage::open(page),
            Next::Start(reached) => {
                game = mode.start(kit, info, reached);
                stage = Stage::Playing;
            }
            Next::Leave => return Exit::Launcher,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badges_reset_during_a_game_do_not_come_straight_back() {
        const fn badge(id: &'static str) -> Badge {
            Badge {
                id,
                name: "",
                how: "",
            }
        }
        const BADGES: &[Badge] = &[badge("far"), badge("win")];
        let mut counted = Vec::new();
        let mut look = |won: &[&str]| -> Vec<&str> {
            let new = newly_earned(BADGES, &mut counted, |id| won.contains(&id));
            new.iter().map(|badge| badge.id).collect()
        };
        assert_eq!(look(&["far"]), ["far"]);
        // Still true in every later frame, whatever happens to the saves.
        assert!(look(&["far"]).is_empty());
        assert_eq!(look(&["far", "win"]), ["win"]);
    }
}
