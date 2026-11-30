/-
Proofs of the statements in `Challenge.lean`. Nothing outside this project is imported.

This file is written by `tools/make_solution.py` from `Challenge.lean`: every statement
is copied as it stands there, and its proof puts together the lemmas of `Proofs/`.

  Proofs/Basic.lean    a step of an observer or of a work, written out as what it changes
  Proofs/Tools.lean    every action; lists; the record; `Good`, what a word stands for
  Proofs/Local.lean    what one step keeps true of what one process holds
  Proofs/InvA.lean     the invariant behind G1, G2 and G5
  Proofs/Descent.lean  from a good word down to the looks it rests on; the bounds
  Proofs/OneStep.lean  the statements about one step
  Proofs/Own.lean      a look comes after a look step; the work's second reads
  Proofs/Once.lean     G3
  Proofs/Clock.lean    the wave as a clock, and what was recorded before a stopping
  Proofs/Runs.lean     the runs that are shown to exist
  Proofs/RunsMore.lean the runs added in the last pass: the verifier's six, and one more
  Proofs/Reader.lean   the extra: a second reader of a gate list
-/
import OneAgentGate.Proofs.Reader
import OneAgentGate.Proofs.Once
import OneAgentGate.Proofs.Clock
import OneAgentGate.Proofs.Runs
import OneAgentGate.Proofs.RunsMore

set_option linter.unusedVariables false
set_option linter.unusedSimpArgs false

namespace OneAgent

variable (P : Params)

/-! ### G1. The gate, with no fault -/

