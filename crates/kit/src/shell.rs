//! Runs a game: timing, pausing, scores and the end screen.

use crate::cast::{Actor, Trophy};
use crate::input::{Action, pressed};
use crate::{
    Align, Bursts, HEIGHT, Menu, STEP, Saves, Screen, Settings, Sound, Sounds, WIDTH, draw, palette,
};
use macroquad::prelude::*;
use std::collections::VecDeque;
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
    /// For a lost game.
    nap: Texture2D,
    trophies: Actor<Trophy>,
    /// What the score of this game is saved under.
    playing: String,
    /// Badges just won, shown one after another, and seconds left to show each.
    news: VecDeque<(&'static str, f32)>,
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
    pub controls: &'static [&'static str],
    /// What is different in a relaxed game.
    pub relaxed: &'static str,
    pub badges: &'static [Badge],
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
        }
        // Closing the window ends the frame, so that a score can be saved first.
        prevent_quit();
        // Otherwise Ruby says the same things in the same order every time.
        rand::srand(macroquad::miniquad::date::now() as u64);
        let muted = demo.is_some() || saves.flag("muted", false);
        Ok(Kit {
            screen: Screen::new()?,
            sounds: Sounds::load(&saves, muted).await?,
            full_screen: saves.flag("full-screen", true),
            saves,
            bursts: Bursts::default(),
            // Placeholder: the cats from two pose sheets, until art/todo/nap-time.txt is done.
            nap: draw::picture(include_bytes!("../../../assets/pictures/nap-time.png")),
            trophies: Actor::load(),
            playing: String::new(),
            news: VecDeque::new(),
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

    /// The best score for the game being played, which may be this one.
    pub fn best(&self, score: u32) -> u32 {
        self.saves.best(&self.playing).max(score)
    }

    pub fn has_badge(&self, info: &GameInfo, badge: &Badge) -> bool {
        self.saves.flag(&badge_name(info.id, badge.id), false)
    }

    /// Gives any badges just earned.
    fn award(&mut self, info: &GameInfo, game: &dyn Game) {
        for badge in info.badges {
            if game.earned(badge.id) && !self.has_badge(info, badge) {
                self.saves.set_flag(&badge_name(info.id, badge.id), true);
                self.sounds.play(Sound::Power);
                self.news.push_back((badge.name, NEWS));
            }
        }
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
        let done = self
            .demo
            .as_ref()
            .is_some_and(|demo| self.frame_times.iter().sum::<f32>() >= demo.seconds);
        self.draw_news();
        self.screen.present();
        if done {
            self.report();
        }
        next_frame().await;
        if self.demo.is_some() {
            self.frame_times.push(get_frame_time());
        }
        done || is_quit_requested()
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

/// Seconds to show a new badge.
const NEWS: f32 = 3.0;

fn badge_name(game: &str, badge: &str) -> String {
    format!("badge.{game}.{badge}")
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
    Ready(Menu),
    Playing,
    Paused(Menu),
    Settings(Settings),
    Over(Menu, bool),
}

impl Stage {
    fn open(page: Page) -> Stage {
        match page {
            Page::Playing => Stage::Playing,
            Page::Paused(row) => Stage::Paused(short_menu().on(row)),
            Page::Settings => Stage::Settings(Settings::new(440.0, 330.0, 400.0)),
            Page::Over { best } => Stage::Over(short_menu(), best),
        }
    }
}

/// A stage to open. Unlike the stage itself, it needs no window.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Playing,
    /// With this row selected.
    Paused(usize),
    Settings,
    Over {
        best: bool,
    },
}

/// What a stage wants once it has been shown.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Next {
    Stay,
    Show(Page),
    /// Starts again, from a board and score if there is one to carry on from.
    Start(Option<(usize, u32)>),
    Leave,
}

/// The ways to play a game. Each has its own best score.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Normal,
    /// No rush: see [`GameInfo::relaxed`].
    Relaxed,
    /// The same start for everyone until midnight, Greenwich time.
    Daily,
}

impl Mode {
    fn relaxed(on: bool) -> Mode {
        if on { Mode::Relaxed } else { Mode::Normal }
    }

    /// What its scores and progress are saved under.
    fn name(self, game: &str) -> String {
        match self {
            Mode::Normal => game.to_owned(),
            Mode::Relaxed => format!("{game}.relaxed"),
            Mode::Daily => format!("{game}.daily"),
        }
    }

