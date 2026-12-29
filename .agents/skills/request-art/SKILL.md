---
name: request-art
description: Get a picture the TillyOS Game Pack does not have yet - put in a placeholder from My_Mascots, write a brief, and ask the owner before using Antigravity. Use when asked to add, move, animate, pose or change a character or prop, or for "temp art", "placeholder", "frames", "sprites" or "ask Antigravity".
---

# Request art

The owner writes short messages. Work out what they need, say in one line how you took it, and get on with every part that uses no picture allowance.

| They say something like | Do |
| --- | --- |
| "Move Patches in this game", "make her move", "animate her" | Move her with code now, using the picture there is. If it needs new poses, write a brief and ask about it |
| "Put Patches over there", "make her bigger" | Change the position or size in code. No art needed |
| "Add Ruby to this game" | A placeholder from My_Mascots now, and a brief if the finished pose does not exist |
| "Temp art", "placeholder", "stand-in" | A placeholder from My_Mascots. Not Antigravity |
| "I want art of...", "add it to the list" | A brief only |
| "Ask Antigravity", "make the pictures" | Check the brief, then ask the question in step 4 |
| "Is it done?", "I made it" | Look in `art/` for the new original, then follow `art/todo/README.md` from step 3 |

If it could mean two of these, do the one that costs nothing, and say what the other would be.

## Steps

1. **Use what exists.** Look in `assets/pictures`, `art`, and [My_Mascots](https://github.com/macg4dave/My_Mascots), usually cloned at `../My_Mascots`. Read the character's `CHARACTER.md`: never use one cat for another.
2. **Put in a placeholder.** Choose a picture of the right character, facing the right way, on a plain background with nothing else in it.
   ```sh
   mkdir -p target/art
   ffmpeg -i ../My_Mascots/patches/patches-sitting.jpg -pix_fmt rgba target/art/in.png
   cargo run -p artist -- cut target/art/in.png assets/pictures/patches.png 210
   ```
   The number is the width: about 1.5 times how wide it is drawn. Bring one picture to life with `draw::Pose`: lean, squash and breathe. Put `Placeholder:` and the brief's file name in a comment where the game loads it. Do not change My_Mascots.
3. **Write the brief** in `art/todo`, in the same shape as those there, with a row in its `README.md`. Ask for the fewest pictures that will do.
4. **Ask the owner, then stop and wait.** Antigravity's picture allowance is small. Ask every time, for one picture at a time, retries included. An earlier yes covers only the picture it was for. Ask like this:
   > Shall I ask Antigravity for 1 picture: Patches sitting, looking up to the right? It would replace the placeholder in Patches Pop. 2 more poses would follow if you like it.
5. **After a yes**, make that one picture and show it before anything else. Antigravity itself uses its image tool. Other agents give the owner this to paste into Antigravity, with the names filled in:
   > Read art/todo/README.md and do the pose "sit" in 1-patches-pop.txt. I have agreed to 1 picture. Make only that, save it where the brief says, show me and stop.
6. **When it is approved**, follow `art/todo/README.md` to put it in, and remove the placeholder.

A placeholder may ship in a release if the owner agrees. Tell them which are left whenever a release comes up: `git grep Placeholder:` lists them.
