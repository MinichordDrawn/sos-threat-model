# Statement review 2

A fresh read of five statements in `lean\OneAgentGate\Challenge.lean` (`G3_beneath_twice`, `G4_needs_above`, `G4_again_vouch`, `G4_again_word`, `G6_edge`) and of the table in section 9 of `protocol-spec.md`.

I read `protocol-spec.md`, `Model.lean`, `Claims.lean`, `Challenge.lean`, and in `brief.md` the fault model and item 3 (G1 to G6). Nothing else.

`lake build` in `lean\` ran once and succeeded (replayed from its cache): 24 theorems, each with the `sorry` warning.

Five small runs were evaluated with `#eval` of `run` on files outside the project, with `lake env lean`, one at a time. Each is given below as its list of actions. An evaluation shows that `run P init actions` is `some s` and prints the record; it is not a proof.

## What I found, shortest first

1. The three existence statements are true of the model. I worked out a run for each and evaluated it.
2. `G4_again_vouch` and `G4_again_word` hold on every branch of `next`, from any state, for any `P`. No other step adds exactly that one event at the head.
3. `G6_edge`: "never found right" in the comment and the row is, in the Lean, "never recorded a look of", which is "never vouched for". A stopped observer's look can come to right with `x` and nothing is recorded. I evaluated a run in which `T000`'s stopped look comes to right with the very state of the step, and the statement still holds of it. The brief's wording ("did not vouch for") fits the Lean; the comment's and the row's wording says more.
4. `G6_edge`: the stopping plays no part. The run goes the same with `T000` not stopped, or never run.
5. `G4_again_word`: the state `x` of the word does not occur in the conclusion. Nothing is said of what the coordinator read, or of its own look when it checks.
6. `G4_again_vouch` and `G4_again_word` speak of a step that adds exactly one event at the head. That no step adds such an event in any other way, and that the fields `stopped`, `prompt`, `right` at the vouch step are this cycle's, are true by reading `obsStep` and `workStep`, and are not stated.
7. `G3_beneath_twice` does not say that the one look of `T000` was of the state of the two steps, or came before them. That follows only with G1. The tower has rings of one, which the program has not; only the comment on `thinTower` in `Claims.lean` says so.
8. `G4_needs_above` is one case: two levels, only `T` wrong, `T00`, the vouch form. The comment and the row word it as "an observer above `Y`".
9. Table: `look_sees` has no row. `G3_instance` has no sentence. Several sentences of the rows have no statement behind them (listed below).
10. Table, outside the five: `no_time_bound` says less than its row and its comment. It speaks of `T`'s wave file in a state whose newest record is the step, not at the step. `T` can count after the step without recording anything. I evaluated a run in which the step begins with `T`'s wave file equal to `N`, and the statement's conditions hold afterwards for `D = 3`.

## Shapes used below

Read from `Model.lean` and `Claims.lean`, and printed by `#eval`.

| Tower | Observers | `gateList Work.first` | Who checks | Who gives a word |
| --- | --- | --- | --- | --- |
| `thinTower` (3 levels, width 1, nobody wrong) | `T`, `T0`, `T00`, `T000` | `T0`, `T00` (both words) | `T00`, `T000` | `T0`, `T00` |
| `topWrongTower` (2 levels, width 3, `T` wrong) | `T`, `T0`..`T2`, `Tij` | `T0` (word), `T00`, `T01`, `T02` (vouches) | all but `T` | `T0`, `T1`, `T2` |
| `edgeTower` (3 levels, width 3, `T0` and `T00` wrong) | names of up to three digits below 3 | `T0`, `T00`, `T01`, `T02` (all words) | names of two and three digits | names of one and two digits |

`wordReads thinTower [0]` is `[[0,0],[0,0,0]]`; `wordReads thinTower [0,0]` is `[[0,0,0]]`. `wordReads edgeTower [1,0]` is `[[0,1,0],[1,1,0],[2,1,0]]`.

