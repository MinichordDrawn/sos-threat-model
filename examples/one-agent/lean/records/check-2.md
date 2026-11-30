# Independent check of the last pass of the One Agent gate proof

**Results in brief**
- **The sandboxed judge accepted all 36 statements in my own run.** I ran `lake comparator`, `lake comparator --paranoid` and `lake comparator --json` under WSL with bubblewrap. Each used its own fresh, unbuilt copy, and each exited 0 ("Your solution is okay!"; JSON `"sandboxed": true`, `"judgement": "accepted"`).
- **The 28 earlier statements are unchanged.** Their Lean text is identical in both `Challenge.lean` and `Solution.lean`. `Model.lean` is byte-identical. `Claims.lean` only gained four new tower definitions. Three comments changed and none of them changes a meaning.
- **All eight new statements say what `claims.md` says of them.** None is narrower or wider. Two points need noting:
  - `G4_needs_one_life` fails the bound only through a stopping recorded by the stale life, which holds the number 0. `claims.md` says so itself.
  - "breaks `clock_up` / G4" in `one_late_write` follows from the statement in one easy step (from `run` to `Reach`). It is not itself a Lean statement.
- **I found no place where the model and the final source differ in a way that matters beyond what `claims.md` already says.** I add three small observations in check 5: a way a life number can be lived twice, an ordering point about the late rename, and that G1 for `T` itself is what fails at one level. I also found five small inaccuracies in `claims.md` (end of check 5).

---

## Check 1. It compiles, on the three axioms

**What I ran.** I copied `lean\` four times into my own new WSL folder `~/oag-final-indep-1129/`:
- `src/` is the reference copy. Its SHA-256 hashes match the Windows `lean\` file for file, 24 files.
- `build/` is for the build.
- `judge-plain/` and `judge-paranoid/` are for the judge. A fifth copy, `judge-json/`, was made later.

Toolchain: Lean 4.37.0-rc1 (commit 0b77e12) and Lake 5.0.0-src+0b77e12. None of the copies had a `.lake` folder.

- `lake build` from clean: 35 jobs, "Build completed successfully", no errors, no warnings (18 s).
- `lake build OneAgentGate.Challenge`: exactly 36 warnings "declaration uses `sorry`", and nothing else.
- **Forbidden words.** I searched every file for `sorry`, `axiom`, `native_decide`, `unsafe`, `implemented_by`, `extern` and `opaque`.
  - None appear in any Lean file except the 36 `sorry` in `Challenge.lean`.
  - `axiom` appears only inside `#print axioms` lines in `Axioms.lean`.
  - `tools\make_solution.py` mentions `sorry` in its own text.
