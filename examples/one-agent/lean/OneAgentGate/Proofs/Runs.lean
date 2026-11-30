/-
Proofs, last part: the runs that are shown to exist. Each is a list of actions; that the
model can take them one after another from the start, and what the record then holds, is
worked out by the kernel (`decide +kernel`).
-/
import OneAgentGate.Proofs.Tools

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

theorem reach_run {s : State} (h : Reach P s) : ∀ (acts : List Action) {s2 : State},
    run P s acts = some s2 → Reach P s2 := by
  intro acts
  induction acts generalizing s with
  | nil =>
    intro s2 hr
    simp only [run, Option.some.injEq] at hr
    subst hr
    exact h
  | cons a rest ih =>
    intro s2 hr
    simp only [run] at hr
    split at hr
    next s3 hs3 => exact ih (Reach.step a h hs3) hr
    next => cases hr

/-- The state a run of actions from the start ends in (the start, if it cannot be taken). -/
def endOf (acts : List Action) : State :=
  (run P init acts).getD init

theorem reach_endOf {acts : List Action} (h : (run P init acts).isSome = true) :
    Reach P (endOf P acts) := by
  unfold endOf
  cases hr : run P init acts with
  | none => rw [hr] at h; cases h
  | some t => exact reach_run P Reach.init acts hr

theorem log_head {l : List Event} {e : Event} (h : l.head? = some e) : l = e :: l.tail := by
  cases l with
  | nil => cases h
  | cons a t =>
    simp only [List.head?_cons, Option.some.injEq] at h
    subst h
    rfl

/-- Every look in a list passes a test. -/
def allFound (p : Name → St → Nat → Bool) (l : List Event) : Bool :=
  l.all (fun e => match e with
    | Event.found Z y m => p Z y m
    | _ => true)

theorem allFound_spec {p : Name → St → Nat → Bool} {l : List Event} (h : allFound p l = true)
    {Z : Name} {y : St} {m : Nat} (hm : Event.found Z y m ∈ l) : p Z y m = true := by
  have h2 := List.all_eq_true.mp h _ hm
  simpa using h2

/-! ### The actions of the runs -/

/-- A step of the first life of an observer: its look comes to right, it is not stopped, it
is in time, it finds its coordinator right. -/
def ob (X : Name) : Action := Action.obs X 0 Verdict.right false true true

/-- The same with the look step settling it as stopped. -/
def obStopped (X : Name) : Action := Action.obs X 0 Verdict.right true true true

/-- A step of a work that goes on; a step it begins leads to the state numbered 7. -/
def wk (W : Work) : Action := Action.work W true 7

def rep (n : Nat) (a : Action) : List Action := List.replicate n a

/-! ### G6: the edge -/

def ringRun (C : Name) : List Action :=
  rep 16 (ob C) ++ rep 12 (ob (0 :: C)) ++ rep 12 (ob (1 :: C)) ++ rep 12 (ob (2 :: C))
    ++ rep 10 (ob C)

/-- The run of G6: the work's first cycle; `T` counts to 1; `T0`'s wave file is made 1; the
rings of `T01` and `T02` vouch and give their words; `T000` begins a cycle stopped; the word
files of `T0` and `T00` are made to name the state; the work opens its gate and begins. -/
def edgeRun : List Action :=
  rep 10 (wk Work.first) ++ rep 11 (ob []) ++ [Action.wrongWave [0] 1]
    ++ ringRun [1, 0] ++ ringRun [2, 0]
    ++ rep 5 (ob [0, 0, 0]) ++ [obStopped [0, 0, 0]]
    ++ [Action.wrongRoll [0] ⟨some (0, 0), 1, 1⟩, Action.wrongRoll [0, 0] ⟨some (0, 0), 1, 1⟩]
    ++ rep 9 (wk Work.first)

