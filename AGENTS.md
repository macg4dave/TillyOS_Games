# TillyOS Game Pack agent instructions

A small pack of 2D games for TillyOS, starring Ruby and her cats Dusty and Patches. This file is the only copy of the project rules. Antigravity, Codex and Copilot read it directly; Claude Code reads it through `CLAUDE.md`. Do not copy these rules into other files.

## Hard rules

- **Rust only.** No Python, ever: not for tools, tests, asset work, one-off scripts or commands run in a terminal. A small shell command is fine; anything with logic is Rust.
- **Look on GitHub before writing something new.** Follow the `borrow-code` skill. Use a maintained crate, or adapt code with a compatible licence, before inventing it.
- **No licence means no copying.** A public repository without a licence is ideas only.
- **Change, update, remove.** See the next section.
- **Shared code goes in `crates/kit`.** Games never import from each other.

## Change, update, remove

Work on the code that is here, in this order:

1. **Change** an existing function, type or file so it covers the new need.
2. **Update** every caller in the same edit, so there is one way to do each thing.
3. **Remove** what the change made unused: code, assets, dependencies, settings and docs.

Add a new file, type or dependency only when nothing existing can reasonably change to fit. In particular:

- No `_old`, `_new` or `v2` copies, commented-out code, compatibility shims, or `#[allow(dead_code)]`. Git keeps the history.
- No options, traits or helpers for a future that has not arrived.
- When a second game needs something, move it from the first game into `kit` and delete the original.

## Layout

| Path | Holds |
| --- | --- |
| `crates/kit` | Everything games share: virtual screen, input, text, menus, sound, settings, particles, saves, palette |
| `crates/pack` | The `tillyos-games` program: the launcher, and one module per game in `src/games/` |
| `crates/artist` | Draws the wool, trophy, big fish and app icon from code, and cuts characters out of plain backgrounds. Not part of the game |
| `crates/pack/linux` | What the Debian package adds: app menu and software centre entries, manual page, licences and changelog |
| `assets` | Pictures, fonts, music and recordings of cats, embedded in the program at build time, and the app icon |
| `art` | Full-size originals of Dusty. New originals go in My_Mascots. `art/todo` is the queue of pictures still to make |
| `CREDITS.md` | Origin and licence of every borrowed asset or piece of code |

## Games

- Split each game into `sim.rs` (rules, no drawing, no clock, seeded randomness) and `mod.rs` (drawing, sound, input). The sim advances in fixed steps of `kit::STEP`, so it plays the same at any frame rate and can be tested.
- Draw in the 1280×720 virtual screen from `kit`. Never use window pixels.
- Everything works from the keyboard alone, and with the touchpad where it makes sense. There is no gamepad requirement and no hover-only control.
- Never rely on colour alone to tell pieces apart.
- Pausing, settings, restarting, leaving, relaxed and daily games, progress and badges are the same in every game because `kit` does them.

## The laptop we target

Lenovo Chromebook with a MediaTek MT8186 (2× Cortex-A76, 6× Cortex-A55), Mali-G52 on `panfrost`, 1920×1080, Debian 13 with GNOME on Wayland.

- The games are drawn at 1920×1080, always. Do not lower that to gain speed.
- Playable is good enough: these are little games. Aim for 60 frames per second, but about 45 is fine, as the rules keep time at any frame rate. Measure on the device before claiming a number.
- Large see-through layers cost the most on this GPU. Prefer opaque shapes, and shrink pictures to about the size they are drawn.
- Stay on macroquad with its default X11 backend. Its Wayland backend draws below 1080p, or slower with `high_dpi`, and can freeze when a held key is released ([miniquad#702](https://github.com/not-fl3/miniquad/issues/702)). At 125% display scaling X11 makes a 3072×1728 window, which costs some frames; that is known and accepted. Do not change engine for it unless the owner asks.

## Code

- `cargo fmt`, Clippy with `-D warnings`, and the tests pass. Lints are in the root `Cargo.toml`; `unsafe` is forbidden.
- Build with Debian 13's Rust (`rustc-web`, 1.96), as CI and TillyOS do. Do not use anything newer.
- No `unwrap` or `expect` outside tests. A missing save file or sound device must never stop a game.
- Few dependencies. Say why each one is there, in a comment beside it in `Cargo.toml`.
- Comments explain why, not what. Plain British English in text and comments.
- Test rules and fairness (for example, that a generated level can be finished), not drawing.

## Working here

- The project is small enough to build and test on the Chromebook. Use the `run-checks` skill once a change is complete, not after every edit.
- After a visible change, run the game and look at it: `run-checks` explains how to take a screenshot. A successful build does not show that a game looks right.
- Do not change the neighbouring TillyOS repository from here unless the owner asks.
- Do not commit, push, tag, publish or install packages unless the owner asks. A `v*` tag publishes a release to everyone.
- When a game needs art that is missing, use a placeholder, queue the finished picture and then ask the owner, as the `request-art` skill describes. Never generate a picture without a yes.
- Follow the `make-art` skill before touching any picture. The mascots come from [My_Mascots](https://github.com/macg4dave/My_Mascots), usually cloned beside this repository. Keep them friendly and family-suitable, and do not put them in the TillyOS logo.

## Skills

Edit the copy in `.agents/skills`. The files in `.claude/skills` only point to it.

| Skill | Use it to |
| --- | --- |
| `borrow-code` | find, judge and credit existing code before writing something new |
| `add-game` | add a game to the pack |
| `make-art` | draw or change characters, animation frames, props and icons in the house style |
| `request-art` | handle art a game is missing: a placeholder now, a queue for the rest, and one question to the owner |
| `run-checks` | check a finished change, including a look at the running game |