/-- G1. No observer does wrong. When a work process begins a step from a state `x`, with
`N` the newest wave number among what it read at its gate, then every observer `Y` that
checks that work (every observer of every ring at the bottom of its towers) found `x`
right in an earlier look, made in a cycle in which `Y` held a wave number `m` with
`N ≤ m + FEW * (d / 2 + 1)`, where `d` is how many levels `Y` is below its head. -/
theorem G1 (hno : ∀ X, P.bad X = false) {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  exact chain_found P h hl hY hc (fun A _ _ => hno A)

/-! ### G2. The gate, with observers doing wrong -/

/-- G2, first part. The same as G1 for every observer `Y` that does not do wrong and has no
observer doing wrong on the way down to it from its head, whoever else does wrong and
however many: observers elsewhere in the tower, in other towers, and `T`. -/
theorem G2_chain {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  exact chain_found P h hl hY hc hr

/-- G2, the same for a coordinator's word: every coordinator `Y` in the work's towers that
does not do wrong and has no observer doing wrong on the way down to it from its head
wrote a word for `x` earlier, with a number within the same bound. -/
theorem G2_chain_word {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : rolls P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.word Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  exact chain_word P h hl hY hc hr

/-- G2, second part. One observer `A` on the way down to `Y` from its head does wrong (the
head itself, or a coordinator between), and no other on that way does. Then the same holds
for `Y` with the bound `FEW * lagPast d q`, where `d` and `q` are how many levels `Y` and
`A` are below the head. -/
theorem G2_past {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true)
    {A : Name} (hA : A <:+ Y) (hAh : headLen P ≤ A.length) (hAY : A.length < Y.length)
    (hbad : P.bad A = true)
    (hrest : ∀ B : Name, B <:+ Y → headLen P ≤ B.length → B ≠ A → P.bad B = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagPast (depth P Y) (depth P A) := by
  exact past_found P h hl hY hc hA hAh hAY hrest

/-- G2, as asked. At most one observer does wrong, wherever in the tower it is. Then the
same holds for every checking observer `Y` that is not the one doing wrong, with the bound
`FEW * lagOne d`. -/
theorem G2_one (hone : OneWrong P) {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hg : P.bad Y = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagOne (depth P Y) := by
  exact one_found P hone h hl hY hc hg

/-! ### An extra: a second reader of a gate list -/

/-- What is read of an observer that does right has been recorded. If the file that is read
as what `Y` says (its word file if `Y` coordinates a ring, its vouch file if not: spec 2.8)
names `x` in a state the model reaches, the record of that state holds `Y`'s word for `x`
with that number, or `Y`'s look of `x` with that number. -/
theorem read_recorded {s : State} (h : Reach P s) {Y : Name} (hg : P.bad Y = false) {x : St}
    (hx : (saysF P s Y).st = some x) : said P Y x (saysF P s Y).num ∈ s.log := by
  exact read_recorded_reach P h hg hx

/-- A step only adds to the record: what was recorded stays, in its order, behind what the
step adds. So what `read_recorded` gives at the moment of a read is still in the record at
every later moment. -/
theorem record_grows {s s' : State} {a : Action} (hs : next P s a = some s') :
    ∃ pre, s'.log = pre ++ s.log := by
  exact record_grows_step P hs

/-- The bound of G2 for any reader of a gate list, the work or another. Suppose that for
every observer `Z` of the gate list of `W` that does right, the record holds that `Z` said
`x` with some number no more than `FEW` behind `N`. (By `read_recorded` and `record_grows`
that is so, at the moment of its last read and after, for a reader that has read such a vouch
or word from each of their files, each as it stood at some moment of the run, and compares
each number with any `N` of its choosing. That argument is in words; the statement is about
the record of one state.) Then every observer `Y` that checks `W`,
does right and has nobody doing wrong on the way down to it found `x` right in a look with a
number `m`, `N ≤ m + FEW * (d / 2 + 1)`; that look is in the record of `s`. This says
nothing of whether the reader has seen those words before, nothing of a mark on the work
file, and nothing of an observer with someone doing wrong above it. -/
theorem reader_bound {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  exact reader_bound_reach P h hread hY hc hr

/-- A reader that reads a gate list one file at a time, at moments of its own, as
`vouched_number` does for `world_seen` and `world_vouches`. Suppose that for every observer
`Z` of the gate list of `W` there is a state `t` of the run, with `s` reached from `t` by
the steps `as`, in which the file read as what `Z` says names `x` with a number no more than
`FEW` behind `N`. Then in `s`, after the last of those reads or at it, the record holds for
every such `Z` that does right its word (or look) of `x` with such a number; and every
observer `Y` that checks `W`, does right and has nobody doing wrong on the way down to it
found `x` right in a look with a number `m`, `N ≤ m + FEW * (d / 2 + 1)`. Nothing is said of
whether the reader read those words before, of a mark on the work file, or of an observer
with someone doing wrong above it. -/
theorem reader_reads {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → ∃ (t : State) (as : List Action), Reach P t
      ∧ run P t as = some s ∧ (saysF P t Z).st = some x ∧ N ≤ (saysF P t Z).num + P.few) :
    (∀ Z, Z ∈ gateList P W → P.bad Z = false → ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
      ∧ ∀ Y, Under P W Y → checks P Y = true → ChainRight P Y →
          ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  exact reader_reads_reach P h hread

/-! ### What the wave numbers are worth -/

/-- While `X` and every observer above it, up to and with `T`, do not do wrong, and no
earlier life of an observer goes on beside its latest, the number in `X`'s wave file never
goes down. -/
theorem clock_up (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s s' : State}
    (h : Reach P s)
    {a : Action} (hs : next P s a = some s') : s.waveF X ≤ s'.waveF X := by
  exact clock_up_reach P hov hX h hs

/-- And it is never above the number in `T`'s wave file. -/
theorem clock_under (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s) :
    s.waveF X ≤ s.waveF [] := by
  exact clock_under_reach P hov hX h

/-- And the numbers of `X`'s looks are in the order of the looks: a later look that it
vouched on has a higher number than every earlier one. -/
theorem clock_order (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s)
    {pre rest : List Event} {y : St} {m : Nat}
    (hl : s.log = pre ++ Event.found X y m :: rest) {x : St} {m' : Nat}
    (hm : Event.found X x m' ∈ rest) : m' < m := by
  exact clock_order_reach P hov hX h hl hm

/-- With `T` doing wrong this fails. In a tower of two levels in which only `T` does wrong,
there is a run in which `T0`, which does not do wrong, finds one state right holding a
wave number and later another state right holding a lower one. -/
theorem top_wrong_disorder :
    ∃ s, Reach topWrongTower s ∧ ∃ (pre rest : List Event) (x y : St) (m m' : Nat),
      s.log = pre ++ Event.found [0] y m :: rest ∧ Event.found [0] x m' ∈ rest
        ∧ m < m' ∧ x ≠ y := by
  exact top_run

/-- No bound in the count of `T`. With no fault, in a tower of two levels: for every `D`
there is a run in which the step that begins a step of the work is taken in a state `s0` in
which `T`'s wave file is already `D` or more above `N`, the newest number read at the gate,
and no look recorded has a number above `N`. The processes run at any pace, so the bounds
of G1 and G2 are in the numbers the processes hold, and cannot be in the count of `T`. -/
theorem no_time_bound (D : Nat) :
    ∃ (s0 s : State) (a : Action), Reach plainTower s0 ∧ next plainTower s0 a = some s
      ∧ ∃ (c : Nat) (x : St) (N : Nat),
        s.log = Event.begin Work.first c x N :: s0.log ∧ N + D ≤ s0.waveF []
          ∧ ∀ (Y : Name) (y : St) (m : Nat), Event.found Y y m ∈ s0.log → m ≤ N := by
  exact ntb_run D

/-- The bound of G1 is reached in a tower of two levels. There is a run with no fault in
which a step begins from `x` and every look of `T00` that found `x` right has a number
exactly `FEW` below `N`. -/
theorem G1_tight_two :
    ∃ s, Reach plainTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ m, Event.found [0, 0] x m ∈ rest)
        ∧ ∀ m, Event.found [0, 0] x m ∈ rest → m + plainTower.few = N := by
  exact tight_run

/-- The bound of G1 is reached at depth 2. In a tower of three levels with rings of three,
`FEW` = 5 and no fault, there is a run with a step from `x` in which every look of `T000`
(two levels below the head `T0`) that found `x` right has a number exactly
`FEW * (2 / 2 + 1)`, that is `2 * FEW`, below `N`; and there is such a look. -/
theorem G1_tight_three :
    ∃ s, Reach plainThree s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ m, Event.found [0, 0, 0] x m ∈ rest)
        ∧ ∀ m, Event.found [0, 0, 0] x m ∈ rest →
            m + plainThree.few * lagRight (depth plainThree [0, 0, 0]) = N := by
  exact tight_three_run

/-- The bound of `G2_one` is reached at depth 3. In a tower of four levels with rings of
three and `FEW` = 5 in which only `T00` does wrong (so at most one observer does), there is a
run with a step from `x` in which every look of `T0000` (three levels below the head `T0`,
with `T00` on the way down to it) that found `x` right has a number exactly
`FEW * lagOne 3`, that is `3 * FEW`, below `N`; and there is such a look. Here the bound of
`G2_past`, with `T00` one level below the head, is the same. -/
theorem G2_one_tight_four :
    OneWrong oneWrongFour
      ∧ lagPast (depth oneWrongFour [0, 0, 0, 0]) (depth oneWrongFour [0, 0])
          = lagOne (depth oneWrongFour [0, 0, 0, 0])
      ∧ ∃ s, Reach oneWrongFour s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
        s.log = Event.begin Work.first c x N :: rest
          ∧ (∃ m, Event.found [0, 0, 0, 0] x m ∈ rest)
          ∧ ∀ m, Event.found [0, 0, 0, 0] x m ∈ rest →
              m + oneWrongFour.few * lagOne (depth oneWrongFour [0, 0, 0, 0]) = N := by
  exact tight_four_run

/-! ### G3. No word twice -/

/-- G3. A work process never opens its gate on a write of a vouch or word, by an observer
that does not do wrong, that it has opened on before or has counted as used. Whoever else
does wrong. -/
theorem G3 {s : State} (h : Reach P s) {pre rest : List Event} {W : Work} {Y : Name} {i : Nat}
    (hl : s.log = pre ++ Event.opened W Y i :: rest) (hg : P.bad Y = false) :
    Event.opened W Y i ∉ rest ∧ Event.spent W Y i ∉ rest := by
  exact once_reach P h hl hg

/-- What a write number is: every step leaves the vouch file and the word file of an
observer that does not do wrong as they were, or gives the file the next write number. -/
theorem G3_instance {s s' : State} {a : Action} (hs : next P s a = some s') {Y : Name}
    (hg : P.bad Y = false) :
    (s'.vouchF Y = s.vouchF Y ∨ (s'.vouchF Y).inst = (s.vouchF Y).inst + 1)
      ∧ (s'.rollF Y = s.rollF Y ∨ (s'.rollF Y).inst = (s.rollF Y).inst + 1) := by
  exact instance_step P hs hg

/-- G3 is about what the work reads at its gate, and no more. In a tower of three levels
the work does not read the vouch of an observer at the bottom, and one such vouch can stand
behind more than one step. This is one example, in the tower `T`, `T0`, `T00`, `T000` with
no fault, which has rings of one (the program has rings of three): there is a run in which
the work begins two steps from one state, in two cycles, and `T000` has one recorded look
in the whole run. (In any such run the state is put back between the two steps. That the
one look was of that state and came before both steps is G1.) -/
theorem G3_beneath_twice :
    ∃ s, Reach thinTower s ∧ ∃ (pre mid rest : List Event) (c c' : Nat) (x : St) (N N' : Nat),
      s.log = pre ++ Event.begin Work.first c' x N' :: (mid ++ Event.begin Work.first c x N :: rest)
        ∧ c ≠ c' ∧ (looksOf [0, 0, 0] s.log).length = 1 := by
  exact thin_run

/-- The same in the program's own shape. In a tower of three levels with rings of three,
`FEW` = 5 and no fault, there is a run in which the world's work begins two steps from one
state, in two cycles, and each of the nine members of the rings at the bottom of the world's
tower, `T000` to `T022`, checks that work, is not read at its gate, and has exactly one
recorded look in the whole run. (In this run the state is put back between the two steps by
a write of the environment.) -/
theorem G3_beneath_twice_three :
    ∃ s, Reach plainThree s ∧ ∃ (pre mid rest : List Event) (c c' : Nat) (x : St) (N N' : Nat),
      s.log = pre ++ Event.begin Work.first c' x N' :: (mid ++ Event.begin Work.first c x N :: rest)
        ∧ c ≠ c'
        ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0], [0, 1, 0], [1, 1, 0], [2, 1, 0],
                    [0, 2, 0], [1, 2, 0], [2, 2, 0]] →
            checks plainThree Y = true ∧ Under plainThree Work.first Y
              ∧ Y ∉ gateList plainThree Work.first ∧ (looksOf Y s.log).length = 1 := by
  exact three_twice_run

/-! ### G4. A stopped observer -/

/-- G4, for a vouch. `Y` checks the work `W`, neither `Y` nor any observer above it does
wrong, and no earlier life of an observer goes on beside its latest. `Y` began a cycle
stopped by a flag, holding wave number `w`. If a step of `W` begins after that, and `Y` has
recorded no look in between, then the newest number at the gate of that step is at most
`w + FEW * (d / 2 + 1)`. The stopping enters this statement only as a moment at which `Y`
held `w`; that a stopped observer records no look, so that "no look in between" goes on
holding while it is stopped, is `G4_again_vouch`. -/
theorem G4_vouch (hov : P.overlap = false) {s : State} (h : Reach P s)
    {pre mid rest : List Event} {W : Work} {c : Nat} {x : St} {N w : Nat} {Y : Name}
    (hl : s.log = pre ++ Event.begin W c x N :: (mid ++ Event.halt Y w :: rest))
    (hY : Under P W Y) (hc : checks P Y = true) (hr : AboveRight P Y)
    (hmid : ∀ (y : St) (m : Nat), Event.found Y y m ∉ mid) :
    N ≤ w + P.few * lagRight (depth P Y) := by
  obtain ⟨m, hm1, hm2⟩ := chain_found P h hl hY hc (fun A hA _ => hr A hA)
  simp only [List.mem_append, List.mem_cons] at hm1
  rcases hm1 with hm1 | hm1 | hm1
  · exact absurd hm1 (hmid x m)
  · cases hm1
  · have hl2 : s.log = (pre ++ Event.begin W c x N :: mid) ++ Event.halt Y w :: rest := by
      rw [hl]; simp
    have hle := halt_vouch_reach P hov hr h hl2 hm1
    exact Nat.le_trans hm2 (Nat.add_le_add_right hle _)

/-- G4, for a word: the same for a coordinator `Y` and its word. -/
theorem G4_word (hov : P.overlap = false) {s : State} (h : Reach P s)
    {pre mid rest : List Event} {W : Work} {c : Nat} {x : St} {N w : Nat} {Y : Name}
    (hl : s.log = pre ++ Event.begin W c x N :: (mid ++ Event.halt Y w :: rest))
    (hY : Under P W Y) (hc : rolls P Y = true) (hr : AboveRight P Y)
    (hmid : ∀ (y : St) (m : Nat), Event.word Y y m ∉ mid) :
    N ≤ w + P.few * lagRight (depth P Y) := by
  obtain ⟨m, hm1, hm2⟩ := chain_word P h hl hY hc (fun A hA _ => hr A hA)
  simp only [List.mem_append, List.mem_cons] at hm1
  rcases hm1 with hm1 | hm1 | hm1
  · exact absurd hm1 (hmid x m)
  · cases hm1
  · have hl2 : s.log = (pre ++ Event.begin W c x N :: mid) ++ Event.halt Y w :: rest := by
      rw [hl]; simp
    have hle := halt_word_reach P hov hr h hl2 hm1
    exact Nat.le_trans hm2 (Nat.add_le_add_right hle _)

/-- The bound of `G4_vouch` fails with `T` doing wrong: one example. In a tower of two
levels in which only `T` does wrong there is a run in which `T00`, which does not do wrong,
begins a cycle stopped holding `w`, records no look after that, and a step then begins with
a newest number above `w + FEW * (d / 2 + 1)`. (By `G2_chain` the step rests on a look `T00`
recorded before, at a higher number; `T` has since made the numbers fall, and the gate
opens on what the work read before `T00` took its vouch back.) In this run `T00` is stopped
twice, and the bound fails for the later stopping only; `G4_needs_above_once` has a run with
one stopping. For a wrong head with `T` right there is `G4_needs_head_right`. No statement is
made for the word. -/
theorem G4_needs_above :
    ∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N := by
  exact g4_run

/-- The same with one stopping. In a tower of two levels in which only `T` does wrong there
is a run in which `T00` begins a cycle stopped holding `w`, which is its first and only
stopping in the run, records no look after it, and a step then begins with a newest number
above `w + FEW * (d / 2 + 1)`. -/
theorem G4_needs_above_once :
    ∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ (∀ w', Event.halt [0, 0] w' ∉ mid ∧ Event.halt [0, 0] w' ∉ rest)
        ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N := by
  exact g4_once_run

/-- G4 needs everybody above `Y` up to `T` to do right, not only `T`. In a tower of two levels
in which only the head `T0` does wrong and `T` does right, there is a run in which `T00`
begins a cycle stopped holding `w`, records no look after, and a step then begins with a
newest number above `w + FEW * (d / 2 + 1)`. -/
theorem G4_needs_head_right :
    ∃ s, Reach headWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + headWrongTower.few * lagRight (depth headWrongTower [0, 0]) < N := by
  exact head_wrong_run

/-- G4 needs "no two lives of one observer at once". In a tower of two levels in which nobody
does wrong and an earlier life of an observer can go on beside its latest (`twoLivesTower`),
there is a run in which `T00` begins a cycle stopped holding `w`, records no look after, and a
step then begins with a newest number above `w + FEW * (d / 2 + 1)`. (In the run as given, the
stopping is recorded by the earlier life of `T00`, after its next life began: the record of a
stopping does not name the life.) -/
theorem G4_needs_one_life :
    ∃ s, Reach twoLivesTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St) (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + twoLivesTower.few * lagRight (depth twoLivesTower [0, 0]) < N := by
  exact two_lives_run

/-- One step of an earlier life is enough to break both the clock and G4. In the same tower
as `G4_needs_one_life` there is a run in which nothing is started again but `T0`, once, and
after that its earlier life `0` takes exactly one step. That step lowers the number in
`T0`'s wave file (so `clock_up` fails without its hypothesis on lives). After that step `T00`,
a member of `T0`, begins a cycle stopped holding `w` (that stopping is not yet in the record
when the late step has been taken), records no look after, and a step of the world's work
begins with a newest number above `w + FEW * (d / 2 + 1)`. -/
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
          ∧ w + twoLivesTower.few * lagRight (depth twoLivesTower [0, 0]) < N := by
  exact late_run

/-- G4, "until it is no longer stopped and has looked again". Whatever a step adds to the
record, a look `found Y x n` is among it only if the step is the vouch step of a life of `Y`
that holds `stopped` false, `prompt` true, `right` equal to `x`, and the wave number `n`.
(That those three are what the look step of the same cycle left is how `obsStep` orders the
steps: only the look step writes them, and a life comes to its vouch step only from its
look step. It is not stated. `found_after_looked` states that a look step came before.) -/
theorem G4_again_vouch {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.found Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.vouch ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).right = some x ∧ (s.obs Y k).wave = n := by
  exact again_vouch P hs hp hl

/-- The same for a word: `word Y x n` is among what a step adds to the record only if the
step is the word step of a life of `Y` that holds `stopped` false, `prompt` true and the
wave number `n`; and, if `Y` checks the work itself, `right` equal to `x`: its own look of
this cycle found `x` right. -/
theorem G4_again_word {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.word Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.word ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).wave = n ∧ (checks P Y = true → (s.obs Y k).right = some x) := by
  exact again_word P hs hp hl

/-- What a look is in the model. Whatever a step adds to the record, `looked X x` is among
it only if the step is a look step of a life of `X`, and at that step the work file of the
work `X` checks holds exactly the state `x`, with no mark. -/
theorem looked_sees {s s' : State} {a : Action} (hs : next P s a = some s')
    {pre : List Event} (hp : s'.log = pre ++ s.log) {X : Name} {x : St}
    (hl : Event.looked X x ∈ pre) :
    (∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs X k v st pr ab
        ∧ (s.obs X k).pc = OPc.look)
      ∧ ∃ W, workOf P X = some W ∧ s.workF W = { st := x, marked := false } := by
  exact looked_step P hs hp hl

/-- Every recorded look that an observer vouched on (`found`) comes after a look step of that
observer that came to right with the same state. (That it is the look step of the same
cycle of the same life is how `obsStep` orders the steps; it is not stated.) -/
theorem found_after_looked {s : State} (h : Reach P s) {pre rest : List Event} {Y : Name}
    {x : St} {n : Nat} (hl : s.log = pre ++ Event.found Y x n :: rest) :
    Event.looked Y x ∈ rest := by
  have hq := (invLook_reach P h).log pre _ rest hl
  simpa [QLook] using hq

/-! ### G5. A changed state -/

/-- G5. No step is ever taken from a state of which some observer checking that work has no
recorded look (it never vouched for it), where that observer does not do wrong and either nobody on the way down to it
from its head does wrong, or at most one observer in all does. This is G2 read the other
way, without its bound. It says nothing of a state that was found right once and is put
back later: for that there is only the bound of G1 and G2. The state of a step is the state
the work read at its gate and read again (`G5_own`). Nothing is stated of a change that lands
after those reads. By reading the source: the step's mark and its last write are written
over a change to the work file. A change to the world's files or to the answer may be
written over by the step's writes or may stay, by when it lands (`store` writes only the
files that differ when it reads them again, and only as far as it gets); one that stays is
not in the number of the new state. For a step from outside, the world's work reads its last
answer a second time, puts the answer as it then finds it, changed or not, into the number
of the new state, and does not write it. Where a change stays, the observers that hold the
state before then find the new one wrong. In the model what the work keeps is one number, and a
step writes it with any value, so the model has such steps too. -/
theorem G5_never {s : State} (h : Reach P s) {W : Work} {Y : Name} {x : St}
    (hY : Under P W Y) (hc : checks P Y = true)
    (hr : ChainRight P Y ∨ (OneWrong P ∧ P.bad Y = false))
    (hnone : ∀ m, Event.found Y x m ∉ s.log) :
    ∀ (c N : Nat), Event.begin W c x N ∉ s.log := by
  intro c N hmem
  obtain ⟨pre, rest, hl⟩ := List.append_of_mem hmem
  rcases hr with hr | ⟨hone, hg⟩
  · obtain ⟨m, hm, _⟩ := chain_found P h hl hY hc hr
    exact hnone m (by rw [hl]; simp [hm])
  · obtain ⟨m, hm, _⟩ := one_found P hone h hl hY hc hg
    exact hnone m (by rw [hl]; simp [hm])

/-- G5, what the work checks of its own state. Before it begins a step from `x` in a
cycle, a work process that is not the counter has, in that same cycle, read its work file
again and found `x` with no mark; and the world's work has also read what it keeps and
found the number of `x`. -/
theorem G5_own {s : State} (h : Reach P s)
    {pre rest : List Event} {W : Work} {c : Nat} {x : St} {N : Nat}
    (hl : s.log = pre ++ Event.begin W c x N :: rest) :
    (kindOf P W ≠ Kind.counter → Event.own W c x ∈ rest)
      ∧ (kindOf P W = Kind.world → Event.number W c x ∈ rest) := by
  have hq := (invOwn_reach P h).log pre _ rest hl
  simpa [QOwn] using hq

/-- What those two records are: each is made by a step at which the file read holds that. -/
theorem G5_reads {s s' : State} {a : Action} (hs : next P s a = some s')
    {W : Work} {c : Nat} {x : St} :
    (s'.log = Event.own W c x :: s.log → s.workF W = { st := x, marked := false })
      ∧ (s'.log = Event.number W c x :: s.log → s.contentF W = x.2) := by
  exact reads_step P hs

/-! ### G6. The edge -/

/-- G6. In a tower of three levels with rings of three, with two coordinators doing wrong,
the head `T0` and its member `T00`, there is a run in which `T000`, which does not do
wrong, is stopped (in its first and only life), and the world's work begins a step from a
state of which neither `T000` nor either of the other two members of its ring, `T001` and
`T002`, has any recorded look: none of them ever vouched for it. All three check the
world's work and do not do wrong. (With those two doing wrong nothing that does right reads
what the three say, so the run does not need them to do anything, nor `T000` to be
stopped.) -/
theorem G6_edge :
    ∃ s, Reach edgeTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ w, Event.halt [0, 0, 0] w ∈ rest) ∧ s.life [0, 0, 0] = 0
        ∧ (s.obs [0, 0, 0] 0).stopped = true
        ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0]] →
            edgeTower.bad Y = false ∧ checks edgeTower Y = true ∧ Under edgeTower Work.first Y
              ∧ ∀ m, Event.found Y x m ∉ s.log := by
  exact edge_run

end OneAgent
