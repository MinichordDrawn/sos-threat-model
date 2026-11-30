# Statement review 4: `looked_sees` and `found_after_looked`

Read: `protocol-spec.md` (4.3, 4.7, 8.1, 9, and 6.2 for `overlap`), `Model.lean`, `Claims.lean`,
`Challenge.lean`. Nothing else in the project was read. No proof was written; what follows is
by reading the definitions case by case, and by evaluating random runs of the model.

Result: I found no fault in either statement. Both are true as far as I can tell, and adding
`Event.looked` changes the truth of none of the seven other statements asked about. Four small
points of wording are at the end.

## 1. What each claims

**`looked_sees`.** For any tower `P`, any state `s` (reachable or not) and any action with
`next P s a = some s'`: if the record after is `pre ++` the record before, and `looked X x` is
in `pre`, then

- the action is `Action.obs X k v st pr ab` for some `k`, `v`, `st`, `pr`, `ab`, and life `k`
  of `X` is at `OPc.look` in `s`; and
- there is a `W` with `workOf P X = some W` and `s.workF W = { st := x, marked := false }`
  (the file as it stands before the step; the look step does not write it).

**`found_after_looked`.** For any tower `P` and any reachable `s`: wherever `found Y x n`
stands in the record, `looked Y x` is among the events older than it.

**Against the doc-comments and the row "the look step".**

- `looked_sees`: the doc-comment and the first sentence of the row say the same as the Lean.
  The Lean says a little more than the row in one place (it names the action and the life's
  place, `pc = look`) and a little less than both in another: "the work `X` checks" is
  `workOf P X` in the Lean, the work `X` has beneath it or checks. That `X` is an observer
  that checks (`checks P X = true`) is true at every step that adds the event, but it is not
  in the conclusion. Neither is `v = Verdict.right`.
- `found_after_looked`: the doc-comment says the same as the Lean. The row says "comes after
  such a look step", where "such" is a step at which the work file holds the state with no
  mark. That is the two statements put together, and the join between them (every event in
  the record of a reachable state was added by a step taken from a reachable state) is by
  reading: the record starts empty and only steps add to it. It is not a statement.
- Both the doc-comment and the row say that "the same cycle of the same life" is not stated.
  That is right: the Lean lets the earlier `looked Y x` be any older one, of any life.
- The row does not say "for any tower, with or without `overlap`, whoever does wrong". The
  Lean has all of that. The header of `Challenge.lean` covers it in general.

