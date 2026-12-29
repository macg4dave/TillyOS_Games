---
name: add-game
description: Add a new game to the TillyOS Game Pack, from finding prior art through to the launcher card, tests and a check on screen. Use when asked to make, start or add a game.
---

# Add a game

1. Follow the `borrow-code` skill for the game's genre and main mechanic.
2. Say in one sentence what the player does and why it is fun. Build that part first.
3. Read an existing game in `crates/pack/src/games/` and follow its shape:
   - `sim.rs`: the rules. No macroquad drawing, input or clock. Fixed steps, seeded randomness.
   - `mod.rs`: implements the `Game` trait: turns input into sim calls, and sim events into sound and particles.
4. Use `kit` for the screen, input, text, sound, particles and saves. If the new game needs something another game already does privately, move it into `kit`, update both and remove the original.
5. Add one entry to `GAMES` in `crates/pack/src/games/mod.rs`. The launcher, command line and scores come from that list. Choose its `id` and badge ids with care: saves use them, so they can never change after a release.
6. Give it music, twelve badges, a relaxed way to play, and its boards, if it has any, through `reached`. The `Start` it is given says where to begin.
7. For characters and other pictures, follow the `request-art` skill. Do not wait for finished art.
8. Give it a `demo` input, so it can play itself for tests and screenshots.
9. Test the rules, and that generated levels are always fair.
10. Update the game list in `README.md`, in the description in `crates/pack/Cargo.toml`, in the `metainfo.xml` file in `crates/pack/linux`, and in `.github/workflows/release.yml`, which plays each game before a release. Credit anything borrowed.
11. Finish with the `run-checks` skill.
