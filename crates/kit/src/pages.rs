//! What is shown over a game: how to play, the pause menu and the end screen.

use crate::input::{Action, pressed, with_keys};
use crate::mode::Mode;
use crate::shell::{End, Game};
use crate::{Align, GameInfo, HEIGHT, Kit, Menu, Saves, Settings, Sound, WIDTH, draw, palette};
use macroquad::prelude::*;

pub enum Stage {
    Ready(Menu),
    Playing,
    Paused(Menu),
    Settings(Settings),
    Over(Menu, bool),
}

impl Stage {
    pub fn open(page: Page) -> Stage {
        match page {
            Page::Playing => Stage::Playing,
            Page::Paused(row) => Stage::Paused(short_menu().on(row)),
            Page::Settings => Stage::Settings(Settings::new(440.0, 242.0, 400.0)),
            Page::Over { best } => Stage::Over(short_menu(), best),
        }
    }

    /// The first stage of a game: how to play, and the ways to start.
    pub fn first() -> Stage {
        Stage::Ready(ready_menu())
    }

    /// Draws what goes over the game. Returns what the player wants next.
    pub fn show(
        &mut self,
        kit: &mut Kit,
        info: &GameInfo,
        game: &dyn Game,
        mode: &mut Mode,
    ) -> Next {
        match self {
            Stage::Ready(menu) => ready(kit, info, menu, mode),
            Stage::Playing => playing(kit, game),
            Stage::Paused(menu) => paused(kit, game, menu),
            Stage::Settings(settings) => {
                let [title, line] = settings.heading();
                wide_dialog(kit, TALL, settings.width() + 100.0, title, line);
                from_settings(settings.show(kit))
            }
            Stage::Over(menu, best) => over(kit, game, menu, *best),
        }
    }
}

/// A stage to open. Unlike the stage itself, it needs no window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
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
pub enum Next {
    Stay,
    Show(Page),
    /// Starts again, from a board and score if there is one to carry on from.
    Start(Option<(usize, u32)>),
    Leave,
}

/// Darkens the game and draws a panel as far from the top as from the bottom.
fn dialog(kit: &Kit, top: f32, title: &str, line: &str) {
    wide_dialog(kit, top, 500.0, title, line);
}

fn wide_dialog(kit: &Kit, top: f32, wide: f32, title: &str, line: &str) {
    draw_rectangle(
        -40.0,
        -40.0,
        WIDTH + 80.0,
        HEIGHT + 80.0,
        palette::INK.with_alpha(0.55),
    );
    draw::panel(
        Rect::new((WIDTH - wide) / 2.0, top, wide, HEIGHT - top * 2.0),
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

const TALL: f32 = 90.0;
const SHORT: f32 = 130.0;

/// What can be picked before a game starts.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Choice {
    Continue(usize, u32),
    Play,
    Relaxed,
}

impl Choice {
    /// Every choice, from the top, with the board `reached` if there is one.
    fn all(reached: Option<(usize, u32)>) -> Vec<Choice> {
        reached
            .map(|(board, score)| Choice::Continue(board, score))
            .into_iter()
            .chain([Choice::Play, Choice::Relaxed])
            .collect()
    }

    /// The way to play once this is picked, and what comes next.
    fn pick(self, mode: Mode) -> (Mode, Next) {
        match self {
            Choice::Continue(board, score) => (mode, Next::Start(Some((board, score)))),
            Choice::Play => (mode, Next::Start(None)),
            Choice::Relaxed => (Mode::relaxed(mode != Mode::Relaxed), Next::Stay),
        }
    }
}

fn ready_menu() -> Menu {
    Menu::new(440.0, 412.0, 400.0)
}

fn short_menu() -> Menu {
    Menu::new(440.0, 330.0, 400.0)
}

/// How to play, and the ways to start.
fn ready(kit: &mut Kit, info: &GameInfo, menu: &mut Menu, mode: &mut Mode) -> Next {
    let relaxed = *mode == Mode::Relaxed;
    let line = if relaxed { info.relaxed } else { info.blurb };
    dialog(kit, TALL, info.name, line);
    for (line, y) in info.controls.iter().zip((268..).step_by(38)) {
        let line = with_keys(line);
        kit.screen
            .text(&line, WIDTH / 2.0, y as f32, 26.0, WHITE, Align::Centre);
    }
    let reached = kit.saves.progress(&kit.playing);
    let choices = Choice::all(reached);
    let names: Vec<String> = choices
        .iter()
        .map(|choice| match choice {
            Choice::Continue(board, _) => carry_on(*board),
            Choice::Play if reached.is_some() => "New game".to_owned(),
            Choice::Play => "Play".to_owned(),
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
const PAUSED_SETTINGS: usize = 2;

fn from_pause(picked: Option<usize>, pause: bool) -> Next {
    match picked {
        Some(0) => Next::Show(Page::Playing),
        Some(PAUSED_AGAIN) => Next::Start(None),
        Some(PAUSED_SETTINGS) => Next::Show(Page::Settings),
        Some(_) => Next::Leave,
        None if pause => Next::Show(Page::Playing),
        None => Next::Stay,
    }
}

/// Goes back to where the player was.
fn from_settings(done: bool) -> Next {
    if done {
        Next::Show(Page::Paused(PAUSED_SETTINGS))
    } else {
        Next::Stay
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
    use crate::cast::Trophy;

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
    fn leaving_the_settings_goes_back_to_where_they_were_opened() {
        let opened = from_pause(Some(PAUSED_SETTINGS), false);
        assert_eq!(opened, Next::Show(Page::Settings));
        let back = Next::Show(Page::Paused(PAUSED_SETTINGS));
        assert_eq!(
            (from_settings(true), from_settings(false)),
            (back, Next::Stay)
        );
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
        }
        // Relaxed is a switch, and stays on the same screen.
        assert_eq!(begin(all[2], Mode::Normal), (Mode::Relaxed, Next::Stay));
        assert_eq!(begin(all[2], Mode::Relaxed), (Mode::Normal, Next::Stay));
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
}
