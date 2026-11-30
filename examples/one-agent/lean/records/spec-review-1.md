# Review 1 of `protocol-spec.md` against `code\`

By reading only. I read `protocol-spec.md`, all of `code\tower\src\main.rs` and `check.rs`, the parts of `world.rs` and `agent.rs` that touch the work file, the gate and what the work keeps, and the passages of `code\docs-plain\` and `code\test\` that section 12 quotes. Nothing was run. I read nothing else in the folder, so every statement the specification makes about the model check, the Lean model, `faithfulness\` or "the outline that came with the task" is unchecked here.

Line numbers below are of the files in `one-agent-gate-proof\code\tower\src\`.

## Summary

- **Line numbers:** every citation I followed in sections 1 to 7, 10, 11 and 12 points at the place it says. I found no wrong or shifted number.
- **Rules of sections 2 to 5:** every condition, comparison, branch, written number and order of file operations agrees with the code. The differences I found there are omissions and loose sentences, listed in part C.
- **One behaviour of the program that section 6.2 says cannot happen:** two lives of one observer can run at the same time (part A). The window is narrow.
- **The run of section 12:** each of the 13 steps does what the cited lines say, and I found no step that cannot happen. But the run needs more than the four pauses the specification lists (part B).
- **Section 12, item 3** undercounts the uses of `FEW`.

## A. A behaviour the description does not cover: two lives of one observer at once (6.2, 10.9)

6.2 says: "The source ends the old process before it starts the new one (`restart`, `713-718`). The model has no moment at which two lives of one name both run." 10.9 rests on it ("Only that observer writes those files").

What the code does (`main.rs:705-720`): `restart` claims the next life, then reads `beat/NAME` and kills the process **whose id that file holds**, if it is the tower's process for that name (`713-716`), then starts the new one. An observer writes its first sign of life only at `800`, in its first cycle, after its new-life reads and writes (`752-775`), `files.record` and `own_moment` (`792-793`). Until then the beat file holds the id of the life before, which is dead, so nothing is killed.

So a life L that takes longer than the grace time (`grace`, 10 cycles, `107-110`; tested in `starting`, `536-539`, and in `Watch::look`, `684`) from its claim to line `800` is found silent, life L+1 is claimed and started, and L is still running. The grace is a test of a time, which by 6.1 can come out either way. The source knows of this case: L leaves when it next checks (`757-759`, `796-798`, with the comments "A life that was slow to begin may have been replaced already" and "another process has this observer's name now"). But the check and the writes after it are not one operation:

1. L passed `757` before L+1 was claimed, and is held up before `760`. It then reads the vouch file as L+1 has written it, and writes it taken back (`764`); the same for the word (`771-773`). L+1 still holds `standing` (or `rolling`) as true with its own number, and its file says taken back. A coordinator of a ring at the bottom counts its own vouch for its word from what it holds, not from the file (`1131-1134`).
2. L passed `796` just before L+1 was claimed (the restarter reads the beat file at `713` before L writes it at `800`). L then runs one whole cycle beside L+1 and can write a vouch (`1097`), a word (`1156`), and its wave file. If L+1 has taken a higher number meanwhile, L's read-back (`1064-1066`) writes L's older, lower number over it. So an observer's wave file goes down, and a vouch can be left standing in a file whose running life holds `standing` false and so does not take it back when stopped (`1103`), with no observer "doing wrong" in the sense of 6.4.

I cannot say whether any theorem depends on this. The statement of section 9 it touches most directly is "clock" ("Y's wave file never goes down"). Case 2 needs a window of a few lines (`796` to `800`) and a slow cycle.

For a work process the same overlap exists (its first sign of life is at `1374`), but I find it covered: a new life cannot open its gate in its first cycle (`mine` is nothing, so `1331-1334` raises every `used` to what was just read and `1346` fails), it leaves at `1306` in the second, and its begun-step write (`world.rs:1050`, `1057`; `agent.rs:1018-1026`) is one of 6.3.

Unsure, and smaller: `kill` (`715`) returns when the signal is sent, and the source does not wait for the old process to be gone before `start` (`718`). I cannot tell by reading whether one file operation of the old process can still land after the new one has begun.

## B. Section 12

### The seven items

1. Agrees. `docs-plain\3-the-observers.txt:68` says "more than a few cycles old"; `main.rs:1150` compares wave numbers.
2. Agrees. `main.rs:9-10`, `27-29`, `1277-1282` speak of the four observers of the work's ring (the last also of "the four of each of its two rings"). The code reads `gate_of_work` (`317-319`), and `says` reads the word of every name of length up to `levels` (`324-326`), so at three levels or more no vouch of a ring at the bottom is in the gate list.
3. **Differs.** "It is used in four places." I count five lines: `main.rs:851` (twice on that line), `1150`, `1346`, `world.rs:1173`, and `main.rs:2287` in `check_records`, which the item leaves out.
4. Agrees. `test\gate.py:475-476` and `test\README.md:384` say "The coordinators above it pass its word on"; `main.rs:1140-1144` reads that coordinator's own members, and `1150` applies to each.
5. Agrees. `test\hunt_1.py:8-12` lists those tests; `main.rs:1052-1058`, `1070-1087`, `1317-1323` are as described.
6. The code side agrees (`world.rs:1106-1114`; `agent.rs:1499`; `main.rs:1409-1413`). I did not have the outline.
7. The code side agrees (`main.rs:741`: `check` is none unless `base_ring_of` gives a ring; `1125-1135`). I did not have the outline.

### The run, step by step

Two levels: the work is `WT0`, its gate list is `T0` (word), `T00`, `T01`, `T02` (vouches).

| # | Does the code do it? |
| --- | --- |
| 1 | Yes. The gate opens only if the work's first cycle (which uses up what it finds, `1331-1334`) came before the vouches. `world.rs:1097-1114` as cited. |
| 2 | Yes. `prompt` and `stopped` are fixed at `1022-1023` and not tested again before the write at `1156`, so the write can be late. The work does not read `vouch/T0`, so this step can also come before step 1. |
| 3 | Yes: `1103-1110`; `1109` is "its check forgets". |
| 4 | Yes: `world.rs:1263`, `1277-1280`, `1281`; `mine` at `main.rs:1391-1393`. |
| 5 | Yes: `1312` reads the four files one after another, and `1324` comes after. |
| 6 | Yes. |
| 7 | Yes for the look (`check.rs:276`, `342`: one step on from the state `T0` vouched for) and the vouch (wave 3 above `vouch_wave` 2). But the vouch needs `T0` not stopped and prompt in K2: see below. |
| 8 | Yes: `check.rs:276` fails because `vouched` is none, `343` gives false, `389` gives wrong; `444-467` puts `x` back. |
| 9 | Yes: `1331-1337`; `used` becomes 1 for each, from the reads of step 5, so the word (x, 2) is not used. |
| 10 | Yes, if no flag stops them then: see below. |
| 11 | Yes. |
| 12 | Yes. K2: the members name `x`, its own vouch names `x'` (`1131-1134`), so it does not agree and `1161-1165` writes the word taken back. K3: `check.rs:343` gives false, the look is wrong, `1103-1110`. |
| 13 | Yes: `newest` is 3; the word (x, 2) has 2 > 1 and 2 + 5 >= 3; each vouch has 3 > 1; `mine` is `x`. `world.rs:1097-1114` passes because step 8 put back the files, the answer and the work file. What step 4 took is still there to take: an arrival is removed only once `gate.step >= at` (`world.rs:1101-1105`). |

