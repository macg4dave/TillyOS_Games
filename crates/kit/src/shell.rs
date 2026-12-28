//! Runs a game: timing, pausing, scores and the end screen.

use crate::input::{Action, pressed};
use crate::{
    Align, Bursts, HEIGHT, Menu, STEP, Saves, Screen, Sound, Sounds, WIDTH, draw, palette,
};
use macroquad::prelude::*;
use std::path::PathBuf;

/// Lets a game play itself for a while, for checks and screenshots.
pub struct Demo {
    pub seconds: f32,
    pub shot: Option<PathBuf>,
}

/// The shared parts, handed to whatever is on screen.
pub struct Kit {
    pub screen: Screen,
    pub sounds: Sounds,
    pub saves: Saves,
    pub bursts: Bursts,
    demo: Option<Demo>,
    full_screen: bool,
    frame_times: Vec<f32>,
}

pub trait Game {
    /// Reads the controls, once a frame. In a demo the game plays itself.
    fn input(&mut self, kit: &Kit, demo: bool);
    /// Advances by [`STEP`] seconds.
    fn step(&mut self, kit: &mut Kit);
    fn draw(&self, kit: &Kit);
    fn score(&self) -> u32;
    /// How the game ended, once it has.
    fn end(&self) -> Option<End<'_>>;
}

#[derive(Clone, Copy)]
pub enum End<'a> {
    Lost,
    /// With a picture to celebrate.
    Won(&'a Texture2D),
}

