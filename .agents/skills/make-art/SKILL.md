---
name: make-art
description: Make or change artwork for the TillyOS Game Pack - Dusty, Patches and Ruby, animation frames, props, backgrounds and icons - in the established style, and check it by eye. Use before drawing, generating or editing any picture.
---

# Make artwork

If the game needs a picture that does not exist, start with the `request-art` skill. Never use an image generator without a yes from the owner.

| Need | Way |
| --- | --- |
| A character | An image generator, with the prompt and references in its brief |
| The wool, ball, Dusty's trophy, big fish, cat clock, plant, mug, books, mouse or app icon | Change the code in `crates/artist`, then run `cargo run -p artist -- target/art`. It writes to `assets`, and larger check pictures to `target/art` |
| The rooms of the Wool Chase, their views and hanging lamps | Change `crates/artist/src/rooms`, and run it as above. What moves in them is drawn by the game, in `wool_chase/rooms/scenery.rs` |
| The window in Patches Pop, from sunset to snow | Change `crates/artist/src/rooms/evenings.rs`, and run it as above. What moves outside is drawn by the game, in `patches_pop/evenings.rs` |
| The room behind the board of Cable Tangle, from day to night | Change `crates/artist/src/rooms/benches.rs`, and run it as above. The squares are painted on, so they must stay where `cable_tangle/desk.rs` has them |
| Another prop, or a simple background | Shapes drawn by the game, or by `crates/artist` if it spins or moves. Use greys if the game chooses the colour |

## Style and characters

[My_Mascots](https://github.com/macg4dave/My_Mascots), usually at `../My_Mascots`, decides how everything looks. Read its `STYLE.md`, and the `CHARACTER.md` of everyone in the picture. In the games, also:

- The pose must read as a solid black silhouette, at the size it is drawn.
- A bump looks comic, never injured.
- Dusty never shows teeth or a fang. Her mouth is a small closed smile in most pictures, and an open smile with a pink tongue only now and then: `CHARACTER.md` says when. Older pictures of her get this wrong, so say which mouth it is in every prompt, and turn down any picture with a tooth. A test checks her parts.
- Finished art is new: do not cut up, trace, warp or paint over a reference. An original picture may be used as it is, resized, cropped or without its background.
- Do not imitate a living artist, a studio or a character from elsewhere.

## Animation

- Plan the key poses first (contact, push, stretch, gather), then the frames between.
- A foot on the ground moves back at a steady speed and stays level. Nothing slides.
- Weight shows: the body sinks after landing and rises after pushing off. The tail, ears and hair follow a little late.
- A loop's last frame leads into its first without repeating it.
- Every frame has the same size, scale and ground line. Movement across the screen belongs to the game, not the sheet.
- Face right. The game mirrors when it needs to.

## New actions and faces, from parts

Dusty, Patches and Ruby can be put together from parts while a game runs: `kit::puppet`. Prefer this for anything that moves. The parts are made to be bent and joined, so the rule against cutting up pictures is not about them.

Every part is a picture of its own, 512×512 with a clear background:

```text
art/parts/<dusty|patches|ruby>/
  heads/   blank, as eyes and mouths go on them    ears-up  ears-back
  eyes/    one eye or iris each, 3 times larger    open-left  iris-left  shut-left ...
  mouths/  also 3 times larger                     open-mouth  smile  worried-mouth
  bodies/  limbs/  tails/
```

See them all together, moving, with any face, and eyes that follow the pointer:

```sh
cargo run --release -p kit --example puppets
```

Add `dusty worried 1.5 target/dusty.png` for a picture of one moment instead.

- **To change a part**, give its new picture and its name to the artist. It takes away a plain green or white background, makes it as large as the part it replaces, puts it in the same place, and updates the games:
  ```sh
  cargo run --release -p artist -- part IN.png dusty "ears up"
  ```
  With several names, it cuts that many parts out of the picture, in reading order. If you change a file in `art/parts` by hand instead, run `artist -- puppets` after it. Everything stays 512×512, and a joint stays where it is.
- **To add a part**, first list it for the mascot in `crates/kit/src/puppet` (`cats.rs` is for both cats, so both need the picture), such as `mouth("tongue out")`. Then do the same. It starts as large as another of its kind.
- **A new face** is a `Face` in `face.rs`: which head, eyes and mouth, and how large the irises are. It needs a picture only for a part that no face has yet, and it goes with every action.
- **A new action** needs no picture. In `cats.rs` (both cats get it) or `ruby.rs`, add an `Action` and list it in `ACTIONS`: a few key poses, each started from `STAND` or `SIT`, and how many beats until the next. Say where the soles of the paws are, not how the legs bend. `mod.rs` explains every number. The tests in `tween.rs` say which paw slides, sinks or cannot reach, and when.
- **In a game**, keep a `Doll`, and each frame draw `ACTION.at(beat)` with a face, such as `HAPPY.looking((1.0, 0.0)).blinking(clock)`. Eyes that look where she goes, or at what matters, bring her to life. `Pose::towards` blends from one action into another. If the ground moves, move her by `stride` for each beat. `wool_chase/dusty.rs` does all of this.
- **If eyes or a mouth sit in the wrong place** on a head, change `features` of that mascot, not the art.

While a mascot has only simple parts, do not mix her with finished pictures. `art/todo/mascot-parts.txt` has the prompts.

## Poses of the cats

Games ask for poses by name, from `kit::cast`. `art/cast.png` shows them all, with placeholders in dashed frames. Look there before asking for a new one.

To add or replace a pose:

1. Save the original in My_Mascots, as `games/sprites/<cat>-<pose>.png`.
2. List it in `crates/artist/src/cast.rs` as an `Original`, with the width of the head from cheek to cheek and the middle of the body, in its own pixels. This gives every pose the same size of head, which a test checks for Patches: adjust the width until it passes. With no original yet, use a `StandIn`: a finished pose, leaned, stretched or painted over.
3. Make the pictures, then look at `art/cast.png`:
   ```sh
   cargo run -p artist -- cast ../My_Mascots
   ```
4. For a new pose, add its name to `crates/kit/src/cast.rs`. Moves made of several poses, such as `Patches::SWAT`, live there too.

## The game's copy

- A PNG with real transparency in `assets/pictures`, about 1.5 times as large as it is drawn in the 1280×720 virtual screen. Nothing touches a frame's edge.
- To cut a character out of a plain white or bright green background and set its width:
  ```sh
  cargo run -p artist -- cut IN.png OUT.png WIDTH
  ```
  It reads PNG only. `ffmpeg -i IN.jpg -pix_fmt rgba OUT.png` converts others.
- Name it after who or what is in it. Replace a picture in place, and delete anything no longer used.
- Record generated pictures in `CREDITS.md` as AI-generated, with the tool and date. Never call them hand-drawn.

## Check it by eye

Open the picture. A program that ran without errors proves nothing.

1. Beside a reference: is it the same character? Go through the table in `CHARACTER.md` row by row.
2. Count legs, tails, ears, whiskers, fingers and toe lines.
3. On light **and** dark, look for holes, gaps in outlines and coloured edges.
4. At the size in the game, do the eyes, pose and outline still read?
5. Across frames, does anything jump, change shape, vanish or slide?
6. In the game itself, moving, with the `run-checks` skill.

Then show the owner and say what is weakest. Taste is theirs.
