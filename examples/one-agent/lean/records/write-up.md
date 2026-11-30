# Results: the gate protocol of One Agent's tower, proved in Lean for a model

**Proved in Lean, all of them: 36 statements.** The 28 of the earlier passes, with their text
unchanged, and 8 added in this last pass: the independent verifier's six results
(`G1_tight_three`, `G2_one_tight_four`, `G3_beneath_twice_three`, `G4_needs_above_once`,
`G4_needs_head_right`, `G4_needs_one_life`), one statement of what `world_seen` and
`world_vouches` rest on (`reader_reads`), and one run in which a single late step of an earlier
life breaks the clock and G4 (`one_late_write`). Each compiles with no `sorry` and rests on no
axiom beyond `propext`, `Quot.sound` and `Classical.choice`. The sandboxed judge accepts all 36,
`lake comparator` and `lake comparator --paranoid`, on clean copies under WSL (section 7).

**Not proved:** nothing that was stated. What was not stated is listed in section 9.

**Found false, or true only in a narrower form:**

1. A bound in the count of `T`, at any pace (`no_time_bound`). The bounds are in wave numbers the
   processes hold. At any pace the wave number is the only clock the protocol has.
2. G4 when an observer above the stopped one does wrong: for `T` (`G4_needs_above`, and with one
   stopping only `G4_needs_above_once`), and for the head `T0` with `T` right
   (`G4_needs_head_right`). With a wrong observer above, G2 is what holds.
3. G4 and the wave as a clock with two lives of one observer at once: false in the model with
   nobody doing wrong (`G4_needs_one_life`), and false already when an earlier life takes one
   step after its next life began (`one_late_write`). They are proved without `overlap`. By
   reading, the final source leaves one such step open: one file operation of an ended process
   can still complete after the signal that ends it, and whether it can land after the next
   life has begun is not settled by reading (section 8.2).
4. G3 for vouches the work does not read itself: two steps from one state on one look of each
   member at the bottom, at three levels, with rings of one (`G3_beneath_twice`) and in the
   program's shape, rings of three (`G3_beneath_twice_three`).
5. "P-gate-last", which the model check's write-up reports as holding with both mendings: a
   91-step run breaks it. It breaks none of G1 to G6. The owner has decided it is listed and not
   closed. It is a run of the model and, by reading, of the final source (section 8.1). It was
   **not tried in the program**.

