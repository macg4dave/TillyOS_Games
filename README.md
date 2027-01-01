# TillyOS Game Pack

Small, friendly 2D games for TillyOS, starring Ruby and her cats Dusty and Patches. They are written in Rust with [macroquad](https://macroquad.rs), and made to run well on a small laptop with only a keyboard and touchpad.

![The launcher, with Ruby and Dusty](crates/pack/linux/screenshots/launcher.png)

## Games

### Dusty's Wool Chase

![Dusty running along a desk towards some wool](crates/pack/linux/screenshots/wool-chase.png)

Run across desks and shelves, grab the wool and jump over whatever is in the way. Bump into something and it goes flying, but it costs a heart and leaves Dusty dizzy and slow for a few seconds. Or do as cats do: dive onto it from above to knock it off on purpose, for points and a bounce. Each one before she lands is worth more. Watch for clockwork mice too, which run away, and are worth three times as much if she pounces. Beds and sofas are bouncy, and the widest gaps take a double jump. Catnip brings on the zoomies, and lemons turn the world upside down. Collect nine lives to win.

| Key | Does |
| --- | --- |
| Space, W, Up or click | Jump. Hold for a higher jump, and press again in the air for a second one |
| S, Down or two-finger tap, held | Dive, and pounce on whatever is below |

### Patches Pop

![Patches aiming at a board of wool](crates/pack/linux/screenshots/patches-pop.png)

Help Patches aim and fire balls of wool to join three or more alike. They pop, and any wool left hanging falls for double points. Pop with every shot to build a streak, and fire again quickly to build a quick-shot bonus. The two add up, to eight times the points at most, but both wear down while you wait to fire, the quick-shot bonus fastest. Bounces off the walls, tight gaps, big drops and bringing the wool back from the line at the last moment earn extra.

All the wool you pop or drop fills the ring of beads beside Patches. When it is full, the next ball is **rainbow wool**, which pops every group it touches, however small. Swap to save it for the right moment, even for the next board. Now and then a firefly crosses the window: hit it on the way to your target for 150 points and another bead.

Watch the cat clock: each time it runs out, a row of black balls comes down and pushes the wool lower. Those rows score nothing, and stay until you have cleared all the other wool. If the wool crosses the stitched line, the game is over. The line wobbles when the wool comes near. Clear thirty-two puzzle boards to win, with more points for each second left on the clock and each shot under par. Each one has a faster clock, from 18 seconds down to 10, and a shorter aiming guide than the last. Outside the window the evening goes on, from sunset to a snowy night.

Some balls are special. A small lesson board brings in each kind, and three boards are puzzles with a short way through for those who look first:

- **Bells**, from board 3, take every ball around them when they pop.
- **Tangled wool**, from board 7, matches nothing until you pop wool beside it twice. A bell cuts straight through.
- **Black balls**, from board 12 and in every new row, never pop, not even beside a bell. They can only drop, so pop the wool that holds them up.
- **Clocks**, from board 16, add five seconds if they fall, but nothing if they pop.
- **Dye**, from board 18, colours all the wool around it when it pops.
- **Two-tone wool**, from board 23, swaps colour after every shot. The small label shows which is next.

Bells and dye do nothing if they fall.

| Touchpad | Key | Does |
| --- | --- | --- |
| Move the pointer | A and D, or Left and Right | Aim |
| Click | Space, W or Up | Fire |
| Two-finger tap | X, S or Down | Swap the ball with the next one |

### Cable Tangle

![Power reaching Ruby's PC, with the lamp and radio on beside the cable](crates/pack/linux/screenshots/cable-tangle.png)

Join the wall socket to Ruby's PC before the cat clock runs out and the power comes on. Turn each tile in your hand, place it, look at which comes next, and work around Dusty and the clutter on the board. A tile you place is sewn down for good, unless you use a patch. Tiles with screws never move, but there is always a way through that uses them as they are.

Each new tile you place adds a second to the clock. Reach the alarm clock with your cable for five more. Neither helps once the power is on.

Once the power is on you can keep building ahead of it, but a gap blows a fuse, and three blown fuses end the game. The longer the cable, the more each tile is worth, with a bonus each time it crosses itself. Running it past the fish earns 100 points each. Points count only when the PC lights up. Clear nine boards to win. Every game has new ones, and each PC lights another bulb along the top while the day outside turns to night.

There is more to a board than the shortest way:

- **Patches**: you start each board with three, and get three more for another go after a blown fuse. Each one removes a tile you have placed, as long as the power has not reached it. The tile is gone for good, and spare patches are not kept for the next board. In a relaxed game they never run out.
- **Gadgets**: run the cable right beside the lamp, the radio or the fan, and it comes on as the power passes. The first on a board earns 20 points, the second 40 and the third 60.
- **Ruby's wishes**: on each board she asks for one thing, such as passing the fish, a cable that crosses itself or finishing early. The board always has room for it. Light the PC that way without blowing a fuse on that board, and she gives you a star. Five stars mend a blown fuse, or wait until one blows. With five stars and no blown fuse, each wish is worth 20 points instead.
- **Dusty**: press her and she hops out of the way, but she picks where. She never sits on the last way through.

| Touchpad | Key | Does |
| --- | --- | --- |
| Move the pointer | W, A, S and D or arrow keys, held to keep going | Pick a square |
| Two-finger tap on an empty square | Q and E, or X on an empty square | Turn the tile in your hand |
| Click | Space or Enter | Place it for good |
| Two-finger tap on a tile you placed | X, on that tile | Use a patch to remove it |
| Click the socket | The same, on the socket | Switch on early, once the cable reaches the PC |
| Click Dusty | The same, on Dusty | Shoo her to another square |

### In every game

| Key | Does |
| --- | --- |
| Escape or P | Pause |
| R | Start again. During a game it asks first |
| M | Mute, or sound back on |
| F or F11 | Full screen on or off |

These tables show the usual keys. To change them, pick **Keys** in the settings: every game uses the same ones, and shows them before it starts. If a key you choose is taken, the two trade places. Arrow keys, Enter, Escape and F11 always work as well.

Each game starts with a choice:

- **Continue** from the furthest board you have reached, in Patches Pop and Cable Tangle. It lasts until you win.
- **Relaxed** stops the cat clock and the quick-shot bonus, and keeps your streak while you think, or in Wool Chase saves your hearts from bumps and falls. It keeps its own best score.

To start Patches Pop on any board, hold Shift as you click it in the launcher, or as you press Enter on it, and type the number. These games have their own best score, and leave your badges and the board to continue from alone.

There are 36 badges to earn, twelve in each game, listed under **Badges** in the launcher. Relaxed games do not count towards them. **Settings**, there and in the pause menu, has separate levels for music and sounds, and can reset your badges. If moving pictures make you feel sick, turn on **Calm motion** there: nothing shakes, and in Wool Chase the walls stand still and lemons no longer turn the world upside down. Your scores and badges count as usual. It asks first, and keeps your scores and progress.

## Build and play

You need [Rust](https://rustup.rs) 1.96 or later. On Debian, sound also needs `libasound2-dev`:

```sh
sudo apt install libasound2-dev
```

Then, from this folder:

```sh
cargo run --release              # the launcher
cargo run --release -- patches-pop  # straight into one game
cargo run --release -- --help    # every option and game
```

Best scores, badges, progress and settings are kept in `~/.local/share/tillyos-games/saves`.

### Install it

On TillyOS:

```sh
sudo apt update
sudo apt install tillyos-games
```

The games then appear in the app menu, and new versions arrive with your other updates. On another arm64 computer with Debian 13, [add the TillyOS archive](https://github.com/macg4dave/TillyOS/blob/main/docs/APPS.md#the-tillyos-apt-archive) first, and the same commands work.

On any other computer with Debian 13, such as most PCs, download the `amd64` package from the [latest release](https://github.com/macg4dave/TillyOS_Games/releases/latest). Then, in the folder it is in:

```sh
sudo apt install ./tillyos-games_*.deb
```

On any other Linux with [Flatpak](https://flatpak.org/setup/), download the `.flatpak` file from the latest release instead: `amd64` for most PCs, or `arm64`. Releases up to 0.9.2 have none. Then:

```sh
flatpak install --user ./tillyos-games_*.flatpak
```

It does not update by itself: download the next one and install that in the same way. It keeps scores of its own, apart from those of the Debian package.

To build the package yourself with [cargo-deb](https://github.com/kornelski/cargo-deb):

```sh
cargo install cargo-deb --locked
cargo deb -p tillyos-games --locked
sudo apt install ./target/debian/tillyos-games_*.deb
```

### Release it

Ask a coding agent to "make this v1.1", or follow the [release steps](.agents/skills/release/SKILL.md) yourself.

An ordinary push to `main` gets only the quick checks, and one that changes only text gets none. A release gets everything: GitHub tests and builds the Debian packages and Flatpaks, installs them, plays each game for a moment, and publishes them with their checksums.

To check that a download was built there, with GitHub's own `gh` 2.49 or later (Debian 13 has an older one):

```sh
gh attestation verify tillyos-games_*.deb --repo macg4dave/TillyOS_Games
```

## Work on it

[AGENTS.md](AGENTS.md) has the project's rules and layout, for people as well as coding agents. Before sending a change:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

A game can play itself, which is handy for a quick look or a screenshot:

```sh
cargo run --release -- patches-pop --demo 10 --shot target/shot.png
```

## Licence

The code is under the [GNU General Public License, version 3](LICENSE.md) only. [CREDITS.md](CREDITS.md) lists borrowed code, music and cat recordings, and the Lilita One font has [its own licence](assets/fonts/LilitaOne-OFL.txt).

Ruby, Dusty and Patches mascot artwork (`assets/pictures/`, and in the screenshots) is copyright © 2026 Dave (`@macg4dave`) and licensed separately under [CC BY-ND 4.0](https://creativecommons.org/licenses/by-nd/4.0/). See [My_Mascots](https://github.com/macg4dave/My_Mascots) for the canonical artwork and usage guidelines.
