# The Lean proof about One Agent's gate, last pass

There are now **36 statements**. The sandboxed judge accepts all 36, both with `lake comparator` and with `lake comparator --paranoid`, each on a fresh copy under WSL. The judge ran in my folder `~/one-agent-gate-final-1129/`; the final run is in `run-3/`.

- **No earlier statement changed.** The 28 earlier statements keep their exact text. `Model.lean` is unchanged.
- **Eight statements are added:** the verifier's six; `reader_reads`, which states what `world_seen` rests on; and `one_late_write`, a run of my own.
- **No hypothesis was added** to any statement.
- **The model and the final source differ in one way that matters, and it is narrow.**
  - G4 and the clock statements are proved only with no two lives of one observer at once. The final source still leaves one window for two lives: one file operation of a process that has just been ended.
  - `one_late_write` shows in the model that one such late step breaks both G4 and `clock_up`.
  - Whether the kernel lets that write land after the next life has begun is not settled by reading.
- **Two smaller differences:**
  - At one level, `T` goes on after a write that fails.
  - A process started from outside the tower can run beside a life. That is outside the model.

Everything said of the program below rests on reading. Nothing was run.

## The model read against the final source

I read `protocol-spec.md` rule by rule against `code-final\tower\src\`, with `code-earlier` open. Every reference in the spec now points to `code-final`.

**Rules that are unchanged text at moved lines:**
- names, shape and gate list (`main.rs:201-376`);
- the new life (`1851-1874`), plus a check at `1856` that ends the life having written nothing;
- the look (`2087-2108`; `check.rs:257-272`, `395-397`);
- `stopped` and `prompt` (`2242-2243`);
- the wave and read-back (`2255-2286`), numbers ahead (`2290-2307`), the vouch (`2312-2334`) and the word (`2343-2388`);
- `work_loop` (`2520-2641`): letting go, `mine`, fresh and open;
- the work's second reads (`world.rs:1364-1381`, `agent.rs:1711`), the steps (`world.rs:1541-1559`, `agent.rs:1719-1722`, `main.rs:2650`) and the end of a cycle (`2630-2632`).

**Changes that bear on a statement** are listed in the new section 13 of the spec. In short:

1. **`restart` and lives.** This is covered below.
2. **`Files::write`.** A write that still fails ends the process, except `T`, which goes on (`main.rs:1415-1435`).
   - At two levels or more this changes nothing: `T`'s only file in the model is its wave file, and what readers see is a model run in which `T` counts later.
   - At one level, `T` also vouches and gives a word. For such a run `T` counts as the observer doing wrong: `G2_one` and `G2_past` cover its members, and nothing covers `T` itself.
3. **The world's journal and `redo`** (`world.rs:1540`, `1209-1277`). These are covered as environment writes.
4. **The backdoor pass takes no step** (`world.rs:1407-1413`). Covered: the model lets a work stop there.
5. **`Files::read` limits, wiring fallback, flag handling, and the folder and process look.** These reach the model only through choices it leaves free: `stopped`, `above`, and restarts.

**Two lives at once.**
- **What the final source does.** A life is claimed before its process starts. A process ends at its start unless the tower started it and its life has a claim (`3922-3944`). `restart` signals every process of the name except one of a later claimed life (`1787-1810`, `mine_to_end` `1654-1659`), and looks again before it starts (`1814-1816`). Each new life checks its claim at once (`1856`, `2536`, `world.rs:1292`, `agent.rs:1158`). The members of `T` end leftover lives (`strangers` `513-565`, used at `2005-2022`).
- **What is left (spec 6.2):**
  - *A late start.* A life started after a later claim reads one file, or its gate list, and ends. It writes nothing.
  - *A signalled life.* An ended life can still complete one system call, so one file operation can land late. That it is one is from knowledge of Linux, not from the source.
- **G3** holds of the final source by reading. A work's gate is opened by one life at a time: a signalled work process cannot both read and write. The verifier's frozen-copy path, in which two lives of a work open on one write, is closed.
- **G1, G2, G5 and the extras** hold for both settings of the model, so the final source is covered for them.
- **G4 and the clock** hold only for runs in which every write of an ended life lands before the next life begins, and no process is started from outside.
- **Outside the model** (found by the fresh reader): a process started from a shell that has ended has `T`, the container's first process, as its parent (`started_by_tower`, `3986-4009`).
  - Under the life that runs, it runs beside that life until a member of `T` next looks, which is every 30 of that member's cycles.
  - Two such work processes can each open their gate on one write, so G3 can fail there. Two such observer processes can both write the wave file, so the clock can fail.

**The second reader.**
- `world_seen` and `world_vouches` share `vouched_number` (`main.rs:1236-1243`).
- `read_recorded`, `record_grows` and `reader_bound` cover `world_seen` as they cover `world_vouches`. The step from reads made at different moments to the hypothesis was argued in words.
- `reader_reads`, proved in Lean, now states that step. If every file of the gate list was read at some moment of the run, each naming `x` within `FEW` of `N`, then at the last read the right observers' words are recorded, and every right checking observer with a right way down to it has a look of `x` within `FEW·(d/2+1)` of `N`.
- That `vouched_number` is this reader is by reading.

**The 91-step run.** It is still a run of the model, which has not changed. By reading it is also a run of the final source: its table now cites `code-final` (spec section 12), and it needs the same list of pauses and flags as before. It is listed and not closed, as the owner decided. It was not tried.

## The six results

All six use the verifier's action lists, copied as they stand; the fresh reader compared all six line by line. Their proofs are in `Proofs\RunsMore.lean`, by `decide +kernel`. All six went through as the verifier wrote them.

| Statement | What it shows |
| --- | --- |
| `G1_tight_three` | Depth 2, three levels: `N` = 11, one look at 1. |
| `G2_one_tight_four` | Depth 3, four levels, `T00` wrong: `N` = 16, one look at 1. Also states `OneWrong`, and that `lagPast` equals `lagOne` there. |
| `G3_beneath_twice_three` | Rings of three: the nine bottom members each check the work, are not read at the gate, and have one look each. |
| `G4_needs_above_once` | The halt shown is the only stopping of `T00`: `w` = 3, `N` = 100. |
| `G4_needs_one_life` | With `overlap`: `w` = 0, `N` = 20. In this run the stopping is recorded by `T00`'s earlier life, which the final source does not allow. The comment says so. |
| `G4_needs_head_right` | Only `T0` wrong, `T` right: `w` = 3, `N` = 20. |

`one_late_write` is my own run, beyond the six. Only `T0` is restarted, once, and its earlier life then takes exactly one step. That step lowers `T0`'s wave file from 7 to 1. After it, `T00` stops holding 1, and a step begins with `N` = 7.

## The comment on `G5_never`

The new comment says nothing is stated of a change that lands after the work's reads. By reading:
- The mark and the last write overwrite a change to the work file.
- A change to the world's files may be overwritten or may stay, depending on when it lands. `store` rewrites only the files that differ when it reads them again, and only as far as it gets.
- For a step from outside, the world reads its answer a second time (`world.rs:1533`). It puts that answer, changed or not, into the new state's number and does not write it.
- Where a change stays, the observers that hold the earlier state find the new one wrong (`check.rs:328`).

The statement itself is unchanged. The same wording is in spec section 9 and in `results.md` 8.4.

## The checks

All checks ran on clean copies under WSL. The outputs are in `one-agent-gate-final\records\`, and the script that ran them is `records\checks.sh`.

| Check | Result | File in `records\` |
| --- | --- | --- |
| `lake build` | 35 jobs, 0 warnings | `build.txt`, `counts.txt` |
| Build of the statement file (`Challenge.lean`) | 36 `sorry` warnings, one per statement | `challenge.txt` |
| Forbidden words | no `sorry`/`axiom`/`native_decide`/`unsafe`/`implemented_by`/`extern`/`opaque` outside `Challenge.lean` | `words.txt` |
| `set_option` | 22 lines, linter options only, at the head of 11 files; none in a definition or statement | `set_option.txt` |
| Axioms | all 36 depend on `[propext, Classical.choice, Quot.sound]` | `axioms.txt`, `axioms-summary.txt` |
| `make_solution.py --check` | passes | `make_solution_check.txt` |
| `leanchecker`, `leanchecker --paranoid`, `leanchecker-paranoid` | each exit 0 | `leanchecker.txt` |
| `lake comparator` | exit 0, "Your solution is okay!" | `comparator-plain.txt` |
| `lake comparator --paranoid` | exit 0; the paranoid, lean4lean, nanoda, con-leche, con-ron and default kernels all accept | `comparator-paranoid.txt` |
| `lake comparator --json` | `"sandboxed": true`, `"accepted"` | `comparator-json.txt` |

The sandbox was `COMPARATOR_BWRAP=$HOME/bwrap-local/usr/bin/bwrap`. Nothing was refused and nothing was worked around.

- `records\lean-changes.diff` is the diff against the project as received.
- `records\challenge-lines-removed.txt` lists the five lines removed from `Challenge.lean`; all are comment lines.
- The old `lean\checks.txt` and `lean\axioms.txt` are left as records of the earlier pass.

Two fresh readers checked the work, each seeing none of my reasoning: one full reading, then one targeted reading of my fixes. Their findings were folded in:
- a conjunct was added to `one_late_write`, so the stopping is pinned after the late step;
- the comments were corrected;
- the outside-start case was added;
- the claims about writes and `store` were narrowed.

All checks were run again after those changes.

## What is not established

- **The program running.** Nothing was run, and none of the runs was tried in the program.
- **G4 and the clock where an ended life's write lands after its next life began.** Whether that can happen is the kernel's matter.
- **Anything for a process started from outside** the tower.
- **`T` at one level** in a run with a failed write. Argued, not run.
- **P-gate-last.** It is not claimed.
- **Any bound in time.**
- **The bounds not shown to be met:** `d` = 0, and depths 2 and 3 at four levels with nobody wrong.
- **G4** with a wrong coordinator below the head, or for the word.
- **G3** for vouches the work does not read.
- **That `world_seen` and `world_vouches` are the reader of `reader_reads`.** By reading only.
- **Liveness.**
- **The comparisons with the model checker** were not redone against `code-final`.

Changed files, in `one-agent-gate-final\`:
- `protocol-spec.md`
- `results.md`, which has all 36 statements in its appendix
- `lean\OneAgentGate\Claims.lean`, `Challenge.lean`, `Solution.lean`
- `lean\OneAgentGate\Proofs\Reader.lean`
- new: `lean\OneAgentGate\Proofs\RunsMore.lean`
- `lean\comparator.json`, `lean\Axioms.lean`, `lean\tools\make_solution.py`
- new: `records\`

Nothing under `shared-templates` was read or changed. The other folders in the WSL home were left alone.
