# Hand-back, part two: the proofs, the comparison, the checks and the write-up

All 28 statements are proved in Lean for the model: the 25 of part one, unchanged, and three extras for a second reader of a gate list. `lake comparator` was not run; everything else asked for was. No statement was found false and none was weakened.

Everything below is about a **model** of the protocol written from a reading of `code\`. The program was not run.

## What was done

- **The proofs.** `lean\OneAgentGate\Solution.lean` proves every statement of `Challenge.lean`; the work is in `lean\OneAgentGate\Proofs\` (eleven files, about 4,500 lines).
- **No hypothesis was added to any statement.** `G2_past` carries `hbad` (the observer above does wrong) and does not use it: the bound holds either way.
- **The six runs** are proved by the kernel carrying them out; the longest is 163 actions, at rings of three as stated. `no_time_bound` is for every `D`: 77 actions carried out by the kernel, then `T` counting `D` times by induction.
- **The extras** (your item c): `read_recorded`, `record_grows`, `reader_bound`. Details below.
- **The write-up** is `results.md`: what is proved, each statement in words and in Lean, every hypothesis and why, abstractions, faithfulness, the checks, what was found, what is not established, and "Changes in the source since the frozen copy".

## The checks on every theorem

| Check | Ran? | Result |
| --- | --- | --- |
| `lake build`, Windows | yes | 33 jobs, no error, no warning |
| `lake build` from a clean copy, WSL (Linux) | yes | the same |
| No `sorry` | yes | none in the model, the definitions, the solution or the proofs |
| `#print axioms`, each of the 28 | yes | each within `propext`, `Classical.choice`, `Quot.sound` (`lean\axioms.txt`) |
| Statements of `Solution.lean` equal those of `Challenge.lean` | yes | `Solution.lean` is written from `Challenge.lean` by `lean\tools\make_solution.py`; `--check` passes; a fresh reader also compared the two as text |
| `leanchecker`, `leanchecker-paranoid` on the solution | yes, both systems | exit 0, no output |
| `lake comparator`, and `--paranoid` | **no** | see below |