- **Dependencies.** `lake-manifest.json` lists no packages and `lakefile.toml` has no `require`. Every import is inside the project, and `Model.lean` imports nothing.
- **No shadowing.** I also found no `macro`, `syntax`, `notation`, `elab`, `instance`, `#exit` or `open` in the library. The only attributes are two `@[simp]` lemmas in `Proofs\Basic.lean`.
- **`test\Runs.lean`.** This new file holds `#eval`s. It is not part of the library, is not built and is not imported.
- **Every `set_option`: 22 of them**, two per file, all at the head of the file, none inside a definition or a statement:
  - The 11 files are `Solution.lean` and ten files of `Proofs\`: Clock, Descent, InvA, Local, Once, OneStep, Own, Reader, Runs, RunsMore.
  - All 22 are `linter.unusedSimpArgs false` and `linter.unusedVariables false`. These are linter options only.
  - `Model.lean`, `Claims.lean`, `Challenge.lean`, `Proofs\Basic.lean` and `Proofs\Tools.lean` have none.
- **Axioms (`lake env lean Axioms.lean`, exit 0).** 34 of the 36 rest on `[propext, Classical.choice, Quot.sound]`. Two rest on only `[propext, Classical.choice]`: `top_wrong_disorder` and `G3_beneath_twice`. All are within the permitted three.

## Check 2. The judge, in its sandbox

`COMPARATOR_BWRAP=$HOME/bwrap-local/usr/bin/bwrap`. Each run was on its own fresh copy with no `.lake`, in `~/oag-final-indep-1129/`. Outputs are in `.../out/`.

| Run | Folder | Result |
| --- | --- | --- |
| `lake comparator` | `judge-plain/` | exit 0, 38 s: "Lean default kernel accepts the solution", "Your solution is okay!" |
| `lake comparator --paranoid` | `judge-paranoid/` | exit 0, 1 min 27 s. Accepted by: Lean paranoid kernel; lean4lean ("checked 3338 declarations"); nanoda; con-leche ("accepted 3341 declarations (--verified)", peak RSS 0.87 GiB); con-ron ("accepted 3341 declarations (--verified)"); Lean default kernel. Ends "Your solution is okay!" |
| `lake comparator --json` | `judge-json/` | exit 0: `"sandboxed": true`, all 8 stages `"success"` (including `compare_statements` and `check_axioms`), `"judgement": "accepted"` |

Output files: `comparator-plain.txt`, `comparator-paranoid.txt`, `comparator-json.txt`, `build.txt`, `challenge.txt`, `axioms.txt`.

## Check 3. The 28 earlier statements against `earlier\lean\`

I compared the two trees file by file.
- **Identical:** `Model.lean`, `OneAgentGate.lean`, `lakefile.toml`, `lake-manifest.json`, `lean-toolchain`, and the proof files Basic, Clock, Descent, InvA, Local, Once, OneStep, Own, Runs and Tools.
- **`Claims.lean`:** four definitions inserted and nothing else changed: `plainThree`, `oneWrongFour`, `headWrongTower`, `twoLivesTower`.
- **`Proofs\Reader.lean`:** two theorems appended at the end, `run_log` and `reader_reads_reach`. Nothing earlier changed.
- **New files:** `Proofs\RunsMore.lean` and `test\Runs.lean`.
- **`Axioms.lean`, `comparator.json`, `tools\make_solution.py`:** only the eight new names were appended.

**Statement text.** A script extracted each `theorem NAME … := by` and found:
- the statement text of all 28 is identical between the earlier and the current `Challenge.lean`;
- it is identical between the earlier and the current `Solution.lean`;
- all 36 statements in `Solution.lean` are word for word those of `Challenge.lean`;
- `Solution.lean` contains no other declaration, only the 36 theorems in `namespace OneAgent` with `variable (P : Params)`, and has no `open`;
- every library file uses only `namespace OneAgent`;
- the judge's `compare_statements` passed, which compares the elaborated statements.

**Comment changes in `Challenge.lean`:**
1. The file head now says the two runs in `twoLivesTower` use `overlap`.
2. The comment on `G4_needs_above` now says `T00` is stopped twice and the bound fails for the later stopping. It points to `G4_needs_above_once` and `G4_needs_head_right`, and drops "no statement for a wrong coordinator between".
3. The comment on `G5_never` now says nothing is stated of a change after the reads, and describes the source.

Five comment lines were removed in all. `Solution.lean` has the same two docstring changes, plus one header line and `import OneAgentGate.Proofs.RunsMore`.

No change touches a definition or statement the 28 use, so none of the 28 is touched.

I evaluated the earlier `g4Run` in Lean. The new remark on `G4_needs_above` is true of it: T00 is stopped at 100 and again at 3, and the begin has N = 100, so only the later stopping fails the bound.

## Check 4. The eight new statements

I wrote my readings from `Challenge.lean` and the definitions before reading `claims.md`. I evaluated each run in Lean (`probe/Probe.lean`, output in `out/probe.txt`).

| Statement | My reading | Verdict |
| --- | --- | --- |
| `G1_tight_three` | 3 levels, rings of 3, FEW = 5, nobody wrong, no overlap. A reachable state whose newest event is a begin of the world's work from x with newest number N. `T000` (depth 2) has at least one recorded look of x before it, and every such look has m + 10 = N. (Run: N = 11, look at 1.) | Same |
| `G2_one_tight_four` | 4 levels, rings of 3, FEW = 5, only `T00` wrong, no overlap. `OneWrong` holds, and `lagPast 3 1` = `lagOne 3` (both 3). A reachable begin from x in which `T0000` (depth 3, with `T00` above it) has a look of x and every such look has m + 15 = N. (N = 16, look at 1.) | Same |
| `G3_beneath_twice_three` | 3 levels, rings of 3, FEW = 5, nobody wrong, no overlap. A reachable state with two begins of the world's work from the same x in different cycles. Each of the nine names `[i,j,0]` (`T000` to `T022`) checks the world's work, is under it, is not in its gate list, and has exactly one recorded look in the whole record. | Same. The put-back between the steps is a remark, not stated. The run does it by `setWork` and `setContent`, and its begins are at cycles 2 and 4 |
| `G4_needs_above_once` | 2 levels, only `T` wrong. A reachable begin with N above w + 5, where `T00` recorded a stopping holding w, no look of `T00` after it, and no other stopping of `T00` anywhere in the record. (w = 3, N = 100.) | Same |
| `G4_needs_head_right` | 2 levels, only the head `T0` wrong, `T` right. The same shape of failure (w = 3, N = 20). It does not say the stopping is the only one. | Same |
| `G4_needs_one_life` | 2 levels, nobody wrong, `overlap` true. The same shape of failure (w = 0, N = 20). | Same. The statement does not say which life records the stopping. In the run it is life 0 of `T00`, holding 0, after life 1 began. `claims.md` says so |
| `reader_reads` | Any tower, `overlap` either way. The assumption: for every observer Z of W's gate list, including any doing wrong, some reachable state t from which s is reached by `run` has Z's says-file naming x with N ≤ num + FEW. Then in s: (a) every right Z has its word or look of x with such a number in the record; (b) every Y under W that checks and has nobody wrong on the way down has a look of x with N ≤ m + FEW·(d/2 + 1). | Same (see below) |
| `one_late_write` | `twoLivesTower`. Action lists as0, as1, as2 with no restart of anything in them. The run is: as0, then the one restart of `T0`, then as1 (no step of life 0 of `T0`) to s1. Then exactly one step of life 0 of `T0` to s2, which lowers `wave/T0`. Then as2 (no step of life 0 of `T0`) to s. s ends with a begin whose N is above w + 5, where w is a stopping of `T00` recorded after s2, with no look of `T00` in between. | Same (see below) |

**On the runs: shape and what they show.**
- The parameters are as `claims.md` says for every run:
  - `plainThree`: 3 levels, width 3, FEW 5, nobody wrong, no overlap.
  - `oneWrongFour`: 4 levels, only `[0,0]` wrong.
  - `headWrongTower`: 2 levels, only `[0]` wrong.
  - `topWrongTower`: 2 levels, only `[]` wrong.
  - `twoLivesTower`: 2 levels, nobody wrong, `overlap` true.
- Each run is a real run of the model, because `Reach` (or `run` from `init`) is proved by `decide +kernel` and accepted by the judge's kernels.
- The tightness statements say "every such look has exactly m = N − bound". That is what tightness of an "∃ m" bound needs.
- Each run shows only what is stated, plus the remarks in comments, which I checked by evaluation:
  - `T00` stopped twice in `g4Run`;
  - the setWork put-back in the three-level G3 run;
  - the stale life 0 in the two-lives run;
  - wave 7 → 1, w = 1 and N = 7 in the late run.
- G4 with a wrong coordinator below the head is not shown. `claims.md` says so.

**`reader_reads`: what it assumes and what it covers.**
- *When and by whom.* The model has no reader. A "read" is only the content of the file at some reachable state t on a way to s. There are no reader steps, no reader process, no `used`, and no tie to the reader's own cycle.
- *Which files.* `saysF`: the word file for a name shorter than `levels`, otherwise the vouch file. This is exactly `says` (`main.rs:330-332`).
- *What it compares.* Only N ≤ num + FEW against an N of the reader's choosing. It needs all gate-list files to name x, including those of observers doing wrong.
- *What it concludes.* The look records, not anything about the present state.
- *How this matches the program.* `vouched_number` (`main.rs:1268-1275`) reads the world's gate list one file at a time, in gate order. It requires every entry to name the first's (step, number), with x.2 + FEW ≥ wave and first.1 = the number it worked out. So `reader_reads` applies with x = the pair named and N = the agent's `gate.wave`.
- *How much of "the agent begins a turn only from a state the world's gate observers vouch for" it covers.* When `world_seen` returns a map, every right bottom observer of the world's tower with a right way down has, at that moment, a recorded look of the named pair within FEW·(d/2 + 1) of the agent's own gate number.
- *What it does not cover:*
  - that the named number is the number of the map taken (that is `state_no` and the inside of the look);
  - that the world's work file is unmarked, or has not moved on;
  - reuse of the same words in many turns;
  - observers with someone wrong above them;
  - whether the agent's gate number is current;
  - one level, where `world_seen` returns None.

  `claims.md` section 3 lists these too.

**`one_late_write`: is the late step one only an ended and replaced process could take?**
- Yes. After the single `restartObs [0]`, `life [0]` = 1, and life 0 can step only because `overlap` is true.
- The one step is from `waveWrite`, writing the 1 it took from `T` before the restart. Evaluated: `s1.waveF [0]` = 7, `s2.waveF [0]` = 1, life 1 of `T0` holds 7.
- The statement also forces every other step of the run to be by the latest life of its name:
  - nothing else is ever restarted;
  - life 0 of `T0` is excluded from as1 and as2;
  - `T0`'s only other possible life is 1.

  So all of the run but the one late step is a run without `overlap`. By `G4_vouch` and `clock_up`, the late step is what breaks them.
- `T00` is never restarted (`lateEnd.life [0,0]` = 0), so the stopping is of `T00`'s only life.
- Does it break what it is said to break? Yes, given `run ⇒ Reach`, which `Proofs\Runs.lean` proves as `reach_run` but no statement states:
  - `clock_up` without its overlap hypothesis fails at s1 (`AboveRight [0]` holds, since nobody is wrong);
  - `G4_vouch` without it fails at s.
- Does it break anything claimed to hold? No. It is a run of the model, and everything else is proved for every P. In the run, G1 holds: all three members found (0,0) at 7, and N = 7.

## Check 5. The model against the final program (by reading only)

**Two lives at once.** I read `restart` (1775-1851), `claim` (1571-1585), `starting`, `Files::life` (1527-1561), `mine_to_end` (1686-1691), `is_ours`, `life_in`, `Watch::look`, `start`, `started_by_tower` (4025-4041), `refused`, `main` (3954-3987), `processes`, `chain`, `running_lives`, `strangers` (421-565), `strays` (687-946), the observer's checks (3972, 1888, 1930) and the work's checks (2568, 2575; `world.rs:1292`; `agent.rs:1158`).

I agree with `protocol-spec.md` 6.2 and `claims.md` 8.2:
- **The claim decides one winner.** A claim is a `hard_link`, so only one caller wins a life.
- **The kill comes before the start.** The restarter SIGKILLs the beat pid and every `/proc` process of that name and kind, except a life claimed later along consecutive claims. It looks again, then starts.
- **A new life checks before it writes.** It checks its claim exists before anything (3972), checks for a later claim after its first read (1883 → 1888; 2560 → 2568; `world.rs:1292`; `agent.rs:1157-1158`), and checks again each cycle.

Cases I traced:
- *Start of a tower.* `run` empties every folder and starts only `T` (2794). Each member's life 1 is claimed by a watcher. Two watchers at once: one wins the link, and the other returns, or finds `starting` true and returns.
- *Held-up restarter.* Held up between 1846 and 1849, the late process reads one file and exits. Held up between claim and kill, the old life runs alone and exits at its next check, and a later kill or start defers to a later claim through `mine_to_end` and 1846.
- *Fork-to-exec window.* A child that is not yet `exec`'d carries its parent's command line, so a scan can miss it. But its 1888 check comes after `exec`, and any later claim is followed by a scan that then sees it.
- *Claim kept by `strays` with no process started.* It ends the running life at its next check, and the name is restarted after the grace time. No overlap.
- *Threads.* Observers are single-threaded. The only threads are in `page`/`relay` and the agent's model calls (`model.rs`), which use the network only. So an ended process can complete at most one file operation of the model's files.
- *The backdoor.* `kill`, `pause` (SIGSTOP), `resume` and `killall` reduce to pace and restarts. No backdoor command writes a wave, vouch or word file.

One way I found that `claims.md` does not mention, outside the model and with no overlap:
- **A life number can be lived twice.** A restarter can be held up from 1797 until three or more later restarts of the name have happened and removed claims below their own. It then wins a stale claim and leaves a gap in the claims, so `Files::life` returns its own number. It then kills the running, higher life (`mine_to_end` is true) and starts the old number again.
- Only one life runs at a time, plus the usual one late operation, so the model is unaffected.
- It defeats the intent stated at `main.rs:1781-1785`: a life's flags are counted by (life, cycle), and a life lived twice counts from the beginning again. Flags are free in the model.
- It needs that restarter to go unrestarted itself for that long. Not tried.

**The late write.** Whether one rename of an ended process can land after the next life's first operation is not settled by reading. I agree. One sharpening:
- For the `one_late_write` pattern, the stale rename of `wave/T0` must already be inside its system call when the SIGKILL lands. In user mode the process would just die.
- It must then stay stalled for the whole silence time, or the other restart reasons, plus the new life's start and its own renames of the same file.
- It must also be ordered after those renames in the same folder `wave/`, where same-folder renames are serialised by the folder's lock.
- That is a matter of kernel scheduling and I/O, consistent with "not settled", and it bounds how such a run could arise in practice.

**The second reader.** Yes. `world_seen` (1284-1293) and `world_vouches` (1258-1265) read, through `vouched_number`, exactly the files that `gateList`/`saysF` name for the world's work, one at a time in gate order, with the test `reader_reads` assumes. The world's work also reads the agent's gate list (`world.rs:1442-1453`), a third reader. No statement claims that.

**`T` at one level after a failed write (1447-1467).**
- At one level `T`'s vouch file is read by nobody: no coordinator, no gate, no `strays` (`levels ≥ 2` only). So only its word and its wave matter.
- A failed word take-back (2414) is the case that matters:
  - it leaves the old word standing while `T` holds `rolling` false;
  - `T` then never retries the take-back;
  - the counter may later open on that stale word if the state is put back and the members' numbers are within FEW of it;
  - the counter's `used` stops it opening on the same number twice.
- Its effect is that G1 for `T` itself can fail. The word rests on a look up to FEW older, so the bound for `T` (one FEW) can be exceeded.
- G2's word bound for `T` still rests on the original, recorded word.
- `T`'s members are still covered: by `G2_past` with `T` as the wrong one (bound FEW at d = 1), and by `G2_one` only if nobody else does wrong.
- Failed wave writes are "counted later", and the file stays monotone. Failed flag or beat writes reach the model only through `stopped` and `above`, which are free.

So, as I read it, `claims.md` covers the case: "no statement covers `T` itself" and "`T` counted as the one doing wrong". The only addition is that the case that bites is the take-back, and that it is G1 for `T` that fails.

**30 references from `protocol-spec.md`, mostly from 6.2 and 13. All 30 point where they say.**
1. `main.rs:1778-1780` `restart` returns for T
2. `1744-1746` no life read for T
3. `3977-3978` observer T refused
4. `2691-2702` `run` only as pid 1, and `2794`
5. `1462-1466` T not ended by a failed write
6. `1816` the claim, and `1571-1585` `claim`
7. `1819-1842` the kills
8. `1686-1691` `mine_to_end`
9. `1846-1848` the last look
10. `1849` the start
11. `3954-3976` refused at start
12. `1888-1890` the observer's first check, after 1883
13. `2568-2570` the work's first check, after 2560
14. `world.rs:1292`
15. `agent.rs:1158`
16. `1930-1932` the observer's per-cycle check
17. `2575-2577` the work's per-cycle check
18. `513-565` `strangers`
19. `481-495` `running_lives`
20. `463-473` `chain`
21. `2037-2054` the members of T end processes
22. `710-716`, `741`, `755`, `763-785` a claim with two names
23. `1564-1567` `starting`, and `1799-1801`
24. `1821`, `1840`, `2046` the signals
25. `1174` the rename in `put_plain`
26. `world.rs:436`, `472`, `476` `store` writes in place
27. `4018-4041` `started_by_tower`
28. `1987-1989` every thirty cycles, `546-561` "two processes", `2039`
29. `1786-1798` and `1805-1811`
30. `1268-1275`, `1258-1265`, `1284-1293`, `agent.rs:1470`, `490`, `1339`, `1759`

About 40 further references from sections 1-5, 7, 12 and `claims.md` were also right. They include 2290-2318, 2322-2366, 2375-2420, 2560-2620, 2662-2667, 2680-2683; `world.rs` 1364-1381, 1407-1413, 1533, 1540-1559, 1209-1277, 1309, 1319, 1324; `agent.rs` 1155-1176, 1711-1722; `check.rs` 239, 257-272, 328, 395-397, 438-489; FEW at 131; `levels` at 146-148; the comments at 9-10, 27-29 and 2546-2551; `docs-plain` 3 line 68 and 6 lines 81-90.

Two near misses:
- `strays` is cited as 687-951, but the function ends at 946.
- `claims.md` section 3 says `world_seen` reads the files at 1289, but the load is at 1290 (1289 reads the count).

**Anything else.** I checked rule by rule the look, wave, read-back, numbers ahead, vouch, word, gate, letting go, own state, fresh/open, reread, content check, mark/store/finish, the counter, `endCycle`/`wrote`, init and restarts. I found no difference that could make a statement true of the model and false of the program within the fault model, beyond what `claims.md` lists.

**Small inaccuracies in `claims.md`:**
1. Section 7 says every statement's axioms are `[propext, Classical.choice, Quot.sound]`. Two have only the first two.
2. It mentions `lean\checks.txt` and `lean\axioms.txt`, which are not in the copy I received.
3. It does not mention the new `lean\test\Runs.lean`.
4. The 1289 citation above.
5. The 687-951 citation above.

None of these affects a result.

## In plain words

**Shown, about a model.** Lean has checked, and six independent kernels accepted, 36 statements about a model of the gate. The main ones:
- With no fault, or with faults off a work's chain of observers, a work steps only from a state that every checking observer found right and vouched for, a bounded number of wave numbers earlier. The bound is FEW·(d/2 + 1), and one wrong observer anywhere adds at most one FEW.
- The bounds are met exactly in three cases: depth 1, depth 2, and depth 3 with one observer doing wrong.
- A work never opens twice on one write of a right observer.
- After a stop, the stopped observer's last number bounds later steps. This holds only if nobody above it is wrong and no earlier life of an observer runs on. Each of those conditions is shown necessary by a run, including one where a single late write of an ended process is enough.
- A second reader of the world's gate list, which is what the agent's `world_seen` does, gets the same guarantee about recorded looks.

**About the program.** That the program behaves like the model rests on reading only; nothing was run.
- My reading agrees with the author's. For runs within the fault model with no process started from outside the tower, G1, G2, G3, G5 and the reader statements carry over.
- G4 and the clock statements carry over only when an ended process's last file operation lands before its replacement starts. Whether the kernel can make it land later is not settled.
- At one level, if a write of `T` fails, `T` itself is no longer covered. Its members still are.

**Not shown:** anything about the program when run; liveness; whether a look is right to find a state right; any bound in time or in `T`'s count; G4 with a wrong coordinator below the head; "P-gate-last"; anything with a process started from outside the tower.

## What I could not check, and why
- **The program's behaviour, and the kernel question of when a late rename can land.** Running the program and experiments are excluded by the brief.
- **That the six runs are copied "as they stand" from `verifier\IndepRuns.lean`.** That file is not in this folder.
- **Section 13's claims about how `code-final-b` differs from `code-earlier` and `code-final`.** Those copies are not here. I checked only that the cited lines of `code\` say what the specification says.
- **The 91-step "P-gate-last" run, and the model-checker comparisons.** The checker and those runs are not here.
- **Not run by me:** `leanchecker` and `make_solution.py --check`. I relied on the paranoid judge and my own statement comparison instead.

**Where my files are**
- WSL (the clean copies, all judge runs, outputs and the probe): `~/oag-final-indep-1129/` — `src/`, `build/`, `judge-plain/`, `judge-paranoid/`, `judge-json/`, `probe/`, `out/`.
- Scratch on Windows:
  - `(a scratch folder)\s\cmp.py` (statement comparison)
  - `(a scratch folder)\probe\Probe.lean` (the run evaluations)

I put scratch in the session scratchpad rather than beside the folders. Nothing in `lean\`, `code\` or `earlier\` was changed or built.
