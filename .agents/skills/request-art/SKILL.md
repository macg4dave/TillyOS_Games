---
name: request-art
description: Handle artwork the TillyOS Game Pack is missing - use a placeholder, queue the finished picture, then ask the owner. Use whenever any work on a game needs a picture, pose or animation that does not exist, is temporary or could be better, even if the owner did not mention art.
---

# Request art

The owner says what they want in the game, in their own words. Noticing that it needs art, and handling that, is your job. Never expect a special phrase, or make them manage the queue.

## Until there is a picture

1. **See if it needs a picture at all.** A new action, or a face made of eyes and a mouth that exist, needs none: see `make-art`.
2. **Finish the job with a placeholder.** Use a picture from `assets/pictures` or `../My_Mascots` of the right character, never another one. `draw::Bend` can lean and squash a still picture, and code can move it. The `make-art` skill says how to add a pose or cut a picture out. Put it where the finished one will go, under the same name, so nothing else changes later. Where it is loaded or listed, add a comment starting `Placeholder:` that names the brief.
3. **Queue the finished picture** in [art/todo](../../../art/todo/README.md), if new art would be plainly better: a brief like the others, and a row. Ask for as few pictures as will do, and three at most.
4. **Match the brief to the My_Mascots rules**, which may have changed: `AGENTS.md`, `STYLE.md`, `USAGE.md` and the `CHARACTER.md` of everyone in it.
5. **Ask once, when the job is done.** Say what is in the game now, what new art would improve, and how many pictures it takes:
   > Patches is in, using a picture you already have. Proper art would let her really bat the ball. Shall I ask Antigravity for 2 pictures?

   Pictures use up a small allowance. Without a yes, make none, retries included, and leave it in the queue without asking again. A yes covers only the pictures named. Do not ask while another request is **Agreed** or **To review**.

## After a yes

1. Set the row to **Agreed**. If you cannot make pictures yourself, give the owner this to paste into Antigravity, with the names filled in:
   > Follow the request-art skill and make the "bat" picture in art/todo/patches-pop.txt. I agree to 1 picture.
2. Make one picture, with one or two references attached. If more poses were agreed, show the first before making the others.
3. Open it, go through the brief's checks, and set the row to **To review**. Show the owner and say what fails. They decide: keep it, or agree to another try.
4. Save the approved original in My_Mascots, where the brief says. That is the only master copy.
5. Make the game's copy, put it in as the brief describes, and finish with `make-art` and `run-checks`.
6. Delete the brief, its row and the `Placeholder:` comment.

## When a picture cannot be made

It worked only if there is a new picture file and you have opened it. "Done" proves nothing.

If not, try no more. Keep the placeholder, set the row to **Blocked** with the date and the error, tell the owner in a sentence, and carry on. Do not investigate why, or check allowances and limits. If the server was busy, offer another go a few hours later.
