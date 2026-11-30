# The Lean proof about One Agent's gate, last pass, follow-up

The mending does not bear on any statement, and no Lean file changed. I moved 338 line references to `code-final-b`, and nothing was run again.

**1. What `final-b.diff` does to the statements and to sections 6.2 and 13: nothing that changes a statement.**

I confirmed the other source files are unchanged: `agent.rs`, `world.rs`, `check.rs`, `corporate.rs` and `model.rs` are byte for byte the same.

The mending is only in `strays`, the look through the tower's folder (`main.rs:710-716`, `741`, `755`, `763-785` of `code-final-b`). In this pass:
- The folder look and the claims of lives are not in the model.
- "folder changed" reaches the model only through `stopped`, which is free there.
- The look takes away no file of the model either way.

On two lives at once: the claim that is now kept is one the tower itself made, for a life it never started, because the restarter was ended between the link and the removal. Kept, it does three things:
- The running life of that name sees a later claim at its next check and ends (`1930-1932`, `2575-2577`).
- After the grace time, the name is started again past that claim (`starting` `1564-1567`, `restart` `1799-1801`).
- It starts no process and lets no earlier life go on.

So ways 1 and 2 in 6.2 stand, and so does every statement about G1 to G5, G4 and the clock. There is one small effect outside the model. A process started from outside under such a kept claim now needs one act, not two, for as long as the claim stands. Before the mending the look took the claim away within about a second.

I added one sentence about this to 6.2 and one row to the section 13 table.

**2. What I moved.**
- I matched the two `main.rs` files line by line on their text, then rewrote every reference into `main.rs` at line 707 or later through that mapping. Nothing in `main.rs` before line 707 moved.
- There were 265 references in `protocol-spec.md` and 73 in `results.md`.
- Each moved reference points to a line with the same text in `code-final-b` as in `code-final`. The script stops if the text differs; it never did.
- Most bare numbers (no file name) take their file from the reference before them. On 17 lines that guess was wrong, so I checked those lines by hand and set them to `main.rs`. I also checked every bare number that stays with `world.rs` or `agent.rs`.
- I spot-checked moved anchors in the new file, for example `restart` 1775, `observer` 1864, the vouch write 2349, `work_loop` 2552, `strays` 687-951 and `started_by_tower` 4025.
- I renamed `code-final` to `code-final-b` wherever it means the final source.
- The citation of `how-it-works.md` now says `code-final\how-it-works.md`, because that file is not in `code-final-b`. `README.md` is not there either. `docs-plain\2-how-a-turn-goes.txt` has one paragraph more in `code-final-b`; the docs I cite (3 and 6) are the same text in both.
- No Lean file cites `main.rs` by line, so none needed moving.

**3. What I ran.** Nothing. No Lean file changed, not even a comment; `lean\` is identical to the copy the judge accepted in `~/one-agent-gate-final-1129/run-3/`. So no file in `records\` is new, and those records still apply.

Nothing was refused. Only `protocol-spec.md` and `results.md` were changed.