**This is a proof about a model.** "Proved in Lean" below means: stated in
`lean\OneAgentGate\Challenge.lean`, proved in `lean\OneAgentGate\Solution.lean` and
`lean\OneAgentGate\Proofs\`, and accepted by Lean's kernel and by the judge, for the model in
`lean\OneAgentGate\Model.lean`. That model was written from `protocol-spec.md`, which was
written by reading the source; in this pass the specification's references were brought to
`code-final-c\tower\src\` and the model was read against that source rule by rule (section 6.1,
and section 13 of the specification). The model did not have to change. The program was not
run. That the program does what the model says rests on that reading, on the earlier fresh
readings of the specification against earlier copies, and on two comparisons of the model with
the model checker, which are model against model (section 6.2).

## What changed in this pass

- **Statements added:** eight, listed above. **Statements changed:** none. `Model.lean` is
  unchanged. `Claims.lean` has four more towers (`plainThree`, `oneWrongFour`, `headWrongTower`,
  `twoLivesTower`).
- **Comments changed in `Challenge.lean`:** the comment on `G5_never` (it said a change that lands
  after the work's reads is written over by the step; section 8.4 says what is true), the
  comment on `G4_needs_above` (it said no statement is made for a wrong coordinator between `T`
  and `Y`; there now is one for the head), and the head of the file (two runs now use the setting
  with `overlap`).
- **Proofs added:** `Proofs\RunsMore.lean` (the seven runs, carried out by the kernel; the
  verifier's six lists of actions are copied as they stand in `verifier\IndepRuns.lean`), and
  `run_log` and `reader_reads_reach` at the end of `Proofs\Reader.lean`.
- **The judge's settings:** `comparator.json` lists the 36; `Axioms.lean` prints the axioms of the
  36; `tools\make_solution.py` writes `Solution.lean` with the eight new proofs.
- **`protocol-spec.md`:** every reference is now to `code-final-c` (the final source; it differs from `code-final` only in `strays` in `main.rs` and in the world's mark in `world.rs`, and every reference those changes moved was moved and checked against it); sections 6.2, 10 (items 6, 7,
  9a, 13a, 14) and 12 were rewritten where the final source differs; section 13 is new and lists
  every change from `code-earlier` that touches a rule, with what it does to the statements.
- **The judge was run, in its sandbox.** The earlier passes had not run it themselves; the
  verifier had, on the 28.

## 1. The statements, in words

A wave number is always a number a process holds or writes. `N` is the newest number among
what the work read at its gate in the cycle of the step. `d` is how many levels an observer is
below the head of its tower (0 for the head). A "look" is a recorded one (`found Y x m`): `Y`
looked, found `x` right, was not stopped, was in time, and wrote its vouch `(x, m)`. A look that
came to right while stopped, late, or with no higher number is not recorded. So "has no look of
`x`" means only "never vouched for `x`". The Lean text of every statement is in the appendix.

The last column says for which source the statement holds, as far as the reading of section 6.1
and of the specification's sections 6.2 and 13 goes. "Final" means `code-final-c` in every run
within the fault model. A run of the model that is shown to exist is a run of the model; that
the program can make it was not tried for any of them.

| Statement | What is proved in Lean, of the model | Source, by reading |
| --- | --- | --- |
| `G1` | Nobody does wrong. At every beginning of a step from `x`, every observer `Y` that checks that work has an earlier look of `x` with a number `m`, `N ≤ m + FEW·(d/2 + 1)`. | final; at one level, not a run in which a write of `T` fails (section 8.3) |
| `G2_chain` | The same for every `Y` that does right and has nobody doing wrong on the way down to it from its head, whoever and however many else do wrong. | final; as `G1` at one level |
| `G2_chain_word` | The same for a coordinator's word in place of a look. | as `G2_chain` |
| `G2_past` | One observer above `Y` on that way does wrong, `q` levels below the head; nobody else on that way does. Then the same with the bound `FEW·((q+1)/2 + 1 + (d−q)/2)`. | final |
| `G2_one` | At most one observer does wrong, anywhere. Then the same for every checking `Y` that is not it, with the bound `FEW` if `d ≤ 1` and `FEW·((d+3)/2)` otherwise. | final, with `T` counted as the one doing wrong in a run at one level in which a write of `T` fails |
| `read_recorded` | What is read of an observer that does right has been recorded, with that number. | final |
| `record_grows` | A step only adds to the record. | final |
| `reader_bound` | If the record holds, for every right observer of a work's gate list, that it said one state `x` with a number no more than `FEW` behind some `N`, every right checking `Y` with a right way down to it has a look of `x` with `N ≤ m + FEW·(d/2 + 1)`. | final |
| `reader_reads` | **New.** If a reader read each file of a work's gate list at a moment of its own in the run, each naming `x` with a number no more than `FEW` behind `N`, then at its last read and after: the record holds the word or look of each right one of them, and every right checking `Y` with a right way down to it has a look of `x` within `FEW·(d/2 + 1)` of `N`. | final: `world_seen` and `world_vouches` (section 3) |
| `clock_up`, `clock_under`, `clock_order` | Without `overlap`, while `X` and all above it up to `T` do right: `X`'s wave file never goes down, is never above `T`'s, and the numbers of its looks rise strictly. | final, for the runs in which every write of an ended life lands before the next life of its name begins and no process is started from outside (8.2) |
| `top_wrong_disorder` | Two levels, rings of three, `FEW` = 5, only `T` wrong: there is a run in which `T0` finds one state right at a number and later another at a lower number. | a run of the model |
| `no_time_bound` | Two levels, rings of three, `FEW` = 5, no fault, for every `D`: there is a run in which a step begins in a state where `T`'s wave file is already `D` or more above `N`, and no look has a number above `N`. | a run of the model |
| `G1_tight_two` | Two levels, rings of three, `FEW` = 5, no fault: there is a run in which every look of `T00` (d = 1) of the step's state has a number exactly `FEW` below `N`. | a run of the model |
| `G1_tight_three` | **New.** Three levels, rings of three, `FEW` = 5, no fault: there is a run in which every look of `T000` (d = 2) of the step's state has a number exactly `2·FEW` below `N` (`N` = 11, the one look at 1). | a run of the model |
| `G2_one_tight_four` | **New.** Four levels, rings of three, `FEW` = 5, only `T00` wrong (so at most one): there is a run in which every look of `T0000` (d = 3) of the step's state has a number exactly `3·FEW` below `N` (`N` = 16, the one look at 1). There `lagPast` with `T00` at depth 1 equals `lagOne`: the run meets both bounds. | a run of the model |
| `G3` | A work never opens its gate on a write, by an observer that does right, that it opened on before or counted as used. | final (8.2: a work's gate is opened by one life at a time); not a run in which a process of a work is started from outside, under the life that runs or with a claim made for it |
| `G3_instance` | Every step leaves a right observer's vouch or word file as it was, or gives it the next write number. | final |
| `G3_beneath_twice` | In the tower `T`, `T0`, `T00`, `T000` (rings of one), no fault: there is a run with two steps from one state in two cycles and one look of `T000`. | a run of the model, in a shape the program has not |
| `G3_beneath_twice_three` | **New.** Three levels, rings of three, `FEW` = 5, no fault: there is a run with two steps of the world's work from one state in two cycles in which each of the nine members of the rings at the bottom of the world's tower checks that work, is not read at its gate, and has exactly one look. | a run of the model; the put-back between the two steps is the environment's write |
| `G4_vouch`, `G4_word` | Without `overlap`, `Y` and all above it up to `T` right. After `Y` begins a cycle stopped holding `w`, every step that begins before `Y` records another look (or word) has `N ≤ w + FEW·(d/2 + 1)`. | as the clock statements |
| `G4_needs_above` | Two levels, only `T` wrong: there is a run in which `T00` is stopped holding `w`, records no look after, and a step begins with `N` above `w + FEW·(d/2 + 1)`. In it `T00` is stopped twice and the bound fails for the later stopping. | a run of the model |
| `G4_needs_above_once` | **New.** The same, with that stopping the first and only stopping of `T00` in the run (`w` = 3, `N` = 100). | a run of the model |
| `G4_needs_head_right` | **New.** Two levels, only the head `T0` wrong, `T` right: the same failure of the bound (`w` = 3, `N` = 20). | a run of the model |
| `G4_needs_one_life` | **New.** Two levels, nobody wrong, with `overlap`: the same failure (`w` = 0, `N` = 20). | a run of the model; in it an earlier life of `T00` begins a stopped cycle after its next life began, which the final source does not do (8.2) |
| `one_late_write` | **New.** Two levels, nobody wrong, with `overlap`: a run in which nothing is started again but `T0`, once; after that its earlier life takes exactly one step, which lowers `T0`'s wave file from 7 to 1; after that step `T00` begins a cycle stopped holding 1 (the stopping is not yet in the record when the late step has been taken), records no look after, and a step begins with `N` = 7 above `1 + FEW`. | a run of the model; of the final source only if an ended process's rename can land that late, which is not settled by reading (8.2) |
| `G4_again_vouch`, `G4_again_word` | A look enters the record only by the vouch step of a life that is not stopped, is in time, holds that state as found right and holds that number. A word only by the word step of such a life; where the coordinator checks the work, it also holds that state as found right. | final |
| `looked_sees`, `found_after_looked` | A look step that comes to right with `x` is a step at which that observer's work file holds `x` with no mark. Every recorded look comes after such a step of the same observer for the same state. | final |
| `G5_never` | No step is ever taken from a state of which some right checking observer (with a right way down to it, or with at most one wrong in all) has no look. | as `G2_chain` and `G2_one` |
| `G5_own`, `G5_reads` | Before a step from `x`, in the same cycle, the world's and the agent's work read the work file again as `x` with no mark, and the world's read what it keeps with the number of `x`. | final |
| `G6_edge` | Three levels, rings of three, `FEW` = 5, `T0` and `T00` wrong: there is a run in which `T000` is stopped and the world's work begins a step from a state none of `T000`, `T001`, `T002` ever vouched for. | a run of the model |

"The same with only one of the two doing wrong is covered by G2": that is `G2_one` and
`G2_past`, as general theorems. There is no separate statement for the tower of G6.

### The bounds, in multiples of `FEW`

| Levels | Checking observers (depth) | Nobody wrong on the way | One wrong anywhere |
| --- | --- | --- | --- |
| 1 | `T` (0), its members (1) | 1, 1 | 1, 1 |
| 2 | head (0), its members (1) | 1, 1 | 1, 1 |
| 3 | head's members (1), theirs (2) | 1, 2 | 1, 2 |
| 4 | depth 2, depth 3 | 2, 2 | 2, 3 |

- In general `d/2 + 1` with nobody wrong on the way, and `(d+3)/2` for `d ≥ 2` with one wrong
  anywhere. A wrong observer costs one more `FEW` only when it is above `Y` and both depths are
  odd. In the program's sizes that is one case: the bottom members at four levels, when the
  head's member above them does wrong.
- **Tight or not.** Met exactly, each in one run: `d = 1` with nobody wrong (`G1_tight_two`, two
  levels); `d = 2` with nobody wrong (`G1_tight_three`, three levels); `d = 3` with one wrong, the
  one case where the wrong observer costs one more `FEW` (`G2_one_tight_four`, four levels, `T00`
  wrong). All with rings of three and `FEW` = 5. Not shown met: `d = 0`, `d = 2` and `d = 3` at
  four levels with nobody wrong, and the bounds with one wrong at other depths, where they equal
  the bounds with nobody wrong.

## 2. Every hypothesis, and why it is there

| Hypothesis | In | Why |
| --- | --- | --- |
| `Reach P s` | every statement about a state or a record; `clock_up` (about one step from such a state) | the statement is about states the model reaches from its start |
| `hs : next P s a = some s'`, and `hp` or `hl` giving what the step adds to the record | the one-step statements: `G3_instance`, `G4_again_vouch`, `G4_again_word`, `looked_sees`, `G5_reads`, `record_grows`, `clock_up` | the statement is about one step, from any state |
| `hl : s.log = pre ++ e :: rest` | G1, the four of G2, `G3`, `G4_vouch`, `G4_word`, `clock_order`, `found_after_looked`, `G5_own` | names an event in the record and what was recorded before it |
| `hno : ∀ X, P.bad X = false` | `G1` | case 1 of the fault model |
| `Under P W Y` | G1, the four of G2, `G4_vouch`, `G4_word`, `G5_never`, `reader_bound`; in the conclusion of `reader_reads` | `Y` is an observer in a tower that keeps `W` |
| `checks P Y` | G1, `G2_chain`, `G2_past`, `G2_one`, `G4_vouch`, `G5_never`, `reader_bound`; in the conclusion of `reader_reads` | `Y` is in a ring at the bottom, so it looks |
| `rolls P Y` | `G2_chain_word`, `G4_word` | `Y` gives a word |
| `ChainRight P Y` | `G2_chain`, `G2_chain_word`, `reader_bound`; in the conclusion of `reader_reads`; one of the two cases of `G5_never` | nobody does wrong on the way down to `Y` from its head. Without it the bound is larger (`G2_past`) or, with two wrong, there is none (`G6_edge`) |
| `hA`, `hAh`, `hAY` (`A` is above `Y`, at or below the head), `hbad`, `hrest` | `G2_past` | name where the one wrong observer is, and that nobody else on the way is wrong. `hbad : P.bad A = true` is carried and not used: the bound holds also if `A` does right |
| `OneWrong P`, `P.bad Y = false` | `G2_one`; the other case of `G5_never` | case 2 of the fault model |
| `hnone` (no look of `x` by `Y` in the record) | `G5_never` | "a state no look finds right", for one observer |
| `P.bad Y = false` | `G3`, `G3_instance`, `read_recorded` | nothing is claimed of a file of an observer that does wrong |
| `hx` (what is read of `Y` names `x`) | `read_recorded` | what was read |
| `P.overlap = false` | `clock_up`, `clock_under`, `clock_order`, `G4_vouch`, `G4_word` | with an earlier life running on, both fail: `G4_needs_one_life`, `one_late_write` |
| `AboveRight P Y` | the same five | with `T` doing wrong, numbers fall (`top_wrong_disorder`) and the bound fails (`G4_needs_above`, `G4_needs_above_once`); with the head doing wrong and `T` right the bound fails too (`G4_needs_head_right`) |
| `hm` (an earlier look of `X`) | `clock_order` | the look compared with |
| `hmid` (no look, or no word, of `Y` between) | `G4_vouch`, `G4_word` | "until it has looked again" |
| `hread` | `reader_bound` (as the record holds it), `reader_reads` (as the files stood at the reads) | what the reader has read |