theorem edge_run : ∃ s, Reach edgeTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ w, Event.halt [0, 0, 0] w ∈ rest) ∧ s.life [0, 0, 0] = 0
        ∧ (s.obs [0, 0, 0] 0).stopped = true
        ∧ ∀ Y, Y ∈ [[0, 0, 0], [1, 0, 0], [2, 0, 0]] →
            edgeTower.bad Y = false ∧ checks edgeTower Y = true ∧ Under edgeTower Work.first Y
              ∧ ∀ m, Event.found Y x m ∉ s.log := by
  have hrun : (run edgeTower init edgeRun).isSome = true := by decide +kernel
  have hhead : (endOf edgeTower edgeRun).log.head? = some (Event.begin Work.first 2 (0, 0) 1) := by
    decide +kernel
  have hhalt : Event.halt [0, 0, 0] 0 ∈ (endOf edgeTower edgeRun).log.tail := by decide +kernel
  have hlife : (endOf edgeTower edgeRun).life [0, 0, 0] = 0 := by decide +kernel
  have hstop : ((endOf edgeTower edgeRun).obs [0, 0, 0] 0).stopped = true := by decide +kernel
  have hnone : allFound (fun Z y _ => !((Z == [0, 0, 0] || Z == [1, 0, 0] || Z == [2, 0, 0])
      && y == (0, 0))) (endOf edgeTower edgeRun).log = true := by decide +kernel
  refine ⟨endOf edgeTower edgeRun, reach_endOf edgeTower hrun, 2, (0, 0), 1, _, log_head hhead,
    ⟨0, hhalt⟩, hlife, hstop, ?_⟩
  intro Y hY
  have hunder : Under edgeTower Work.first Y := by
    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hY
    rcases hY with rfl | rfl | rfl
    · exact ⟨by decide, [0], by decide, ⟨[0, 0], rfl⟩⟩
    · exact ⟨by decide, [0], by decide, ⟨[1, 0], rfl⟩⟩
    · exact ⟨by decide, [0], by decide, ⟨[2, 0], rfl⟩⟩
  have hbad : edgeTower.bad Y = false := by
    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hY
    rcases hY with rfl | rfl | rfl <;> decide
  have hchk : checks edgeTower Y = true := by
    simp only [List.mem_cons, List.mem_nil_iff, or_false] at hY
    rcases hY with rfl | rfl | rfl <;> decide
  refine ⟨hbad, hchk, hunder, ?_⟩
  intro m hm
  have h3 := allFound_spec hnone hm
  simp only [List.mem_cons, List.mem_nil_iff, or_false] at hY
  rcases hY with rfl | rfl | rfl <;> simp at h3

/-! ### The bound of G1 is met at two levels -/

/-- The members of `T0` vouch at 1; `T` counts to 6; `T0` vouches and gives its word at 6,
on its members' vouches at 1; the work opens its gate and begins. -/
def tightRun : List Action :=
  rep 10 (wk Work.first) ++ rep 11 (ob [])
    ++ rep 16 (ob [0]) ++ rep 12 (ob [0, 0]) ++ rep 12 (ob [1, 0]) ++ rep 12 (ob [2, 0])
    ++ rep 30 (ob [])
    ++ rep 11 (ob [0])
    ++ rep 9 (wk Work.first)

theorem tight_run : ∃ s, Reach plainTower s ∧ ∃ (c : Nat) (x : St) (N : Nat) (rest : List Event),
      s.log = Event.begin Work.first c x N :: rest
        ∧ (∃ m, Event.found [0, 0] x m ∈ rest)
        ∧ ∀ m, Event.found [0, 0] x m ∈ rest → m + plainTower.few = N := by
  have hrun : (run plainTower init tightRun).isSome = true := by decide +kernel
  have hhead : (endOf plainTower tightRun).log.head? = some (Event.begin Work.first 2 (0, 0) 6) := by
    decide +kernel
  have hone : Event.found [0, 0] (0, 0) 1 ∈ (endOf plainTower tightRun).log.tail := by
    decide +kernel
  have hall : allFound (fun Z y m => !(Z == [0, 0] && y == (0, 0)) || m + 5 == 6)
      (endOf plainTower tightRun).log.tail = true := by decide +kernel
  refine ⟨endOf plainTower tightRun, reach_endOf plainTower hrun, 2, (0, 0), 6, _,
    log_head hhead, ⟨1, hone⟩, ?_⟩
  intro m hm
  have h3 := allFound_spec hall hm
  simp at h3
  subst h3
  rfl

/-! ### With `T` doing wrong the numbers do not order the looks -/

def topRun : List Action :=
  [Action.wrongWave [] 5] ++ rep 12 (ob [0]) ++ rep 4 (ob [0])
    ++ [Action.wrongWave [] 1, Action.setWork Work.first ⟨(1, 7), false⟩]
    ++ rep 7 (ob [0])

theorem top_run : ∃ s, Reach topWrongTower s ∧ ∃ (pre rest : List Event) (x y : St) (m m2 : Nat),
      s.log = pre ++ Event.found [0] y m :: rest ∧ Event.found [0] x m2 ∈ rest
        ∧ m < m2 ∧ x ≠ y := by
  have hrun : (run topWrongTower init topRun).isSome = true := by decide +kernel
  have hhead : (endOf topWrongTower topRun).log.head? = some (Event.found [0] (1, 7) 1) := by
    decide +kernel
  have hold : Event.found [0] (0, 0) 5 ∈ (endOf topWrongTower topRun).log.tail := by
    decide +kernel
  exact ⟨endOf topWrongTower topRun, reach_endOf topWrongTower hrun, [], _, (0, 0), (1, 7), 1, 5,
    log_head hhead, hold, by decide, by decide⟩