So the run stands, by reading. The closing paragraph's reasons (agreed in 2, written in 6, not used by the second mending, first mending met) agree with the code.

### What the run needs that the specification does not list

1. **The flag of step 3 at `T0`'s cycle K2.** `T00` is of scope `T0`, so only a flag for `T0` or `T` stops it. Whatever stops `T00` is in `flag/T00` once it is published: at `1172`, the next file write after the take-back at `1104` (and the record at `1105`). `T0` reads `flag/T00` at `961` in K2, after K2's look, which must see `x'`, so after step 4. If the flag is there, `T0` takes it (`970-996`: none of the refusals there applies) and holds it (`1005-1009`), so `stopped` is true and `1095` does not vouch. If `T0` was so slow that `1006` fails, then `prompt` (`1023`) fails too, since `began` is earlier than `now`. Either way step 7 does not happen. The specification names the need ("has not reached `T0` by its cycle K2") and gives as its ground that the flag is published after the take-back. That alone does not give it, because K2's read is after steps 4 to 6. By the code it takes one of:
   - a **fifth pause**, of `T00` between `1104` and `1172`, lasting from step 3 past `T0`'s read at `961` in K2; or
   - one more cycle of `T00` before step 4, in which the flag has lapsed (`955`), it writes its flag file empty (`1031-1033`) and does **not** vouch again (not prompt, or `above_right` false; a vouch would set `vouched` at `1101` and step 8 would then find `x'` right), with `T01` not reading `flag/T00` in between (`T01` hears `T00`, `226-231`, and `T0` reads `flag/T01`).
