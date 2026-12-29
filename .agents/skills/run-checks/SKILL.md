---
name: run-checks
description: Check a finished change to the TillyOS Game Pack - format, Clippy, tests, and a look at the running game with a screenshot and frame rate. Use before saying a change works, and before committing.
---

# Run the checks

Run these once the change is complete. For text-only changes, read the diff instead.

1. Tests exist for what changed, and for every bug fixed: see Tests in `AGENTS.md`.
2. Code:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets --locked -- -D warnings
   cargo test --workspace --locked
   ```
3. Anything visible: let the game play itself, then open the picture and look at it.
   ```sh
   cargo run --release --locked -- wool-chase --demo 10 --shot target/shot.png
   ```
   Leave out the game name to see the launcher. The command prints the frame times, saves nothing to the player's scores and closes by itself.
4. Anything in `crates/pack/linux` or the package settings: build the package and check it. Without `cargo-deb` or `lintian`, say so; CI runs both.
   ```sh
   cargo deb -p tillyos-games --locked
   lintian --fail-on error,warning target/debian/*.deb
   ```
5. Look for leftovers: unused assets, dependencies, settings or docs, and borrowed work missing from `CREDITS.md`.
6. Report what ran and what it showed. Say plainly what was not checked. Only a person can judge how a game feels and sounds.

If linking fails with `cannot find -lasound`, the machine needs `libasound2-dev`. Ask the owner to install it.
