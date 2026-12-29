# Art to make

Pictures the games would like, one text file each, most wanted first. The `request-art` skill explains how to add one and how to ask for it.

| File | What | Need |
| --- | --- | --- |
| [1-patches-pop.txt](1-patches-pop.txt) | Patches in her own game, in three poses | Needed: one still picture from My_Mascots is standing in |
| [2-launcher.txt](2-launcher.txt) | Ruby, Dusty and Patches together, for the first screen | Wanted: Patches is missing |
| [3-nap-time.txt](3-nap-time.txt) | The cats asleep, for the end of a lost game | Nice to have: there is no picture now |
| [4-patches-trophy.txt](4-patches-trophy.txt) | A Patches trophy, for winning Patches Pop | Nice to have: Dusty's is used |

## How to do one

1. Read the `make-art` skill in `.agents/skills`, then the character sheet and reference pictures the brief names. They are in [My_Mascots](https://github.com/macg4dave/My_Mascots), usually cloned beside this repository.
2. Making pictures uses up a limited allowance. Ask the owner before each one, retries included, and make only one at a time. Paste the prompt from the brief, with its references attached, and compare the result with the brief's checks.
3. Show the owner, and say what fails the checks. They decide whether to keep it, fix it or try again.
4. Save the approved full-size original where the brief says, under `art/`.
5. Make the game's copy in `assets/pictures`, at the size in the brief: `cargo run -p artist -- cut IN.png OUT.png WIDTH` removes a plain white or bright green background. Look for holes and coloured edges on both light and dark. Tools are Rust only, never Python.
6. Put it in the game as the brief describes, then follow `run-checks`, with a screenshot.
7. Record it in `CREDITS.md` as AI-generated, with the tool and date.
8. Delete the brief, its row above and any `Placeholder:` comment about it.

If you can only make the picture, stop after step 4 and say so in the brief. Another agent can do the rest.
