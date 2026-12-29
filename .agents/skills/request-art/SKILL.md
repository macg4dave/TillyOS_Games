---
name: request-art
description: Handle artwork the TillyOS Game Pack is missing - use a placeholder, queue the finished picture, then ask the owner. Use whenever any work on a game needs a picture, pose or animation that does not exist, is temporary or could be better, even if the owner did not mention art.
---

# Request art

The owner says what they want in the game, in their own words. Noticing that it needs art, and handling that, is your job. Never expect a special phrase or make them manage the queue.

1. **Finish the job with a placeholder.** Use a picture from `assets/pictures` or [My_Mascots](https://github.com/macg4dave/My_Mascots) (usually at `../My_Mascots`) of the right character, never another one. Code can move, lean and squash a still picture with `draw::Pose`. To cut one out of a plain background:
   ```sh
   mkdir -p target/art
   ffmpeg -i ../My_Mascots/patches/patches-sitting.jpg -pix_fmt rgba target/art/in.png
   cargo run -p artist -- cut target/art/in.png assets/pictures/patches.png 210
   ```
   The number is the width, about 1.5 times how wide it is drawn. Where the game loads it, add a comment starting `Placeholder:` that names the brief.
2. **Queue the finished picture.** If new art would be plainly better, add a brief and a row to `art/todo`, or improve the one there. Ask for as few pictures as will do.
3. **Read the My_Mascots rules before asking**, as they change: `AGENTS.md`, `STYLE.md`, `USAGE.md` and the `CHARACTER.md` of everyone in the picture. Correct the brief to match. If they disagree with this repository about a character, they win.
4. **Ask once, when the job is done.** Say what is in the game now, what new art would improve, and how many pictures it takes:
   > Patches is in, using a picture you already have. Proper art would let her really bat the ball. Shall I ask Antigravity for 2 pictures?

   Pictures use up a small allowance, so nothing is generated without a yes, retries included. A yes covers only the pictures named. After a no or no answer, leave it in the queue and carry on; do not keep asking.
5. **After a yes**, follow `art/todo/README.md`, including what to do when no picture can be made.
