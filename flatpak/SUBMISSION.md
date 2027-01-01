# TODO: AI-written draft. Rewrite before use

Notes for putting the games on Flathub, which is where GNOME Software finds apps on most Linux computers. Nothing has been submitted.

## Flathub's rules on AI

From its [requirements](https://docs.flathub.org/docs/for-app-authors/requirements), read on 1 January 2027:

- The manifest must not contain AI-generated or AI-assisted content. Saying so does not make it allowed. A rewrite of the draft here may still count, so work from Flathub's documentation, or ask the reviewers first.
- AI must not open the pull request, or write its description, commit messages or replies. The points below are facts to check, not text to paste.
- AI-made code, documentation and other material in the games must be declared, with which parts and roughly how much. Reviewers may refuse the app because of it.

## Before submitting

- [ ] The project is no longer brand new. Flathub generally refuses apps that have "only existed for a very short period of time".
- [ ] A release after 0.9.2 is out, with its version in `<releases>` in the metainfo.
- [ ] The reviewers are happy with CC BY-ND 4.0 for the mascots. It allows sharing, but not changed versions, and the rules do not mention it.
- [ ] `runtime-version` is the newest freedesktop runtime.
- [ ] `cargo-sources.json` is made from the `Cargo.lock` of that release. The command below writes it.
- [ ] The [Flatpak workflow](../.github/workflows/flatpak.yml) passes. It builds the last commit for both kinds of computer, runs Flathub's linter and plays each game.
- [ ] Played in the sandbox by a person: sound works, and scores are still there after closing.

## Building it here

Once, to get the builder. The first build also downloads about 5 GB of build tools:

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user flathub org.flatpak.Builder
```

Then, to build and install the last commit, check it and play:

```sh
cargo run -p artist -- flatpak target/flatpak
cd target/flatpak
flatpak run --command=flathub-build org.flatpak.Builder --install io.github.macg4dave.TillyOS_Games.yml
flatpak run --command=flatpak-builder-lint org.flatpak.Builder repo repo
flatpak run io.github.macg4dave.TillyOS_Games
```

## What the reviewers will want to know

- **What it is:** three small games in one program, written in Rust with macroquad.
- **Who is submitting:** the author of the games.
- **Why X11:** macroquad's Wayland backend draws below 1080p or slower, and can freeze when a held key is released ([miniquad#702](https://github.com/not-fl3/miniquad/issues/702)).
- **Why each permission:** `x11` and `ipc` for the window, `dri` for OpenGL, `pulseaudio` for sound. No network and no access to files.
- **Licences:** code GPL-3.0-only, mascots CC BY-ND 4.0, music and recordings CC0, font OFL 1.1. `CREDITS.md` has the details.
- **What AI made:** to be filled in by the owner.

## Scores

The Flatpak keeps its own saves in `~/.var/app/io.github.macg4dave.TillyOS_Games/data`. Someone who moves from the Debian package starts again unless they copy `~/.local/share/tillyos-games` there.