pub struct GameInfo {
    /// Used on the command line and for saved scores, so it never changes.
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub controls: &'static [&'static str],
    pub start: fn(seed: u64) -> Box<dyn Game>,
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
        }
        let muted = demo.is_some() || saves.flag("muted", false);
        Ok(Kit {
            screen: Screen::new()?,
            sounds: Sounds::load(muted).await?,
            full_screen: saves.flag("full-screen", true),
            saves,
            bursts: Bursts::default(),
            demo,
            frame_times: Vec::new(),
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

    pub fn toggle_mute(&mut self) {
        let muted = !self.sounds.muted();
        self.sounds.set_muted(muted);
        self.saves.set_flag("muted", muted);
    }

    /// Starts a frame and handles the keys that work everywhere.
    pub fn begin(&mut self) {
        self.screen.begin(get_frame_time());
        if pressed(Action::Mute) {
            self.toggle_mute();
        }
        if pressed(Action::FullScreen) {
            self.toggle_full_screen();
        }
    }

    /// Shows the frame. Returns whether a demo has now run its course.
    pub async fn end(&mut self) -> bool {
        let done = self
            .demo
            .as_ref()
            .is_some_and(|demo| self.frame_times.iter().sum::<f32>() >= demo.seconds);
        self.screen.present();
        if done {
            self.report();
        }
        next_frame().await;
        if self.demo.is_some() {
            self.frame_times.push(get_frame_time());
        }
        done
    }

    fn report(&mut self) {
        if let Some(shot) = self.demo.as_ref().and_then(|demo| demo.shot.as_ref()) {
            self.screen.picture().export_png(&shot.to_string_lossy());
            println!("Saved {}", shot.display());
        }
        // The first frames include opening the window.
        let mut times = self.frame_times.split_off(self.frame_times.len().min(30));
        times.sort_by(f32::total_cmp);
        if let (Some(slowest), false) = (times.last(), times.is_empty()) {
            let total = times.iter().sum::<f32>();
            let average = total / times.len() as f32;
            let refreshes = (total / REFRESH).round();
            let missed = (refreshes - times.len() as f32).max(0.0);
            let nearly_all = times[times.len() * 99 / 100];
            println!(
                "{} frames at {}x{}: average {:.1} ms, 99% within {:.1} ms, slowest {:.1} ms, \
                 missed {missed} of {refreshes} refreshes",
                times.len(),
                screen_width(),
                screen_height(),
                average * 1000.0,
                nearly_all * 1000.0,
                slowest * 1000.0,
            );
        }
    }
}

/// One refresh of the laptop's screen.
const REFRESH: f32 = 1.0 / 60.0;

/// Decides how far the game moves each frame.
///
/// The measured times jump about (28 ms, then 5 ms) even while the screen shows
/// every frame on time. So the game moves by whole refreshes and carries the
/// difference over, which keeps scrolling even.
struct Pace {
    /// Time that has passed but has not been played yet.
    owed: f32,
    /// Slow average, to notice displays faster than 60 Hz.
    usual: f32,
}

impl Pace {
    fn new() -> Pace {
        Pace {
            owed: 0.0,
            usual: REFRESH,
        }
    }

    /// Seconds to play for a frame that took `frame_time`.
    fn next(&mut self, frame_time: f32) -> f32 {
        // Long stalls slow the game instead of making it jump.
        let frame_time = frame_time.min(0.05);
        self.usual += (frame_time - self.usual) * 0.02;
        if self.usual < 0.015 {
            self.owed = 0.0;
            return frame_time;
        }
        self.owed += frame_time;
        // A quarter of slack, as a missed refresh can measure a little short.
        let refreshes = (self.owed / REFRESH + 0.25).floor().max(1.0);
        // At most one refresh ahead, for a frame that came early.
        self.owed = (self.owed - refreshes * REFRESH).max(-REFRESH);
        refreshes * REFRESH
    }
}

enum Stage {
    Ready,
    Playing,
    Paused(Menu),
    Over(Menu, bool),
}

fn dialog(kit: &Kit, title: &str, line: &str) {
    draw_rectangle(
        -40.0,
        -40.0,
        WIDTH + 80.0,
        HEIGHT + 80.0,
        Color::from_hex(0x211A29).with_alpha(0.55),
    );
    draw::panel(
        Rect::new(390.0, 130.0, 500.0, 460.0),
        32.0,
        palette::LAVENDER,
    );
    let middle = WIDTH / 2.0;
    kit.screen
        .text(title, middle, 210.0, 56.0, WHITE, Align::Centre);
    kit.screen
        .text(line, middle, 264.0, 32.0, palette::PAPER, Align::Centre);
}

/// Plays a game until the player leaves it.
pub async fn play(kit: &mut Kit, info: &GameInfo) -> Exit {
    let menu = || Menu::new(440.0, 330.0, 400.0);
    let start = || (info.start)(macroquad::miniquad::date::now() as u64);
    let demo = kit.demo.is_some();
    let mut game = start();
    let mut stage = if demo { Stage::Playing } else { Stage::Ready };
    let mut waiting = 0.0;
    let mut pace = Pace::new();
    kit.bursts.clear();

    loop {
        kit.begin();
        let mut restart = false;

        if let Stage::Playing = stage {
            game.input(kit, demo);
            waiting += pace.next(get_frame_time());
            // Half a step of slack keeps rounding from dropping a step.
            while waiting >= STEP * 0.5 {
                waiting -= STEP;
                game.step(kit);
            }
        }
        game.draw(kit);

        let next = match &mut stage {
            Stage::Ready => {
                dialog(kit, info.name, info.blurb);
                for (line, y) in info.controls.iter().zip((330..).step_by(46)) {
                    kit.screen
                        .text(line, WIDTH / 2.0, y as f32, 28.0, WHITE, Align::Centre);
                }
                kit.screen.text(
                    "Press Space to start",
                    WIDTH / 2.0,
                    550.0,
                    34.0,
                    palette::GOLD,
                    Align::Centre,
                );
                if pressed(Action::Pause) {
                    return Exit::Launcher;
                }
                (pressed(Action::Main) || pressed(Action::Confirm)).then_some(Stage::Playing)
            }
            Stage::Playing => {
                if let Some(end) = game.end() {
                    let best = kit.saves.finish(info.id, game.score());
                    kit.sounds.play(match end {
                        End::Lost => Sound::Over,
                        End::Won(_) => Sound::Power,
                    });
                    Some(Stage::Over(menu(), best))
                } else {
                    pressed(Action::Pause).then(|| Stage::Paused(menu()))
                }
            }
            Stage::Paused(menu) => {
                dialog(kit, "Paused", &format!("Score {}", game.score()));
                let sound = if kit.sounds.muted() {
                    "Sound: off"
                } else {
                    "Sound: on"
                };
                let picked = menu.show(kit, &["Carry on", "Start again", sound, "Leave game"]);
                match picked {
                    Some(1) => restart = true,
                    Some(2) => kit.toggle_mute(),
                    Some(3) => return Exit::Launcher,
                    _ => {}
                }
                (picked == Some(0) || pressed(Action::Pause)).then_some(Stage::Playing)
            }
            Stage::Over(menu, best) => {
                let line = if *best {
                    format!("New best: {}!", game.score())
                } else {
                    format!("Score {}   Best {}", game.score(), kit.saves.best(info.id))
                };
                if let Some(End::Won(picture)) = game.end() {
                    dialog(kit, "You win", &line);
                    draw::standing(picture, vec2(1085.0, 590.0), 320.0, draw::Pose::default());
                } else {
                    dialog(kit, "Nap time", &line);
                }
                match menu.show(kit, &["Play again", "Leave game"]) {
                    Some(0) => restart = true,
                    Some(_) => return Exit::Launcher,
                    None if pressed(Action::Pause) => return Exit::Launcher,
                    None => {}
                }
                None
            }
        };
        if let Some(next) = next {
            stage = next;
        }
        if restart || !matches!(stage, Stage::Ready) && pressed(Action::Restart) {
            game = start();
            kit.bursts.clear();
            stage = Stage::Playing;
        }
        if kit.end().await {
            return Exit::Quit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn played(times: &[f32]) -> Vec<f32> {
        let mut pace = Pace::new();
        times.iter().map(|time| pace.next(*time)).collect()
    }

    #[test]
    fn uneven_timing_still_moves_evenly() {
        let times = [0.0167, 0.028, 0.005, 0.0167, 0.006, 0.027].repeat(50);
        assert!(played(&times).iter().all(|time| *time == REFRESH));
    }

    #[test]
    fn the_game_keeps_time_at_any_frame_rate() {
        for hertz in [30.0, 45.0, 50.0, 60.0, 75.0, 120.0, 144.0] {
            let times = vec![1.0 / hertz; hertz as usize * 60];
            let minute: f32 = played(&times).iter().sum();
            assert!((minute - 60.0).abs() < 0.5, "{hertz} Hz played {minute} s");
        }
    }
}