No statement carries a lower limit on `levels`, `width` or `FEW`: none was needed. No hypothesis
was added to any statement in this pass. `reader_reads` carries `Reach P s`, which follows from
its `hread` whenever the gate list is not empty (and with an empty one both conclusions say
nothing); it is redundant, and is there because the proof uses it directly.

## 3. The extra: a second reader of a gate list

The agent's work reads the world's gate list in two places, through one function,
`vouched_number` (`code-final-c` `main.rs:1268-1275`): `world_vouches` (`1258-1265`), by which it
believes the world's answer to its action (`agent.rs:1759`), and `world_seen` (`1284-1293`), by
which it takes the world's files to begin a turn (`agent.rs:1470`), a reorientation
(`agent.rs:490`) and the telling of a halt (`agent.rs:1339`). `vouched_number` reads, one file at
a time, what each of the four observers of the world's gate list says, and asks that the first
names a state with the number the reader worked out from the files and the answer it read, that
all name that state, and that each number `n` has `n + FEW >= wave`, with `wave` the agent's own
newest number at its gate (`main.rs:1272`).

Four statements cover such a reader:

- `read_recorded`: what is read of an observer that does right has been recorded.
- `record_grows`: a step only adds to the record.
- `reader_bound`: if the record holds, for every right observer of a work's gate list, that it
  said one state `x` with a number no more than `FEW` behind some `N`, then every right checking
  observer `Y` with a right way down to it has a look of `x` with `N ≤ m + FEW·(d/2 + 1)`.
- `reader_reads`, **new**: the step from reads made at different moments to the hypothesis of
  `reader_bound`, which the earlier passes argued in words. Each file is read in a state `t` of
  the run from which the run goes on to `s`; at `s` the conclusion of `reader_bound` holds, and so
  do the words and looks of the right observers that were read.

**Do the three earlier statements cover `world_seen` as they stand?** As they cover
`world_vouches`: a call of either that returns true or a state meets `reader_bound`'s hypothesis
with `N` = the agent's `wave` and `x` the state named, by `read_recorded` and `record_grows`, and
that step was in words. `reader_reads` now states it: what `world_seen` takes is a state that
every observer of the world's gate list named, with words no older than `FEW` behind the agent's
number, and every bottom observer of the world's tower with a right way down to it has a look of
it within the bound. That the reader is `vouched_number` and that its reads are of those files is
by reading; the reader is not in the model.

What these statements do not say of `world_seen` and `world_vouches`:

- They have nothing like `used`: the same four standing words pass in every cycle.
- They do not read the world's work file, so nothing is said of a mark.
- `N` is the agent's newest number, read earlier in its cycle from the agent's own towers. If
  that number is old, the bound is against an old number.
- That the number named is the number of the files and the answer that `world_seen` took, or of
  the answer `world_vouches` believes, is the matter of the look and of `state_no`, which the
  model takes as given. `world_seen` reads the files once (`main.rs:1290`), works the number out
  from them and the answer, and reads the answer again after the vouches (`1292`); what it gives
  is that one reading of the files.
- Nothing for an observer with someone doing wrong above it, and nothing "before" anything: the
  look is in the record at that moment.

## 4. What one observer doing wrong can and cannot cause

**Cannot** (proved in Lean): make a work begin a step from a state that some other checking
observer has not vouched for within the bound of `G2_one`; make a work open its gate twice on one
write of a right observer (`G3`).

**Can:**

- Make its own look count for nothing: it is left out of every claim.
- Halt the work beneath it, by saying nothing. Not a statement; the model has no liveness.
- Stretch the bound by one `FEW` for observers at odd depth 3 or more beneath it. That no more
  than that can happen is proved (`G2_past`, `G2_one`). That it does happen is shown at depth 3
  only, in one run (`G2_one_tight_four`, four levels, `T00` wrong).
- If it is `T`: make an observer's numbers fall, so that they no longer order its looks
  (`top_wrong_disorder`), and so that G4's bound fails (`G4_needs_above`,
  `G4_needs_above_once`). If it is the head of a tower, with `T` right: make G4's bound fail
  (`G4_needs_head_right`). Each is one run, at two levels. For a wrong coordinator lower down, the
  same is argued, not shown.

