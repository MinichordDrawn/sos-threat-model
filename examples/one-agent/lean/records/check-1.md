# Independent check of the One Agent gate proofs: hand-back

**All twenty-eight statements are accepted by the sandboxed judge in my own run**, by `lake comparator` and by `lake comparator --paranoid`, each on a clean copy.

**No statement says anything other than what `claims.md` says of it.** Against `asked-for.md`, G4, G5 and the three extras are narrower than what was asked, and `claims.md` says so each time. Two things are worth knowing:
- G4 and the clock statements carry a hypothesis that is not among the three decisions in `asked-for.md`: no two lives of one observer at once. `code\` allows two lives, so for the frozen program they cover only runs without that.
- One comment in `Challenge.lean` (on `G5_never`) is not quite true of the program: "a change that lands after those reads is written over by the step". It is a comment, not a statement.

**I found one place where the model and the program differ in a way that matters, and it touches G3 only.** By reading, `code\` can have two lives of one work process running at once, the earlier one past its first cycle. The model has one life of a work at a time, and the specification's reason for that covers only a life in its first cycle. Two lives can then open the gate on the same write of a vouch or word. This is by reading; it was not tried. I found nothing that would make G1, G2, G4 or G5 false of the program.

Everything about "the model is the program" rests on reading and on model against model. The program was not run.

## Check 1. It compiles, on the three axioms

**What I ran.** `lake build` from clean on my own copies, in WSL and on Windows: "Build completed successfully (33 jobs)", exit 0, no error and no warning. Lake 5.0.0-src+0b77e12, Lean 4.37.0-rc1. Then `lake env lean Axioms.lean`.

**Forbidden words.** I searched all seventeen `.lean` files, comments included, for whole words.
- `sorry`: 28, all in `Challenge.lean`, one per statement.
- None anywhere of: `axiom`, `native_decide`, `unsafe`, `implemented_by`, `extern`, `opaque`.
- Also none of: `partial`, `macro`, `notation`, `syntax`, `elab`, `instance`, `attribute`, `local`, `scoped`, `open`, `initialize`, `run_cmd`, `#eval`, `noncomputable`.

**Dependencies.** None. `lake-manifest.json` has `"packages": []`, `lakefile.toml` has no `require`, and every import is a file of the project.

**Every `set_option`.** There are twenty, two in each of ten files: `linter.unusedVariables false` and `linter.unusedSimpArgs false`.

| File | Lines |
| --- | --- |
| `Solution.lean` | 24-25 |
| `Proofs\Clock.lean` | 10-11 |
| `Proofs\Descent.lean` | 7-8 |
| `Proofs\InvA.lean` | 10-11 |
| `Proofs\Local.lean` | 6-7 |
| `Proofs\Once.lean` | 12-13 |
| `Proofs\OneStep.lean` | 7-8 |
| `Proofs\Own.lean` | 7-8 |
| `Proofs\Reader.lean` | 10-11 |
| `Proofs\Runs.lean` | 8-9 |

All stand at the top of their file, before `namespace`. None is inside a definition or a statement. In `Solution.lean` they are in force over the twenty-eight statements, but they are linter options and change only warnings. `Model.lean`, `Claims.lean`, `Challenge.lean`, `Proofs\Basic.lean` and `Proofs\Tools.lean` have none. `lakefile.toml` sets `relaxedAutoImplicit = false` for every file alike.

