# Statement review 5: `said`, `read_recorded`, `record_grows`, `reader_bound`

Reading only. Nothing was run or built.

Read: `protocol-spec.md`, `Model.lean`, `Claims.lean`, `Challenge.lean`; in
`code-later\tower\src\main.rs` the functions `gate_of_work`, `says` and `world_vouches`; in
`agent.rs` lines 1532 to 1552 around the call. My window on `world_vouches` also showed the
last five lines of the function before it and the two lines after it; nothing is used from
them. Not read: `heads_of_work`, `ring_four`, `first_ring`, `vouch_of`, `world::state_no`, and
whatever sets `gate.wave`. What those do is taken from the spec (2.6, 2.7, section 3, 5.1),
which describes `code\`, not `code-later\`.

Verdict in one line: the three statements say what their comments say, none looks false, and
the argument in the comment of `reader_bound` is sound but is an argument in a comment: no
Lean statement joins a read at an earlier state to `hread` at a later one.

## 1. What each claims

**`said P Y x n`** (`Claims.lean`). The event `word Y x n` if `saysRoll P Y` (the name has
fewer digits than `levels`), the event `found Y x n` otherwise. It picks the event by the same
test by which `saysF` picks the file, so file and event always go together. The comment says
"if `Y` gives words". That is `saysRoll`, not `rolls` (spec 2.5). The two differ only for `T`
in a tower of two levels or more and for names that are not observers; for those no `word`
event is ever recorded and the word file of one that does right never names a state.

**`read_recorded`.** For every tower `P`, every state `s` the model reaches, every name `Y`
(any list of digits, observer or not) with `P.bad Y = false`, and every state `x`: if the file
read as what `Y` says, as it stands in `s`, names `x`, then `said P Y x n` is in `s.log`, where
`n` is the number in that same file. The comment says the same. Three small things:

- It covers only the one file `says` picks. A coordinator of a ring at the bottom has a vouch
  file too; nothing is stated of it. The comment's opening words "a vouch file or a word file"
  could be read as both.
- It gives membership in the record only: not where, not that it is the newest such event, and
  nothing of the write number.
- There is no reader in the statement. It is about the files of a state. "At the moment of a
  read" is the reading of it.

**`record_grows`.** For every tower `P`, any two states `s`, `s'` (reached or not) and any
action `a`: if `next P s a = some s'` then `s'.log = pre ++ s.log` for some `pre`. The first
sentence of the comment says exactly this. The second sentence ("still in the record at every
later moment") is this over many steps. That follows by repeating it, but is not stated: there
is no statement about `run` or about two states of one run.

**`reader_bound`.** For every tower `P`, every reached state `s`, every work `W`, state `x`
and number `N`. Hypothesis `hread`: for every name `Z` in `gateList P W` with
`P.bad Z = false` there is a number `n` (its own for each `Z`) with `N ≤ n + FEW` and
`said P Z x n` in `s.log`. Then for every name `Y` with `Under P W Y` (an observer in a tower
that keeps `W`), `checks P Y = true` (in a ring at the bottom) and `ChainRight P Y` (`Y` and
everyone above it up to and with its head do right; `T` is left out at two levels or more),
there is `m` with `found Y x m` in `s.log` and `N ≤ m + FEW * lagRight (depth P Y)`, that is
`FEW * (d / 2 + 1)`, `d` the digits of `Y` beyond its head. The comment says the same. Its
bracket about a reader is an argument, not part of the statement. "The bound of G2" is the
bound of `G2_chain` for a look only.

## 2. The argument in the comment of `reader_bound`

Sound, on these terms. For `hread` to hold at `s`, a state at or after the reader's last read,
this has to be true for each `Z` of the gate list that does right:

1. The reader read the file `says` picks for `Z` (word file for a coordinator, vouch file for a
   member of a ring at the bottom) as it stood in some state `s_Z`.
2. `s_Z` is a state the model reaches, and `s` is reached from `s_Z` by steps of `next`: one
   run. `Reach P s_Z` and `Reach P s` apart are not enough.
3. What it read named `x`, the same `x` from every such `Z`, with a number `n_Z`,
   `N ≤ n_Z + FEW`.

Then `read_recorded` at `s_Z` puts `said P Z x n_Z` in `s_Z.log`, and `record_grows`, once per
step from `s_Z` to `s`, keeps it in `s.log`.

Checked against the three examples in the brief:

- **The reads are of files as they stood in reached states.** Needed, and it is all that is
  needed of the moments: they can be far apart, in any order, and the file may have been taken
  back since. The reader itself is not in the model, so it must write nothing the model has,
  and each read must see a whole file (spec 1).
- **The observer does right for the whole run.** Yes: `bad` is fixed for a run (spec 6.4). An
  observer wrong for a while is `bad`; `hread` then asks nothing of it, and `ChainRight` leaves
  out everything beneath it.
- **`N` is any number.** Yes. Nothing ties it to a read, to the newest number, or to any clock.

Missing from the Lean, not from the argument: the many-step form of `record_grows`, and a
statement with a hypothesis of the form "the file named `x` with `n` at an earlier state of
this run". The comment cites `read_recorded` only; it needs `record_grows` as well.

## 3. Empty reasons, and what is and is not concluded

- `read_recorded` is empty for a name whose file never names a state: a name that is no
  observer, `T` at two levels or more, any observer before its first vouch or word. Not empty
  otherwise.
- `record_grows` is not empty. It is one step.
- `reader_bound`. An empty gate list makes `hread` hold for nothing, but then `W` has no heads
  and no `Y` is `Under P W Y`. If every observer of the gate list does wrong, `hread` again
  asks nothing, but `ChainRight P Y` needs the head to do right, and the head is in the gate
  list. So whenever the conclusion is about some `Y`, `hread` has said something of `Y`'s head
  and, for `d ≥ 1`, of the head's member above `Y`. Not empty.
- At `levels = 0` with `width ≥ 1` the gate list holds names that are no observers. If one of
  them is not `bad`, `hread` cannot hold and the statement is empty. The program does not allow
  that tower.
- At one and two levels the statement says little beyond `hread`. Every `Y` that checks is in
  the gate list. For a member of the bottom ring the conclusion is `hread` word for word (and
  `ChainRight` asks more than is used: the head too). For the head it adds one thing: its word
  `(x, n)` rests on its own recorded look `(x, n)`. The content is at three levels and more:
  the members of the rings at the bottom, which the reader never read, at `2 * FEW` for
  `d = 2, 3`.

What is concluded: for `Y` checking `W`, under one of its heads, with `ChainRight`: an event
`found Y x m` somewhere in `s.log`, with `N ≤ m + FEW * (d / 2 + 1)`.

What is not concluded:

- Nothing "before" anything. `hread` has lost the moments of the reads, so the look is only in
  the record at `s`. (By the argument of section 2 each look is in fact in the record at the
  read it stands behind; the statement cannot say so.)
- Nothing for an observer with someone doing wrong above it (no counterpart of `G2_past` or
  `G2_one`), nothing for a word (no counterpart of `G2_chain_word`), nothing for `T`.
- Not that the vouch still stands, that `x` is the state of the work file now, that the file
  has no mark, or that `x` was not left and put back since.
- Not that the words are new to the reader (no counterpart of G3).
- The bound is against `N` only. A low or old `N` makes it say nothing about now. It is in
  numbers observers held, not in the count of `T` (`no_time_bound`).

The comment's last sentence names two of these (seen before, mark). It says no more than the
statement.

## 4. `world_vouches` and its caller

The code (`main.rs:446-458`): false below two levels; `number` worked out from the world's
files as loaded, `taken` and `answer`; one read of `says` for each name of
`gate_of_work(levels, work)`, parsed by `vouch_of`; true only if the first names a state,
`first.1 == number`, every one names the same `(x.0, x.1)` as the first with
`x.2 + FEW >= wave`, and then `files.read("agent", "result") == Some(answer)`. The caller
(`agent.rs:1542`): `numbered && crate::world_vouches(c, files, gate.wave, n, &text)`.

**Does a true return meet `hread`?** Yes, with `W` the world's work, `x = (first.0, first.1)`
and `N = wave`, at the state right after the last of the reads, and it asks it of every
observer of the gate list where `hread` asks only those that do right. Comparison by
comparison:

| Code | Lean | Same? |
| --- | --- | --- |
| `name.len() <= levels` picks `roll` | `saysRoll`: digits `< levels` | same (the name counts its `T`) |
| `(x.0, x.1) == (first.0, first.1)` for all | one `x` for every `Z` | same |
| `x.2 + FEW >= wave` | `N ≤ n + P.few` | same, both not strict |
| nothing | no upper limit on `n` | same: a number ahead of `wave` passes in both |

The reads are separate file reads at separate moments, which "at any moments" allows. This
rests on three things I could not check from what I may read: that the model is a model of the
later source (the spec is of `code\`); that `gate_of_work` for that work name is the world's
gate list of spec 2.7; that `vouch_of` gives (step, number, wave). One detail: `x.2 + FEW` is
`u64` arithmetic and can overflow for a number near the top of the range. Only a file of an
observer doing wrong can hold such a number, and `hread` asks nothing of those.

**What `world_vouches` asks that `reader_bound` says nothing about:**

- two levels or more;
- `first.1 == number`: the number of `x` is the number of the world's files, the count and the
  answer as this process read them. The model has no such link for a reader; that an observer's
  look of that number covers this answer rests on `state_no` and on the look, which the model
  takes as given;
- that the observers doing wrong name `x` within `FEW` too;
- that the answer file still equals `answer` after the reads (`==`);
- in the caller, `numbered` first.

**What `reader_bound` would need that `world_vouches` does not ask:** for `hread`, nothing more
in the code. For the conclusion, `ChainRight` of `Y`, which is a fact of the run and not a
test. For anything beyond the conclusion, `world_vouches` leaves out what the work's own gate
has (spec 5.4 to 5.6) and `reader_bound` rightly claims none of it:

- no `used`: the gate asks a number strictly above (`>`) the one last used; here the same four
  words pass on every call;
- no read of the world's work file: no test of the mark, and the step `first.0` is compared
  with nothing but the other three;
- `wave` is not the newest of these four reads. The caller passes `gate.wave`, by spec 5.1 the
  newest number the agent's work read at its own gate, from the agent's towers, earlier in its
  cycle. If that number is old or low, `x.2 + FEW >= wave` passes for old words, and the
  conclusion bounds the looks against that old number only.

Also: the caller goes on under `answered || withdrawn`. On the `withdrawn` side
`world_vouches` need not have been true.

## 5. Is either likely false?

I could not build a run against either. What I tried:

**`read_recorded`.** A file of an observer that does right naming a state with no matching
event. The only writes that name a state are the vouch step (`naming … x o.wave`, with
`found X x o.wave` added in the same step) and the last word step (`naming … x o.wave`, with
`word X x o.wave`). Every other write of these files takes back (`init3`, `init5`, `ahead1`,
`ahead2`, the take-backs of the vouch and word steps) or needs `bad` (`wrongVouch`,
`wrongRoll`). `restartObs` writes no file. With `overlap` an earlier life's naming write adds
its own event. File and event are picked by the same `saysRoll`. `T` at two levels or more and
names that are no observers never have the picked file written. The record never loses an
entry.

**`reader_bound`.**

- The head's word without its own look, at one and two levels: stopped by `ownSaid`, which
  names a state only if the vouch stands and this cycle's look found that very state.
- A word of a coordinator at the bottom with a number above its own vouch's, which would break
  the `FEW * 1` bound for `d ≤ 1`. In a cycle that agrees the life is not stopped and in time
  with `right = some x`, so its vouch step either wrote the vouch at `wave` or left
  `vouchWave ≥ wave`, and `agree` asks `vouchWave ≤ wave`. The numbers are equal.
- A word resting on stale members, at three to five levels: `agree` asks
  `wave ≤ y.num + FEW` of every copy, members and members' members, and each copy was a file
  of a reached state, so `read_recorded` applies to it. That gives `2 * FEW` at `d = 2, 3`
  and `3 * FEW` at `d = 4, 5`, which is `lagRight` exactly.
- `T` doing wrong, so that numbers fall: each comparison used is made at one step between a
  number read and the number held then. Nothing needs the numbers to rise.
- An old record entry with the file since taken back: the conclusion is only membership in the
  record, so it cannot be hurt by that.
- A life started again between its vouch and its word, and two lives side by side: each life
  holds its own `standing`, `right` and `copies`, and a new life begins with none.
- Observers doing wrong off the way down to `Y`; a different `n` for each `Z`; `FEW = 0`;
  `width` 0 and 1; `levels` 0 and 1; the agent's work with two heads. None gave a run.

The one soft spot is not falsity. It is the step from "the reader read the files" to `hread`,
which is sound as argued in section 2 and stated nowhere in Lean.