    /// Whether a board reached can be carried on from another time.
    fn keeps_progress(self) -> bool {
        self != Mode::Daily
    }

    fn gives_badges(self) -> bool {
        self != Mode::Relaxed
    }

    /// Starts a new game, or one from the board `reached`.
    fn start(self, kit: &mut Kit, info: &GameInfo, reached: Option<(usize, u32)>) -> Box<dyn Game> {
        let now = macroquad::miniquad::date::now();
        let today = (now / 86_400.0) as u32;
        kit.playing = self.name(info.id);
        if self == Mode::Daily {
            kit.saves.begin_day(&kit.playing, today);
        }
        kit.bursts.clear();
        let (board, score) = reached.unwrap_or((0, 0));
        (info.start)(Start {
            seed: if self == Mode::Daily {
                u64::from(today)
            } else {
                now as u64
            },
            board,
            score,
            relaxed: self == Mode::Relaxed,
        })
    }
}

/// Darkens the game and draws a panel as far from the top as from the bottom.
fn dialog(kit: &Kit, top: f32, title: &str, line: &str) {
    draw_rectangle(
        -40.0,
        -40.0,
        WIDTH + 80.0,
        HEIGHT + 80.0,
        palette::INK.with_alpha(0.55),
    );
    draw::panel(
        Rect::new(390.0, top, 500.0, HEIGHT - top * 2.0),
        32.0,
        palette::LAVENDER,
    );
    let middle = WIDTH / 2.0;
    kit.screen
        .text(title, middle, top + 80.0, 56.0, WHITE, Align::Centre);
    kit.screen.text(
        line,
        middle,
        top + 134.0,
        32.0,
        palette::PAPER,
        Align::Centre,
    );
}

const TALL: f32 = 40.0;
const SHORT: f32 = 130.0;

/// What can be picked before a game starts.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Choice {
    Continue(usize, u32),
    Play,
    Daily,
    Relaxed,
}

impl Choice {
    /// Every choice, from the top, with the board `reached` if there is one.
    fn all(reached: Option<(usize, u32)>) -> Vec<Choice> {
        reached
            .map(|(board, score)| Choice::Continue(board, score))
            .into_iter()
            .chain([Choice::Play, Choice::Daily, Choice::Relaxed])
            .collect()
    }

    /// The way to play once this is picked, and what comes next.
    fn pick(self, mode: Mode) -> (Mode, Next) {
        match self {
            Choice::Continue(board, score) => (mode, Next::Start(Some((board, score)))),
            Choice::Play => (mode, Next::Start(None)),
            Choice::Daily => (Mode::Daily, Next::Start(None)),
            Choice::Relaxed => (Mode::relaxed(mode != Mode::Relaxed), Next::Stay),
        }
    }
}

fn ready_menu() -> Menu {
    Menu::new(440.0, 374.0, 400.0)
}

fn short_menu() -> Menu {
    Menu::new(440.0, 330.0, 400.0)
}

