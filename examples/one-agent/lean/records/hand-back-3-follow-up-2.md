# The Lean proof about One Agent's gate, last pass, second follow-up

The `world.rs` change bears on no statement. I moved 60 `world.rs` references, renamed the final source to `code-final-c`, and ran nothing because no Lean file changed.

**1. What `final-c.diff` does: it bears on no statement.**

I checked that `world.rs` is the only source file that changed. `docs-plain\3-the-observers.txt` also changed, in one sentence at line 61. The line I cite there, line 68, is unchanged.

In the model the work file is only a state and a mark; its further lines are not modelled. So the mending is outside the model:
- **Before:** a new life of the world's work that took the mark away wrote a line of its own.
- **Now:** the mark carries the line the file had before it (`world.rs:1553-1555`), and the new life writes that line back (`1306-1307`, `1312-1315`). The work file is then as it was before the mark.

In the model, a new life's write of the work file is an environment write (spec 6.3) of any value, both before and after the mending. Whether observers find a changed line is inside the look, which the model takes as given. The mending removes a halt and a put-back after such a new life. It adds no write and no step.

What `protocol-spec.md` says of a new life and of the mark stays true. To match the source I added:
- In 5.2, that the new life writes back the earlier line.
- In the 3.5 row, the lines a marked world's work file carries.
- A new last row in the section 13 table.

**2. What I moved.**
- I matched the two `world.rs` files line by line on their text and moved every `world.rs` reference at line 1300 or later.
- That was 43 references in `protocol-spec.md` and 17 in `results.md`.
- The two changed lines I mapped by hand: 1309 becomes 1315, and 1547 becomes 1555.
- I checked which file each number without a file name belongs to. Those taken as `world.rs` I checked one by one. Those above `world.rs`'s length are `main.rs` and were left alone.
- I spot-checked moved anchors against `code-final-c`:
  - `begun_step` 1289-1339, its call at 1361;
  - the re-read of the work file at 1370, and the number check at 1384-1385;
  - `still()` at 1399 and 1462;
  - the second read of the answer at 1539;
  - the journal at 1546;
  - the mark at 1547-1556;
  - `store` at 1563, the answer at 1565, and the end of the step at 1567.
- Every mention of `code-final-b` as the final source is now `code-final-c`. Mentions that describe the history of the copies stay as `code-final-b`.
- I worked from the files as they stand now, with the owner's corrections. Those corrections touch no `world.rs` reference.

**3. What I ran: nothing.** No Lean file changed, not even a comment. `lean\` is identical to the copy the judge accepted in `~/one-agent-gate-final-1129/run-3/`. No file in `records\` is new.

Nothing was refused. Only `protocol-spec.md` and `results.md` were changed.