**`T` doing wrong is different in this:** it gives no word at two levels or more, so the bounds of
G2 are untouched (`G2_chain` allows it). But its wave file is everyone's number. With `T` wrong
the numbers of the observers beneath it can fall (shown for `T0` in one run); by the rules of 4.5
and 5.4 of the specification every observer then takes the lower number and every work lets go of
what it remembers, which is argued. Each vouch or word is still its own write, and is opened on at
most once (`G3`). In a tower of one level `T` is the head, and counts as one.

## 5. Abstractions, and what each leaves out

The full list with source lines is section 10 of `protocol-spec.md`. In short:

1. **The inside of the look** is taken as given: a look comes to right, wait or wrong in any
   way, but to right with a state only when the work file holds that state with no mark. So
   nothing here says a state found right is a right state, or that an observer has found no
   other state right since.
2. **The look is one step**, at its last read.
3. **Flags:** `stopped` comes out either way each cycle.
4. **Time:** every test of a time comes out either way. Nothing is bounded in cycles or in the
   count of `T`.
5. **Repair:** a put-back is a write of the work's files of any value at any step; starting
   again is at any step.
6. **A new life of a work** begins with "what it wrote" holding any state or none; its writes,
   and those it does again from the world's journal, are the environment's.
7. **What the work keeps** is one number.
8. **What there is to do:** with its gate open a work goes on or not, to any next state.
9. **Lives:** with `overlap` every earlier life of an observer may go on without end; without it
   none. A work has one life at a time. The final source leaves an earlier life a read, or one
   late file operation (8.2).
10. **An observer doing wrong** has no steps and is wrong for the whole run; its three files hold
    anything at any step.
11. **A write that fails** ends the process; `T` goes on (8.3).
12. **Not modelled:** a file that cannot be read, signs of life, wiring, lives' claims, records,
    the log, the page, the backdoor, the language model, the other files, the reads for "word
    not true" and "wave ahead", the look through the tower's folder and its list of processes,
    and a process started from outside the tower.

Each of these lets the model do more than the program, except 2, 7, 9 (without `overlap`), 11 at
one level, and 12, which leave something out. A theorem about every run of the model holds of
every run of the program only as far as the program's runs are runs of the model. That is the
reading.

## 6. Faithfulness

### 6.1 From each Lean definition to the specification and the final source

Read in this pass, rule by rule, against `code-final\tower\src\`, with `code-earlier\` open to
see what changed, and the references then moved to `code-final-c\tower\src\`, whose two changes
(in `strays`, and in the world's mark and its new life) touch no row. For every row the final source does what the model says; where it differs, the
last column says so and section 8 and the specification's section 13 say what it does to the
statements.

| Lean (`Model.lean`) | Specification | Source (`code-final-c\tower\src\`) | The final source |
| --- | --- | --- | --- |
| `Name`, `isObs` | 2.1 | `is_name`, `main.rs:201-203` | same |
| `members` | 2.2 | `members`, `main.rs:209-211` | same |
| `workOf`, `kindOf`, `Work`, `Kind` | 2.3 | `work_of_observer`, `main.rs:291-300`; `kind_of`, `1404-1412` | same |
| `checks` | 2.4 | `base_ring_of`, `main.rs:258-266`; `1869-1872` | same |
| `rolls` | 2.5 | `main.rs:1877` | same |
| `heads` | 2.6 | `heads_of_work`, `main.rs:313-318` | same |
| `gateList` | 2.7 | `gate_of_work`, `main.rs:323-325`; `ring_four`, `268-272` | same |
| `saysRoll`, `saysF` | 2.8 | `says`, `main.rs:330-332` | same; a file that is no plain file, too large, or not text reads as missing (`1431-1433`), which an observer that does right never writes |
| `wordReads` | 2.9 | `main.rs:2376`, `2392-2396` | same |
| `State.waveF` | 3.1 | `main.rs:2292`, `2300`, `2309`, `2316-2317` | same |
| `VFile`, `State.vouchF`, `State.rollF`, `takenBack`, `naming` | 3.3, 3.4 | `vouch_of`, `vouch_wave_of`, `main.rs:1615-1623` | same; only an observer's own process writes its three files (every write, `main.rs:1895`, `1904`, `2292`, `2309`, `2317`, `2324`, `2335`, `2349`, `2356`, `2408`, `2414`) |
| `WFile`, `State.workF` | 3.5 | `work_of`, `world.rs:1137-1142` | same |
| `State.contentF` | 3.6 | `world.rs:1384-1385` | same |
| `Obs` and its fields | 4.1 | `main.rs:1883-1906`, `2119`, `2274-2275`, `2345`, `2376` | same |
| `Obs.born`, `OPc.init1` to `init5` | 4.2 | `main.rs:1883-1906` | same; a life that finds a later claim at `1888` ends after its first read, writing nothing |
| `OPc.look` (and `Verdict`) | 4.3, 4.4 | `main.rs:2119-2140`, `2274-2275`; `check.rs:257-272`, `395-397` | same |
| `OPc.wave`, `waveWrite`, `waveBack` | 4.5 | `main.rs:2287-2318` | same |
| `OPc.ahead1`, `ahead2` | 4.6 | `main.rs:2322-2339` | same |
| `OPc.vouch` | 4.7 | `main.rs:2344-2366` | same |
| `OPc.word`, `agree`, `ownSaid` | 4.8 | `main.rs:2375-2420` | same |
| `WorkL` and its fields | 5.1 | `main.rs:2560`, `2562`, `2581-2582`, `2595`, `2614`; `world.rs:1148-1168` | same |
| `WorkL.born`, `WPc.fresh` | 5.2 | `main.rs:2560`, `2562` | same; a life that finds a later claim at `2568` ends after these reads |
| `WPc.idle`, `WPc.gate` (the reads) | 5.3 | `main.rs:2581-2582` | same |
| `letGo` | 5.4 | `main.rs:2586-2592` | same |
| `WPc.gate` (the deciding step) | 5.5, 5.6 | `main.rs:2593-2606`, `2614-2620` | same |
| `isFresh` | 5.6 | `main.rs:2615` | same |
| `WPc.reread`, `WPc.content` | 5.7 | `world.rs:1370-1373`, `1384-1387`; `agent.rs:1711` | same |
| `WPc.mark`, `store`, `finish`, `count` | 5.8 | `world.rs:1547-1567`; `agent.rs:1719-1722`; `main.rs:2682` | same; the world writes its journal before the mark (`world.rs:1546`), a file the model does not have |
| `endCycle` | 5.9 | `main.rs:2662-2664` | same |
| `Action.restartObs`, `restartWork`, `Params.overlap`, `State.life` | 6.2 | `restart`, `main.rs:1775-1851`; `1888-1890`, `1930-1932`, `2568-2570`, `2575-2577`; `3954-3978`; `2037-2054` | **changed**: section 8.2 |
| `Action.setWork`, `setContent` | 6.3 | `check.rs:438-489`; `world.rs:1289-1339`; `agent.rs:1155-1176`; `world.rs:1395-1420`; `main.rs:3011` | same, with the world's new life now also doing a begun step's writes again (`world.rs:1209-1277`) |
| `Action.wrongWave`, `wrongVouch`, `wrongRoll`, `Params.bad` | 6.4 | the fault model | — |
| `init` | 7 | `main.rs:2780-2788`, `2794` | same |
| `Event`, `VFile.inst`, `WorkL.cyc` | 8.1, 8.2, 8.3 | kept for the theorems; no source | — |
| (no definition: what a failed write does) | 10, item 13a | `main.rs:1439-1469` | **changed for `T`**: section 8.3 |

### 6.2 The comparisons with the model checker

**These are model against model.** One side is the model checker `check_gate.py`, the other
`Model.lean`. Neither is the program. Both comparisons were made in earlier passes, against the
first copy of the source; neither was made again here, and `Model.lean` has not changed since.

- **The author's** (first pass; its harness and outputs are not in this folder): 2,212 runs,
  418,647 checker steps, 285,396 with a Lean counterpart. The only difference that counted was
  what the work holds as `mine`, and there the source sides with the Lean model: `mine` takes the
  state found at the gate when it is not `mine` (`code-final-c` `main.rs:2600-2606`) and otherwise
  only what the process itself wrote (`2662-2664`).
- **The verifier's** (`verifier\handback.md`, check 4): 2,688 runs, 3,516,000 checker steps, at
  two and three levels, with no difference but the same one.
- Not covered by either: levels 1 and 4, the counter, `T` stopped, two lives at once, verdicts
  other than the checker's, Lean's write numbers.

## 7. The checks on every theorem, as the project is left

All on clean copies of `lean\` as it is left, with no build output, under WSL (Linux
6.18.58.1-microsoft-standard-WSL2, Lean 4.37.0-rc1, Lake 5.0.0-src+0b77e12), in
`~/one-agent-gate-final-1129/run-3/`: one copy for the build and the other checks, and
one fresh copy for each run of the judge. The script that ran them is `records\checks.sh`; the
outputs are in `records\` beside this file. `records\lean-changes.diff` is every change to
`lean\` against the project as it was received, and `records\challenge-lines-removed.txt` the
five lines removed from `Challenge.lean`, all of them comment lines.

| Check | Ran? | Result | Output |
| --- | --- | --- | --- |
| `lake build` | yes | 35 jobs, no error, no warning | `records\build.txt`, `records\counts.txt` |
| `lake build OneAgentGate.Challenge` | yes | 36 warnings "declaration uses 'sorry'", one per statement, and nothing else | `records\challenge.txt`, `records\counts.txt` |
| No `sorry`, `axiom`, `native_decide`, `unsafe`, `implemented_by`, `extern`, `opaque` outside `Challenge.lean` | yes | none; `sorry` 36 times in `Challenge.lean` | `records\words.txt` |
| Every `set_option` | yes | 22, two in each of eleven Lean files (`Solution.lean` and ten files of `Proofs\`), `linter.unusedVariables false` and `linter.unusedSimpArgs false`, at the head of the file, in no definition or statement | `records\set_option.txt` |
| `#print axioms` of each of the 36 | yes | 34 on `[propext, Classical.choice, Quot.sound]`; `top_wrong_disorder` and `G3_beneath_twice` on `[propext, Classical.choice]` alone | `records\axioms.txt`, `records\axioms-summary.txt` |
| The statements of `Solution.lean` are those of `Challenge.lean` | yes | `tools\make_solution.py --check`: "Solution.lean is what this script writes"; the judge's comparison of the statements passed | `records\make_solution_check.txt` |
| `leanchecker` on `OneAgentGate.Solution` | yes | `leanchecker`, `leanchecker --paranoid` and `leanchecker-paranoid`: each exit 0, no output | `records\leanchecker.txt` |
| `lake comparator`, in its sandbox | yes | exit 0: "Lean default kernel accepts the solution", "Your solution is okay!" | `records\comparator-plain.txt` |
| `lake comparator --paranoid`, in its sandbox | yes | exit 0: the Lean paranoid kernel, lean4lean, nanoda, con-leche and con-ron (3,341 declarations) and the Lean default kernel each accept; "Your solution is okay!" | `records\comparator-paranoid.txt` |
| `lake comparator --json` | yes | exit 0: `"sandboxed": true`, `"judgement": "accepted"`, every stage `"success"` | `records\comparator-json.txt` |