In the runs, `o X` is `Action.obs X 0 Verdict.right false true true` and `w` is `Action.work Work.first true c` (`c` is 0 in the first run, 1 in the others). "×n" is the action n times.

One cycle of an observer is: look, wave, (wave write, if it took a number), read-back, the two "ahead" steps, the vouch step, then its word reads and its word if it gives one. A new life has five steps before that.

## 1. `G3_beneath_twice`

### What the Lean claims

```lean
∃ s, Reach thinTower s ∧ ∃ (pre mid rest : List Event) (c c' : Nat) (x : St) (N N' : Nat),
  s.log = pre ++ Event.begin Work.first c' x N' :: (mid ++ Event.begin Work.first c x N :: rest)
    ∧ c ≠ c' ∧ (looksOf [0, 0, 0] s.log).length = 1
```

In the tower `T`, `T0`, `T00`, `T000` (three levels, rings of one, `FEW` 5, no observer doing wrong, no `overlap`) there is a reachable state whose record holds two `begin` events of the first work from one state `x`, the earlier in cycle `c` and the later in cycle `c'`, with `c ≠ c'`, and in whose whole record there is exactly one `found` event of `T000`.

A `found` event is added only at the vouch step that writes a vouch naming a state. So "one `found` of `T000`" is exactly "one write of `T000`'s vouch file that names a state".

### Against the comment

The comment says the same, with three things the Lean does not say:

- "(Between the two steps the state is put back.)" Not in the statement. Any run must do it (`Action.setWork`), because the step writes `(x.1 + 1, c)`. It is a remark on the run.
- "one such vouch can stand behind more than one step". The statement does not say the one look was of `x`, or that it came before the first step. With G1 (no fault in this tower) each `begin` has a `found [0,0,0] x m` before it, so the one look is of `x` and precedes both. That is G1's doing, not this statement's.
- "has looked once". The Lean counts recorded looks. Look steps that waited, or came to right while stopped, late, or with no higher number, are not counted.

`c ≠ c'` adds nothing I can see: a work passes `idle`, which counts a cycle, between any two `mark` steps. It is harmless.

### Is it true of the model

Yes. Run, 104 actions, evaluated (`c` = 0, so the step leads to `(1, 0)` and what the work keeps stays 0):

1. `w` ×6: the two reads of a new life; cycle 1 (begin, two gate reads, the decision: it finds a state that is not `mine`, and does not open).
2. `o T` ×11: `T`'s wave file becomes 1.
3. `o T0` ×12: takes 1, and stands at its word.
4. `o T00` ×12: takes 1, its look finds `(0,0)` right, vouches `((0,0), 1)`, stands at its word.
5. `o T000` ×12: takes 1, vouches `((0,0), 1)`. This is the one `found [0,0,0] (0,0) 1`.
6. `o T00` ×2: reads `T000`'s vouch; word `((0,0), 1)`.
7. `o T0` ×3: reads `T00`'s word and `T000`'s vouch; word `((0,0), 1)`.
8. `w` ×9: cycle 2: the gate opens, reread, content, mark (`begin first 2 (0,0) 1`), store, finish. The work file is `(1,0)`.
9. `Action.setWork Work.first { st := (0,0), marked := false }`.
10. `w` ×4: cycle 3: it finds `(0,0)`, not `mine`; what it read counts as used; no opening.
11. `o T` ×6: `T`'s wave file becomes 2.
12. `o T0` ×7: takes 2, stands at its word.
13. `o T00` ×9: takes 2, its look finds `(0,0)` right, vouches `((0,0), 2)`, reads `T000`'s vouch (still write 1, `((0,0), 1)`), word `((0,0), 2)`.
14. `o T0` ×3: word `((0,0), 2)`.
15. `w` ×7: cycle 4: opens, reread, content, mark: `begin first 4 (0,0) 2`.

