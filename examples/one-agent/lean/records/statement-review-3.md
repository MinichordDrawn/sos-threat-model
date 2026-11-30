# Statement review 3

Read: `protocol-spec.md`, `Model.lean`, `Claims.lean`, `Challenge.lean`, and nothing else.
Two runs and one corner case were evaluated with `lake env lean` on a file outside the
project. Nothing was proved.

Names below are the spec's: `T00` is `[0, 0]`, `T01` is `[1, 0]`, `T02` is `[2, 0]`.

## Summary

- `no_time_bound`: true for every `D`. A run is given and was evaluated for `D` = 0, 2 and 9.
  The Lean does say `T`'s wave file is `D` or more above `N` in the state the step is taken
  from. It cannot be met by `T` counting after the step has begun.
- `G4_again_vouch`, `G4_again_word`: true of every step of `next`, from any state, for any `P`,
  by going through every branch. No branch drops or rewrites older entries.
- Table: three places where a row says more than the Lean or something different (rows
  "the look", G3, G4). Every theorem has a row or a sentence.

## 1. What each says, and its comment

**`no_time_bound`.** For every `D` there are a reachable state `s0` of `plainTower` (two
levels, rings of three, `FEW` = 5, no fault, no overlap), an action `a` and a state `s` with
`next plainTower s0 a = some s`, such that the step adds exactly one event to the record,
`begin Work.first c x N`, and `N + D ≤ s0.waveF []`, and every `found` in `s0.log`, of any
observer and any state, has a number at most `N`.
The comment says the same. Its last sentence ("cannot be in the count of `T`") is a
conclusion drawn from the statement, and is not part of it: see section 4.

**`G4_again_vouch`.** For any `P`, any states `s`, `s'` and action `a` with
`next P s a = some s'`, and the list `pre` with `s'.log = pre ++ s.log`: if `found Y x n` is in
`pre`, then `a` is a step of some life `k` of `Y`, and in `s` that life is at `vouch` and
holds `stopped` false, `prompt` true, `right = some x` and `wave = n`.
The comment's first sentence says the same. Its sentence in brackets (that these three are
what the look step of the same cycle left) is more than the Lean: see section 4.

**`G4_again_word`.** The same shape for `word Y x n`: `a` is a step of some life `k` of `Y`,
which in `s` is at `word` and holds `stopped` false, `prompt` true and `wave = n`; and if
`checks P Y` then it holds `right = some x`.
The comment says the same, and adds the reading "its own look of this cycle found `x` right"
for `right = some x`: the same point as for the vouch.

## 2. `no_time_bound`

True for every `D`. The observer steps are all `Action.obs X 0 Verdict.right false true true`
and the work steps all `Action.work Work.first true 7`.

Run A, for a general `D`:

| # | Who | Times | What |
| --- | --- | --- | --- |
| 1 | work | 10 | four reads of a new life, cycle 1 begins, four gate reads, the decision: every file is empty, the gate stays shut, `mine` becomes (0, 0) |
| 2 | `T` | 7 | five steps of a new life, look, count: its file holds 1 |
| 3 | `T0` | 12 | five, look (right, (0, 0)), reads `T`'s file (1), writes its own, read-back, ahead 1, ahead 2, vouch: `found T0 (0,0) 1` |
| 4 | `T00`, `T01`, `T02` | 12 each | the same, from `T0`'s file: `found .. (0,0) 1` each |
| 5 | `T0` | 4 | three reads, the word: `word T0 (0,0) 1` |
| 6 | work | 8 | cycle 2 begins, four gate reads, the decision (open, `N` = 1), reads its file again, reads what it keeps. It is now at `mark` |
| 7 | `T` | 6 × `D` | each count is read-back, ahead 1, ahead 2, vouch, look, count. Its file holds 1 + `D` |
| 8 | work | 1 | the step `a`: the mark is written |

Step 1 must come first: the first cycle of a life of the work counts everything it read as
used, so its gate cannot open in that cycle.

Evaluated for `D` = 2 (89 actions, then the step): `s.log = begin Work.first 2 (0,0) 1 :: s0.log`,
`s0.waveF [] = 3`, the four looks in `s0.log` all have number 1, the work is at `mark` in `s0`
and its file has no mark. All three conjuncts hold. For `D` = 0 and 9 likewise (`T`'s file 1
and 10). Asking for `D` = 3 of the `D` = 2 run fails, as it should.

