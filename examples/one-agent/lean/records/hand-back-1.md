# Hand-back, part one: the specification, the model's definitions and the theorems' statements

Part one is done: the specification, the Lean model as definitions, and 25 theorem statements with no proofs. Nothing is proved yet. Everything below is about a **model** of the protocol written from a reading of `code\`; it is not about the program's source text, and the program was not run.

No statement I wrote looks false to me or to the readers. Five things in the brief's own wording are false or need a narrower form, and one property the model check reported as holding is broken by a longer run; they are listed first under "What I believe to be false".

## Files

All in `one-agent-gate-proof\`:

| File | What |
| --- | --- |
| `protocol-spec.md` | The specification: sections 1 to 8 the protocol and the model with function and line for each item, 9 the theorems in words, 10 the abstractions, 11 the differences from `model-check\model-spec.md`, 12 where the author's account differs from the source and one run. |
| `lean\OneAgentGate\Model.lean` | The model: definitions only, each comment naming its specification item. General in levels, width and `FEW`. |
| `lean\OneAgentGate\Claims.lean` | What the theorems are stated with: `Under`, `ChainRight`, `AboveRight`, `OneWrong`, `depth`, the three bound functions, the example towers. |
| `lean\OneAgentGate\Challenge.lean` | The 25 statements, each ending in `sorry`. |
| `lean\lean-toolchain`, `lakefile.toml`, `lake-manifest.json`, `OneAgentGate.lean` | The project: `leanprover/lean4:v4.37.0-rc1`, no dependencies. `lake build` succeeds with 25 `sorry` warnings and nothing else. |
| `lean\test\Runs.lean` | Runs of the model evaluated with `#eval`, for the existence statements. Not a proof and not part of the build. |
| `reviews\spec-review-1.md` | The first reader's report, word for word (specification against `code\`). |
| `reviews\statement-review-1.md` | The second reader's report, word for word (statements against specification and fault model). |
| `reviews\statement-review-2.md`, `-3.md`, `-4.md` | Three further fresh readings, each of what I changed after the reading before it. |
| `faithfulness\pgate_last_replay.py`, `.txt` | A replay of one run through `model-check\check_gate.py`, written by an agent; see the last item of "What I believe to be false". |

Not yet made: `comparator.json`, the proofs, the faithfulness comparison, `results.md`.

Agents used: four fresh readers given artefacts only, and one agent given my hypothesis to replay a run in `check_gate.py`. Each reader wrote its own report file. The readers were not given `model-check\`, so section 11 of the specification is checked only on its `code\` side.

## What I believe to be false

1. **A bound in the count of `T`.** The fault model says processes run at any pace. Then no bound of G1, G2 or G4 can be in `T`'s count or in cycles: `prompt` and `still()` are tests of a time made before the writes they guard, so a process can be late by any amount after passing them. The bounds I state are in the wave numbers the processes hold and write. `no_time_bound` is the counterexample as a statement; a run was evaluated for D = 0, 2 and 9. The model check's "+4" (P-stale, `FEW` + 4) belongs to its clock pace, which this model does not have.
2. **G4 with an observer above the stopped one doing wrong.** With `T` doing wrong the bound fails: `G4_needs_above` (a 94-step run evaluated, with `w` = 3 and `N` = 100). So G4 is stated only where the stopped observer and everything above it up to `T` do right. For the other cases G2 alone holds.
3. **G4 and the wave as a clock, when two lives of one observer run at once.** The first reader found that the source allows this: `restart` ends the process whose id is in the sign-of-life file (`main.rs:713-716`), and a new life writes its sign of life only at `main.rs:800`. A life started again before that goes on until its next check (`757-759`, `796-798`): it can take its first writes and one whole cycle beside the new life, and its read-back (`1064-1066`) can write a lower wave number over a higher one. I checked this against the source and agree. The model now has a setting `overlap`; G1, G2, G3 and G5 are stated for both settings, and G4 and the clock statements only without it.
4. **G3 beyond what the work reads.** At three levels or more the work does not read the vouches of the members of the rings at the bottom. One such vouch can stand behind several words and more than one step. `G3_beneath_twice` states one example (a 147-step run evaluated). G3 holds for the files of the gate list and no further.
5. **"After it has worked out again that its own state is the state named."** Only the world's work does (`world.rs:1106-1114`). The agent's work reads its work file again and no more (`agent.rs:1499`). The counter at one level reads nothing again (`main.rs:1409-1413`).
6. **P-gate-last, which `model-check\results.md` reports as holding with both mendings.** It is not one of G1 to G6, and the run below does not break them. A 91-step run in the shape S2 (`flags-S2-w3` settings: `FEW` 1, wave to 3, one flag, free pace, both mendings) breaks it. The agent replayed it through `check_gate.py`'s own `succ` and `monitor`: at step 91 P-gate-last is broken for `T0` and P-gate-ever holds. The checker's search with the wave counted to 3 was cut off at 64 steps, so this does not contradict what it explored.
   - In outline: `T0` agrees on a word for `x` from a look made before a step, and writes it late; the work steps to `x'`; `T0` vouches for `x'`; a stopped member puts `x` back; the work counts what it had read as used, but the late word was written after its gate read and before the put-back, so it counts as new; the work steps from `x` after `T0` has taken its vouch for `x'` back.
   - The table with source lines is in section 12 of the specification. The first reader followed all 13 steps through the source and found each does what the cited lines say.
   - In the program it needs more than in the checker's model, none of it tried: the flag that stops the member must not reach `T0` in its next cycle; each wrong look raises a flag of its own that must lapse in time; five pauses of single processes between two file operations. Whether real timing can produce them is not shown.