**Why the comparator was not run.** On Windows it needs `--inadvisably-no-sandbox`; the tool harness refused that command and I did not go round it. In WSL it needs `bwrap` (bubblewrap), which is not installed, and I did not install it. `lean\comparator.json` is ready with the 28 names. To run it: in a Linux with bubblewrap, from a clean copy of `lean\`, `lake comparator` and `lake comparator --paranoid`.

The outputs of all the checks are in `lean\checks.txt`.

## The comparison with the model checker

This is model against model: `check_gate.py` against `Model.lean`. Program against model rests on reading.

- **Situations:** 2,212 runs. 2,200 are seeded random walks through the checker, 40 for each of 5 shapes and 11 kinds (no fault, stops, flags, changes, hold-ups, mixed, `T` wrong, head lying, member lying, each of the last two also writing the work's files). The rest are the 91-step run and five by-hand runs, each twice.
- **Size:** 418,647 checker steps, 285,396 with a Lean counterpart, 1,600 gate openings, 1,135 step beginnings, 29,917 vouch writes and 6,164 word writes.
- **Shapes:** S2, M2, R2, and two agent shapes both models have. The checker's A1 and A2 as named cannot be expressed in the Lean model, where every ring has one width.
- **Whether any differed:** yes, 49 runs, all for one reason.

| Difference | Which is right by the source |
| --- | --- |
| `mine` at the end of a work's cycle, and from it `used` and whether the gate opens next (all 49 runs; it can go either way) | The Lean model. `main.rs:1331-1337` and `1388-1393`: `mine` does not take a read of the file. The checker follows the earlier copy |
| The wave read-back and the word take-back in a new life are steps in Lean only; nothing visible changes | The Lean model (`main.rs:1064-1066`, `772-774`) |
| The checker's head reads no member when stopped, late or when its own vouch does not count; Lean reads all; what is written is the same | The Lean model (`main.rs:1124`, `1140-1144`) |

- No difference was found in any wave, vouch, word or work file, or in the step at which anything is written.
- A control (a wrong verdict fed to Lean; a wrong expected value) was reported as a mismatch both times.
- Not covered: levels other than 2, `overlap`, `T` stopped, the counter, two wrong observers, Lean's write numbers. Hold-ups were thin (71 looks).

The third row is one more difference from `model-check\model-spec.md` than part one listed; it is now item 7a of section 11 of the specification.

## Your three decisions

1. **Carried wave numbers.** Kept; no pace hypothesis. `results.md` says in its first lines that at any pace the wave number is the only clock the protocol has, with `no_time_bound` as the reason.
2. **G4.** Kept as stated, with `G4_needs_above` as the reason. The write-up says that with a wrong observer above, G2 is what holds.
3. **P-gate-last.** Not claimed. The 13-row table with source lines, the replay, and the list of what the program would need are in section 8.1 of `results.md`. It says the run breaks P-gate-last and none of G1 to G6, was replayed in the model checker, and was NOT tried in the program.
   - New from the comparison: the 91-step run is a run of the Lean model too, and so of the rule in `code\` as read. A variant of it exists in the checker only, because the source no longer reads the work file back.

## The three changes in the source

**a. Two lives at once.** `code\` is in the setting with `overlap`; `code-later\` is meant to be in the setting without it. G1, G2, G3, G5 and the extras are proved for both settings; the clock statements and G4 only without. Reading the new `restart` against the first reader's argument:
- **Closed:** a life started again before its first sign of life is now found in `/proc` and ended, once the `start` that made it has returned.
- **Left, a read only:** a restarter held up ten cycles or more between its claim (`code-later` `main.rs:794`) and its `start` (`819`) can start a life after a newer one exists. That life reads its own wave file once (`853`), finds the later life (`858`) and exits. It writes nothing.
- **Left, not settled by reading:** `kill` is sent and not waited for (`799`, `816`). If a file operation of the old process is under way, whether it can land after the new life's first operations is the kernel's matter. If it can, it is one late write of a vouch, word or wave file. G1, G2, G3 and G5 as proved cover that; the clock statements and G4 would rest on it not happening.
- **Left, outside the source:** the scan passes over a process whose `exe` cannot be read, does nothing if `/proc` cannot be listed, and drops the result of `kill`, silently.
- **New:** nothing compares a life, so a held-up restarter ends the life a later restarter started. That is one process ended, not two running.

**b. `T`.** Mended as you say: no path claims a life for `T`. One read of a life file for `T` is left (`763`, of `life/T.0`, which nothing writes).

**c. `world_vouches`.** `reader_bound` is the statement that carries over.
- It says: whenever the record holds, for every right observer of a work's gate list, that it said one state with a number no more than `FEW` behind some `N`, every right checking observer with a right way down to it has a look of that state within `FEW·(d/2 + 1)` of `N`.
- By reading, a call of `world_vouches` that returns true meets that hypothesis, with `N` the agent's own newest number.
- The step from "read at different moments" to the hypothesis is argued from `read_recorded` and `record_grows`; it is not itself a Lean statement.
- Not covered: `world_vouches` has nothing like `used` (the same four standing words pass every cycle), reads no work file (no mark), and compares with a number the agent read earlier from its own towers. Nothing is said for an observer with someone doing wrong above it.

The answer naming its action is inside the look, as you say; the condition the model takes from the look is unchanged text.

**The other observation (a new life's write left in "what it wrote").** In the model it cannot let a step be taken that G1 to G5 forbid: a new life begins there with "what it wrote" holding any state or none, and G1 to G5 are proved for every such value. What it changes is when the second mending counts what was read as used. The comparison has a run in which it keeps the gate shut where a read of the file would have opened it. That it can also open the gate a cycle earlier is argued; no run was made.

## What is not established

The full list is section 9 of `results.md`. The main ones:
- anything about the program when run;
- the comparator's judgement;
- that any bound but one (`d = 1`, two levels) is met;
- what a wrong observer can cause beyond three runs;
- G4 with a wrong coordinator between `T` and the stopped observer;
- that G4 and the clock fail with two lives (argued, not shown by a run);
- that a look step and the vouch after it are of the same cycle (by the order of the steps, not a statement);
- liveness of any kind.

## Readings and agents

- Two more fresh readings: `reviews\statement-review-5.md` (the three extras; found the statements right and the join to a reader an argument in words) and `reviews\results-review-1.md` (the write-up against the artefacts). The second found seven statements the artefacts did not bear out and twelve loose ones; all were corrected. Those corrections were not read again by a fresh reader.
- Agents wrote the G3 proof, the clock proofs, the comparison harness, and the reading of `code-later\`; each was given a plan or the artefacts, and I checked their output by building it or against the source.
- The comparison agent could not write its report file; its content is section 6.2 of `results.md` and its raw output is kept.

## Left behind

- Two copies of `lean\` in the WSL home, `~/one-agent-gate-check` and `~/one-agent-gate-check-3`, used for the clean builds. A safety check stopped me removing them; they can be deleted.
- `lean\test\Runs.lean` is the part-one evaluation file; `Proofs\Runs.lean` supersedes it.

Limits kept: no Docker, no git, the program not run, nothing sent to any port, no process stopped, one Lean process at a time, nothing read or written under `X\` outside this folder except the two reference folders the brief names.

## Files

In `one-agent-gate-proof\`:
- `results.md`
- `protocol-spec.md` (updated: the extras in section 9, item 7a in section 11)
- `lean\OneAgentGate\Model.lean`, `Claims.lean`, `Challenge.lean`, `Solution.lean`
- `lean\OneAgentGate\Proofs\` (`Basic`, `Tools`, `Local`, `InvA`, `Descent`, `OneStep`, `Own`, `Once`, `Clock`, `Reader`, `Runs`)
- `lean\tools\make_solution.py`, `lean\comparator.json`, `lean\Axioms.lean`, `lean\axioms.txt`, `lean\checks.txt`
- `faithfulness\compare.py`, `compare_lean.lean`, `compare-output.txt`
- `faithfulness\code-later-diff.md`
- `faithfulness\pgate_last_replay.py`, `pgate_last_replay.txt`
- `reviews\statement-review-5.md`, `reviews\results-review-1.md`