**Does it say "already"?** Yes. `s0` is the state the step is taken from, and the bound is on
`s0.waveF []`. The only steps that give `s.log = begin .. :: s0.log` are the work's `mark`
step and the counter's one write; in `plainTower` the work is the world's, so it is the write
of the mark, which is where spec 5.8 says a step begins.

**Could `T` count only after the step has begun?** No. Nothing after `s0` enters the
statement, and in `plainTower` only `T`'s own wave step writes `T`'s file. For `D` of 1 or
more `T` must have counted to `N + D` before the mark is written.

## 3. `G4_again_vouch` and `G4_again_word`

Both are true of every step, from any state, for any `P`.

`pre` is fixed by the step: `s'.log = pre ++ s.log` has one solution. Every branch gives a
record that is `s.log`, `e :: s.log` or `l ++ s.log` as written, so `pre` is exactly what the
branch adds, and no branch drops or rewrites an older entry.

What each branch adds:

| Step | Adds |
| --- | --- |
| `obsStep`: `init1` to `init5` | nothing |
| `look` | `[halt X o.wave]` if the `stopped` argument is true, else nothing |
| `wave` (all five outcomes), `waveWrite`, `waveBack` | nothing |
| `ahead1`, `ahead2` (both outcomes each) | nothing |
| `vouch` | `[found X x o.wave]` in the one branch with `checks P X`, `o.right = some x`, `!o.stopped && o.prompt && o.vouchWave < o.wave`; nothing in the other five |
| `word`, a read | nothing |
| `word`, the decision | `[word X x o.wave]` in the one branch with `agreed = some x` and `o.rollWave < o.wave`; nothing in the other three |
| `workStep`: `fresh` | `[spent W Y f.inst]` at a read; nothing when there is nothing left to read |
| `idle`; `gate`, a read | nothing |
| `gate`, the decision | the `opened` list if `may`, in front of the `spent` list if `changed`; both outcomes of `go` write the same record |
| `reread` | `[own ..]` or nothing |
| `content` | `[number ..]` or nothing |
| `mark`, `count` | `[begin ..]` or nothing |
| `store`, `finish` | nothing |
| `restartObs`, `restartWork`, `setWork`, `setContent`, `wrongWave`, `wrongVouch`, `wrongRoll` | nothing: none of them touches the record |

**The branch that adds several at once** is the gate decision. It adds only `spent` and
`opened` events, never `found` or `word`. From a state that cannot be reached (`used` shorter
than what was read) it can add both lists in one step; in a reachable state `used` is as long
as the gate list, so `changed` makes nothing fresh and at most one of the two lists is added.
Neither case touches these two statements.

**`G4_again_vouch`.** `found` is made in one place, with `X = Y`, `o = s.obs X k`, and the
branch conditions give `pc = vouch`, `stopped = false`, `prompt = true`, `right = some x`; the
number in the event is `o.wave`. Holds.

**`G4_again_word`.** `word` is made in one place. `agreed = some x` needs `!o.stopped &&
o.prompt`, so `stopped = false` and `prompt = true`; the number is `o.wave`. For the last
conjunct: with `checks P Y`, `vals = o.copies ++ [ownSaid o]`. `agree` returns `some x` only if
the first of `vals` names `x` and every one of `vals` names `x`. `ownSaid o` is in `vals`, as
the last, and as the first and only one when nothing was read. So `(ownSaid o).st = some x`,
which needs `o.standing`, `o.myVouch = some x` and `o.right == o.myVouch`, so
`o.right = some x`. Holds, also with an empty list of reads. With no reads and no check,
`vals` is empty, `agree` gives none, and no word is written.

Corner evaluated: one level, rings of none (`width` = 0). `T` checks and gives a word and
reads nobody. After 11 steps it is at `word` with nothing read and `right = some (0, 0)`; its
next step adds `word [] (0,0) 1`. The conjunct holds there.

Both also hold from states that make no sense (a member at the bottom standing at `word`
writes a word on its own vouch): the conclusion does not say `rolls P Y`.