The sandbox was bubblewrap, taken from `COMPARATOR_BWRAP=$HOME/bwrap-local/usr/bin/bwrap`.

The runs that are shown to exist are proved by the kernel carrying them out (`decide +kernel`),
which adds no axiom. The longest is the verifier's run for `G2_one_tight_four`, 729 actions.
`no_time_bound` is for every `D`: a first part is carried out by the kernel, and that `T` can then
count `D` times with nothing else moving is proved by induction on `D`.

The earlier pass's own records of its checks, for 28 statements, are not carried on: the
records here are of this pass, for all 36. `lean\test\Runs.lean` holds evaluations of the runs
(`#eval`) only. It is not part of the library, is not built and is not imported.

## 8. What was found

### 8.1 A run that breaks "P-gate-last"

The model check judged a stronger form than G1: at a step from a state, each observer's vouch
names that state, or the state it most recently ceased to name is that state. Its write-up
reports this as holding with both mendings. The run of section 12 of `protocol-spec.md` breaks
it.

- **It breaks none of G1 to G6.** In it every observer did find the state right within the
  bound.
- **It is a run of the model.** The first pass replayed it in the model checker (91 steps, with
  a ring of one) and reported it a run of the Lean model too; those records are not in this
  folder. The verifier made it again from the table, 86 steps with a ring of one and 120 with a
  ring of three, and its own Lean evaluator carried both out with no difference
  (`verifier\handback.md`, the section on the run). No statement says it; the model has not
  changed since.