The record printed has `begin first 4 (0,0) 2` at its head, `begin first 2 (0,0) 1` further down, and `looksOf [0,0,0]` is `[found [0,0,0] (0,0) 1]`. `T000`'s vouch file at the end is `{ some (0,0), 1, inst 1 }`. So `pre = []`, `c' = 4`, `c = 2`, `x = (0,0)`.

### Empty reason, or less than it seems

Not empty. Three limits:

- `T000` takes no step after its vouch in my run. The model's free pace allows that. The statement does not ask that it goes on running.
- `T00` also checks the work, and in my run it has two recorded looks. By my reading it must in any such run: its second word needs a number above its first, its own vouch must stand with this cycle's look, and so it vouches again. So the statement can only be about `T000`. I did not prove this.
- It is one tower of three levels with rings of one. The comment and the row say "at three levels" and "at three levels or more". No statement is about rings of three or about four levels. The comment on `thinTower` in `Claims.lean` says the program has no ring of one; the theorem's comment and the row name the four observers and leave that out.

## 2. `G4_needs_above`

### What the Lean claims

```lean
∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
  s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
    ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
    ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N
```

In the tower of two levels, rings of three, `FEW` 5, only `T` doing wrong, no `overlap`: there is a reachable state whose newest record is a `begin` of the first work with newest number `N`; before it in the record is `halt [0,0] w` (a look step of `T00` that settled `stopped` as true, when it held `w`); between the two there is no `found` of `T00`; and `w + 5 < N` (`depth` of `T00` is 1, `lagRight 1` is 1; evaluated).

This is `G4_vouch` with every hypothesis but `AboveRight` met (`pre = []`, `W` first, `Y = T00`, which is under the first work and checks, no `overlap`) and its conclusion denied.

### Against the comment

The same. Two notes:

- The heading sentence, "G4 fails when an observer above `Y` does wrong", is wider than the statement, which is the one case: `T`, two levels, `T00`, the vouch form. There is no statement for a wrong coordinator between `T` and `Y`, and none for `G4_word`.
- "(The step rests on a look `T00` made before, at a higher number; `T` has since made the numbers fall.)" is not in the statement. It follows with `G2_chain`, which applies to `T00` here (`T` is off the way at two levels): a `found [0,0] x m` with `N ≤ m + 5` lies before the `begin`, is not in `mid`, so lies before the `halt`, and `m > w`.

### Is it true of the model

Yes. Run, 84 actions, evaluated (`c` = 1):

1. `w` ×10: the four reads of a new life; cycle 1 (no opening).
2. `Action.wrongWave [] 10`.
3. `o T0` ×12: takes 10, its look finds `(0,0)` right, vouches `((0,0), 10)`, stands at its word.
4. `o T00` ×12, `o T01` ×12, `o T02` ×12: each takes 10 and vouches `((0,0), 10)`.
5. `o T0` ×4: three reads; word `((0,0), 10)`.
6. `w` ×5: cycle 2 begins; the four gate reads. Not yet the decision.
7. `Action.wrongWave [] 0`.
8. `o T0` ×3: look, wave (0 is below 10, it takes 0), wave write: `T0`'s wave file is 0.
9. `Action.obs [0,0] 0 Verdict.wait false true true` ×7: look (waits, not stopped), wave (takes 0), wave write, read-back, ahead (its vouch number 10 is above 0: it takes its vouch back), ahead, vouch step (nothing).
10. `Action.obs [0,0] 0 Verdict.wait true false true`: look, stopped: `halt [0,0] 0`.
11. `w` ×4: the decision (the gate opens on what was read in 6, `N` = 10), reread, content, mark: `begin first 2 (0,0) 10`.

The record printed: `begin first 2 (0,0) 10`, then `number`, `own`, four `opened`, then `halt [0,0] 0`, then the word and the four looks at 10. `w = 0`, and `0 + 5 < 10`.

### Empty reason, or less than it seems

Not empty: without `T` doing wrong `G4_vouch` forbids it.

One thing a reader should know. At the `begin`, `T00`'s vouch file is taken back (printed: `{ none, 0, inst 2 }`); the gate opened on the copy the work read in 6 (write 1). By my reading this is so in every witness: `T00`'s number can fall only at its wave step or in a new life, and the "ahead" step (or the new life's third step) takes the vouch back before its next look. So the work must hold a copy read before the fall. The statement allows it, as G1 does; the comment does not mention it.

## 3. `G4_again_vouch`

### What the Lean claims

```lean
theorem G4_again_vouch {s s' : State} {a : Action} (hs : next P s a = some s')
    {Y : Name} {x : St} {n : Nat} (hl : s'.log = Event.found Y x n :: s.log) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.vouch ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).right = some x ∧ (s.obs Y k).wave = n
```

For any tower, any state `s` (reachable or not) and any step: if the record after the step is the record before with the one event `found Y x n` put in front, then the step is a step of some life `k` of `Y`, and before it that life is at its vouch step, holds `stopped` false, `prompt` true, `right` equal to `some x`, and wave number `n`.

There is no hypothesis on `overlap` and none of `Reach`. The `st`, `pr` given in the action are not the cycle's; the conclusion rightly reads the fields the life holds.

### Every branch that changes the record

`next`: `restartObs`, `restartWork`, `setWork`, `setContent`, `wrongWave`, `wrongVouch`, `wrongRoll` leave `log` as it is. Then `hl` would say `s.log = e :: s.log`, which no list satisfies.

`obsStep`:

| Branch | Record after | Can it be `found Y x n :: s.log` |
| --- | --- | --- |
| the five steps of a new life, wave, wave write, read-back, the two "ahead" steps, a word read | unchanged | no |
| look, with `stopped` | `Event.halt X o.wave :: s.log` | no: another constructor |
| vouch, `checks`, `o.right = some x'`, `!o.stopped && o.prompt && o.vouchWave < o.wave` | `Event.found X x' o.wave :: s.log` | yes, with `X = Y`, `x' = x`, `o.wave = n` |
| vouch, any other case | unchanged | no |
| word, all read, agreed, `o.rollWave < o.wave` | `Event.word X x o.wave :: s.log` | no |
| word, any other case | unchanged | no |

`workStep`:

| Branch | Record after | Can it be |
| --- | --- | --- |
| a read of a new life | `Event.spent W Y f.inst :: s.log` | no |
| idle, a gate read, store, finish | unchanged | no |
| the gate's decision | `opened`s `++` `spent`s `++ s.log`, each list possibly empty | no: if one event is added it is an `opened` or a `spent` |
| reread | `Event.own .. :: s.log` or unchanged | no |
| content | `Event.number .. :: s.log` or unchanged | no |
| mark, count | `Event.begin .. :: s.log` or unchanged | no |

In the one branch that can, `o` is `s.obs X k`, the match gave `o.pc = OPc.vouch` and `o.right = some x'`, and the condition gives `o.stopped = false`, `o.prompt = true`. The action is `Action.obs X k v stopped prompt above`. So the conclusion holds there. The statement is true of every step.

### Against the comment, and what it leaves out

The comment says the same. Three things rest on reading the model and are not in the statement:

- "Only". The statement covers a step whose record is exactly `found Y x n :: s.log`. That a `found` never enters the record otherwise is true by the tables above (every step's record is new events `++ s.log`; the only step that can add more than one event adds `opened` and `spent` only). It is not stated. A form with `s'.log = pre ++ s.log` and `found Y x n ∈ pre` would state it.
- "In this cycle", "in its look". The conclusion is about fields the life holds at its vouch step. They are this cycle's because `right`, `stopped`, `prompt` are written only at the look step and a life reaches its vouch step only from its look. That is so in a reachable state; the statement has no `Reach` and no statement gives the invariant. `look_sees` gives the look step itself.
- "Has looked again" after a `halt`. Nothing joins the event `halt Y w` of `G4_vouch` to the field `stopped` here. By reading: without `overlap` only the latest life steps; a life whose look recorded `halt` holds `stopped` true up to its next look; a new life must pass a look before its vouch step. With `overlap` an earlier life can stand at its vouch step, not stopped, from a look made before the `halt`; the specification says so in 6.2.

The conclusion leaves out that `Y` checks, that `Y` does not do wrong, and that `vouchWave < wave`. Harmless.

## 4. `G4_again_word`

### What the Lean claims

```lean
theorem G4_again_word {s s' : State} {a : Action} (hs : next P s a = some s')
    {Y : Name} {x : St} {n : Nat} (hl : s'.log = Event.word Y x n :: s.log) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.word ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).wave = n
```

For any tower, state and step: if the record after is `word Y x n` put in front of the record before, then the step is a step of some life `k` of `Y` that is at its word, holds `stopped` false, `prompt` true and wave number `n`.

### Every branch

The tables above serve. The one branch that adds a `word` at the head is the word step with all read, `agreed = some x` and `o.rollWave < o.wave`. `agreed` is `if !o.stopped && o.prompt then agree P.few o.wave vals else none`, so `some x` gives `stopped = false` and `prompt = true`. `o.pc = OPc.word` by the match, and the number is `o.wave`. Every other branch leaves the record, or adds a `halt`, `found`, `spent`, `opened`, `own`, `number` or `begin`. The statement is true of every step.

### Against the comment, and what it leaves out

The comment says the same as the Lean: not stopped, in time, holds that number. The same three notes as for the vouch apply ("only", "in this cycle", the join to `halt`).

It says less than the vouch form in one way that matters. **`x` does not occur in the conclusion.** The step also has `agree P.few o.wave vals = some x`: everything the coordinator read names `x` with a number within `FEW` of `n` and not above it; and for a coordinator that checks (`T00` in a tower of three levels, `T0` in one of two), `ownSaid` names `x` only if its vouch stands and this cycle's look found `x` right. None of that is concluded. So for a word, "has looked again" is not covered at all, also where the coordinator has a look. The comment lists three conditions and does not claim more. The row says "and a look only if it found that state right in that cycle", which limits it openly. Neither says that a checking coordinator's word rests on its own look of that cycle and that this is left unstated.

`pc = OPc.word` also covers the reads of the word; `hl` forces the last step, but "all read" is not in the conclusion.

## 5. `G6_edge`

### What the Lean claims

```lean
∃ s, Reach edgeTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
  s.log = Event.begin Work.first c x N :: rest
    ∧ (∃ w, Event.halt [0, 0, 0] w ∈ rest) ∧ s.life [0, 0, 0] = 0
    ∧ (s.obs [0, 0, 0] 0).stopped = true
    ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0]] →
        edgeTower.bad Y = false ∧ checks edgeTower Y = true ∧ Under edgeTower Work.first Y
          ∧ ∀ m, Event.found Y x m ∉ s.log
```

In the tower of three levels, rings of three, `FEW` 5, with `T0` and `T00` doing wrong: there is a reachable state whose newest record is a `begin` of the first work (the world's: `kindOf edgeTower Work.first` is `world`) from a state `x`; a `halt` of `T000` is recorded before it; `T000` is in its first life and that life holds `stopped` true; and each of `T000`, `T001`, `T002` does not do wrong, checks, is under the first work, and has no `found` for `x` anywhere in the record.

The three facts about `bad`, `checks` and `Under` do not depend on the run. They make plain that the hypotheses of `G2_one` other than `OneWrong` are met, so the statement denies `G2_one` with `OneWrong` dropped (and `G2_chain` with `ChainRight` dropped).

"Is stopped" is sound as stated. The field could only have become true after the step by a look with `stopped`, which records a `halt` in front of the `begin`; and `life = 0` rules out a new life. So `T000` held `stopped` true when the step began. The `halt ∈ rest` conjunct follows from the rest.

### Against the comment

The same, but for one word. The comment and the row say "a state that neither ... has ever found right". The Lean says none of the three has a `found` event for `x`: none has recorded a look of `x`, which is none has written a vouch naming `x`. A look step that comes to right with `x` while the observer is stopped (or late, or with no higher number) sets `right := some x` and records nothing.

I evaluated the run below with `T000`'s stopped look given as `Action.obs [0,0,0] 0 Verdict.right true true true`, followed by `o T000` ×5 to carry it through its vouch step. At the end `(s.obs [0,0,0] 0).right` is `some (0,0)`, `stopped` is true, `looksOf [0,0,0]` is empty, and the newest record is `begin first 2 (0,0) 1`. So the statement holds of a run in which `T000`'s look did come to right with the state of the step. The brief's words, "did not vouch for", are what the Lean says. Section 8.1 and the comment on `Event.found` define the event that way; the comment on `G6_edge` and the row do not repeat it.

### Is it true of the model

Yes. Run, 132 actions, evaluated (`c` = 1):

1. `w` ×10: the four reads of a new life; cycle 1 (no opening).
2. `Action.wrongWave [0] 1`.
3. `o T01` ×12 (takes 1, vouches `((0,0), 1)`, stands at its word); `o T010` ×12, `o T011` ×12, `o T012` ×12 (each vouches `((0,0), 1)`); `o T01` ×4: word `((0,0), 1)`.
4. The same for `T02` with `T020`, `T021`, `T022`: word `((0,0), 1)`.
5. `o T000` ×5 (its new life), then `Action.obs [0,0,0] 0 Verdict.wait true false true`: `halt [0,0,0] 0`.
6. `Action.wrongRoll [0] { st := some (0,0), num := 1, inst := 0 }`, `Action.wrongRoll [0,0] { st := some (0,0), num := 1, inst := 0 }`.
7. `w` ×9: cycle 2: four gate reads, the gate opens, reread, content, mark: `begin first 2 (0,0) 1`.

Printed at the end: the record has the `begin` at its head and `halt [0,0,0] 0` behind it; `s.life [0,0,0]` is 0; `stopped` is true; no `found` of `T000`, `T001` or `T002` for any state. `x` is the state the tower starts with.

### Empty reason, or less than it seems

True, and thin in two ways:

- **The stopping plays no part.** With `T0` and `T00` wrong nothing reads the vouches of `T000`, `T001`, `T002`: the work reads four words, two of them written by the wrong ones. The run goes the same with `T000` not stopped or never started. The statement has `T000` stopped because the brief's case has it; it cannot show that the step got past a stopping.
- **The ring did nothing.** In my run `T001` and `T002` take no step, `T000` takes six, and `x` is the start state. The ring "did not vouch for" `x` because it vouched for nothing. The row says so openly ("In the run given, the other two never take a step"); the comment on the theorem does not. A stronger form (the three run, and vouch for another state) is not claimed. Nothing in `Challenge.lean` fixes "the run given"; mine has the property the row names.

## The table of section 9, row by row

| Row | Lean | Where the row and the Lean differ |
| --- | --- | --- |
| G1 | `G1` | None. "Checks that work" is `Under P W Y ∧ checks P Y`. "Found right in an earlier look" is a `found` event before the `begin`: a look that was vouched on (8.1). |
| G2 (chain) | `G2_chain`, `G2_chain_word` | None. The word form is for `rolls P Y` with the same bound. |
| G2 (past) | `G2_past` | "The same" could be read to take in the word form of the row above. There is no word form of `G2_past`. |
| G2 (one) | `G2_one` | The same remark: no word form of `G2_one`. |
| clock | `clock_up`, `clock_under`, `clock_order`, `top_wrong_disorder` | The row does not say where the run with `T` wrong is: two levels, rings of three, only `T` wrong, the observer `T0`. Less, not different. |
| no time bound | `no_time_bound` | **The row says more.** See below. |
| tight | `G1_tight_two` | None. "No statement shows any other bound met" is so: nothing for d = 0, d ≥ 2, `lagPast`, `lagOne`, or the bound of G4. |
| G3 | `G3`, `G3_beneath_twice`; `G3_instance` behind "a write" | No sentence for `G3_instance` (8.2 defines write numbers; the theorem says a step leaves the file or gives it the next number). "At three levels or more" and "several words" are wider than `G3_beneath_twice`, which is one tower of three levels with rings of one and speaks of steps, not words. "While it is within the bound of G1" is G1's, not this statement's. The row leaves out "no fault", the put-back, and that the program has no ring of one. |
| G4 | `G4_vouch`, `G4_word`, `G4_again_vouch`, `G4_again_word`, `G4_needs_above` | "Without `overlap`" at the head reads as covering the whole row; `G4_again_vouch` and `G4_again_word` have no such hypothesis (and no `Reach`): the Lean says more. The row leaves out that the recording step is the vouch step or the word step and that the life holds that number: less. The row does not say `Y` checks (or gives a word) and is under the work; "its work" and "another look" imply it. "With an observer above `Y` doing wrong the bound fails" is wider than `G4_needs_above` (only `T`, two levels, `T00`, the vouch form). "What holds then is G2 alone" has no statement of its own; `G2_chain` does apply there. |
| G5 | `G5_never`, `G5_own`, `G5_reads` | "A change that lands after its reads is written over by the step" has no statement behind it; it is a reading of the mark step. "The state of a step is the state the work read" has only `G5_own` behind it. "Never found right" is "no `found` event", as for G6. Otherwise none. |
| G6 | `G6_edge` | "Ever found right" says more than "no `found` event" (section 5 above). The Lean adds the `halt` before the step, the first life, and the three facts about `bad`, `checks`, `Under`. "(In the run given ...)" speaks of a run that no statement fixes. |

**A theorem with no row:** `look_sees`. Section 4.3 gives its content as a condition of the model; the table has nothing for it. `G3_instance` has no sentence in its row.

**A row with no theorem:** none. Sentences with no statement behind them are in the table above.

### `no_time_bound`

```lean
∃ s, Reach plainTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
  s.log = Event.begin Work.first c x N :: rest ∧ N + D ≤ s.waveF []
    ∧ ∀ (Y : Name) (y : St) (m : Nat), Event.found Y y m ∈ rest → m ≤ N
```

The row: "a step begins when `T`'s wave file is D or more above N". The comment: "a step begins while `T`'s wave file is `D` or more above `N`". The Lean: there is a reachable state whose newest record is a `begin`, and in that state `T`'s wave file is `D` or more above `N`. A cycle of `T` that is not stopped records nothing. So `T` can count after the step has begun and the record stays as it is.

Evaluated in `plainTower` (`c` = 1): `w` ×10; `o T` ×11; `o T0` ×12; `o T00` ×12, `o T01` ×12, `o T02` ×12; `o T0` ×4; `w` ×9. The newest record is `begin first 2 (0,0) 1` and `T`'s wave file is 1, equal to `N`. Then `o T` ×18: the record is the same 20 events, the same `begin` at its head, and `T`'s wave file is 4. Every look has number 1. So the conditions of `no_time_bound 3` hold of a run in which the step began with `T`'s wave file at `N`.

The stronger form the row words is, by my reading, also true of the model (let `T` count on after the others have vouched and before the work reads its gate). But the statement as written does not say it; it would need the wave file of the state at the step. `G6_edge` also reads fields of the state beside the record, and is sound there, for the reason given in section 5.

## Against the brief's G3, G4 and G6

### G3

- **Covered:** by `G3` with `G3_instance` (not among the five). `G3` is stronger than asked: it also rules out a write counted as used.
- **Added, not asked:** `G3_beneath_twice` marks where G3 stops. A vouch the work does not read (at the bottom, at three levels) can stand behind two steps. The title "no word twice" could be read to promise otherwise. The comment on `G3_beneath_twice` and the row say it openly.
- **Not covered:** nothing joins a `begin` to an `opened` of the same cycle. That a step needs an open gate is by reading `workStep`. The brief's G3 is about openings, so this is no shortfall against it. The example is for rings of one only; said in `Claims.lean`, not in the row.

### G4

- **Covered:** the bound. After `halt Y w`, a step that begins before `Y` records a look (or a word) has `N ≤ w + FEW * (d/2 + 1)`: `G4_vouch`, `G4_word`. And a look is recorded only in a cycle that is not stopped, is in time and found that state right: `G4_again_vouch`.
- **Weaker or different:**
  - "An observer that is not doing wrong" becomes: `Y` and every observer above it up to `T` do not do wrong, and no `overlap`. Under the brief's one fault, G4 is claimed when the wrong one is off the way up from `Y`, and fails when it is `T` (`G4_needs_above`, and the run above). Said openly in the comments, the row and 6.2.
  - "None after that" becomes a bound on `N`. No statement says steps cease, or counts them. Said openly: the comment on `G4_vouch` gives the form, and `no_time_bound` says the numbers are not `T`'s count.
  - "Stopped by a flag" enters only as a moment at which `Y` held `w`. Said openly in the comment and the row.
  - "Until it is no longer stopped and has looked again": for a vouch, covered by `G4_again_vouch` together with a reading of the model that no statement gives (the fields are this cycle's; a `found` enters no other way; a stopped life stays stopped to its next look). Not said.
  - For a word: `G4_again_word` gives "not stopped" and "in time" only. "Has looked again" is not covered for a word, also for a coordinator that checks. The row limits it openly ("a look only if ..."); that a checking coordinator's word rests on its own look is not stated anywhere in the theorems.
- **Not covered:**
  - A wrong coordinator between `T` and `Y`: `G4_vouch` does not apply, and no statement shows it failing. The comment's and the row's "an observer above `Y`" is shown for `T` only.
  - The word form with `T` wrong: no statement either way.
  - That G4 fails with `overlap`: 6.2 says so; no statement shows it.
  - Whether the bound of G4 is met: the row "tight" says openly that no statement shows it.

### G6

- **Covered:** a concrete tower with the head `T0` and its member `T00` doing wrong, `T000` beneath that member stopped when the step begins, and a step of the world's work from a state none of the three members of that ring vouched for. "Did not vouch for" is exactly the Lean. It denies the conclusion of `G2_one` for three observers that meet its other hypotheses, so "one" cannot be made "two" there. "The same with only one of the two doing wrong is covered by G2" is `G2_one` (and `G2_past`), as general theorems, not as a statement about this tower.
- **Weaker or different:**
  - The stopping plays no part in the run. Not said.
  - The ring vouched for nothing, and `x` is the start state. The row says the other two never step; the theorem's comment does not.
  - The comment's and the row's "never found right" says more than the Lean. Not said at the statement; 8.1 defines the event.
  - The ring's coordinator `T00` is one of the wrong ones, so "the ring" is its three members. Plain from the statement.
- **Not covered:** nothing I can name against the brief's wording.

## What I am unsure of

- Where I write "follows with G1" or "with `G2_chain`", I took those statements as true. I did not check them.
- "In every witness `T00`'s vouch is taken back before the step" (`G4_needs_above`) and "`T00` must have two recorded looks" (`G3_beneath_twice`) are from reading `obsStep`. I did not prove either.
- That the stronger form of `no_time_bound` is true is my reading; I did not evaluate a run for it.
- I did not look at towers with `levels` 0 or `width` 0. The two step statements hold for any `P` by the branch tables, which do not depend on the shape.