## 4. Empty reasons, and less than the comment

None of the three is true for an empty reason.

**`no_time_bound` is a statement about the numbers in one state.** It does not say `T`
counted between a look and the step, or since the gate read or opened. Run B: move step 7 of
run A to just after the 7th step of `T0` in step 3 (when `T0` has read `T`'s file as 1 and
written nothing). Then all four looks, the word, the gate reads and the opening come after
`T`'s file holds 1 + `D`, and `T` does not count again. Evaluated for `D` = 2 and 9: the
statement holds just the same. So what it refutes is a bound of the form "`T`'s file at the
step is at most `N`, or the number of some look, plus B". It does not by itself refute "`T`
counts at most B times between a recorded look and the step", though run A shows that too.
The comment's own sentence matches the Lean; only the heading "No bound in the count of `T`"
can be read the wider way. It is also one tower and the world's work, where the comment says
"a tower of two levels".

**`G4_again_vouch` and `G4_again_word` are about one step from any state**, so they cannot
say where `stopped`, `prompt` and `right` came from. That they are what this cycle's look
step left is true of reachable states by reading `obsStep` (only the look step writes them,
and every life passes it before `vouch`), but no theorem states it. The heading "until it is
no longer stopped and has looked again" rests on that reading too. With `overlap` the life
may be an earlier one, so "not stopped" is of that life, not of the observer; the comment
says "a life of `Y`", which is right.

**The last conjunct of `G4_again_word` is empty for a coordinator that does not check**:
every coordinator above the rings at the bottom. For those the statement gives `stopped`,
`prompt` and the number, and nothing on what the word rests on. The comment says as much.

Not claimed by either, though the branch gives it: `checks P Y` for a look; that the number
is above the last vouch or word; that everything read for the word names `x` within `FEW`;
for the word of a checking coordinator, that its vouch stands and names `x`.

## The table

| Row | Lean | Difference |
| --- | --- | --- |
| G1 | `G1` | none |
| G2 (chain) | `G2_chain`, `G2_chain_word` | none |
| G2 (past) | `G2_past` | none |
| G2 (one) | `G2_one` | none |
| clock | `clock_up`, `clock_under`, `clock_order`, `top_wrong_disorder` | none |
| no time bound | `no_time_bound` | the row says less: the Lean is one tower (rings of three, `FEW` = 5) and the world's work. See also section 4 |
| tight | `G1_tight_two` | the row says less: the Lean names `T00` and the world's work, and says there is a look of `T00` of that state and every such look has a number exactly `FEW` below `N` |
| G3 | `G3`, `G3_instance`, `G3_beneath_twice` | **the row says more**: "the state put back between them" is not in `G3_beneath_twice`. It is true of any such run by reading the model (after the mark only a write by the environment makes the file hold that state with no mark again), and the Lean comment says it in brackets, but it is not stated. The row says less in one place: the Lean has the two steps in two cycles |
| G4 | `G4_vouch`, `G4_word`, `G4_again_vouch`, `G4_again_word`, `G4_needs_above` | **the row says more**: "whose look of this cycle found that state right" and "its own look of this cycle". The Lean says the life holds `right = some x` in the state the step is taken from; "of this cycle" is by reading (section 4). Also "such a life" for the word can be read to carry the clause about the look to every coordinator; the Lean has it only for one that checks, as the rest of the sentence says |
| G5 | `G5_never`, `G5_own`, `G5_reads` | none. `G5_reads` has no sentence of its own: the last sentence of the row is `G5_own` and `G5_reads` together |
| G6 | `G6_edge` | none (the Lean adds: `T000` in its first and only life, its stopping recorded before the step) |
| the look | `look_sees` | **the row says something different.** By 9.1 a look is always the recorded one, `found`, which is made at the vouch step. `look_sees` is about the look step (from `look` to `wave`), of any life, whether or not a vouch follows. At the vouch step the work file may hold anything. No statement joins a `found Y x m` to a look step of the same cycle at which the file held `x`: that join is by reading `obsStep`. So "found that state right in an earlier look" in G1 to G5 is tied to the work file only through this unstated step |

Every theorem of `Challenge.lean` has a row or a sentence.