Two smaller observations about the source, neither a fault of the kinds claimed:
- A new life of a work that ends a begun step leaves that write in `world::wrote`; it becomes `mine` at the end of the new life's first cycle whatever the work file held then (`world.rs:986`, `main.rs:1391-1393`).
- "Flag out of its scope" can claim a life for `T` (`main.rs:1194`, `710`); the new process refuses the name (`2690-2692`), and `T`'s watchers then find it silent.

## Decisions for you

- **Is a bound in carried wave numbers what you want?** It is the only kind that holds at any pace. A bound in `T`'s count would need a pace hypothesis added to the model (the model check's clock pace); I have not modelled one.
- **G4 is narrower than the brief words it** (items 2 and 3 above). If you want G4 with a wrong observer above, the only true form I know is G2 itself.
- **P-gate-last is not claimed.** The model takes the inside of the look as given and lets the work's files be written at any step, so it cannot say that an observer has found no other state right since. Proving it would need `check.rs` and the put-back modelled, and item 6 says it is false at any pace anyway.

## The statements, in words

A wave number is always one a process holds or writes. `N` is the newest number among what the work read at its gate in the cycle of the step. `d` is how many levels an observer is below the head of its tower (0 for the head). A "look" is a recorded one (`Event.found Y x m`): `Y` looked, found `x` right, was not stopped, was in time, and wrote its vouch `(x, m)`. A look that came to right while stopped, late, or with no higher number is not recorded, so "has no look of `x`" means only "never vouched for `x`".

