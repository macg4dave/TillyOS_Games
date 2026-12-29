//! TillyOS Game Pack: a launcher and the games it starts.

mod games;
mod launcher;

use games::GAMES;
use kit::{Demo, Exit, GameInfo, Kit, Saves};
use macroquad::window::Conf;
use std::process::ExitCode;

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

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let (mut game, mut seconds, mut shot) = (None, None, None);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" => {
                let value = args.next().and_then(|value| value.parse::<f32>().ok());
                let value = value.filter(|value| *value > 0.0);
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
    Ok(Options { game, demo })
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
    let mut last = None;
    loop {
        let game = match next.take() {
            Some(game) => game,
            None => match launcher::choose(&mut kit, last).await {
                Some(game) => game,
                None => return,
            },
        };
        last = Some(game);
        if kit::play(&mut kit, game).await == Exit::Quit {
            return;
        }
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "--help") {
        println!("{USAGE}\n\nGames:");
        for game in GAMES {
            println!("  {:<14}{}", game.id, game.name);
        }
        return ExitCode::SUCCESS;
    }
    if args.peek().is_some_and(|arg| arg == "--version") {
        println!("tillyos-games {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let options = match options(args) {
        Ok(options) => options,
        Err(problem) => {
            eprintln!("tillyos-games: {problem}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let saves = Saves::open();
    let mut conf = Conf {
        window_title: "TillyOS Game Pack".to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: saves.flag("full-screen", true),
        ..Default::default()
    };
    conf.platform.linux_wm_class = "tillyos-games";
    macroquad::Window::from_config(conf, run(options, saves));
    ExitCode::SUCCESS
}
