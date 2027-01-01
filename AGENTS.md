# TillyOS Game Pack agent instructions

A small pack of 2D games for TillyOS, starring Ruby and her cats Dusty and Patches. This file is the only copy of the project rules. Antigravity, Codex and Copilot read it directly; Claude Code reads it through `CLAUDE.md`. Do not copy these rules into other files.

## Hard rules

- **Rust only.** No Python, ever: not for tools, tests, asset work, one-off scripts or commands run in a terminal. A small shell command is fine; anything with logic is Rust.
- **Look on GitHub before writing something new.** Follow the `borrow-code` skill. Use a maintained crate, or adapt code with a compatible licence, before inventing it.
- **No licence means no copying.** A public repository without a licence is ideas only.
- **Change, update, remove.** See the next section.
- **Shared code goes in `crates/kit`.** Games never import from each other.
- **Ask before generating a picture.** Use a placeholder first: see the `request-art` skill. If an image cannot be generated because of tokens, quota, or server capacity, put placeholder art in its place and queue it in `art/todo` so the game still works.
- **The mascots stay themselves.** Ruby, Dusty and Patches belong to [My_Mascots](https://github.com/macg4dave/My_Mascots), usually cloned beside this repository. Keep them friendly and suitable for families, and out of the TillyOS logo.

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
| `crates/kit` | Everything games share: virtual screen, input, text, menus, sound, settings, particles, painted backdrops, saves, palette, the mascots' poses and moves, and the mascots put together from parts (`src/puppet`) |
| `crates/pack` | The `tillyos-games` program: the launcher, and one module per game in `src/games/` |
| `crates/artist` | Paints the rooms of the Wool Chase, the evenings outside the window in Patches Pop, and the room behind Cable Tangle, and draws the wool, ball, Dusty's trophy, big fish, cat clock, small props, clockwork mouse and app icon from code, makes the cats' poses from the originals in My_Mascots, gets the parts of all three mascots ready for `kit::puppet` (`src/puppets`), cuts characters out of plain backgrounds, and lists the crates for a Flatpak build (`src/flatpak.rs`). Not part of the game |
| `crates/pack/linux` | What the Debian package adds: app menu and software centre entries, manual page, licences, changelog and screenshots |
| `flatpak` | Drafts for a later Flathub submission, which the owner will rewrite. CI builds the manifest |
| `assets` | Pictures, fonts, music and recordings of cats, embedded in the program at build time, and the app icon |
| `art/parts` | The parts of the mascots, each a picture of 512×512, in folders by mascot and kind. The originals of what `kit::puppet` puts together. See the `make-art` skill |
| `art/cast.png` | Every pose of the cats, with placeholders in dashed frames. Made by `artist` |
| `art/todo` | The queue of pictures still to make. Other finished originals live in My_Mascots |
| `CREDITS.md` | Origin and licence of every borrowed asset or piece of code |

## Games

- Split each game into `sim.rs` (rules, no drawing, no clock, seeded randomness) and `mod.rs` (drawing, sound, input). The sim advances in fixed steps of `kit::STEP`, so it plays the same at any frame rate and can be tested.
- Draw in the 1280×720 virtual screen from `kit`. Never use window pixels.
- Everything works from the keyboard alone, and with the touchpad where it makes sense. There is no gamepad requirement and no hover-only control.
- Never rely on colour alone to tell pieces apart.
- Go easy on players who get motion sick. Never change how fast the world moves all at once, keep screen shake small and rare, and leave out anything else that moves the whole picture when `Kit::calm` says so.
- Pausing, settings, restarting, leaving, relaxed games, progress and badges are the same in every game because `kit` does them.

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

## Tests

Tests are Rust, run by `cargo test`, and sit in a `mod tests` at the foot of the file they test.

- **Every bug gets a test.** First write one that fails because of the bug, then fix the bug and see it pass. Name it after what should happen, such as `leaving_a_game_and_pressing_again_does_not_open_it`. It stays for good.
- **New or changed behaviour comes with tests**, in the same change. Write them first when the rule is clear.
- Test what a player would notice: rules, scores, saves, menus, timing, and fairness (for example, that a generated level can be finished). Not drawing: look at that instead.
- If something is hard to test because it needs a window, a clock or a key press, move the decision into a plain function and test that.
- Tests give the same result every time: fixed seeds, no waiting, no real saves. Keep them quick.
- Never delete, ignore or weaken a test to make it pass. Change one only when the behaviour is meant to change, and say so.
- If a bug really cannot be tested, say why when reporting the fix.

## Released games

People install these games and keep their scores, so:

- **Never lose a player's saves.** Do not rename or reuse a game or badge `id`, or anything else `kit` saves under. If a saved value must change its meaning, read the old one too.
- Keep the command line options working. Add new ones to `--help` and the manual page.
- Say in the commit message what players will notice. The `release` skill turns that into `crates/pack/linux/changelog`, in their words. Do not add to an entry that is already released.
- A `v*` tag publishes a release to everyone, and only the owner decides when. "Make this v1.1" is that decision: follow the `release` skill to the end.

## Working with the owner

- They write short, informal messages. Work out what they mean, do it, and say in a line how you took it if it could mean something else.
- Reply in plain words: what changed, what they need to do, and what was not checked.
- Ask before anything that costs them money or allowance, or that others will see. Decide the rest yourself.
- Do not commit, push, tag, publish or install packages unless they ask. Asking for a version is asking for all but installing. Leave the neighbouring TillyOS repository alone unless they ask.

## Skills

Follow the one that fits. Edit the copy in `.agents/skills`: the files in `.claude/skills` only point to it, and repeat its name and description.

| Skill | When |
| --- | --- |
| `borrow-code` | Before writing a game, a mechanic, a shared feature or adding a dependency |
| `add-game` | Adding a game to the pack |
| `request-art` | A game needs a picture that is missing, temporary or could be better |
| `make-art` | Before touching any picture |
| `run-checks` | Once a change is complete, not after every edit. A build that works does not show that a game looks right |
| `release` | The owner names a version to make, or asks for a release |