| Statement | What it says |
| --- | --- |
| `G1` | Nobody does wrong. At every beginning of a step from `x`, every observer `Y` that checks that work has an earlier look of `x` with number `m` and `N ≤ m + FEW·(d/2 + 1)`. Any levels, width, `FEW`; with restarts, with `overlap`, with the work's files written by the environment at any step. |
| `G2_chain` | The same for every `Y` that does right and has nobody doing wrong on the way down to it from its head, whoever and however many else do wrong (`T` too at two levels or more). Same bound. |
| `G2_chain_word` | The same for a coordinator's word in place of a look. |
| `G2_past` | One observer above `Y` on that way does wrong, `q` levels below the head, nobody else on that way: bound `FEW·((q+1)/2 + 1 + (d−q)/2)`. |
| `G2_one` | At most one observer does wrong, anywhere: for every checking `Y` that is not it, bound `FEW` if `d ≤ 1`, else `FEW·((d+3)/2)`. |
| `clock_up`, `clock_under`, `clock_order` | Without `overlap`, while `X` and all above it up to `T` do right: `X`'s wave file never goes down, is never above `T`'s, and the numbers of its looks rise strictly. |
| `top_wrong_disorder` | Two levels, only `T` wrong: a run in which `T0` finds one state right at a number and later another at a lower number. |
| `no_time_bound` | Two levels, no fault, for every `D`: a step begins in a state where `T`'s wave file is already `D` or more above `N` and no look has a number above `N`. |
| `G1_tight_two` | Two levels, no fault: a run in which every look of `T00` of the step's state has number exactly `FEW` below `N`. |
| `G3` | A work never opens its gate on a write, by an observer that does right, that it opened on before or counted as used (at the start of a life, or on finding a state it did not write). |
| `G3_instance` | Every step leaves a right observer's vouch or word file as it was or gives it the next write number. |
| `G3_beneath_twice` | In the tower `T`, `T0`, `T00`, `T000` (rings of one, which the program has not): two steps from one state in two cycles, with one look of `T000` in the whole run. |
| `G4_vouch`, `G4_word` | Without `overlap`, `Y` and all above it right. After `Y` begins a cycle stopped holding `w`, every step that begins before `Y` records another look (or word) has `N ≤ w + FEW·(d/2 + 1)`. The stopping enters only as a moment at which `Y` held `w`. |
| `G4_needs_above` | Item 2 above. |
| `G4_again_vouch`, `G4_again_word` | A look is added to the record only by the vouch step of a life that is not stopped, is in time, holds that state as found right and holds that number. A word only by the word step of such a life; where the coordinator checks, it also holds that state as found right. |
| `looked_sees`, `found_after_looked` | A look step that comes to right with `x` is a step at which that observer's work file holds `x` with no mark. Every recorded look comes after such a step of the same observer for the same state. |
| `G5_never` | No step is ever taken from a state of which some right checking observer (with a right way down, or with at most one wrong in all) has no look. |
| `G5_own`, `G5_reads` | Before a step from `x`, in the same cycle, the world's and the agent's work read the work file again as `x` with no mark, and the world's read what it keeps with the number of `x`. |
| `G6_edge` | Three levels, rings of three, `T0` and `T00` wrong: `T000` is stopped and the world's work begins a step from a state none of `T000`, `T001`, `T002` ever vouched for (a 163-step run evaluated). |

"The same with only one of the two doing wrong" is `G2_one` and `G2_past`; there is no separate statement for that tower.

### The bounds, in multiples of `FEW`

| Levels | Checking observers (depth) | No wrong on the way | One wrong anywhere |
| --- | --- | --- | --- |
| 1 | `T` (0), its members (1) | 1, 1 | 1, 1 |
| 2 | head (0), its members (1) | 1, 1 | 1, 1 |
| 3 | head's members (1), theirs (2) | 1, 2 | 1, 2 |
| 4 | depth 2, depth 3 | 2, 2 | 2, 3 |

- In general: `d/2 + 1` with nobody wrong on the way; `(d+3)/2` for `d ≥ 2` with one wrong anywhere. A wrong observer costs one more `FEW` only when it is above `Y` and both depths are odd.
- In the program's sizes that is one case: the bottom members at four levels, when the head's member above them does wrong.
- The formulas were checked against a count of reading paths by a script for depths 0 to 11. That is not a proof.
- **Tightness:** stated only for `d = 1` at two levels (`G1_tight_two`). No other bound is shown met. For `d ≥ 2` a run needs rings of two or more; I described one for three levels but have not built it.

## What the readers found, and what I corrected

