# Credits

## Mascot Artwork

Ruby, Dusty and Patches mascot artwork (`assets/pictures/`, and in the screenshots) is copyright © 2026 Dave (`@macg4dave`) and licensed under [CC BY-ND 4.0](https://creativecommons.org/licenses/by-nd/4.0/). See [My_Mascots](https://github.com/macg4dave/My_Mascots) for full usage guidelines.

- `art/parts/dusty`, which `assets/pictures/parts/dusty.png` is made of: AI-generated with Nano Banana (2026-12-30) from the `My_Mascots` character sheets, and taken to pieces by `crates/artist`.
- The poses in `assets/pictures/patches`, `assets/pictures/ruby/cheer.png`, `assets/pictures/trophy/patches.png`, `assets/pictures/mascots-sitting.png`, and `assets/pictures/nap-time.png`: AI-generated with Nano Banana (2026-12-29) from the `My_Mascots` character sheets, and cut out by `crates/artist`.

## Sounds

Everything here is in the public domain under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). Thank you all the same!

### Music, by MintoDog

The files in `assets/music`, made smaller, and slower or faster by less than a thousandth so that they repeat without a gap:

| File | Tune |
| --- | --- |
| `title.ogg` | [Cozy Puzzle Title](https://opengameart.org/content/cozy-puzzle-title) |
| `wool-chase.ogg` | [Cozy Puzzle In-Game 1](https://opengameart.org/content/cozy-puzzle-in-game-1) |
| `cable-tangle.ogg` | [Cozy Puzzle In-Game 2](https://opengameart.org/content/cozy-puzzle-in-game-2) |
| `patches-pop.ogg` | [Cozy Puzzle In-Game 3](https://opengameart.org/content/cozy-puzzle-in-game-3) |

### Cats

The files in `assets/sounds` are short pieces of these recordings, with less background noise and evened loudness. Those from Freesound were cut from its previews.

| Files | Recording |
| --- | --- |
| `chirp-1` to `chirp-4`, `mew-1` to `mew-6`, `wail-1` to `wail-5` | [Kitten meows](https://freesound.org/people/Luke100000/sounds/476918/), by Luke100000 |
| `mew-7`, `mew-8`, `wail-6`, `wail-7`, `grumble-1`, `grumble-2` | [Animal - Cat Meow](https://freesound.org/people/Vrymaa/sounds/756236/), by Vrymaa |
| `trill-1` to `trill-5` | [Cat trilling](https://freesound.org/people/jsbarrett/sounds/200336/), by jsbarrett |
| `trill-6` | [Cat trill 4](https://freesound.org/people/MBPL/sounds/668825/), by MBPL |
| `chirp-6`, `chirp-7`, `happy-1`, `happy-2`, `purr-1` to `purr-4` | [Cat Purr & Meow](https://opengameart.org/content/cat-purr-meow), by Kerzoven |
| `chirp-5` | [Meow](https://opengameart.org/content/meow), by IgnasD |
| `chirp-8`, `happy-6` | [3 meows_Loop](https://freesound.org/people/VoxHumanaMusiCurators/sounds/529800/), by VoxHumanaMusiCurators |
| `happy-3` | [tiny meow 2](https://freesound.org/people/Ineedfreesoundeffectspls/sounds/877612/), by Ineedfreesoundeffectspls |
| `happy-4` | [Cat Meow](https://freesound.org/people/willswats/sounds/879510/), by willswats |
| `happy-5` | [Cat_Meow](https://freesound.org/people/Countrygirls13/sounds/763906/), by Countrygirls13 |

## Code

### Bubble Shooter, by MoBeReal

The board in [`patches_pop/board.rs`](crates/pack/src/games/patches_pop/board.rs) and [`patches_pop/sim.rs`](crates/pack/src/games/patches_pop/sim.rs) (nested rows, matching, loose balls, bells that ring each other, tangled wool, tins, dye, two-tone wool, and how a ball flies and settles) is adapted from [`src/grid.rs` and `src/game.rs`](https://github.com/MoBeReal/mobe-bubble-shooter/tree/263d5578ebf604aa383878953e2c725cf2d6f89f/src), commit `263d557`.

> MIT License
>
> Copyright (c) 2026 MoBeReal
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

### rs-netwalk, by tkuestner

How Cable Tangle grows a level in [`cable_tangle/board.rs`](crates/pack/src/games/cable_tangle/board.rs) (a random tree that favours corners, then turned tiles) is adapted from [`src/puzzle/builder.rs`](https://github.com/tkuestner/rs-netwalk/blob/af14ea23e48f6ed07ea03e4344f4ff6f8dbc8256/src/puzzle/builder.rs), commit `af14ea2`.

> MIT License
>
> Copyright (c) 2025 tkuestner
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

### Pipeline Panic, by Daniel Stocks

The queue of tiles in [`cable_tangle/sim.rs`](crates/pack/src/games/cable_tangle/sim.rs) and, in [`board.rs`](crates/pack/src/games/cable_tangle/board.rs), how power finds its way through them are adapted from [`src/grid.ts`](https://github.com/danielstocks/pipeline-panic/blob/d40dfe12a1025100109cc8419632169e3b21309a/src/grid.ts), commit `d40dfe1`.

> MIT License
>
> Copyright (c) 2024 Daniel Stocks
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.