- **It is a run of the final source, by reading.** Every rule it goes through is the same text
  in `code-final-c` (the specification's section 13), and the table now cites `code-final-c`. It needs
  what the specification lists below the table: flags that lapse in time, the work's pause
  between `still()` and its mark, and four pauses of single processes. Nothing new in
  `code-final-c` stands in its way in a run with no other fault. None of it was tried.
- **The owner has decided it is listed and not closed.** It is listed here and in the
  specification, and no statement claims P-gate-last.

### 8.2 Two lives at once, in the final source

In `code-earlier` an observer that starts a process again ends every process started for that
name. In `code-final-c` (specification 6.2): a life is claimed before its process is started;
a process ends at its start unless the tower started it and its life has a claim; `restart`
ends every process of the name except one of a life claimed after its own, and looks once more
before it starts; a new life ends at its first check if a later life is claimed; and the members
of `T` end, about once a second, every process of the tower's names that is not the running life
of its name.

**What is left, by reading.**

1. A life started after a later life of its name was claimed (its restarter held up between
   `main.rs:1846` and `1849`). It reads its wave file (an observer) or its gate list (a work) and
   ends at its first check. It writes nothing, and in the model it is no step.
2. A life ended by the signal. The signal is sent and not waited for. From knowledge of Linux,
   not from the source: the ended process completes at most the one system call it is in or
   enters next. (Before that, from the claim to the signal, the earlier life goes on alone; that
   is a run of the model with the restart placed after it.) So one file operation can still
   land after the signal was sent: of an observer,
   one rename of its wave, vouch or word file; of a work, one rename of its work file, answer
   or action handed in, or one write or removal of one of the world's files, which `store`
   writes in place and can leave part written (`world.rs:436`, `472`, `476`); or an operation on
   a file the model does not have. Whether that operation can land after the next life's first file operation, and how long
   after, is the kernel's matter and is not settled by reading. Nothing in the source bounds it.
3. Outside the model and the fault model: a process of the tower's program started by a hand from
   a shell that has ended has the tower's first process as its parent and passes the test at its
   start if its life has a claim. Under the life that runs, it runs beside it, both doing
   everything, until a member of `T` next looks through the list of processes (each member every
   thirty of its own cycles) and ends them; two such work processes can open their gates on one
   write, and two such observer processes can each write their wave file, so that it goes
   down. With a
   claim written for it that follows on, it is taken as the next life, and the life it replaces
   runs to its next check, up to the rest of one cycle; the author's own account says so
   (`code-final\how-it-works.md`, lines 125-131). The first case was found by the fresh reader
   of this pass.

**Two lives of one observer.** By 1 and 2 an earlier life can take, beside a later one, no step
but one late write. The model with `overlap` lets an earlier life do anything, so, as far as this
reading goes, **G1, G2, G3, G5, the extras, `G4_again_*`, `looked_sees` and `found_after_looked`**
hold of the final source, as they are proved for both settings, in the runs without 3, which
is outside the model. **G4 and the clock** are proved without `overlap`. They hold of
the final source for the runs in which every write of an ended life lands before the next life of
its name begins and no process is started from outside: those are runs of the model without
`overlap`, with the restart placed after the late write. For the other runs they are not established, and the model shows that one late step
is enough to break both: in `one_late_write` the one step of `T0`'s earlier life, a write of its
wave file with the number 1 it had taken, lands after its next life wrote 7; the file goes from 7
to 1, `T00` takes 1, takes its vouch back and stops holding 1, and the work begins a step on what
it read before, with `N` = 7. In the source that step would be the write at `main.rs:2309`, signalled
inside its rename and landing after the next life had taken 7, its members had vouched and the
work had read its gate. The earlier pass's paths, in which a life started again before its first
sign of life went on for its first steps and one whole cycle (frozen copy), are closed in
`code-earlier` and `code-final`. `G4_needs_one_life` (the verifier's run) has an earlier life of
`T00` begin a stopped cycle after its next life began; by reading the final source does not let
an earlier life do that.

**Two lives of one work.** By 1 and 2 an earlier life can, beside a later one, read and end, or
complete one file operation. It cannot read its gate or its own state and then also write. So a
work's gate is opened by one life at a time, as in the model, and the late write is one of the
environment's (6.3). **G3** holds of the final source, by reading, for every run in which no
process of a work is started from outside (3 above); with 3 it can fail. The verifier's difference 1 (the frozen copy could have
two lives of a work open the gate on one write) is closed. **G1, G2 and G5** hold for each
beginning by either life, as the verifier argued: each is a beginning in a run of the model in
which the other life's writes are the environment's.

### 8.3 A write that fails, and `T`

In `code-final-c` a write that fails is tried again after the reserve of space is given up and what
is not the tower's is taken away; a process that still cannot write ends, but `T`, the container's
first process, goes on without that write (`main.rs:1447-1467`). In `code-earlier` every process
ended.

- At two levels or more `T` writes, of the model's files, only its wave file. After a failed
  write the file holds an older number than `T` does, and a later write a higher one. Every
  reader sees what it sees in a run of the model in which `T` takes the missed counts later, one
  after another, while nobody reads; `T`'s own stoppings are in no statement. None of the
  statements changes.
- At one level `T` is the head, checks the counter, vouches and gives a word. A failed write of
  its vouch or word leaves the file as it was while `T` goes on as if it had written it, which a
  `T` that does right in the model would not do. As far as every other process sees, the run is a
  run of the model with `T` doing wrong. For it, `G2_one` and `G2_past` cover `T`'s members, and no
  statement covers `T` itself. This is by reading; no run of it was made.

### 8.4 The comment on `G5_never`

It said: "a change that lands after those reads is written over by the step". By reading
`code-final-c` that is true of the work file, which the mark and the last write write over
(`world.rs:1547`, `1567`). A change to the world's files may be written over by the step's
writes (`world.rs:1563`) or may stay, by when it lands: `store` reads the folder again and
writes only the files that then differ (`445-477`), and only as far as it gets. A change of the
answer after its write at `1565` stays. A change that stays is not in the number of the new
state, and the observers find it wrong. It is not true of the world's answer in a step from outside: the world's work
reads the answer for its check (`world.rs:1385`), reads it again (`1539`), puts what it then finds,
changed or not, into the number of the new state (`1546`, `1555`, `1567`), and does not write it
(`1564-1566` writes the answer only for an action of the agent's). The observers that hold the
earlier state then find the new one wrong (`check.rs:328`: a step from outside must leave the
answer as it was). For a step that takes an action of the agent's, the world writes the answer,
and the agent's own step writes the action handed in (`agent.rs:1721`). The comment now says this,
and that nothing is stated of a change after the reads. In the model a step writes what the work
keeps with any value, so the model has such steps too. The statement is unchanged.

### 8.5 Smaller

- **The agent's work does not work its number out again** before a step; it reads its work
  file again and no more (`agent.rs:1711`). The counter at one level reads nothing again.
- **The author's account against the source**: section 12 of `protocol-spec.md`. `FEW` is now
  used in six places; the comments that say a work steps on "the four observers of its ring" are
  still there.
- **What the verifier's six runs show, as it wrote them:** each went through the judge as a
  statement with the verifier's own list of actions, unchanged. `G4_needs_one_life` is a run with
  `overlap` in which the earlier life begins a stopped cycle after its next life began, which the
  final source does not let it do; `one_late_write` is the run that bears on the final source.

## 9. What is not established

- **Anything about the program's source text or its behaviour when run.** The model was written
  from a reading; the program was not run.
- **G4 and the clock for runs of the final source in which a write of an ended life lands after
  the next life of its name has begun.** In the model they fail there. Whether the kernel lets it
  happen is not settled by reading.
- **Anything for a process started from outside the tower**, under the life that runs or with a
  claim made for it; for a work, G3 can fail there (8.2).
- **G1, G2, G3 for `T` at one level in a run in which a write of `T` fails** (8.3); argued, not
  run.
- **P-gate-last**: not claimed, and broken by the run of 8.1. Whether the program can do that run
  was not tried.
- **Any bound in the count of `T`, in cycles or in time.** At any pace there is none (shown in
  one tower of two levels).
- **That the other bounds are met**: `d = 0`; depths 2 and 3 at four levels with nobody wrong.
- **What a wrong observer can cause**, beyond the runs for `T`, for the head, and the run of G6.
  G4 with a wrong coordinator below the head; G4 for the word with anybody wrong above.
- **G3 for anything the work does not read itself.**
- **That a look step and the vouch that follows are of the same cycle of the same life.**
  `found_after_looked` gives a look step before; the rest is how the steps are ordered.
- **That `world_seen` and `world_vouches` are the reader of `reader_reads`.** By reading; the
  reader is not in the model. Nor anything of them beyond what section 3 lists.
- **That the gate ever opens, or opens again after a fault.** The model has no liveness.
- **Whether a look is right to find a state right; repair; the order to settle; flags and
  their scopes; a planned leave; the page, the backdoor, the model.** Outside the claim.
- **A work process doing wrong**, and a process that writes files other than its own. Outside
  the claim.
- **Two observers doing wrong**, beyond the one run of G6.
- **What the comparisons did not cover** (6.2); neither was made against `code-final`, `code-final-b` or `code-final-c`.

## 10. The copies of the source

- `code\` (not in this folder) is the frozen copy the first part of the proof was read against.
- `code-earlier\` is the copy the second part was last read against. Against `code\` it ended
  every process of a name on a restart, mended the claim of a life for `T`, and added
  `world_vouches`; the second part's account of those changes was in its `results.md`, section 10.
- `code-final\` is the copy this pass was first read against. `code-final-b\` differs from it in
  `strays` in `main.rs` only (and in the docs: `README.md` and `how-it-works.md` are not in
  `code-final-b`, and `docs-plain\2-how-a-turn-goes.txt` has one paragraph more).
  `code-final-c\` differs from `code-final-b\` in `world.rs` only: the world's mark carries the
  line the state had before it, and a new life that takes the mark away writes that line back
  (and in the docs: one sentence of `docs-plain\3-the-observers.txt`, line 61). Neither change
  bears on a statement (`protocol-spec.md`, section 13, last two rows).
- `code-final-c\` is the final source, and every reference in this file and in `protocol-spec.md`
  is to it. Every change from `code-earlier` that touches a rule is in section 13 of
  `protocol-spec.md`.

## Appendix: every statement in Lean

Copied from `lean\OneAgentGate\Challenge.lean` (the comment above each statement there says it
in words). `Solution.lean` has the same statements with their proofs. The definitions they use
are in `Model.lean` and `Claims.lean`.

**`G1`**

```lean
theorem G1 (hno : ∀ X, P.bad X = false) {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y)
```

**`G2_chain`**

```lean
theorem G2_chain {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y)
```

**`G2_chain_word`**

```lean
theorem G2_chain_word {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : rolls P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.word Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y)
```

**`G2_past`**

```lean
theorem G2_past {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true)
    {A : Name} (hA : A <:+ Y) (hAh : headLen P ≤ A.length) (hAY : A.length < Y.length)
    (hbad : P.bad A = true)
    (hrest : ∀ B : Name, B <:+ Y → headLen P ≤ B.length → B ≠ A → P.bad B = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagPast (depth P Y) (depth P A)
```

**`G2_one`**

```lean
theorem G2_one (hone : OneWrong P) {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hg : P.bad Y = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagOne (depth P Y)
```

**`read_recorded`**

```lean
theorem read_recorded {s : State} (h : Reach P s) {Y : Name} (hg : P.bad Y = false) {x : St}
    (hx : (saysF P s Y).st = some x) : said P Y x (saysF P s Y).num ∈ s.log
```

**`record_grows`**

```lean
theorem record_grows {s s' : State} {a : Action} (hs : next P s a = some s') :
    ∃ pre, s'.log = pre ++ s.log
```

**`reader_bound`**

```lean
theorem reader_bound {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y)
```

**`reader_reads`**

```lean
theorem reader_reads {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → ∃ (t : State) (as : List Action), Reach P t
      ∧ run P t as = some s ∧ (saysF P t Z).st = some x ∧ N ≤ (saysF P t Z).num + P.few) :
    (∀ Z, Z ∈ gateList P W → P.bad Z = false → ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
      ∧ ∀ Y, Under P W Y → checks P Y = true → ChainRight P Y →
          ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y)
```

**`clock_up`**

```lean
theorem clock_up (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s s' : State}
    (h : Reach P s)
    {a : Action} (hs : next P s a = some s') : s.waveF X ≤ s'.waveF X
```

**`clock_under`**

```lean
theorem clock_under (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s) :
    s.waveF X ≤ s.waveF []
```

**`clock_order`**

```lean
theorem clock_order (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s)
    {pre rest : List Event} {y : St} {m : Nat}
    (hl : s.log = pre ++ Event.found X y m :: rest) {x : St} {m' : Nat}
    (hm : Event.found X x m' ∈ rest) : m' < m
```

**`top_wrong_disorder`**

```lean
theorem top_wrong_disorder :
    ∃ s, Reach topWrongTower s ∧ ∃ (pre rest : List Event) (x y : St) (m m' : Nat),
      s.log = pre ++ Event.found [0] y m :: rest ∧ Event.found [0] x m' ∈ rest
        ∧ m < m' ∧ x ≠ y
```

**`no_time_bound`**

```lean
theorem no_time_bound (D : Nat) :
    ∃ (s0 s : State) (a : Action), Reach plainTower s0 ∧ next plainTower s0 a = some s
      ∧ ∃ (c : Nat) (x : St) (N : Nat),
        s.log = Event.begin Work.first c x N :: s0.log ∧ N + D ≤ s0.waveF []
          ∧ ∀ (Y : Name) (y : St) (m : Nat), Event.found Y y m ∈ s0.log → m ≤ N
```

**`G1_tight_two`**

```lean
theorem G1_tight_two :
    ∃ s, Reach plainTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ m, Event.found [0, 0] x m ∈ rest)
        ∧ ∀ m, Event.found [0, 0] x m ∈ rest → m + plainTower.few = N
```

**`G1_tight_three`**

```lean
theorem G1_tight_three :
    ∃ s, Reach plainThree s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ m, Event.found [0, 0, 0] x m ∈ rest)
        ∧ ∀ m, Event.found [0, 0, 0] x m ∈ rest →
            m + plainThree.few * lagRight (depth plainThree [0, 0, 0]) = N
```

**`G2_one_tight_four`**

```lean
theorem G2_one_tight_four :
    OneWrong oneWrongFour
      ∧ lagPast (depth oneWrongFour [0, 0, 0, 0]) (depth oneWrongFour [0, 0])
          = lagOne (depth oneWrongFour [0, 0, 0, 0])
      ∧ ∃ s, Reach oneWrongFour s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
        s.log = Event.begin Work.first c x N :: rest
          ∧ (∃ m, Event.found [0, 0, 0, 0] x m ∈ rest)
          ∧ ∀ m, Event.found [0, 0, 0, 0] x m ∈ rest →
              m + oneWrongFour.few * lagOne (depth oneWrongFour [0, 0, 0, 0]) = N
```

**`G3`**

```lean
theorem G3 {s : State} (h : Reach P s) {pre rest : List Event} {W : Work} {Y : Name} {i : Nat}
    (hl : s.log = pre ++ Event.opened W Y i :: rest) (hg : P.bad Y = false) :
    Event.opened W Y i ∉ rest ∧ Event.spent W Y i ∉ rest
```

**`G3_instance`**

```lean
theorem G3_instance {s s' : State} {a : Action} (hs : next P s a = some s') {Y : Name}
    (hg : P.bad Y = false) :
    (s'.vouchF Y = s.vouchF Y ∨ (s'.vouchF Y).inst = (s.vouchF Y).inst + 1)
      ∧ (s'.rollF Y = s.rollF Y ∨ (s'.rollF Y).inst = (s.rollF Y).inst + 1)
```

**`G3_beneath_twice`**

```lean
theorem G3_beneath_twice :
    ∃ s, Reach thinTower s ∧ ∃ (pre mid rest : List Event) (c c' : Nat) (x : St) (N N' : Nat),
      s.log = pre ++ Event.begin Work.first c' x N' :: (mid ++ Event.begin Work.first c x N :: rest)
        ∧ c ≠ c' ∧ (looksOf [0, 0, 0] s.log).length = 1
```

**`G3_beneath_twice_three`**

```lean
theorem G3_beneath_twice_three :
    ∃ s, Reach plainThree s ∧ ∃ (pre mid rest : List Event) (c c' : Nat) (x : St) (N N' : Nat),
      s.log = pre ++ Event.begin Work.first c' x N' :: (mid ++ Event.begin Work.first c x N :: rest)
        ∧ c ≠ c'
        ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0], [0, 1, 0], [1, 1, 0], [2, 1, 0],
                    [0, 2, 0], [1, 2, 0], [2, 2, 0]] →
            checks plainThree Y = true ∧ Under plainThree Work.first Y
              ∧ Y ∉ gateList plainThree Work.first ∧ (looksOf Y s.log).length = 1
```

**`G4_vouch`**

```lean
theorem G4_vouch (hov : P.overlap = false) {s : State} (h : Reach P s)
    {pre mid rest : List Event} {W : Work} {c : Nat} {x : St} {N w : Nat} {Y : Name}
    (hl : s.log = pre ++ Event.begin W c x N :: (mid ++ Event.halt Y w :: rest))
    (hY : Under P W Y) (hc : checks P Y = true) (hr : AboveRight P Y)
    (hmid : ∀ (y : St) (m : Nat), Event.found Y y m ∉ mid) :
    N ≤ w + P.few * lagRight (depth P Y)
```

**`G4_word`**

```lean
theorem G4_word (hov : P.overlap = false) {s : State} (h : Reach P s)
    {pre mid rest : List Event} {W : Work} {c : Nat} {x : St} {N w : Nat} {Y : Name}
    (hl : s.log = pre ++ Event.begin W c x N :: (mid ++ Event.halt Y w :: rest))
    (hY : Under P W Y) (hc : rolls P Y = true) (hr : AboveRight P Y)
    (hmid : ∀ (y : St) (m : Nat), Event.word Y y m ∉ mid) :
    N ≤ w + P.few * lagRight (depth P Y)
```

**`G4_needs_above`**

```lean
theorem G4_needs_above :
    ∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N
```

**`G4_needs_above_once`**

```lean
theorem G4_needs_above_once :
    ∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ (∀ w', Event.halt [0, 0] w' ∉ mid ∧ Event.halt [0, 0] w' ∉ rest)
        ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N
```

**`G4_needs_head_right`**

```lean
theorem G4_needs_head_right :
    ∃ s, Reach headWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + headWrongTower.few * lagRight (depth headWrongTower [0, 0]) < N
```

**`G4_needs_one_life`**

```lean
theorem G4_needs_one_life :
    ∃ s, Reach twoLivesTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + twoLivesTower.few * lagRight (depth twoLivesTower [0, 0]) < N
```

**`one_late_write`**

```lean
theorem one_late_write :
    ∃ (as0 as1 as2 : List Action) (s1 s2 s : State),
      (∀ a, a ∈ as0 ++ as1 ++ as2 →
          (∀ X, a ≠ Action.restartObs X) ∧ ∀ W o, a ≠ Action.restartWork W o)
      ∧ (∀ a, a ∈ as1 ++ as2 → ∀ v st pr ab, a ≠ Action.obs [0] 0 v st pr ab)
      ∧ run twoLivesTower init (as0 ++ Action.restartObs [0] :: as1) = some s1
      ∧ next twoLivesTower s1 (Action.obs [0] 0 Verdict.right false true true) = some s2
      ∧ s2.waveF [0] < s1.waveF [0]
      ∧ run twoLivesTower s2 as2 = some s
      ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
        s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
          ∧ Event.halt [0, 0] w ∉ s2.log
          ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
          ∧ w + twoLivesTower.few * lagRight (depth twoLivesTower [0, 0]) < N
```

**`G4_again_vouch`**

```lean
theorem G4_again_vouch {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.found Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.vouch ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).right = some x ∧ (s.obs Y k).wave = n
```

**`G4_again_word`**

```lean
theorem G4_again_word {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.word Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.word ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).wave = n ∧ (checks P Y = true → (s.obs Y k).right = some x)
```

**`looked_sees`**

```lean
theorem looked_sees {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log) {X : Name} {x : St}
    (hl : Event.looked X x ∈ pre) :
    (∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs X k v st pr ab
        ∧ (s.obs X k).pc = OPc.look)
      ∧ ∃ W, workOf P X = some W ∧ s.workF W = { st := x, marked := false }
```

**`found_after_looked`**

```lean
theorem found_after_looked {s : State} (h : Reach P s) {pre rest : List Event} {Y : Name}
    {x : St} {n : Nat} (hl : s.log = pre ++ Event.found Y x n :: rest) :
    Event.looked Y x ∈ rest
```

**`G5_never`**

```lean
theorem G5_never {s : State} (h : Reach P s) {W : Work} {Y : Name} {x : St}
    (hY : Under P W Y) (hc : checks P Y = true)
    (hr : ChainRight P Y ∨ (OneWrong P ∧ P.bad Y = false))
    (hnone : ∀ m, Event.found Y x m ∉ s.log) :
    ∀ (c N : Nat), Event.begin W c x N ∉ s.log
```

**`G5_own`**

```lean
theorem G5_own {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest) :
    (kindOf P W ≠ Kind.counter → Event.own W c x ∈ rest)
      ∧ (kindOf P W = Kind.world → Event.number W c x ∈ rest)
```

**`G5_reads`**

```lean
theorem G5_reads {s s' : State} {a : Action} (hs : next P s a = some s')
    {W : Work} {c : Nat} {x : St} :
    (s'.log = Event.own W c x :: s.log → s.workF W = { st := x, marked := false })
      ∧ (s'.log = Event.number W c x :: s.log → s.contentF W = x.2)
```

**`G6_edge`**

```lean
theorem G6_edge :
    ∃ s, Reach edgeTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ w, Event.halt [0, 0, 0] w ∈ rest) ∧ s.life [0, 0, 0] = 0
        ∧ (s.obs [0, 0, 0] 0).stopped = true
        ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0]] →
            edgeTower.bad Y = false ∧ checks edgeTower Y = true ∧ Under edgeTower Work.first Y
              ∧ ∀ m, Event.found Y x m ∉ s.log
```