**Reader 1 (specification against `code\`).** Every citation it followed points at the right place, and every condition, comparison, branch and order in sections 2 to 5 agrees with the code. Findings:
- Two lives of one observer at once (item 3 above). Corrected: `overlap` added to the model, a new life is five steps, and the read-back of the wave file is a step.
- `FEW` is used in five places, not four (`main.rs:2287`). Corrected.
- The run of section 12 stands step by step, but needs more of the program than I had listed. Corrected: the list is now in the specification.
- Fifteen omissions or loose sentences (which step settles `stopped` for an observer with no look; reads of the work file not listed; `still()` also asked at `world.rs:1126`; the work file is read at `main.rs:1396` for the record only; `above_right` needs the sign of life seen changing; and others). All corrected in the text.
- Left open by reading: whether a file operation of a process being ended can still land after its next life begins. With `overlap` this is covered for an observer; for a work it is not in the model.

**Reader 2 (statements against specification and fault model).** No statement looked false; it gave a run for each existence statement and tabulated the bounds. Findings:
- `G4_again_*` did not tie the life to the step. Corrected: they now name the action and the step.
- G4 fails with `T` wrong (it gave the run). Added as `G4_needs_above`.
- G3 says nothing of vouches the work does not read (it gave a three-level run). Added as `G3_beneath_twice`.
- G5 is G2 read the other way and says nothing of a state put back; the state of a step is the state read. Now said in the comment and the row.
- `G6_edge` did not say `T000`'s life was its latest. Corrected.
- Rows of section 9 that said more than the Lean. Corrected.

**Reader 3 (the five changed statements).** All three existence statements true by evaluated runs. Findings:
- `no_time_bound` said less than its comment: `T` could count after the step. Corrected: it is now about the state the step is taken from.
- `G6_edge`'s "never found right" was really "never vouched for". Corrected in the comments, the rows and a note at the head of `Challenge.lean`.
- `G4_again_word` said nothing of the coordinator's own look. Corrected: a conjunct added for a coordinator that checks.
- "Only" was not stated in `G4_again_*`. Corrected: both are now over everything a step adds.

**Reader 4 (those three, and the table).** All true on every branch; `no_time_bound` evaluated for D = 0, 2, 9. Finding: no statement joined a recorded look to a look step at which the file held that state. Added: the event `looked`, `looked_sees`, `found_after_looked`.

**Reader 5 (the two added).** No fault found; 46,250 random steps evaluated with no failure. One loose comment corrected.

Still by reading and not stated: that the look step a recorded look rests on is the one of the same cycle of the same life; that a `begin` follows an `opened` of the same cycle.

## Abstractions, and what each leaves out

1. **The inside of the look** is taken as given: a look comes to right, wait or wrong in any way, but to right with a state only when the work file holds that state with no mark. Left out: `seen`, `before`, `vouched`, the working out of a step, the order to settle, the count of the agent's actions. So nothing here says a state found right is a right state, or that an observer has found no other state right since.
2. **The look is one step**, at its last read. Left out: that the same text stood at the first read.
3. **Flags:** `stopped` comes out either way each cycle. Left out: who raises what for which scope, passing on, hold times, the flag files.
4. **Time:** every test of a time comes out either way (`prompt`, `still()`, waiting too long, silence, flag hold). Left out: every bound that rests on being in time.
5. **Repair:** a put-back is a write of the work's files of any value at any step; starting again is at any step. Left out: which state, by whom, when.
6. **A new life of a work** does not look for a begun step; that write is one of the environment's, and "what it wrote" starts as anything.
7. **What the work keeps** is one number. Two contents with one number are one.
8. **What there is to do:** with its gate open a work goes on or not, and the state a step leads to is any. The world's own condition on the agent's action is not modelled.
9. **The read-back of the wave file** is one step, not a read and a write.
10. **Lives:** with `overlap` every earlier life of an observer may go on without end (the source allows first steps and one cycle). Without it, none. A work has one life at a time: a work started again before its first sign of life cannot open its gate in its first cycle and leaves at the next (`main.rs:1306`, `1331-1334`), by the first reader's and my reading.
11. **Steps that write nothing** exist where the source writes under a condition. `T`'s count and its write are one step. Letting go, the read of the work's own state and the deciding of the gate are one step.
12. **The reads for "word not true" and "wave ahead"** (`main.rs:846-876`) lead only to flags and restarts, and are not steps.
13. **An observer doing wrong** has no steps and is wrong for the whole run; its wave, vouch and word files hold anything at any step. It does not write the work's files as itself, but item 5 lets anyone.
14. **A file that cannot be read** is not modelled.
15. **Not modelled at all:** signs of life, wiring, lives' claims, records, the log, the page, the backdoor, the language model, the other files.
16. **`width` is one number** for every ring; every work file starts at (0, 0).
17. **`levels`, `width` and `FEW` have no lower limit** in the statements. If a proof needs `levels ≥ 1` I will add it and say so.

## Where `code\` differs from `model-check\model-spec.md`

1. **Levels.** It is two levels; the source runs one to four. At three or more a coordinator reads its members' members too (`main.rs:1136-1144`) and a head's members give words.
2. **One level.** The source has a counter whose step has no mark and no second read. The model check has no such shape.
3. **`T` can be stopped.** Its 8.1 says never. In the source `T` does not count while it holds a flag for scope `T` (`main.rs:1038`).
4. **The end of a work's cycle.** Its 6.6 reads the work file again and takes that as `mine`. The source no longer does: `mine` becomes what the process itself wrote (`main.rs:1388-1393`, `world.rs:983-1003`), and becomes the found state at once when it is not `mine` (`main.rs:1336`). That read was the reason its results gave for the second mending alone failing.
5. **A new life of a work** leaves the write that ends a begun step in "what it wrote" (see the smaller observations).
6. **Lives.** It ends the old process before the new begins. The source can leave an earlier life of an observer running.
7. **The word.** The rule about no number ahead, which it cites from a working folder, is in the source here (`main.rs:1150`). The first mending is at `1131-1134`, the second at `1331-1337`.
8. **Members' numbers ahead** is `main.rs:865-876` and `1193`, by the silence time, and reads the word file too.
9. **Repair.** The put-back now follows another's put-back only on its note (`check.rs:248-254`, `440`); an order to settle takes only a state near the one held (`283-287`). Neither is in either model.
10. **The agent's second read** is `agent.rs:1499`.
11. **A process doing wrong** could write the work's files a set number of times there. Here it writes its own three files only, and the work's files are the environment's without limit.
12. **A wrong number in one file** is not a fault of its own here; it is covered by an observer doing wrong, which is then left out of every claim for the whole run.
13. **Modelled differently, not a difference in the source:** the look (three reads with what the observer keeps, there; given, here), flags (one mark per observer and a held count, there; free each cycle, here), the wave read-back (only in runs with a wrong number, there; every cycle, here), pace (free, clock and rounds with a hold-up, there; free only, here), contents (named, with a rule for a valid step, there; a number, here), bounds on the wave and steps (there; none here).

## Where the author's account differs from the source (read, not run)

- `docs-plain\3-the-observers.txt` says a word "more than a few cycles old"; the source compares wave numbers (`main.rs:1150`).
- The comments at the head of `main.rs` (9-10, 27-29) and at `work_loop` (`1277-1282`) say a work steps on "the four observers of its ring"; the source reads the gate list, which at three levels or more holds no member of a ring at the bottom.
- The comment on `FEW` (`main.rs:130`) describes one of its five uses.
- `test\gate.py` (`coordinators_word_deep_L4`) and `test\README.md` say "the coordinators above it pass its word on"; the source has the coordinator above read that coordinator's members itself (`main.rs:1140-1144`).
- `test\hunt_1.py` lists as failing tests in which a wave number too high for a moment leaves the work never stepping; the source here takes a number down, takes back a vouch or word whose number is ahead, and lets go of a remembered number. The tests were not run.
- The brief's outline says a coordinator names a state only in a cycle in which its own look found it right. That holds for a coordinator of a ring at the bottom; one higher up has no look.

## For part two

- The proofs of the 20 universal statements, and the five runs by kernel evaluation. If the kernel is too slow for the 163-step run at rings of three I will say so before changing a statement.
- The model-against-model comparison with `check_gate.py`, `comparator.json` and the axioms of each theorem, and `results.md`.
- Limits kept so far: no Docker, no git, the program not run, nothing sent to any port, no process stopped, one Lean build at a time, nothing read or written under `X\` outside this folder except the two reference folders the brief names. The readers and I used the session's scratchpad folder under `%TEMP%` for throwaway scripts.