**The row for `looked` in 8.1** ("X's look step comes to right with (s, h) (4.3), whether or
not a vouch follows") matches the step. The `OPc.look` branch adds `looked X x` exactly when
the `right` it computes is `some x`: `X` checks, the verdict is `right`, `workOf P X` is
`some W`, the file of `W` has no mark, and `x` is its state. The vouch step is not consulted.
"Comes to right" has to be read as the field `right` being set, as 4.3 has it: a verdict
`Verdict.right` on a marked file sets `right` to nothing and adds no event.

## 2. `looked_sees`: true of every step, from any state, for any `P`

Yes. `pre` is fixed by `hp` (cancel the record before on the right), so it is exactly what the
step adds. What each branch of `next` adds:

| Branch | Adds |
| --- | --- |
| observer, `init1` to `init5`, `wave`, `waveWrite`, `waveBack`, `ahead1`, `ahead2` | nothing |
| observer, `look` | `looked X x` if `right = some x`, and beneath it (older) `halt X w` if `stopped` |
| observer, `vouch` | `found` or nothing |
| observer, `word` | `word` or nothing |
| work, `fresh` | one `spent` |
| work, `gate` (all read) | `opened` and `spent` only |
| work, `reread`, `content` | `own`, `number`, or nothing |
| work, `mark`, `count` | `begin` or nothing |
| work, `idle`, `gate` (a read), `store`, `finish` | nothing |
| both restarts, `setWork`, `setContent`, the three wrong writes | nothing |

So only the `OPc.look` branch of `obsStep` adds a `looked`, at most one a step, and the only
other thing that step can add is `halt X (wave)`. There `pre` is one of `[]`, `[halt]`,
`[looked X x]`, `[looked X x, halt X w]`, so a `looked X' x'` in `pre` has `X' = X` and
`x' = x`.

The conclusion holds there:

- The action and the place: the action is `Action.obs X k v st pr ab` with the very arguments
  of the step, and the branch is the one for `(s.obs X k).pc = OPc.look`.
- The work file: `right = some x` needs `workOf P X = some W`, `(s.workF W).marked = false`
  and `x = (s.workF W).st`, which is `s.workF W = { st := x, marked := false }`.

No reachability is used anywhere, so it holds from any state.

## 3. `found_after_looked`: I could not break it

Why it holds. In every reachable state, for every name `Y`, life `k` and state `x`: if
`(s.obs Y k).right = some x` then `looked Y x` is in the record.

- At the start `right` is nothing in every slot, also for lives not yet begun and for names
  that are not observers.
- Only two things write `right`: the look step, which adds `looked Y x` in the same step
  whenever it sets `some x`; and a restart, which writes `Obs.born` (nothing) into the next
  life's slot only.
- No step removes anything from the record or reads it.

`found Y x n` is added only by the vouch step of a life holding `right = some x`, as the one
newest event of that step. So for any place a `found` stands in the record, what is older
than it is the whole record of the state that vouch step was taken in, and `looked Y x` is in
it.

What I tried, none of which gives a run:

- A new life: it is born with `right` nothing, the five steps of a new life do not touch
  `right`, and it comes to `vouch` only through `look`.
- A restart at any moment of the old life, also between its look and its vouch: the restart
  writes the new slot only. Without `overlap` the old life never steps again. With it the
  old life can vouch later, and its own `looked` is already older.
- An earlier life beside a later one: the later life looks at another state `y` in between,
  so the newest `looked Y _` before `found Y x n` names `y`. The statement still holds,
  because the older life's `looked Y x` is older still.
- The same `found Y x n` recorded twice (two lives): each place has its own `rest`.
- The initial state, an observer that does not check (its look sets nothing, its vouch step
  adds nothing), `T` (never started again, same path), a name that is not an observer, an
  observer doing wrong (it takes no step, and its files are not `right`).
- A marked file with verdict `right`: `right` is nothing, no `looked`, no `found`.
- A look that is `stopped`: `looked` and `halt` are added, and no `found` follows.
- `setWork` between the look and the vouch: `found Y x n` is then recorded while the file
  holds something else. The statement allows that.
- Towers of nought and one level, rings of one.

Evaluated (random runs from `init`, each step checked against both statements): towers of
one level and width 2 (with and without `overlap`), two levels and width 2 with `FEW` = 2
(without `overlap`; with it; with it and `T` wrong; with it and `T0` wrong), three levels
and width 1 with `overlap`, nought levels with `overlap`. 46,250 steps taken, 1,985 `looked`
events (163 with a `halt` in the same step), 667 `found` events (53 by an earlier life).
No step failed `looked_sees`, no `found` lacked an older `looked`, and no step failed to keep
the old record as the tail of the new.

For `looked_sees` from states the model does not reach, I also ran 20,607 steps from 80
made-up states (any `pc`, any `right`, a record that does not fit): 786 `looked` events, none
failing. `found_after_looked` failed 29 times in those runs, as it should: it needs `Reach`.

Files: `(a scratch folder)\r4\Runs.lean`
and `(a scratch folder)\r4\Any.lean`.

## 4. The other statements

No step reads the record, and the look step adds no `found`, `word`, `own`, `number`, `begin`,
`opened` or `spent`. I checked only whether the new event changes each statement, not each
statement's truth afresh.

| Statement | Changed by `looked`? |
| --- | --- |
| `G4_again_vouch` | No. It asks for `found` in what a step adds; the look step still adds none. |
| `G4_again_word` | No. The same, for `word`. |
| `G5_reads` | No. Its premise is that the whole new record is `own .. :: s.log` (or `number .. :: s.log`). The look step gives `s.log`, `halt :: s.log`, `looked :: s.log` or `looked :: halt :: s.log`, never those. |
| `no_time_bound` | No. The step that begins still adds `begin` alone, so `s.log = begin .. :: s0.log` is as before. The `looked` events are inside `s0.log`, and the condition on `s0.log` speaks of `found` only. |
| `G6_edge` | No. `rest` is chosen by the statement, and the `looked` events lie in it. The conditions speak of `begin` at the head, `halt` in `rest`, and no `found`. |
| `G4_needs_above` | No. `mid` and `rest` are chosen. The look step that adds `halt [0,0] w` can now add a `looked` above it, which falls in `mid`; `mid` is barred only from holding `found`. |
| `G4_vouch` | No. It is over every way of cutting the record at a `begin` and an older `halt`. The new events add no `begin`, `halt` or `found` and change no order among them, so the cases are the same, each with a `mid` that may hold `looked` events the premise and the conclusion do not mention. |

## 5. Small points

1. Header of `Challenge.lean`: "`Event.looked Y x` is the look step itself" is loose. It is
   a look step that came to right. A look step that waits or finds wrong, or of an observer
   that does not check, leaves no `looked`.
2. `looked_sees` could also conclude `checks P X = true` (and `v = Verdict.right`). Both hold
   wherever the event is added. As it stands "the work `X` checks" in the doc-comment is
   `workOf P X` in the Lean.
3. The row "the look step" joins the two statements with "such a look step". The join is by
   reading (section 1 above).
4. `looked` carries no life and no number, so with `overlap` "the look step of the same
   cycle" cannot be picked out of the record: in the runs with `overlap`, 37 of 449 `found`
   events had a newest older `looked` of that observer naming another state. Without
   `overlap` the newest older `looked Y _` is always `looked Y x` (by reading: between a
   life's look and its vouch no other life of `Y` steps; 0 of 218 in the runs). That would be
   a stronger statement for towers without `overlap`. It is not needed for what is claimed.
