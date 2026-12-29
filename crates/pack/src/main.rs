//! TillyOS Game Pack: a launcher and the games it starts.

mod games;
mod launcher;

use games::GAMES;
use kit::{Demo, Exit, GameInfo, Kit, Saves};
use macroquad::window::Conf;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitCode};

/// How much sound PipeWire prepares at a time, for programs that do not say.
const LATENCY: &str = "PIPEWIRE_LATENCY";

const USAGE: &str = "Usage: tillyos-games [GAME] [--demo SECONDS] [--shot FILE.png]

  GAME            start this game instead of the launcher
  --demo SECONDS  let the game play itself, report frame times and quit
  --shot FILE     save a picture when the demo ends
  --help          show this and the list of games
  --version       show the version";

struct Options {
    game: Option<&'static GameInfo>,
    demo: Option<Demo>,
}

enum Request {
    Play(Options),
    Help,
    Version,
}

fn request(mut args: impl Iterator<Item = String>) -> Result<Request, String> {
    let (mut game, mut seconds, mut shot) = (None, None, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => return Ok(Request::Help),
            "--version" => return Ok(Request::Version),
            "--demo" => {
                let value = args.next().and_then(|value| value.parse::<f32>().ok());
                let value = value.filter(|value| *value > 0.0 && value.is_finite());
                seconds = Some(value.ok_or("--demo needs a number of seconds")?);
            }
            "--shot" => shot = Some(args.next().ok_or("--shot needs a file name")?.into()),
            name => {
                let found = GAMES.iter().find(|game| game.id == name);
                game = Some(found.ok_or_else(|| format!("there is no game called {name}"))?);
            }
        }
    }
    if shot.is_some() && seconds.is_none() {
        return Err("--shot needs --demo".to_owned());
    }
    let demo = seconds.map(|seconds| Demo { seconds, shot });
    Ok(Request::Play(Options { game, demo }))
}

async fn run(options: Options, saves: Saves) {
    let mut kit = match Kit::new(saves, options.demo).await {
        Ok(kit) => kit,
        Err(error) => {
            eprintln!("tillyos-games: could not start: {error}");
            std::process::exit(1);
        }
    };
    let mut next = options.game;
    let mut leaving = false;
    loop {
        let (game, board) = match next.take() {
            Some(game) => (game, None),
            None => match launcher::choose(&mut kit, leaving).await {
                Some(choice) => choice,
                None => return,
            },
        };
        leaving = true;
        if kit::play(&mut kit, game, board).await == Exit::Quit {
            return;
        }
    }
}

/// Starts this program again with a setting that stops the sound from popping.
///
/// The sound library does not say how much to prepare at a time. PipeWire then
/// settles for 3 ms, which the laptop often misses. The setting is only read
/// from the environment, which a running program cannot safely change.
fn steady_sound() {
    if std::env::var_os(LATENCY).is_some() {
        return;
    }
    if let Ok(program) = std::env::current_exe() {
        // This only returns if it fails, and then the games still play.
        let _ = Command::new(program)
            .args(std::env::args_os().skip(1))
            .env(LATENCY, "1024/44100")
            .exec();
    }
}

fn main() -> ExitCode {
    let options = match request(std::env::args().skip(1)) {
        Ok(Request::Play(options)) => options,
        Ok(Request::Help) => {
            println!("{USAGE}\n\nGames:");
            for game in GAMES {
                println!("  {:<14}{}", game.id, game.name);
            }
            return ExitCode::SUCCESS;
        }
        Ok(Request::Version) => {
            println!("tillyos-games {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(problem) => {
            eprintln!("tillyos-games: {problem}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    steady_sound();
    let saves = Saves::open();
    let mut conf = Conf {
        window_title: "TillyOS Game Pack".to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: saves.flag("full-screen", true),
        ..Default::default()
    };
    conf.platform.linux_wm_class = "tillyos-games";
    // `kit` times the frames itself.
    conf.platform.swap_interval = Some(0);
    macroquad::Window::from_config(conf, run(options, saves));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_goes_round_without_a_gap() {
        // The sound library fills blocks of this many samples, and leaves a hole
        // in the last one when a tune ends part of the way through it.
        const BLOCK: usize = 4096;
        for tune in GAMES.iter().map(|game| game.music).chain([launcher::MUSIC]) {
            let mut reader = audrey::Reader::new(std::io::Cursor::new(tune)).unwrap();
            let about = reader.description();
            assert_eq!((about.sample_rate(), about.channel_count()), (44_100, 2));
            let samples = reader.samples::<f32>().count() / 2;
            assert!(samples > 0 && samples.is_multiple_of(BLOCK), "{samples}");
        }
    }

    fn ask(line: &str) -> Result<Request, String> {
        request(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn every_game_starts_by_its_name_and_no_name_opens_the_launcher() {
        for game in GAMES {
            let Ok(Request::Play(options)) = ask(game.id) else {
                panic!("{} does not start", game.id);
            };
            assert_eq!(options.game.map(|it| it.id), Some(game.id));
            assert!(options.demo.is_none());
        }
        assert!(matches!(
            ask(""),
            Ok(Request::Play(Options {
                game: None,
                demo: None
            }))
        ));
    }

    #[test]
    fn a_demo_takes_its_seconds_and_picture_in_any_order() {
        for line in [
            "wool-chase --demo 2.5 --shot a.png",
            "--shot a.png --demo 2.5 wool-chase",
        ] {
            let Ok(Request::Play(Options {
                game: Some(_),
                demo: Some(demo),
            })) = ask(line)
            else {
                panic!("not understood: {line}");
            };
            assert_eq!(demo.seconds, 2.5);
            assert_eq!(demo.shot, Some("a.png".into()));
        }
    }

    #[test]
    fn help_and_version_work_after_other_words() {
        assert!(matches!(ask("--help"), Ok(Request::Help)));
        assert!(matches!(ask("wool-chase --help"), Ok(Request::Help)));
        assert!(matches!(ask("--demo 3 --version"), Ok(Request::Version)));
    }

    #[test]
    fn a_demo_that_would_never_end_is_refused() {
        for seconds in ["inf", "nan", "0", "-3", "soon", ""] {
            assert!(ask(&format!("--demo {seconds}")).is_err(), "{seconds}");
        }
    }

    #[test]
    fn mistakes_are_refused() {
        for line in ["chess", "--fast", "--shot a.png", "--demo 3 --shot"] {
            assert!(ask(line).is_err(), "{line}");
        }
    }
}