/// Plays a game until the player leaves it.
pub async fn play(kit: &mut Kit, info: &GameInfo) -> Exit {
    kit.sounds.play_music(info.music).await;
    let demo = kit.demo.is_some();
    let mut mode = Mode::relaxed(!demo && kit.saves.flag("relaxed", false));
    let mut game = mode.start(kit, info, None);
    let mut stage = if demo {
        Stage::Playing
    } else {
        Stage::Ready(ready_menu())
    };
    let mut waiting = 0.0;
    let mut pace = Pace::new();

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

        let next = match &mut stage {
            Stage::Ready(menu) => ready(kit, info, menu, &mut mode),
            Stage::Playing => playing(kit, &*game),
            Stage::Paused(menu) => paused(kit, &*game, menu),
            Stage::Settings(settings) => {
                dialog(kit, SHORT, "Settings", "Left and Right change them");
                if settings.show(kit) {
                    Next::Show(Page::Paused(0))
                } else {
                    Next::Stay
                }
            }
            Stage::Over(menu, best) => over(kit, &*game, menu, *best),
        };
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

/// How to play, and the ways to start.
fn ready(kit: &mut Kit, info: &GameInfo, menu: &mut Menu, mode: &mut Mode) -> Next {
    let relaxed = *mode == Mode::Relaxed;
    let line = if relaxed { info.relaxed } else { info.blurb };
    dialog(kit, TALL, info.name, line);
    for (line, y) in info.controls.iter().zip((222..).step_by(38)) {
        kit.screen
            .text(line, WIDTH / 2.0, y as f32, 26.0, WHITE, Align::Centre);
    }
    let reached = kit.saves.progress(&kit.playing);
    let choices = Choice::all(reached);
    let names: Vec<String> = choices
        .iter()
        .map(|choice| match choice {
            Choice::Continue(board, _) => carry_on(*board),
            Choice::Play if reached.is_some() => "New game".to_owned(),
            Choice::Play => "Play".to_owned(),
            Choice::Daily => "Daily challenge".to_owned(),
            Choice::Relaxed if relaxed => "Relaxed: on".to_owned(),
            Choice::Relaxed => "Relaxed: off".to_owned(),
        })
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let picked = menu.show(kit, &names);
    let Some(choice) = picked.and_then(|index| choices.get(index)) else {
        return if pressed(Action::Pause) {
            Next::Leave
        } else {
            Next::Stay
        };
    };
    let next;
    (*mode, next) = choice.pick(*mode);
    if *choice == Choice::Relaxed {
        kit.saves.set_flag("relaxed", !relaxed);
        kit.playing = mode.name(info.id);
        // The list may have grown or shrunk above this choice.
        let choices = Choice::all(kit.saves.progress(&kit.playing));
        let row = choices.iter().position(|it| it == choice);
        *menu = ready_menu().on(row.unwrap_or(0));
    }
    next
}

/// Saves a finished game. Returns whether it is a new best.
fn record(saves: &mut Saves, playing: &str, end: End, score: u32) -> bool {
    if let End::Won(_) = end {
        saves.forget_progress(playing);
    }
    saves.finish(playing, score)
}

fn playing(kit: &mut Kit, game: &dyn Game) -> Next {
    if let Some(end) = game.end() {
        let best = record(&mut kit.saves, &kit.playing, end, game.score());
        kit.sounds.play(match end {
            End::Lost => Sound::Over,
            End::Won(_) => Sound::Power,
        });
        Next::Show(Page::Over { best })
    } else {
        stopped(pressed(Action::Restart), pressed(Action::Pause))
    }
}

/// What the keys do during a game.
fn stopped(restart: bool, pause: bool) -> Next {
    if restart {
        // One stray key must not throw a good game away.
        Next::Show(Page::Paused(PAUSED_AGAIN))
    } else if pause {
        Next::Show(Page::Paused(0))
    } else {
        Next::Stay
    }
}

const PAUSED: [&str; 4] = ["Carry on", "Start again", "Settings", "Leave game"];
/// The row to start again.
const PAUSED_AGAIN: usize = 1;

fn from_pause(picked: Option<usize>, pause: bool) -> Next {
    match picked {
        Some(0) => Next::Show(Page::Playing),
        Some(PAUSED_AGAIN) => Next::Start(None),
        Some(2) => Next::Show(Page::Settings),
        Some(_) => Next::Leave,
        None if pause => Next::Show(Page::Playing),
        None => Next::Stay,
    }
}

fn paused(kit: &mut Kit, game: &dyn Game, menu: &mut Menu) -> Next {
    dialog(kit, SHORT, "Paused", &format!("Score {}", game.score()));
    from_pause(menu.show(kit, &PAUSED), pressed(Action::Pause))
}

/// What the end screen offers, from the top, and what each choice does.
fn after(reached: Option<(usize, u32)>) -> Vec<(String, Next)> {
    let from = reached.map(|(board, _)| (carry_on(board), Next::Start(reached)));
    from.into_iter()
        .chain([
            ("Play again".to_owned(), Next::Start(None)),
            ("Leave game".to_owned(), Next::Leave),
        ])
        .collect()
}

/// The score, a picture, and another go. `best` is whether it beat the rest.
fn over(kit: &mut Kit, game: &dyn Game, menu: &mut Menu, best: bool) -> Next {
    let line = if best {
        format!("New best: {}!", game.score())
    } else {
        format!("Score {}   Best {}", game.score(), kit.best(0))
    };
    let (feet, wide, still) = (vec2(1085.0, 590.0), 320.0, draw::Bend::default());
    if let Some(End::Won(trophy)) = game.end() {
        dialog(kit, SHORT, "You win", &line);
        kit.trophies.draw(trophy, feet, wide, still);
    } else {
        dialog(kit, SHORT, "Nap time", &line);
        draw::standing(&kit.nap, feet, wide, still);
    }
    let choices = after(kit.saves.progress(&kit.playing));
    let names: Vec<&str> = choices.iter().map(|(name, _)| name.as_str()).collect();
    let picked = menu.show(kit, &names).and_then(|row| choices.get(row));
    match picked {
        Some((_, next)) => *next,
        None if pressed(Action::Restart) => Next::Start(None),
        None if pressed(Action::Pause) => Next::Leave,
        None => Next::Stay,
    }
}

fn carry_on(board: usize) -> String {
    format!("Continue: board {}", board + 1)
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

    #[test]
    fn a_stray_restart_key_asks_first() {
        assert_eq!(stopped(true, false), Next::Show(Page::Paused(PAUSED_AGAIN)));
        assert_eq!(PAUSED[PAUSED_AGAIN], "Start again");
        assert_eq!(stopped(false, true), Next::Show(Page::Paused(0)));
        assert_eq!(stopped(false, false), Next::Stay);
    }

    #[test]
    fn each_choice_on_the_pause_menu_does_what_it_says() {
        let does = [
            ("Carry on", Next::Show(Page::Playing)),
            ("Start again", Next::Start(None)),
            ("Settings", Next::Show(Page::Settings)),
            ("Leave game", Next::Leave),
        ];
        for (row, (name, next)) in does.into_iter().enumerate() {
            assert_eq!((PAUSED[row], from_pause(Some(row), false)), (name, next));
        }
        // The key that paused the game also carries on.
        assert_eq!(from_pause(None, true), Next::Show(Page::Playing));
        assert_eq!(from_pause(None, false), Next::Stay);
    }

    #[test]
    fn the_end_screen_offers_the_board_reached_first() {
        let carry_on = ("Continue: board 4".to_owned(), Next::Start(Some((3, 900))));
        let again = ("Play again".to_owned(), Next::Start(None));
        let leave = ("Leave game".to_owned(), Next::Leave);
        assert_eq!(after(None), [again.clone(), leave.clone()]);
        assert_eq!(after(Some((3, 900))), [carry_on, again, leave]);
    }

    #[test]
    fn each_way_to_start_plays_in_the_right_mode() {
        let all = Choice::all(Some((3, 900)));
        let begin = |choice: Choice, mode| choice.pick(mode);
        for mode in [Mode::Normal, Mode::Relaxed] {
            assert_eq!(begin(all[0], mode), (mode, Next::Start(Some((3, 900)))));
            assert_eq!(begin(all[1], mode), (mode, Next::Start(None)));
            assert_eq!(begin(all[2], mode), (Mode::Daily, Next::Start(None)));
        }
        // Relaxed is a switch, and stays on the same screen.
        assert_eq!(begin(all[3], Mode::Normal), (Mode::Relaxed, Next::Stay));
        assert_eq!(begin(all[3], Mode::Relaxed), (Mode::Normal, Next::Stay));
        // Without a board to carry on from, the rest move up.
        assert_eq!(Choice::all(None), all[1..]);
    }

    #[test]
    fn a_win_leaves_nothing_to_carry_on_from_but_a_loss_does() {
        for (end, left) in [(End::Won(Trophy::Dusty), None), (End::Lost, Some((3, 900)))] {
            let mut saves = Saves::default();
            saves.reach("pop", (3, 900));
            assert!(record(&mut saves, "pop", end, 1200));
            assert!(!record(&mut saves, "pop", end, 1200));
            assert_eq!((saves.best("pop"), saves.progress("pop")), (1200, left));
        }
    }

    #[test]
    fn a_daily_game_keeps_no_progress_and_a_relaxed_one_gives_no_badges() {
        let rules = |mode: Mode| (mode.keeps_progress(), mode.gives_badges());
        assert_eq!(rules(Mode::Normal), (true, true));
        assert_eq!(rules(Mode::Relaxed), (true, false));
        assert_eq!(rules(Mode::Daily), (false, true));
    }

    #[test]
    fn names_in_the_saves_never_change() {
        assert_eq!(Mode::Normal.name("wool-chase"), "wool-chase");
        assert_eq!(Mode::Relaxed.name("wool-chase"), "wool-chase.relaxed");
        assert_eq!(Mode::Daily.name("wool-chase"), "wool-chase.daily");
        assert_eq!(badge_name("wool-chase", "far"), "badge.wool-chase.far");
    }
}