2. **More flags than one.** The wrong look of step 8 raises `T00`'s own flag for `T0` (`896`, `938-954`), stops `T00` in that cycle, and is published (`1172`) before the put-back (`1203`). The wrong look of K3 does the same at `T0`. So "one observer stopped by a flag once" is not what the program does in this run. For step 10, `T00`'s own flag has to lapse (`955`), and `T01` and `T02` must not hold it when they vouch (x, 3). For step 13, the work has to read the members' vouches before they take them back on `T0`'s flag of K3. All are tests of a time.
3. **`T0`'s repair in K3** (`1203`): `put_back` follows `T00`'s note only if it is no more than two stretches of five cycles old (`check.rs:253`, `440`). Otherwise `T0` writes `x'` back (`check.rs:457-467`), and step 13's second read has to come before that.
4. `T00` must not look between the first and last write of step 4: with `vouched` none, `check.rs:268-272` gives wrong, not wait, and it would put `x` back in the middle of the step.

## C. Smaller differences: omissions and loose wording, no difference in behaviour under the abstractions

1. **4.4, 8.1 (`halt`): the step at which `stopped` and `prompt` are settled.** 4.4 says "at the step of the look", and 4.3 says only an observer that checks a work looks. `T` at two levels or more and every coordinator above the rings at the bottom have no look, yet have `stopped` and `prompt` (4.5, 4.8), and G4 speaks of "a coordinator and its word". In the code both are computed for every observer at `1022-1023`. The specification names no step for these observers.
2. **6.4 against 11.14.** 6.4 does not say whether an observer does wrong for the whole run; 11.14 says "for a while". If it can end and the observer takes steps again, then the read-back left out in 4.5 (`1064-1066`) is what puts its wave file right, and what it holds (`vouch_wave`, `standing`, `roll_wave`, `rolling`) need not match its files, which it does not read again.
3. **4.9, "change the files of section 3 only in three ways".** The parts not named in 4.2 to 4.8 also write `beat/X` (`800`) and `flag/X` (`1032`, `1172`), which are files of section 3.
4. **4.9, the order.** It gives the flag file once (`1171-1174`). The code also reads it (`1026`) and writes it when not stopped (`1031-1034`), before the wave; 3.7 does cite `1032`. Also not in the order: the check that the life is still its own (`796-798`; `757-759` in 4.2), and the flag out of its scope (`880-884`).
5. **5.9 and 11.10, "The work file is not read back."** It is read at the end of every cycle (`main.rs:1396`), only to decide whether to write a `step` line into the record. `mine` does not take it.
6. **3.5, "Read by".** Not listed: `main.rs:1396`; `agent.rs:1079` and `1542`; `check.rs:414` and `418` (`stands`, from `put_back`); the new-life reads `world.rs:1036` and `agent.rs:1014`; `main.rs:2021` (`status_told`, which the world's work calls at `world.rs:1248`). None reaches `used`, `mine` or the gate; 10.5 and 10.8 cover what they lead to.
7. **3.3, 3.4, 3.6, "Read by".** The world's work reads the vouch and word files of the **agent's** gate list (`world.rs:1170-1175`, the list handed over at `main.rs:1406`) and the action handed in (`world.rs:1168`). 5.8 names this as the world's own condition, outside the gate; the tables of section 3 say only "a work that has it in its gate list". Also: a member of a ring at the bottom reads its own vouch file (`760`); a coordinator reads its member's word file for the number (`869`; 11.8 says so).
8. **6.2, why `T` is never started again.** `1179-1180` and `1184` guard two calls. The call at `1194` ("flag out of its scope") has no such guard and can name `T` (`T` reports to its members and is in their wiring). `T` is still not started: the new process refuses the name (`2690-2692`). But `restart` has by then claimed a life for `T` (`710`). The first such claim is life 1, which is `T`'s own number; after a second, `Watch::look` finds `T`'s sign of life not of the latest life (`680`).
9. **6.3 and the backdoor.** The world's work process itself carries out a backdoor command the agent handed in (`world.rs:1122-1140`, `door_from`), after its second read and before its step. It can so change what it keeps, the action handed in, or end a process. 6.3 covers this; 3.6 and 5.7 do not say the work process can be the one.
10. **4.7, last sentence.** A standing vouch is left standing when the look waited or the observer was not prompt only if it is also not stopped (`1103`).
11. **4.5, `above_right`.** "Not silent" is `Live::Yes` in the code (`837`); `NotYet` does not count, so in its first cycle an observer never takes its coordinator's number.
12. **Section 7.** At the start the wave files are missing (`1493-1499`) and read as nought (`752`, `1048`). So the read-back does write once, in each observer's first cycle (`1064-1065`), which changes nothing a reader sees.
13. **Section 2, `width`.** The 3 is also written into `is_name` (`196`).
14. **4.2.** A new life that neither checks nor gives a word, or whose vouch file names no state, makes no write, so its reads have no write to be "taken with".
15. **5.8.** `still()` is also asked at `world.rs:1126`.

## D. What I checked and found to agree

- **Section 1:** `Files::write` (`477-484`).
- **Section 2:** 2.1 to 2.10 against `is_name`, `coordinator`, `members`, `base_rings`, `base_ring_of`, `work_of_observer`, `kind_of`, `heads_of_work`, `gate_of_work`, `ring_four`, `says`, `scope_of`, `covers`, `rolls` (`746`), the levels (`138-142`) and `FEW` (`131`). The order of 2.7 and 2.9 is the code's.
- **Section 3:** every "Written by" line number; `vouch_of` and `vouch_wave_of`; a missing file reads as empty.
- **4.1, 4.2:** each variable and line; the order read wave, read vouch, write, read word, write; the vouch taken back only if it names a state, the word always.
- **4.3:** `check.rs:257-273` and `385-387`; a look gives right only with the step and number of a text read twice the same with no mark; `check.rs:239`.
- **4.5:** `theirs < wave || (theirs > wave && !stopped)`; `T` counts only if prompt and not stopped; read before write.
- **4.6:** both conditions, `wave - 1` or nought, not under `prompt` or `stopped`.
- **4.7:** the three arms; `wrong` is true only for this observer's own look (the note detection at `903-905` names the other work).
- **4.8:** all reads made whatever `stopped` and `prompt` are; the own vouch only if `standing` and `right` is that state, with `vouch_wave`; `n + FEW >= wave` and `n <= wave`; the four outcomes.
- **Order of an observer's cycle:** wave, numbers ahead, vouch, word, as in 4.9.
- **5.1 to 5.9:** `used` at `1291`; gate reads before the work file; letting go; `mine` compared without the mark; `settled`; fresh with `>` and `+ FEW >=`; `used` taken when open; the second reads of each work; the three writes of each step in order; the counter's one write; `wrote` and `mine`.
- **Every `files.write(`, `files.read(` of a wave, vouch, roll or work file, `write_work(`, `read_work(`, `says(`, `vouch_of(`:** each is in sections 3 to 5, or covered by 6.3, 10.5, 10.8, 10.11 or 10.14, or listed in C.6 and C.7. The backdoor writes no wave, vouch, word or flag file. `spoil` (`1736`) reaches only a counter, so it cannot set "what it wrote" in the world's process.
- **Section 6:** the table of 6.1; 6.3 allows more than every writer of the work's files does (none but the work's own step writes a mark).
- **Section 10:** items 1 to 8 and 10 to 16 allow everything I find the code doing. For item 7 I checked that a read of the world's files made across a put-back is allowed, because 6.3 can change what is kept at any step. Item 9 holds but for part A. Item 11: the reads at `846-876` lead only to `found`, so to flags and `restart`.
- **Section 11:** every citation into `code\`. The other side was not read.
- **Section 8.1:** each event matches the rule it points to. `halt` is in C.1. `spent` says "a state that is not `mine`", which has to include `mine` being nothing, as 5.5 does. Section 9 was not checked.