/-! ### One look beneath, two steps -/

def thinRun : List Action :=
  rep 6 (wk Work.first) ++ rep 11 (ob [])
    ++ rep 15 (ob [0]) ++ rep 14 (ob [0, 0]) ++ rep 12 (ob [0, 0, 0]) ++ rep 8 (ob [0, 0])
    ++ rep 9 (ob [0])
    ++ rep 9 (wk Work.first)
    ++ [Action.setWork Work.first ⟨(0, 0), false⟩, Action.setContent Work.first 0]
    ++ rep 6 (ob []) ++ rep 10 (ob [0]) ++ rep 9 (ob [0, 0])
    ++ rep 4 (wk Work.first)
    ++ rep 6 (ob []) ++ rep 10 (ob [0]) ++ rep 9 (ob [0, 0])
    ++ rep 7 (wk Work.first)

/-- The earlier of the two beginnings. -/
def thinFirst : Event := Event.begin Work.first 2 (0, 0) 1

theorem thin_run : ∃ s, Reach thinTower s ∧ ∃ (pre mid rest : List Event) (c c2 : Nat) (x : St)
      (N N2 : Nat),
      s.log = pre ++ Event.begin Work.first c2 x N2 :: (mid ++ Event.begin Work.first c x N :: rest)
        ∧ c ≠ c2 ∧ (looksOf [0, 0, 0] s.log).length = 1 := by
  have hrun : (run thinTower init thinRun).isSome = true := by decide +kernel
  have hsplit : (endOf thinTower thinRun).log
      = Event.begin Work.first 4 (0, 0) 3
          :: (((endOf thinTower thinRun).log.tail.takeWhile (fun e => !(e == thinFirst)))
              ++ thinFirst
                :: ((endOf thinTower thinRun).log.tail.dropWhile (fun e => !(e == thinFirst))).tail) := by
    decide +kernel
  have hone : (looksOf [0, 0, 0] (endOf thinTower thinRun).log).length = 1 := by decide +kernel
  exact ⟨endOf thinTower thinRun, reach_endOf thinTower hrun, [], _, _, 2, 4, (0, 0), 1, 3,
    hsplit, by decide, hone⟩

/-! ### G4 with `T` doing wrong -/

def g4Run : List Action :=
  rep 10 (wk Work.first) ++ [Action.wrongWave [] 100]
    ++ rep 16 (ob [0]) ++ rep 12 (ob [0, 0]) ++ rep 12 (ob [1, 0]) ++ rep 12 (ob [2, 0])
    ++ rep 10 (ob [0])
    ++ rep 5 (wk Work.first)
    ++ [Action.wrongWave [] 3] ++ rep 3 (ob [0])
    ++ [obStopped [0, 0]] ++ rep 6 (ob [0, 0]) ++ [obStopped [0, 0]]
    ++ rep 4 (wk Work.first)

/-- The later stopping of `T00`. -/
def g4Halt : Event := Event.halt [0, 0] 3

theorem g4_run : ∃ s, Reach topWrongTower s ∧ ∃ (mid rest : List Event) (c : Nat) (x : St)
      (N w : Nat),
      s.log = Event.begin Work.first c x N :: (mid ++ Event.halt [0, 0] w :: rest)
        ∧ (∀ (y : St) (m : Nat), Event.found [0, 0] y m ∉ mid)
        ∧ w + topWrongTower.few * lagRight (depth topWrongTower [0, 0]) < N := by
  have hrun : (run topWrongTower init g4Run).isSome = true := by decide +kernel
  have hsplit : (endOf topWrongTower g4Run).log
      = Event.begin Work.first 2 (0, 0) 100
          :: (((endOf topWrongTower g4Run).log.tail.takeWhile (fun e => !(e == g4Halt)))
              ++ g4Halt
                :: ((endOf topWrongTower g4Run).log.tail.dropWhile (fun e => !(e == g4Halt))).tail) := by
    decide +kernel
  have hnone : allFound (fun Z _ _ => !(Z == [0, 0]))
      ((endOf topWrongTower g4Run).log.tail.takeWhile (fun e => !(e == g4Halt))) = true := by
    decide +kernel
  refine ⟨endOf topWrongTower g4Run, reach_endOf topWrongTower hrun, _, _, 2, (0, 0), 100, 3,
    hsplit, ?_, by decide⟩
  intro y m hm
  have h3 := allFound_spec hnone hm
  simp at h3

