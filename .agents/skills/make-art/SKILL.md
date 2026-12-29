---
name: make-art
description: Make or change artwork for the TillyOS Game Pack - Dusty, Patches and Ruby, animation frames, props, backgrounds and icons - in the established style, and check it by eye. Use before drawing, generating or editing any picture.
---

# Make artwork

## Which way to make it

| Need | Way |
| --- | --- |
| Dusty moving | Generated pictures in `art/dusty`, joined into `assets/pictures/dusty.png`. |
| A prop, icon or simple background | Vector shapes: `crates/artist` for a spinning or moving prop such as the wool, or drawn by the game. Draw it in greys if the game should choose its colour |
| One detailed still picture | An image generator, if this session has one, following *Generated pictures* below |

For Dusty, always give the generator the approved `art/dusty/run-3.png` as a reference. For anyone else, use only the references their brief or character sheet names. Reject any frame where the face or proportions have changed, because it shows as flicker.

Finished art is new. Study the reference pictures for style and details, but do not cut up, trace, warp or paint over them. Do not imitate a living artist, a studio or a character from elsewhere. Only a placeholder may be cut from a picture in My_Mascots.

For a picture that does not exist yet, follow the `request-art` skill. Never use an image generator without asking the owner first.

## House style

- **Line:** near-black `#0E0810`, rounded ends and corners. The outside line is thickest; lines inside a shape are about two thirds of it. Fur ends in tapered points.
- **Light:** always from the upper left. A lavender rim follows upper-left edges, in two steps (`#6B4766`, then `#BF82B8`), and undersides are darker. Turning a part must not turn its light.
- **Colour:** flat areas with one or two soft-edged steps. No texture, noise, photo detail or outer glow.
- **Shape:** big head, big eyes, small body, chunky paws. Clear outline: the pose must read as a solid black silhouette.
- **Mood:** friendly, lively and suitable for all ages. A bump looks comic, never injured.

## Dusty

A small, fluffy black cat. "Black" is a warm aubergine, so that her lines and shading show. Reference: `dusty/` in [My_Mascots](https://github.com/macg4dave/My_Mascots).

| Part | Must have | Colour |
| --- | --- | --- |
| Fur | Warm aubergine, darker on the far legs | `#3D2A38`, far `#2C1E29` |
| Head | As wide as two thirds of her body; pointed fluff on both cheeks | |
| Forelock | Fringe over the forehead and one lock flicking up and back | rim `#BF82B8` |
| Ears | Large, rounded tips, pink inside with dark tufts at the inner edge | `#FB8694`, shade `#D9657B` |
| Eyes | Very large; pale, shaded under the lid; purple iris, dark at the top and bright below; tall pupil; one white highlight, upper left; lashes at the outer corners | `#FAEAEE`, `#5A1078` to `#E95BE2` |
| Nose and mouth | Small pink nose; open smile with a pink tongue and **one** small fang on her right (the viewer's left) | `#FC7C92`, `#972A33`, `#FB7F8B` |
| Whiskers | Three on each side, white, tapered | `#FFFFFF` |
| Tail | Long, very fluffy, widest past the middle, curling to a point | |
| Paws | Round, with two short toe lines | |

No collar, clothes, white patches, claws or human hands. Four legs, one tail.

Patches is a smaller, sleeker, cream-and-black cat. Her character sheet and reference pictures are in [My_Mascots](https://github.com/macg4dave/My_Mascots/tree/main/patches).

Ruby is an adult with long wavy mulberry hair in a high ponytail, red-brown eyes, hoop earrings, a purple top, blue jeans and purple trainers. Keep her clothed as in the reference, natural and friendly, never posed or framed to be suggestive.

## Animation

- Plan the key poses first (contact, push, stretch, gather), then the frames between.
- A foot on the ground moves back at a steady speed and stays level. Nothing slides.
- Weight shows: the body sinks after landing and rises after pushing off. The tail, ears and forelock follow a little late.
- A loop's last frame leads into its first without repeating it.
- Every frame has the same size, scale and ground line. Movement across the screen belongs to the game, not the sheet.
- Face right. The game mirrors when it needs to.

## Files

- Transparent PNG, sized about 1.5 times how large it is drawn in the 1280×720 virtual screen. Nothing may touch a frame's edge.
- Name pictures after who or what is in them. Replace a picture in place, and delete the one it replaces along with any code for it.
- `cargo run -p artist` makes the wool and the app icon. Change its code and run it; never edit the files by hand:
  ```sh
  cargo run -p artist -- target/art
  ```
  This writes `assets/pictures/wool.png` and `assets/icon/tillyos-games.svg`, and larger check pictures in `target/art`. It must never write `dusty.png`.

## Generated pictures

1. Give the generator the house style, the character table and a plain-background reference picture from My_Mascots. Ask for one subject, the whole figure in the frame, on a plain flat background.
2. Say what to leave out: text, watermark, signature, extra limbs, extra tails, collar, background scenery.
3. Reject and redo rather than patching a wrong anatomy or face.
4. Keep the approved original in My_Mascots. Record it in `CREDITS.md` as AI-generated, with the tool and date. Never describe it as hand-drawn.

## Check it by eye

Open the picture; do not trust that it is right because the program ran.

1. Beside a reference picture: would someone say it is the same cat? Go through the table row by row.
2. At the size used in the game: do the eyes, the pose and the outline still read? On light **and** dark?
3. Across a row: does anything jump in size, change shape, vanish or slide? Does the last frame lead into the first?
4. Count legs, tails, ears, whiskers and toe lines. Look for gaps in outlines and halos at the edges.
5. In the game itself, moving, with the `run-checks` skill.

Fix what you see and look again. Then show the owner, say what is weakest, and let them judge: taste is theirs.