**Other things that could change a meaning.** `@[simp]` on two lemmas about `upd` in `Proofs\Basic.lean`; `deriving DecidableEq, Repr` ten times, all in `Model.lean`; `decide +kernel` fifteen times in `Proofs\Runs.lean`, which is evaluation by the kernel and adds no axiom. `Proofs\` declares only new names.

**Axioms of the twenty-eight as proved** (the same on both machines).
- `[propext, Classical.choice, Quot.sound]`: `G1`, `G2_chain`, `G2_chain_word`, `G2_past`, `G2_one`, `read_recorded`, `record_grows`, `reader_bound`, `clock_up`, `clock_under`, `clock_order`, `no_time_bound`, `G1_tight_two`, `G3`, `G3_instance`, `G4_vouch`, `G4_word`, `G4_needs_above`, `G4_again_vouch`, `G4_again_word`, `looked_sees`, `found_after_looked`, `G5_never`, `G5_own`, `G5_reads`, `G6_edge`.
- `[propext, Classical.choice]`: `top_wrong_disorder`, `G3_beneath_twice`.

## Check 2. The judge accepts it, in its sandbox

**Where.** A new folder of my own in the WSL home: `~/one-agent-gate-verify-indep-1128/`. Each run was on a fresh copy of `lean\` with no `.lake`: `lean/` (plain), `lean-paranoid/`, `lean-json/`. The sandbox was `COMPARATOR_BWRAP=$HOME/bwrap-local/usr/bin/bwrap` (bubblewrap 0.6.1), run as user 1000.

**`lake comparator`: exit 0.** The challenge built with its 28 expected `sorry` warnings and the solution built in 30 jobs. The output ends:

```
Running Lean default kernel on solution
Lean default kernel accepts the solution
Your solution is okay!
```

**`lake comparator --paranoid`: exit 0.**

```
Running Lean paranoid kernel on solution
Lean paranoid kernel accepts the solution
Running lean4lean kernel on solution
checked 3239 declarations
lean4lean kernel accepts the solution
Running nanoda kernel on solution
nanoda kernel accepts the solution
Running con-leche kernel on solution
con-leche: accepted 3242 declarations (--verified)
con-leche kernel accepts the solution
Running con-ron kernel on solution
con-ron: accepted 3242 declarations (--verified)
con-ron kernel accepts the solution
Running Lean default kernel on solution
Lean default kernel accepts the solution
Your solution is okay!
```

**`lake comparator --json`: exit 0.** The report says `"sandboxed": true` and `"judgement": "accepted"`, with every stage a success: `resolve_dependencies`, `build_challenge`, `export_challenge`, `build_solution`, `export_solution`, `compare_statements`, `check_axioms`, and the Lean default kernel.

Nothing stopped me and nothing was worked round. The full outputs are in `verify-scratch\judge\`.

## Check 3. Each statement against what is claimed and what was asked

I read every statement in `Challenge.lean` with `Model.lean` and `Claims.lean` and wrote my reading before opening `claims.md`.

**Is `Solution.lean` the same as `Challenge.lean`?** Yes.
- The judge's `compare_statements` stage passed.
- My own text comparison finds the two files equal once proof bodies are removed.
- The Lean text in the appendix of `claims.md` is the text of `Challenge.lean`, all 28.
- No name is redefined or shadowed, and there is no notation, instance or coercion in `Proofs\`.

In the table, `N` is the newest number among what the work read at its gate, `d` is how many levels `Y` is below its head, and "look" means a recorded one (`found`).

| # | Statement | My reading | Against `claims.md` | Against `asked-for.md` |
| --- | --- | --- | --- | --- |
| 1 | `G1` | Nobody wrong. At every recorded beginning of a step of `W` from `x`, every observer of `W`'s towers that checks `W` has an earlier look of `x` with number `m`, `N ≤ m + FEW·(d/2+1)` | same | same as G1, with the bound against `N` (first decision) |
| 2 | `G2_chain` | The same for any `Y` with nobody wrong among itself and those above it up to its head; anybody else, and `T` above the head, may be wrong | same | part of G2: wider in who may be wrong, narrower in needing a clean way down |
| 3 | `G2_chain_word` | The same for a coordinator's earlier recorded word | same | extra |
| 4 | `G2_past` | One named observer strictly above `Y` on that way, nobody else on it wrong: bound `FEW·((q+1)/2+1+(d−q)/2)` | same (the unused hypothesis is noted there) | part of G2 |
| 5 | `G2_one` | At most one name wrong anywhere: every checking `Y` that is not it has an earlier look within `FEW` if `d ≤ 1`, else `FEW·((d+3)/2)` | same | same as G2 |
| 6 | `read_recorded` | In a reachable state, if the file read as what a right `Y` says names `x`, the record holds `Y`'s word (or look, at the bottom) for `x` with that number | same | extra |
| 7 | `record_grows` | One step only puts events in front of the record | same | extra |
| 8 | `reader_bound` | If the record holds, for every right observer of `W`'s gate list, that it said `x` with a number no more than `FEW` behind some `N`, every checking `Y` with a clean way down has a look of `x` within `FEW·(d/2+1)` of `N` | same | extra; narrower than "the agent takes the answer only when the world's observers vouch" |
| 9 | `clock_up` | No two lives at once, `X` and all above it up to `T` right: no step lowers `X`'s wave file | same | not asked as such |
| 10 | `clock_under` | Same hypotheses: `X`'s wave file is never above `T`'s | same | not asked as such |
| 11 | `clock_order` | Same hypotheses: a later look of `X` has a strictly higher number | same | not asked as such |
| 12 | `top_wrong_disorder` | A run exists (two levels, rings of three, only `T` wrong) in which `T0` vouches one state and later another with a lower number | same | answers "if `T` is different, say how", by one run |
| 13 | `no_time_bound` | For every `D` a run exists (two levels, no fault) in which a step begins while `T`'s wave file is `D` or more above `N` and no look has a number above `N` | same | first decision |
| 14 | `G1_tight_two` | A run exists (two levels, no fault) where a step begins from `x`, `T00` has a look of `x`, and every such look has number exactly `N − FEW` | same | tightness, for one case |
| 15 | `G3` | For any recorded opening of `W`'s gate on write `i` of what a right `Y` says, the record holds no earlier opening on, or counting as used of, that write | same | same as G3 |
| 16 | `G3_instance` | One step leaves a right observer's vouch and word files as they were or raises the write number by exactly one | same | says what "instance" is |
| 17 | `G3_beneath_twice` | A run exists (three levels, rings of one, no fault) with two beginnings from one state in two cycles and exactly one look of `T000` | same | a limit of G3, in a shape the program has not |
| 18 | `G4_vouch` | No two lives at once, `Y` and all above it up to `T` right: if `Y` began a cycle stopped holding `w`, a step of `W` begins later, and `Y` recorded no look between, then `N ≤ w + FEW·(d/2+1)` | same | narrower than G4 |
| 19 | `G4_word` | The same for a coordinator and its recorded words | same | narrower than G4 |
| 20 | `G4_needs_above` | A run exists (two levels, only `T` wrong) where `T00` begins a cycle stopped holding `w`, records no look after, and a step begins with `N > w + FEW` | same | the run of the second decision |
| 21 | `G4_again_vouch` | One step adds a look only if it is the vouch step of a life of `Y` holding not stopped, in time, that state as found right, and that number | same | the "has looked again" half, one step at a time |
| 22 | `G4_again_word` | The same for a word; where `Y` checks the work, it also holds that state as found right | same | as 21 |
| 23 | `looked_sees` | One step adds `looked X x` only if it is a look step of `X` taken while `X`'s work file holds `x` with no mark | same | says what a look is |
| 24 | `found_after_looked` | Every recorded look of `Y` for `x` has an earlier `looked Y x` | same | as 23 |
| 25 | `G5_never` | If some checking `Y` (clean way down, or at most one wrong in all and `Y` right) has no look of `x` in the whole record, the record holds no beginning of a step of `W` from `x` | same | narrower than G5 |
| 26 | `G5_own` | Before each beginning from `x` in cycle `c`: a work that is not the counter has `own W c x` in the record, and the world's work also `number W c x` | same | part of G5 |
| 27 | `G5_reads` | A step that adds just `own W c x` is taken with the work file holding `x` unmarked; one that adds just `number W c x`, with what the work keeps having `x`'s number | same | part of G5 |
| 28 | `G6_edge` | A run exists (three levels, rings of three, `T0` and `T00` wrong) where `T000` is stopped in its only life and the world's work begins a step from `x` with no look of `x` by `T000`, `T001` or `T002` | same | same as G6 |

### Every one that is not the same as asked

**G2 comes as four statements.** `G2_one` is the statement asked for.
- With one observer wrong the bound equals the no-fault bound everywhere in the program's sizes but one: the bottom members at four levels, at `3·FEW` instead of `2·FEW`.
- "Say exactly what the wrong one can and cannot cause" is answered partly by statements and partly in words (`claims.md` section 4). For `T` there are two runs.
- `G2_past`'s unused hypothesis does not matter. The proof does not take it, and the bound it gives is never below the bound of `G2_chain`, so with `A` doing right the statement is just weaker than `G2_chain`. Nothing false follows from carrying it.

**G4 is narrower in three ways.**
- It needs "no two lives of one observer at once". That is not one of the three decisions, and `code\` allows two lives. I confirm by a kernel-checked run that the statement is false in the model with two lives and nobody wrong: a stopping recorded holding 0, then a step with `N = 20`, no look between.
- It needs everybody above `Y` up to `T` right, which was accepted. I confirm it is also false for a wrong head with `T` right: `w = 3`, `N = 20`.
- It is a bound on `N`, a number the work read. It says "at most so many wave numbers later" only because, under the same hypotheses, the numbers are a clock.

**Is the narrower G4 the most that is true?** As formalised, both hypotheses are needed; the runs above show it. The bound itself is met: I have a kernel-checked run with no fault at depth 1 where `N = w + FEW` exactly.

**Does `G4_needs_above` show what is said?** Yes, but note what it shows. In the theorem's run `T00` is stopped twice. The bound holds for the first stopping (holding 100) and fails only for the second (holding 3, after `T` made the numbers fall). The gate reads were made before either stopping. I made a cleaner run, kernel-checked, in which the stopping holding 3 is `T00`'s first and only one, and `N = 100`.

**`G4_again_vouch` and `G4_again_word` are one-step statements.** That the look step and the vouch step belong to the same cycle of the same life is not stated, as `claims.md` says. It follows from how `obsStep` orders the steps.

**G5 is narrower.** `G5_never` is `G2_chain` and `G2_one` with the bound dropped; its proof is exactly that. It says nothing about a changed state that G2 does not.
- `G5_own` and `G5_reads` add one thing: the work read its work file again (and the world's work what it keeps) in the same cycle before beginning.
- Nothing is said of a change that lands after those reads. A kernel-checked run of the model has a step begin from the state numbered 0 while what the work keeps has the number 99.
- Nothing is said of a state put back after having been found right once.
- "A state no look finds right" cannot be said in the model, because the look is taken as given.

**`G3_beneath_twice` uses rings of one.** What that leaves is a run in a shape the program has not. I made the same run in the program's shape (three levels, rings of three, no fault), kernel-checked: two steps from one state, and each of the nine members at the bottom of the world's tower has exactly one look. So the point stands for the program's shape. In the program the put-back between the two steps would be made by some observer that found the stepped state wrong; in my run and the author's it is the environment's write.

**Tightness is shown for one bound only.** I add two by kernel-checked runs:
- The no-fault bound at depth 2 (three levels, rings of three): `N = 11`, and the only look of `T000` has number 1.
- The one-wrong bound at depth 3 with `T00` wrong (four levels, rings of three): `N = 16`, and the only look of `T0000` has number 1.

These ten runs of mine are in a scratch file that Lean's kernel carried out (`decide +kernel`, exit 0, axioms `propext` and `Classical.choice`). They were not put through the judge.

### The points to look hardest at

**Are the universal statements about every run?** Yes. `Reach` is every list of actions from the start. `P` is any number of levels, any width, any `FEW`, any set of wrong observers, with or without two lives. Restarts and the environment's writes of the work's files are actions like any other. The exceptions are stated: `G1` needs nobody wrong, and G4 and the clock need no two lives at once. What "every run" leaves out is two lives of a work (check 4).

**Does the environment do everything the fault model names?**
- For a wrong observer: its wave, vouch and word files take any value at any step.
- Its flags and sign of life are covered because every observer may be stopped, may find its coordinator not right, and may be started again, at any step.
- One effect of a flag goes through the look: an order to settle (`main.rs:891-893`, `check.rs:283-287`, `351-353`) makes a ring find a nearby state right that it would otherwise put back. The model takes the look as given, and the asker put this outside.

**What is a recorded look?** `found Y x m` is recorded exactly when `Y` writes its vouch `(x, m)`. So it means: this life's look step read the work file as `x` with no mark, the verdict (taken as given) was "right", `Y` was not stopped, was in time, and held `m` above its last vouch number. It does not mean that the vouch still stands, that `Y` has found no other state right since, or that this was `Y`'s latest look.

**Can a look be recorded that the source would not make?** Yes: the model lets any unmarked state be found right. That is the safe direction for the universal statements. In the other direction I found none: the conditions for writing a vouch are the source's (`main.rs:1095-1102`).

Among the existence runs, one uses such a look. `top_wrong_disorder` changes the state by an environment write of the work file alone, which the source's check would not then find right. I made a variant in which the state changes by a step of the work itself; it is kernel-checked and shows the same thing.

**Is "doing wrong" every single fault of an observer?** Of the kind asked, yes: wrong published files. A wrong process could do more in the program than the model lets it:
- write a right observer's vouch, word or wave file (`Files::write`, `main.rs:477-484`, writes any name);
- start a process under another name.

Neither is in the model, and neither is in the fault model as worded. With that, nothing of G2 would be left.

**Are the bounds as stated?** Yes: `lagRight d = d/2 + 1`, `lagPast`, `lagOne` as in `claims.md`. The depth is the name's length less the head's. `N` is what the work compares with: `newest` at `main.rs:1345-1346`, the same value as `gate.wave` at `1379`.

**Is the instance in G3 tied to a write?** Yes. Every write by an observer's own life gives the file the next number; `G3_instance` shows nothing else changes the file. G3 holds only for the files the gate reads, as the author says.

**Are the existence runs of the program's shape?** All use rings of three except `G3_beneath_twice`.
- `G6_edge` shows what is said. `T000` takes its first five steps and one look step in which it is stopped; `T001` and `T002` take no step.
- `no_time_bound` needs the work to pause between its last time test and its mark while `T` counts.

**How much do the three extras cover?** If a reader saw every right observer of the world's gate list name one state within `FEW` of some `N`, then every bottom observer of the world's tower with a clean way down had vouched for that state within the bound of `N`. They do not cover:
- that the state is the one that holds the answer the agent then reads;
- whether the reader had seen those words before;
- a mark on the work file;
- any observer with someone wrong above it. With the world's head wrong, the statement says nothing at all of the world's tower, whereas `G2_one` does cover a wrong head for the work itself;
- the step from reads made at different moments to the hypothesis, which is in words.

The reader itself, `world_vouches`, is not in `code\`, so I could not check that it meets the hypothesis. By my reading the same three statements do fit a reader that is in `code\`: the world's condition on the agent's action (`world.rs:1168-1176`).

## Check 4. The model against the program

### The reading

I read `main.rs` (shape 195-370; `observer` 733-1223; `work_loop` 1283-1402; `work` 1404-1415; `restart` and `Watch::look` 663-720; the start 1500-1523; the end 2676-2700), `check.rs` 237-481, `world.rs` 972-1066 and 1072-1293, `agent.rs` 1012-1032 and 1494-1543, against `protocol-spec.md`, and then `Model.lean` against the specification.

**The specification against the code.** These follow the source rule for rule, and the line numbers cited are right:
- names and shape; the new life (752-775);
- the look's condition (`check.rs:257-273`, `385-387`);
- `stopped` and `prompt` (1022-1023);
- the wave (1035-1066) and numbers ahead (1070-1087);
- the vouch (1092-1114);
- the word and exactly what it reads (1123-1168);
- the work's gate (1291, 1312-1351);
- its second reads (`world.rs:1097-1114`, `agent.rs:1499`, none for the counter);
- its step (`world.rs:1263-1281`, `agent.rs:1507-1510`, `main.rs:1411`);
- the end of its cycle (1388-1393).

Only an observer's own process writes its wave, vouch and word files; I searched every write of those three kinds.

**The model against the specification.** I found no difference. The model's freedoms are choices where the specification says "either": the look's verdict, `stopped`, `prompt`, `above`, and `go` at the gate and again at the mark.

### Every difference, with references

**1. Two lives of one work process (matters, for G3).**

The specification (6.2, and item 9a of section 10) says a work started again before its first sign of life runs on for at most its first cycle, in which its gate cannot open, "so the model has one life of a work at a time". That is right as far as it goes. But that lingering life still writes its sign of life (`main.rs:1374`) after its check at `1306`. The path then is:
- The keeper reads a life number in the file that is not the newest, and once the newest life is older than the grace time finds the work silent (`main.rs:680-686`, `1211-1215`).
- `restart` claims the next life and ends the process whose id is in the file (`713-716`). That is the lingering one, not the newest.
- The newest life, with `mine` set and a gate that can open, runs on beside the life after it until its next check at `1306`.

What follows, since each life has its own `used` and `mine`:
- Two lives can open on the same write. This needs only that the earlier is held up between `1306` and its gate reads.
- With a put-back between, both can begin a step on it. This needs the earlier life's step inside one cycle length of its beginning, because of `still()`.
- G1, G2, G4 and G5 are not touched. Each beginning by either life is a beginning in some run of the model: take the other life's writes as the environment's.

The same path lets a full-grown life of an observer run beside a newer one. The model's setting with two lives covers that.

**2. The answer on a step from outside (a comment, no theorem).**

The world's work reads the answer for its check at `world.rs:1112`. For a step from outside it reads it again at `1259`, puts it into the number of the new state, and does not write it (`1278-1280` only for the agent's action). So an answer changed between those two reads is carried into the next state, not written over.
- The comment on `G5_never` and the G5 row of the specification's section 9 say otherwise.
- It is true of the work file (the mark at `1263`) and of the world's files (`store`, `world.rs:316-365`).
- The observers that hold the earlier state then find the new one wrong (`check.rs:326`).

**3. Steps after a pause (the model does more).** The model lets a step begin after any pause. In the source the last test of time is `still()` (`world.rs:1182`, `agent.rs:1500`, `main.rs:1410`).

**4. Looks, flags and restarts (the model does more).** The model lets any unmarked state be found right, any observer be stopped or restarted at any step, and any earlier life run without end.

**5. Number arithmetic (no effect found).** The source adds `FEW` to a 64-bit number (`main.rs:851`, `1150`, `1346`; `world.rs:1173`). The model's numbers have no top. A wrapped sum makes the comparison fail, which shuts the gate.

**6. Grain only.** The read-back of the wave file is one step (`main.rs:1064-1066`). I checked the three orders in which another life's write can fall around it, and the outcome is the same.

Could any of these make a theorem true of the model and false of the program? Only the first, and only G3.

### The abstractions, one by one

For each item of section 10: could one fault of the asked kind act through what was left out and let a step be taken that G1 to G5 forbid?

| Item | Verdict |
| --- | --- |
| 1, the inside of the look | Not a step G1 to G5 forbid as stated. One wrong giver of an order to settle can widen what is found right, which bears on G5 as it was asked |
| 2, the look as one step | No; the model does more |
| 3, flags | No; the model does more |
| 4, time | No; the model does more |
| 5, repair | No; the model does more |
| 6, a new life of a work | No; any value of "what it wrote" is allowed |
| 7, what the work keeps as one number | Not by an observer's files. Two contents with one number would need someone to make them |
| 8, what there is to do | No |
| 9, the read-back | No |
| 9a, lives | For an observer, no, with two lives allowed. For a work, yes: difference 1, by pace and restarts rather than by a wrong observer |
| 10 to 12 | No |
| 13, a file that cannot be read | No. It reads as taken back or as a look come to wrong, and the gate stays shut (`main.rs:1326-1327`) |
| 14 to 16 | No |

### My comparison with the model checker

**How.** My own harness (`verify-scratch\compare.py`, `Eval.lean`) walks `check_gate.py` by its own `Model.succ`, one chosen successor a step. It turns each step into Lean actions and takes `OneAgent.next` itself along them, through a small program run by Lean. The Lean look step is given the verdict, `stopped` and `prompt` the checker came to.

**What is compared, after every checker step.**
- the wave file of `T` and of every right observer;
- every right vouch and word file;
- the work file and what the work keeps;
- at each gate decision: `used` for every gate observer, whether the gate opens, and the newest number;
- that a step begins in the same step;
- that each vouch and word is written in the same step with the same observer, state and number.

**How many.** 2,688 runs, 24 for each shape and kind, with `FEW` 1, 2 and 5 in turn and two ways of choosing the next step.

Shapes, eight:
- two levels: world with a ring of one; world with a ring of three; the agent's two towers with rings of three; one agent tower with a ring of two;
- three levels, which the author did not cover: world with rings of one, of two, and of three; one agent tower with rings of two.

Kinds:
- no fault; stops; flags; changes of content; hold-ups; mixed;
- `T` wrong; the head wrong; a member of the head wrong;
- each of the last two also writing the work's files;
- a wrong member with stops, flags and hold-ups;
- two wrong, the head and its member (the situation of G6 at three levels);
- at three levels, a wrong bottom member, with and without writing the work's files.

| Counted | Number |
| --- | --- |
| checker steps | 3,516,000 |
| of them with a Lean counterpart | 2,306,586 |
| Lean actions | 5,868,246 |
| gate openings | 5,622 |
| step beginnings | 3,412 |
| vouch writes | 155,842 |
| word writes | 21,033 |
| take-backs | 55,392 |
| looks | 615,859 |
| of them stopped | 42,040 |
| of them late (hold-ups) | 3,281 |
| values read from a wrong observer | 172,888 |
| observer restarts | 2,023 |
| work restarts | 473 |

**Whether any differed.** One thing, the one the author names: what the work holds as `mine`.
- It differed at 164 gate decisions.
- In 80 of them, in 71 runs, the checker's own decision would have come out otherwise: `used` differs, and three times the checker would open where the Lean model does not.
- By `code\` the Lean model is right. `mine` becomes the state found at the gate when that is not `mine` (`main.rs:1331-1337`) and afterwards only what the process itself wrote (`1388-1393`). The read at `1396` is for the record alone. The checker's end-of-cycle read is of an earlier copy.
- So that the rest of each run could still be compared, my harness gives the checker's state the Lean model's `mine` at such a decision. With that, there was no other difference in any run, in any file or in the step at which anything is written.

**Controls.**
- A wrong verdict fed to Lean was reported as a difference.
- A Lean action left out was reported as a difference.
- 18 runs gave the same output with and without the tables my Lean program keeps the state in.

**Not covered.** Levels 1 and 4; the counter; `T` stopped; an observer not finding its coordinator right; two lives at once; verdicts other than the checker's; Lean's write numbers. `check_gate.py` accepts three levels although its documents say only two were checked, so agreement at three levels is, as everywhere, agreement of two models.

### The run that breaks "P-gate-last"

I did not have the author's script, so I built the run from the table. `x` is the starting state and `A` is `T00`.

**In both models.**
- With the checker's settings for `flags-S2-w3` (ring of one, `FEW` 1) my run is 86 steps; the author reports 91.
- With the ring of three it is 120 steps.
- Every step is a successor `Model.succ` returned.
- At the last step the checker's own monitor reports P-gate-last broken for `T0` ("vouched for (0,L0) once, and has since vouched for or taken back another state") and does not report P-gate-ever.
- The Lean model carried out both runs with no difference, and `mine` never differed.

**Does it break any of G1 to G6?** No.
- At the last beginning `N = 3`. `T0` has looks of `x` at 1 and 2, and `T00` (with the ring of three also `T01`, `T02`) at 1 and 3. All are within `FEW = 1`.
- Both openings are on writes not opened on or counted as used before. The word `(x, 2)` was written after the gate read of row 5.
- Each beginning has its two second reads in the same cycle.
- `A`'s and `T0`'s stoppings are within G4's bound, or have a look between.

**Does the source do what the table says?** Row by row, yes, by the lines cited. Three notes:
- With the table's order, the work must also pause between `still()` (`world.rs:1182`) and its mark (`1263`) through rows 2 and 3. That pause is not in the list of four. It is avoidable: row 2 can come before the gate reads of row 1, since the gate reads `T0`'s word and not its vouch, and row 3 can fall during the step.
- Row 13 needs the work to have the same thing to do again. The put-back restores the count (`check.rs:467`) and an arrival is kept (`world.rs:1101-1105`), so it does.
- I agree with the author's list of what the flags must do (`main.rs:961`, `1031-1034`, `1171-1174`; `check.rs:253`, `440`, `445`).

None of it was tried in the program.

## In plain words: what has been shown about the program, and what has not

**Shown, for certain, about the model.** The twenty-eight statements are theorems of the Lean model. Lean's kernel and five other checkers accept them, in a sandbox, on a clean copy, on the three usual axioms. They say what `claims.md` says they say.

**Shown, by reading and by model against model, that the model follows the program.** The rules of an observer's cycle, a coordinator's word, the wave, what stops an observer, and the work's gate and second reads are the frozen source's, rule for rule as far as I read. The Lean model agrees with the earlier model checker in 2,688 runs on everything but one rule, and there the source sides with Lean.

**So, as far as that reading holds, in the frozen program, at any pace, with restarts and put-backs:**
- A work begins a step only from a state (its step and its number) that every observer at the bottom of its towers has looked at, found right and vouched for, with a wave number no more than `FEW`, or `2·FEW` deeper down, behind the newest number the work read.
- The same holds for every observer that is not the wrong one when one observer's files hold anything, wherever it is, `T` included. The only cost is one more `FEW` for the bottom members at four levels.
- One life of a work never opens its gate twice on the same write of a vouch or word that it reads.
- A work that is not the counter reads its own state again before it steps.
- Two wrong coordinators, a head and its member, are enough to defeat this.

**Not shown.**
- Anything by running the program.
- Any bound in time, in cycles or in `T`'s count. There is none at any pace.
- That the gate ever opens.
- That a look is right to find a state right, or that an observer has not found another state right since. A step can be taken while an observer's last vouch was for another state; the 86-step run does it.
- G4 and the clock for the frozen copy in runs with two lives of one observer. In the model they are false there.
- G3 in runs with two lives of one work, which the frozen copy can have.
- G3 for vouches the work does not read itself.
- Anything about a change that lands after the work's second reads.
- A wrong process that writes other files than its own, or a work process doing wrong.
- The later source and its `world_vouches`.

## What I could not check, and why

- **The program running.** Docker was ruled out, so every "the source does this" is by reading.
- **Difference 1 (two lives of a work).** It is a reading of five places in `main.rs`; it was not tried.
- **`code-later\` and `world_vouches`.** They are not in my folder. So I could not check `claims.md` section 10, nor that `world_vouches` meets `reader_bound`'s hypothesis.
- **The author's comparison.** Its 2,212 runs and harness, and the files `claims.md` cites from `reviews\`, `faithfulness\`, `lean\axioms.txt` and `lean\checks.txt`, are not in my folder. My comparison is a separate one.
- **What my comparison cannot reach** because the checker cannot: levels 1 and 4, the counter, `T` stopped, two lives, and looks whose verdict the checker would not give. For these the model was checked against the source by reading only.
- **The proofs in `Proofs\`.** I did not read them line by line. I took the judge's word for them.
- **The sandbox binary.** I used the one at `~/bwrap-local` as told and did not examine it.

## Where my files are

Nothing in `lean\`, `code\` or `model-check\` was changed. No Docker, git, web or other agents were used, and no process of mine is left running.

In `one-agent-gate-verify\verify-scratch\`:
- `judge\`: the three judge outputs and the axioms
- `Eval.lean`: the evaluator of the Lean model
- `compare.py`, `compare-main.out`, `controls.out`: the comparison, its output and its controls
- `hand.py`, `pgate1.out`, `pgate3.out`: the P-gate-last run in both models, step by step
- `lean_runs.py`, `IndepRuns.lean`, `lean-runs.out`, `indep-kernel.out`: my ten runs of the Lean model and the kernel's check of them
- `lean-win\`: my Windows build

In WSL, `~/one-agent-gate-verify-indep-1128/` holds the clean copies and the same outputs.