/-! ### No bound in the count of `T` -/

/-- Everything up to the point where the work has opened its gate, read its state again and
is about to write its mark. `T` has counted to 1. -/
def ntbRun : List Action :=
  rep 10 (wk Work.first) ++ rep 7 (ob [])
    ++ rep 12 (ob [0]) ++ rep 12 (ob [0, 0]) ++ rep 12 (ob [1, 0]) ++ rep 12 (ob [2, 0])
    ++ rep 4 (ob [0])
    ++ rep 8 (wk Work.first)

/-- `T` is between two counts, holding `n`, and the record and the work are as `ntbRun`
left them. -/
structure TReady (s : State) (n : Nat) : Prop where
  pc : (s.obs [] 0).pc = OPc.waveBack
  life : s.life [] = 0
  wave : (s.obs [] 0).wave = n
  file : s.waveF [] = n
  log : s.log = (endOf plainTower ntbRun).log
  work : s.work Work.first = (endOf plainTower ntbRun).work Work.first

theorem T_count {s : State} {n : Nat} (h : TReady s n) :
    ∃ s2, run plainTower s (rep 6 (ob [])) = some s2 ∧ TReady s2 (n + 1) := by
  obtain ⟨hpc, hl, hw, hf, hlog, hwork⟩ := h
  have hI : isObs plainTower [] = true := by decide
  have hB : plainTower.bad [] = false := by decide
  have hC : checks plainTower [] = false := by decide
  have hR : rolls plainTower [] = false := by decide
  have hO : plainTower.overlap = false := by decide
  simp [run, rep, List.replicate, next, ob, obsStep, hI, hB, hC, hR, hO, hpc, hl]
  constructor <;> simp [hw, hf, hlog, hwork, hl]

theorem ntb_ready : (run plainTower init ntbRun).isSome = true
    ∧ TReady (endOf plainTower ntbRun) 1 := by
  refine ⟨by decide +kernel, ⟨?_, ?_, ?_, ?_, rfl, rfl⟩⟩ <;> decide +kernel

theorem T_counts (D : Nat) : ∃ s, Reach plainTower s ∧ TReady s (1 + D) := by
  induction D with
  | zero => exact ⟨_, reach_endOf plainTower ntb_ready.1, ntb_ready.2⟩
  | succ D ih =>
    obtain ⟨s, hs, hT⟩ := ih
    obtain ⟨s2, hr, hT2⟩ := T_count hT
    exact ⟨s2, reach_run plainTower hs _ hr, hT2⟩

theorem ntb_run (D : Nat) :
    ∃ (s0 s : State) (a : Action), Reach plainTower s0 ∧ next plainTower s0 a = some s
      ∧ ∃ (c : Nat) (x : St) (N : Nat),
        s.log = Event.begin Work.first c x N :: s0.log ∧ N + D ≤ s0.waveF []
          ∧ ∀ (Y : Name) (y : St) (m : Nat), Event.found Y y m ∈ s0.log → m ≤ N := by
  obtain ⟨s0, hs0, hT⟩ := T_counts D
  have hE : (gateList plainTower Work.first).isEmpty = false := by decide
  have hpcW : (s0.work Work.first).pc = WPc.mark := by rw [hT.work]; decide +kernel
  have hcur : (s0.work Work.first).cur = (0, 0) := by rw [hT.work]; decide +kernel
  have hnew : (s0.work Work.first).newest = 1 := by rw [hT.work]; decide +kernel
  have hcyc : (s0.work Work.first).cyc = 2 := by rw [hT.work]; decide +kernel
  have hall : allFound (fun _ _ m => decide (m ≤ 1)) (endOf plainTower ntbRun).log = true := by
    decide +kernel
  have hnext : ∃ s, next plainTower s0 (wk Work.first) = some s
      ∧ s.log = Event.begin Work.first 2 (0, 0) 1 :: s0.log := by
    simp [next, wk, workStep, hE, hpcW, hcur, hnew, hcyc]
  obtain ⟨s, hs, hlog⟩ := hnext
  refine ⟨s0, s, wk Work.first, hs0, hs, 2, (0, 0), 1, hlog, ?_, ?_⟩
  · rw [hT.file]; omega
  · intro Y y m hm
    rw [hT.log] at hm
    have h3 := allFound_spec hall hm
    simpa using h3

end OneAgent
