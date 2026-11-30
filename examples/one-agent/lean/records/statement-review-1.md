# Statement review 1: the gate theorems as stated in Lean

Fresh reader. Read: `protocol-spec.md`, `lean\OneAgentGate\Model.lean`, `Claims.lean`, `Challenge.lean`, and from `brief.md` only "The fault model" and item 3 of "What I want". `lake build` in `lean\` completes: the three files compile and each of the 22 statements in `Challenge.lean` ends in `sorry`. Whatever I say below about a statement being true or reachable is hand reading of `next`; none of it was run.

## Summary

- No statement looks false of the model as defined. For each of the four existence statements I give a run (part 4).
- Each universal statement says what its comment and its row of section 9 say, with small exceptions listed in part 1. The main one: `G4_again_vouch` and `G4_again_word` say less than their comments.
- Against the brief, the real differences in meaning are these, in my order of weight:
  1. G4 and the three clock statements are stated only with `overlap = false` and with nobody doing wrong from `T` down to `Y`. The brief's G4 has neither condition. Spec 6.2 says the program does let an earlier life run on. With `T` (or any observer above `Y`) doing wrong the conclusion of `G4_vouch` fails (run in part 4), and no statement says what G4 becomes then.
  2. In `G4_vouch` and `G4_word` the `halt` event only supplies a moment and a number. Being stopped does no work in them; the same would be true of any moment at which `Y` held `w`.
  3. G3 is about the files the work reads at its gate. At three levels or more the vouches of the members of the rings at the bottom are not among them, and at four levels no checking observer's file is. Two steps from one state can rest on the same looks (run in part 4). Nothing stated says this or forbids it.
  4. G5: "a state no look finds right" has become "a state for which one named checking observer has no recorded look in the whole run". A state put back to one that was found right earlier is outside `G5_never`. And the state of a `begin` is the state the work read, not what the file holds when the mark is written.
  5. Tightness is stated for one case only (two levels, `T00`, depth 1). For every other bound nothing is stated and nothing says it is not tight.
  6. G2 gives upper bounds only. No statement shows what a wrong observer can cause, except `top_wrong_disorder` (for `T`) and `G6_edge`.
  7. The witness of `G6_edge` can be a run in which the ring of `T00` never looks at all and the state is the start state.

## 1. Each statement in words

Words used below. "Older than" an event means in `rest` (the log is newest first, and in `pre ++ e :: rest` the list `rest` is what was recorded before `e`; I checked every statement uses it that way). A name is a list of digits from the bottom up; `A <:+ Y` says `A` is `Y` or stands above `Y` (Lean's suffix, used the right way round in every place). `Under P W Y`: `Y` is a name of the tower and ends in a head of `W`. `depth P Y` is the length of `Y` less the length of a head (0 at one level, 1 otherwise); under `Under` the subtraction never cuts off.

Where `next` adds each event:

| Event | Step that adds it | Values |
| --- | --- | --- |
| `found X x n` | the vouch step of a life of `X`, only when `checks X`, `right = some x`, not stopped, prompt, `vouchWave < wave`; the same step writes the vouch `(x, n)` | `n` is `wave` as held after this cycle's wave step |
| `word X x n` | the word step after all reads, only when it agrees on `x` (not stopped, prompt) and `rollWave < wave`; the same step writes the word | `n` is `wave` |
| `halt X w` | the look step, when the action's `stopped` is true; for any observer, checking or not | `w` is `wave` as held before this cycle's wave step |
| `opened W Y i` | the last gate step when the gate is open, one for each `Y` of the gate list, whether or not the work goes on | `i` is `inst` of the copy read |
| `spent W Y i` | each read of a new life; and the last gate step when the state read is not `mine`, one for each `Y` | `i` is `inst` of what was read |
| `own W c x` | the second read of the work file, when it holds `cur` with no mark | `c` is `cyc`, `x` is `cur` |
| `number W c x` | the world's read of what it keeps, when it equals `cur.2` | as above |
| `begin W c x N` | the write of the mark (world, agent), or the counter's one write | `x` is `cur`, the state read at the last gate step of the cycle; `N` is `newest` of that step |

So a "look" in every statement is a `found` event: a look that came to right and was also written as a vouch. A look that came to right in a cycle that was stopped, late, or had no higher number than the last vouch is not a `found`. The number of a `found` is taken in the wave step, after the look step of the same cycle. Spec 8.1 and the comment on `Event.found` say both.

**G1.** For every `P` whose `bad` is false on every name (any `levels`, `width`, `few`; `overlap` either way), every reachable `s`, every place where `begin W c x N` stands in the record, and every `Y` with `Under P W Y` and `checks P Y`: there is `m` such that `found Y x m` is older than that `begin` and `N ≤ m + few * (depth Y / 2 + 1)`. Comment: the same. Row G1: the same. The `m` is some look, not the last one, and nothing says `Y` found no other state right in between (spec 10, item 1 says so).

**G2_chain.** As G1 without "nobody does wrong"; instead `ChainRight P Y`: `bad` is false for `Y` and for every name above it that is at least as long as a head. At two levels or more that leaves `T` free; at one level `T` is the head and must be right. Any other names may be bad, in any number. Same conclusion, same bound. Comment: the same. Row "G2 (chain)": the same, except that its "`T` included" is true only at two levels or more (the comment on `ChainRight` says this; the row does not).

**G2_chain_word.** The same with `rolls P Y` in place of `checks P Y` and `word Y x m` in place of `found Y x m`. Comment and row: the same.

**G2_past.** `Y` under `W` and checking. `A` is strictly above `Y` (`A.length < Y.length`), at or below the head, and bad; every other name from the head down to `Y`, `Y` included, is not bad. Then there is `m` with `found Y x m` older than the `begin` and `N ≤ m + few * ((q + 1) / 2 + 1 + (d - q) / 2)`, `d = depth Y`, `q = depth A`, `q < d`. Others off that way may be bad. Comment: the same. Row "G2 (past)": the same formula, but the row says "one observer on the way down to `Y`", and 9.1 defines that way as including `Y`; the Lean excludes `Y`. Wording of the row only.

**G2_one.** `OneWrong P` (any two bad names are equal, so none or one). `Y` under `W`, checking, not bad. Then `found Y x m` older than the `begin` with `N ≤ m + few * L`, `L = 1` if `d ≤ 1` and `(d + 3) / 2` otherwise. Comment and row: the same.

**clock_up.** `overlap = false`; `bad` false for `X` and every name above it up to and with `T`; `s` reachable; one step from `s` to `s'`. Then `waveF X` in `s` is at most `waveF X` in `s'`. Comment and row: the same.

**clock_under.** Same hypotheses, `s` reachable: `waveF X ≤ waveF []`. The same as comment and row.

**clock_order.** Same hypotheses. If `found X y m` stands in the record and `found X x m'` is older, then `m' < m` (strict; any states). The same as comment and row.

**top_wrong_disorder.** In `topWrongTower` (two levels, width 3, `FEW` 5, only `T` bad, no overlap: as the comment says) there is a reachable state whose record has `found [0] y m` and, older, `found [0] x m'`, with `m < m'` and `x ≠ y`. `[0]` is `T0`. The same as comment and row.

**no_time_bound.** For every `D`, in `plainTower` (two levels, width 3, `FEW` 5, nobody bad, no overlap) there is a reachable state whose newest event is `begin Work.first c x N`, with `N + D ≤ waveF []` and every older `found` of any observer and state having `m ≤ N`. Comment: the same for the statement. Its last sentence ("the bounds of G1, G2 and G4 ... cannot be in the count of `T`") is shown by this statement for G1 and G2 at two levels; nothing in it involves a `halt`, so for G4 it is the comment's word. Row: does not say "two levels".

**G1_tight_two.** In `plainTower` there is a reachable state whose newest event is `begin Work.first c x N`, with at least one older `found [0, 0] x m`, and every older `found [0, 0] x m` having `m + 5 = N`. `[0, 0]` is `T00`, depth 1. The same as comment and row. It is tightness of `lagRight 1` only.

**G3.** `s` reachable, `opened W Y i` in the record, `Y` not bad (others may be). Then neither `opened W Y i` nor `spent W Y i` is older. The same as comment and row. `i` is the write number of the file; `Y` only ever appears in these events if it is on the gate list of `W`.

**G3_instance.** For any step at all (no `Reach`) and any `Y` not bad: the vouch file of `Y` is unchanged or its `inst` is one more; the same for its word file. The same as its comment. So a file of a right observer never shows one write number with two contents.

**G4_vouch.** `overlap = false`; `s` reachable; the record has `halt Y w`, then later `begin W c x N`, and between them no `found Y y m` for any `y`, `m`; `Y` under `W`, checking; `bad` false for `Y` and every name above it up to and with `T`. Then `N ≤ w + few * (depth Y / 2 + 1)`. The same as comment and row.

**G4_word.** The same with `rolls P Y` and no `word Y y m` between.

**G4_again_vouch.** For any step from `s` to `s'` with `s'.log = found Y x n :: s.log`: there is a life number `k` such that in `s` the life `k` of `Y` holds `stopped = false`, `prompt = true`, `right = some x`, `wave = n`. The comment says more: that the event is recorded "only by a step of a life of that observer that, in this cycle, ..." holds these. The Lean does not say that life `k` is the one that took the step, that it is at its vouch step, or that it is a life that exists (`k` ranges over all numbers). It is true of the model for the right reason (the stepping life is the witness), but as stated another life holding those four values would satisfy it.

**G4_again_word.** The same shape for `word Y x n`, with `stopped = false`, `prompt = true`, `wave = n`. Same remark. It does not say the word was agreed.

**look_sees.** For any step in which life `k` of `X` goes from `pc = look` to `pc = wave` and then holds `right = some x`: `X` has a work `W` and in `s` the work file of `W` is `x` with no mark. The same as its comment. The link from `right = some x` at the vouch step (G4_again_vouch) back to the look step of the same cycle is not a statement; it is how `obsStep` is written.

**G5_never.** `s` reachable; `Y` under `W`, checking; either `ChainRight P Y`, or `OneWrong P` and `Y` not bad; and the record of `s` holds no `found Y x m` for any `m`. Then it holds no `begin W c x N` for any `c`, `N`. The same as comment and row. It is G2_chain and G2_one read backwards with the bound and the order dropped; it adds nothing to them.

**G5_own.** `s` reachable, `begin W c x N` in the record. If `W` is not the counter, `own W c x` is older; if `W` is the world's work, `number W c x` is older. The cycle number `c` is counted over all lives of `W`, so "same `c`" is the same cycle of the same life. The same as comment and row.

**G5_reads.** For any step: if it adds exactly `own W c x`, the work file of `W` in `s` is `x` with no mark; if it adds exactly `number W c x`, what `W` keeps in `s` equals `x.2`. The same as its comment.

**G6_edge.** In `edgeTower` (three levels, width 3, `FEW` 5, bad exactly `[0]` and `[0, 0]`, that is `T0` and `T00`; no overlap) there is a reachable state whose newest event is `begin Work.first c x N`; some `halt [0, 0, 0] w` is older; life 0 of `[0, 0, 0]` holds `stopped = true`; and each of `[0, 0, 0]`, `[1, 0, 0]`, `[2, 0, 0]` (that is `T000`, `T001`, `T002`, bottom-up, and the conjuncts `checks` and `Under ... Work.first` confirm the reading) is not bad, checks, is under the world's head, and has no `found Y x m` anywhere in the record. The same as comment and row.

The header of `Challenge.lean` says a statement that does not mention `overlap` holds either way. The four existence statements do not mention it but their towers fix `overlap := false`. Spec 6.2 says their runs are runs with it too; that is so (every action in them is by the latest life) but it is not what the Lean states.

## 2. Against what is wanted

**G1 (no fault).** Answered by `G1`. What "a stated number of wave numbers before" has become: `N - m ≤ FEW * (d / 2 + 1)`, where `N` is the highest number among what the work read at its gate in the cycle of the step, and `m` is the number `Y` wrote in the vouch for that look. It is not `T`'s count at the step, not `Y`'s own number at the step, and not a count of anything that passed. `no_time_bound`, the header of `Challenge.lean`, and spec 9.1 and 10 (item 4) say so openly. "Every observer at the bottom of every ring beneath the heads it reads" is every `Y` with `checks`, members and coordinators of the rings at the bottom: all that was asked. "For any number of levels": yes, and any width and `FEW`. Stronger than asked in that it holds with restarts, with `overlap`, and with the work files written by the environment at any step. The bound is a function of `FEW` and of the depth of `Y`, not of the number of levels; for the checking observers the depth is `levels - 2` and `levels - 1` (0 and 1 at one level), table in part 3.

**G2 (one wrong).** Answered by `G2_one` ("as asked"), refined by `G2_chain`, `G2_chain_word` and `G2_past`, which allow any number of wrong observers off the way down to `Y` and so are stronger than asked. "The same": the same conclusion, with a bound that is larger than G1's only at odd depth 3 or more (three times `FEW` against two for the bottom members of a four-level tower, and by `G2_past` only when the wrong one is at odd depth above `Y`). Said openly in the comments and rows. "Wherever the wrong one is": covered, `T` too. "Say exactly what the wrong one can and cannot cause": the statements give only what it cannot cause. No statement shows a run in which a wrong observer stretches the bound to `lagPast` or `lagOne`, so these are upper bounds not said to be tight. "If `T` doing wrong is different, say how": the G2 bounds are the same with `T` wrong; the three clock statements need `T` right, `top_wrong_disorder` shows the order failing, and G4 is not claimed with `T` wrong (below). No sentence in the three files draws these together as the answer to the question.

**G3.** Answered by `G3` with `G3_instance`. "The same instance" has become: the same write number of the same file among those the work reads at its gate. Stronger than asked in one way: it also excludes opening on a write the work had counted as used. Different in one way that neither comment nor row says: at three levels or more the gate list holds no member of a ring at the bottom (spec 2.7; section 12, item 2), and at four levels no checking observer at all, so G3 says nothing about the instance of a vouch on which the words it opens on rest. See the run in part 4.

**G4.** Answered by `G4_vouch`, `G4_word`, `G4_again_vouch`, `G4_again_word`, `look_sees`. Differences:
- Added hypothesis `overlap = false`. Openly said (comment, row, spec 6.2). But spec 6.2 also says the program lets an earlier life go on for its first steps and one cycle, so under "no fault, every process does what the source says" G4 is stated for less than was asked.
- Added hypothesis that nobody from `T` down to `Y` does wrong. Openly said. The brief asks for "an observer that is not doing wrong" under the one-fault case, where the wrong one may be above it. For that case there is no G4 statement, and the conclusion of `G4_vouch` fails there (part 4). What still holds there follows from G2 alone: a step in the gap needs a look of `Y` from before the stop, within the bound of that look's own number.
- "Stopped" has become: the look step of one cycle came out with `stopped = true`, which the environment may choose for any observer in any cycle (spec 4.4 and 10, item 3 say so). The statement does not ask that `Y` stays stopped.
- "At most a stated number of wave numbers later" has become `N ≤ w + FEW * (d / 2 + 1)`: the newest number at the gate of the step against the number `Y` held when its stopped cycle began. Not a bound on when the step is taken, in `T`'s count or otherwise, and not on how many steps are taken.
- "None after that until it is no longer stopped and has looked again" has become: none with a higher `N` until `Y`'s next `found` (or `word`). By `G4_again_*` such an event needs a cycle that is not stopped, so the Lean covers at least the stretch asked for.
- The theorem does not use the stopping: see part 3.

**G5.** Answered by `G5_never`, `G5_own`, `G5_reads`. Differences:
- "Changed behind the observers' backs" is not in the statement. It speaks of any state `x`.
- "A state no look finds right" has become: a state for which one checking observer `Y` (right, with a right way down to it or at most one wrong in all) has no `found` in the whole record so far. Easier to meet than "no look", so stronger there. But a state that was found right at some earlier time and is put back later is outside `G5_never`; for it only the bound of G1 or G2 speaks, in numbers. The row of section 9 has the Lean's wording; nothing says openly that this is a narrower reading of the brief.
- "No step is taken from the changed state": the `x` of a `begin` is the state the work read at its gate and read again, not what the file holds when the mark is written. A change that lands between the second read and the mark is written over by the mark and no statement notices it. The counter reads nothing again (spec 5.7 says so; `G5_own` leaves it out openly).
- A change of what the work keeps that leaves the work file alone is met only by the world's read of what it keeps (`number`); the agent's work makes no such read (spec 5.7 says so).
- A state is a pair (step, number); two contents with one number are one (spec 10, item 7, openly).

**G6.** Answered by `G6_edge`, as asked: head and its member wrong, one observer beneath stopped, a step from a state none of the three members found right. "The same with only one of the two doing wrong is covered by G2": yes, by `G2_past` and `G2_one` in general (bound two times `FEW` for those members); there is no separate statement for this tower. See part 3 on how little the witness needs.

**The fault model.**
1. No fault: `G1`, and G3, G4, G5 and the clock statements, which do not need `bad` to be false everywhere. Pace: any interleaving, and every test of a time free. The exception is `overlap = false` in G4 and the clock.
2. One wrong: `G2_one`, `G3`, `G5_never`; G4 only if the wrong one is not `Y` or above it. The wrong observer's three files hold anything at any step; its flags and sign of life are covered by `stopped`, `above` and restarts being free for everyone. It is wrong for the whole run and takes no steps, so an observer that is right for a while has no looks recorded and is left out of every claim (spec 6.4 and 11, item 14, openly).
3. Two wrong: `G6_edge` only.

**Asked for and not covered by any statement.**
- Tightness of any bound but `lagRight 1` at two levels, or a statement that the others are not known tight.
- What a wrong observer can cause (only upper bounds).
- G4 with an earlier life running on; G4 with a wrong observer above `Y`, `T` included.
- G5 for a state put back to one found right before, other than through the bounds of G1 and G2.
- That a new step needs a new look from each checking observer (true at two levels through G3; not so at three or more).

## 3. Vacuity and traps

**The three bounds, in multiples of `FEW`.**

| depth `d` | 0 | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- | --- |
| `lagRight d` | 1 | 1 | 2 | 2 | 3 | 3 |
| `lagOne d` | 1 | 1 | 2 | 3 | 3 | 4 |

`lagPast d q`, for `q < d`:

| `d` \ `q` | 0 | 1 | 2 | 3 | 4 |
| --- | --- | --- | --- | --- | --- |
| 1 | 1 | | | | |
| 2 | 2 | 2 | | | |
| 3 | 2 | 3 | 2 | | |
| 4 | 3 | 3 | 3 | 3 | |
| 5 | 3 | 4 | 3 | 4 | 3 |

At depth 0 `G2_past` has no case (nobody is strictly above the head and at or below it). `lagOne d` is the largest of `lagRight d` and the `lagPast d q`; `lagPast` is above `lagRight` only when `d` and `q` are both odd.

| Levels | Head | Read at the gate | Checking observers, depth | No fault | One wrong |
| --- | --- | --- | --- | --- | --- |
| 1 | `T` | `T`'s word, its members' vouches | `T` (0), `T0`.. (1) | 1, 1 | 1, 1 |
| 2 | `T0` | `T0`'s word, `T00`..'s vouches | `T0` (0), `T00`.. (1) | 1, 1 | 1, 1 |
| 3 | `T0` | words of `T0` and `T00`.. | `T00`.. (1), `T000`.. (2) | 1, 2 | 1, 2 |
| 4 | `T0` | words of `T0` and `T00`.. | `T000`.. (2), `T0000`.. (3) | 2, 2 | 2, 3 |

With `FEW` = 5 that is 5, 10 or 15 wave numbers. In towers of one to four levels one wrong observer changes a bound in one place only: the members of the bottom rings of a four-level tower, when the wrong one is the head's member above them (`lagPast 3 1 = 3`).

**Checked and found in order.** `rest` and `pre` in every statement; `<:+` in `Under`, `ChainRight`, `AboveRight`, `G2_past`; the bottom-up names in `G6_edge`, `G1_tight_two`, `top_wrong_disorder` and `edgeTower`; each example uses the tower its comment names; the subtraction in `depth` and in `lagPast` under the hypotheses given; `wave - 1` at nought follows spec 4.6. Every one of the eight events is added by some step, at the step section 8.1 names. `opened` and `spent` are never both added for one read in one step (a state that is not `mine` raises `used` to the numbers read, so the gate cannot open). The gate cannot open on fewer comparisons than the gate list has entries: `used` and `copies` both have its length at the deciding step.

**Traps and weak places.**
1. `G4_vouch`, `G4_word`: the `halt` event is used only as a moment at which `Y` held `w`. The same conclusion would hold if `halt` were recorded in cycles that are not stopped. What ties stopping to it is `G4_again_*` (a stopped cycle records no look) and the hypothesis "no look between", not the theorem itself. The comment reads as if stopping were the cause.
2. `G4_again_vouch`, `G4_again_word`: the life `k` is not tied to the step (part 1).
3. `G4_again_*`, `look_sees`, `G3_instance`, `G5_reads` are true by how the record and the write numbers are kept. They are needed, to say what the record means, but they are statements about the bookkeeping.
4. `G5_never` is a corollary of `G2_chain` and `G2_one`.
5. `G6_edge`: the conclusion "none of the three ever found `x` right" is met by a run in which `T001` and `T002` never take a step and `T000` takes six, and `x` is the start state (part 4). The clauses about `T000` being stopped add nothing to the difficulty: the same run without them exists. Life 0 of `T000` is not said to be its latest life.
6. Non-emptiness of the universal statements (that a `begin` can be reached at all) is shown by a statement only for the two-level tower with no fault and for `edgeTower`. I believe a step is reachable with no fault at one, three and four levels, but no statement says it.
7. `G1_tight_two` shows the bound met for `T00` only, with width 3 and `FEW` 5.
8. `Params` puts no lower limit on `levels`, `width` or `few`, and `bad` may be true of names that are not observers. At `levels = 0` the gate list holds three names that are not observers; with nobody bad their files stay empty and the gate never opens. I found nothing false there, only cases the specification does not speak of (it gives 1 to 4 levels).
9. `OneWrong` and "nobody does wrong" range over all names, not only names of the tower. Harmless.
10. In G1 and G2 the number `m` is taken after the look step of its cycle, and `prompt` is free, so the look may be older than its number suggests. In the comments "in a cycle in which `Y` held `m`" is exact; "a look no more than so many wave numbers before" in the brief is not what is stated.

## 4. The model against the specification

I read each definition against the item it names. I found the model to do what sections 2 to 8 say in every condition, comparison and number written, and in the order of the steps of `obsStep` (look; wave; write; read-back; vouch ahead; word ahead; vouch; word reads; word) and of `workStep` (reads of a new life; start of a cycle; gate reads; letting go, own state, fresh and open in one step; second read; what it keeps; mark; store; new state). The differences, all small:

1. Spec 4.2 counts the two writes of a new life as steps "if there is one"; `init3` and `init5` are steps also when nothing is written. The same for the two steps of 4.6, the vouch step and the last word step when they write nothing. These are steps that change no file.
2. Spec 5.8 has the counter write "(s + 1, the value of s + 1)"; `WPc.count` writes `(s + 1, c)` for any `c`. Section 10, item 8 covers it ("the state a step leads to is any").
3. `go` is asked twice for the world and the agent (at the deciding gate step and at the mark) and twice for the counter. Spec 5.8 lets the work stop "here in any way"; no difference in what can happen.
4. `gateList` builds a head's members from `width` directly and not through `members`; they differ only at `levels = 0`.
5. `Action.wrongWave`, `wrongVouch`, `wrongRoll` ask only `bad X`, not that `X` is a name of the tower.
6. At the start `wrote` is nothing for each work; spec 5.2 lets a new life hold any. `restartWork` gives the rest.

`Action` lets the environment do what section 6 says and no more: restart any right observer but `T`; restart a work with any `wrote`; write a work file or what a work keeps with any value; write any value into the three files of a bad name. A bad observer takes no step and cannot be restarted.

**Does any statement look false?** No. I tried, by hand: the gate deciding on short lists; a state not `mine` together with an open gate; letting go lowering `used` under a write already opened on (it cannot, because the copy read in the cycle is itself among the numbers `top` is taken from); a coordinator's word whose number differs from its own vouch's (it cannot: after the step of 4.6 and the vouch step, in a cycle that is not stopped and is prompt, `vouchWave = wave`); earlier lives with `overlap` in G1 to G3; a restart between the wave step and its write for the clock; `T` wrong for G2. None gave a contradicting run.

**Runs for the existence statements** (each action is a step of `next`; "cycle" of an observer means its steps from the look to the end of the word).

`top_wrong_disorder`: (1) `wrongWave [] 5`. (2) `T0` takes its five first steps, then a cycle with the look right, not stopped, prompt, `above`: it takes 5, writes it, and its vouch step records `found [0] (0,0) 5`; its word reads find nothing and it writes no word. (3) `setWork Work.first ((1,7), no mark)`. (4) `wrongWave [] 3`. (5) `T0`, a second cycle, look right: it reads 3, lower than 5, takes it; the step of 4.6 takes its vouch back with number 2; the vouch step records `found [0] (1,7) 3`.

`no_time_bound`: (1) the world's work takes its four first reads and one whole cycle on empty files (`mine` becomes `(0,0)`, `used` all 0). (2) `T` counts to 1; `T0` takes 1; `T00`, `T01`, `T02` take 1 and vouch `((0,0), 1)`; `T0` vouches and gives the word `((0,0), 1)`. (3) The work reads its gate and opens, `N = 1`. (4) `T` takes `D` more cycles. (5) The work reads its file again, reads what it keeps, writes the mark: `begin` is the newest event, `T`'s file is `1 + D`, every `found` has number 1.

`G1_tight_two`: as above through the work's first cycle; `T` counts to 1, `T0` takes 1, `T00` takes 1 and vouches `((0,0), 1)` and takes no further step; `T` counts to 6; `T0` takes 6; `T01`, `T02` take 6 and vouch; `T0` vouches at 6 and agrees (6 ≤ 1 + 5) and writes the word `((0,0), 6)`; the work opens with `N = 6` (6 ≤ 1 + 5 for `T00`'s vouch) and begins.

`G6_edge`: (1) the world's work takes its four first reads and one cycle on empty files. (2) `T000` takes its five first steps and a look step with `stopped`: `halt [0,0,0] 0`. (3) `wrongWave [0] 1`. (4) `T01` takes 1 from `T0`'s file; its members take 1 and vouch `((0,0), 1)`; `T01` vouches and gives the word `((0,0), 1)`. The same for `T02`. (5) `wrongRoll [0]` and `wrongRoll [0,0]` each with `((0,0), 1)`. (6) The work reads its gate, opens, reads its file and what it keeps, writes the mark. `T001` and `T002` never step.

**A run showing the hypothesis of G4 about those above `Y` is needed** (two levels, only `T` wrong, no overlap; `Y` is `T00`). (1) The world's work takes its first reads and one cycle on empty files. (2) `wrongWave [] 100`; `T0` and its members take 100 and vouch `((0,0), 100)`; `T0` gives its word. (3) The work reads its four gate files and does not yet decide. (4) `wrongWave [] 3`; `T0` takes 3 and writes it. (5) `T00` begins a cycle stopped (`halt [0,0] 100`), takes 3 because it is lower, takes its vouch back; it begins another cycle stopped: `halt [0,0] 3`. (6) The work decides on what it read: open, `N = 100`; it reads its file again, reads what it keeps, writes the mark. Between `halt [0,0] 3` and the `begin` there is no look of `T00`, and 100 is above 3 + 5. This does not contradict `G4_vouch`, which excludes it; it shows G4 as the brief words it is not true with `T` wrong.

**A run showing what G3 and G1 leave open at three levels** (no fault, width 3, `FEW` 5, the world's work; `x` is `(0,0)`). (1) The work takes its first reads and one cycle on empty files. (2) `T` counts to 1 and all take 1; `T000`.. `T022` vouch `(x, 1)`; `T00`, `T01`, `T02` vouch and give the word `(x, 1)`; `T0` gives the word `(x, 1)`. (3) The work opens (`N = 1`), begins a step from `x` and ends it. (4) `setWork` puts `x` back with no mark and `setContent` puts 0 back. (5) `T` counts to 2; `T0`, `T00`, `T01`, `T02` take 2; the three look again, vouch `(x, 2)` and agree on their members' vouches `(x, 1)`, which are still the first writes; all four give the word `(x, 2)`. (6) The work reads the gate, finds a state that is not `mine`, counts the four words as used. (7) `T` counts to 3 and step 5 repeats with 3. (8) The work opens on the four words `(x, 3)`, each a write it has not seen, and begins a second step from `x`, `N = 3`. Both steps rest on the one look each member of the bottom rings ever made. G1 holds (3 ≤ 1 + 10) and G3 holds. At four levels the same run needs no second look from any checking observer, because neither `T0` nor its members check and the words of the checking coordinators can stand unchanged. At two levels it cannot happen: every checking observer's own file is read at the gate. I traced this run by hand only.
