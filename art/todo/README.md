# Art queue

Pictures the games would like, most wanted first. Agents look after this list, following the `request-art` skill. The owner only says yes or no, and what they think of the results.

| Brief | What | Pictures | In the game now | State |
| --- | --- | --- | --- | --- |
| [patches-pop.txt](patches-pop.txt) | Patches in her own game | 2 | Her sitting picture, leaned and squashed | Blocked 2026-12-29: Google's picture server was full (error 503). Nothing made |
| [launcher.txt](launcher.txt) | Ruby, Dusty and Patches on the first screen | 1 | Ruby and Dusty only | Waiting |
| [nap-time.txt](nap-time.txt) | The cats asleep, for a lost game | 1 | No picture | Waiting |
| [patches-trophy.txt](patches-trophy.txt) | A trophy for winning Patches Pop | 1 | Dusty's trophy | Waiting |

**State** is one of:

- **Waiting**: the owner has not agreed to it yet.
- **Agreed**: the owner said yes. Add the date, and which pictures if not all.
- **To review**: made, and the owner has not decided.
- **Blocked**: agreed, but it could not be made. Add the date and the reason.

Rows leave the table when the art is in the game.

## Keep it small

- Antigravity makes only a few pictures at a time, so ask for **three at most**.
- Ask for no more while anything is **Agreed** or **To review**. Finish that first.
- For several poses of one character, make the first, show it, and use it as a reference for the rest. If it is wrong, stop there and save the others.
- If one cannot be made, follow *When a picture cannot be made* below, and do not start the others.

## Make an agreed picture

1. Read the brief, and the My_Mascots rules it depends on. Attach one or two reference pictures, no more.
2. Make it, and go through the brief's checks. Set the row to **To review**.
3. Show the owner, and say what fails the checks. They decide: keep it, or agree to another try.
4. Save the approved original in My_Mascots, where the brief says, following its `AGENTS.md`. That is the only master copy.
5. Make the game's copy: `cargo run -p artist -- cut IN.png OUT.png WIDTH` removes a plain white or bright green background. Look for holes and coloured edges on light and dark. Tools are Rust only, never Python.
6. Put it in the game as the brief describes, then follow `run-checks`, with a screenshot.
7. Record it in `CREDITS.md` as AI-generated, with the tool and date.
8. Delete the brief, its row and the `Placeholder:` comment.

An agent that cannot make pictures gives the owner one line to paste into Antigravity, such as:

> Read art/todo/README.md, then make the "bat" picture in art/todo/patches-pop.txt. I agree to 1 picture.

## When a picture cannot be made

It worked only if there is a new picture file and you have opened it. "Done" proves nothing.

If not, try no more. Keep the placeholder, set the row to **Blocked** with the date and the error, tell the owner in a sentence, and carry on. Do not investigate why, or check allowances and limits. If the server was busy, offer another go a few hours later.
