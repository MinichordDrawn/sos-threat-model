/-
Proofs, eighth part: the clock. With no earlier life going on (`P.overlap = false`), for an
observer `X` that does right under coordinators that all do right, up to and with `T`
(`AboveRight P X`): its wave file never goes down, it is never above `T`'s, the numbers of
its recorded looks rise, and when it begins a cycle stopped, every look and every word it
recorded before has a number no higher than the one it holds.
-/
import OneAgentGate.Proofs.Own

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-! ### Names above -/

theorem aboveRight_self {X : Name} (h : AboveRight P X) : P.bad X = false :=
  h X (List.suffix_refl X)

theorem aboveRight_tail {X : Name} (h : AboveRight P X) : AboveRight P X.tail :=
  fun A hA => h A (List.IsSuffix.trans hA (List.tail_suffix X))

/-! ### What the latest life of an observer holds against its files -/

/-- The numbers. `o` is what the latest life of `X` holds, `wv` its wave file, `vn` and `rn`
the numbers of its vouch file and its word file, `ab` the wave file of its coordinator
(for `T`, which has none, nothing is said of `ab`). -/
structure ClkNum (X : Name) (o : Obs) (wv vn rn ab : Nat) : Prop where
  /-- Outside the two places where they differ, it holds the number in its wave file. -/
  held : o.pc ≠ OPc.init1 → o.pc ≠ OPc.waveWrite → o.wave = wv
  /-- A number it took and has not yet written is not below its wave file. -/
  taken : o.pc = OPc.waveWrite → wv ≤ o.wave
  /-- The number it holds is not above its coordinator's wave file. -/
  heldUnder : X ≠ [] → o.pc ≠ OPc.init1 → o.wave ≤ ab
  /-- Its wave file is not above its coordinator's. -/
  under : X ≠ [] → wv ≤ ab
  /-- The number of its vouch file is not above its wave file. -/
  vouch : vn ≤ wv
  /-- Once read, the number it holds for its vouch is the number of its vouch file. -/
  vouchHeld : o.pc ≠ OPc.init1 → o.pc ≠ OPc.init2 → o.vouchWave = vn
  /-- The number of its word file is not above its wave file. -/
  roll : rn ≤ wv
  /-- Once read, the number it holds for its word is the number of its word file. -/
  rollHeld : o.pc ≠ OPc.init1 → o.pc ≠ OPc.init2 → o.pc ≠ OPc.init3 → o.pc ≠ OPc.init4 →
    o.rollWave = rn

/-- The numbers, and the record `L`: no look and no word of `X` in the record has a number
above the number of the file it was written to. -/
structure Clk (X : Name) (o : Obs) (wv : Nat) (vf rf : VFile) (ab : Nat) (L : List Event) :
    Prop where
  num : ClkNum X o wv vf.num rf.num ab
  found : ∀ x m, Event.found X x m ∈ L → m ≤ vf.num
  word : ∀ x m, Event.word X x m ∈ L → m ≤ rf.num

/-- One step of the latest life keeps the numbers; and no file's number goes down. -/
theorem ClkNum.step {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (c : ClkNum X o (s.waveF X) (s.vouchF X).num (s.rollF X).num (s.waveF X.tail))
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    ClkNum X o2 wf vf.num rf.num (s.waveF X.tail) ∧ (s.vouchF X).num ≤ vf.num
      ∧ (s.rollF X).num ≤ rf.num ∧ s.waveF X ≤ wf := by
  obtain ⟨w1, w2, w3, w4, v6, v7, r9, r10⟩ := c
  cases eff <;>
    (refine ⟨⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩, ?_, ?_, ?_⟩ <;> simp_all [takenBack, naming] <;>
      first
        | omega
        | (split <;> simp_all <;> omega))

/-- A look is added to the record only by the write of a vouch with a number above the one
before. -/
theorem ObsEff.found_pre {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) {Z : Name} {x : St} {m : Nat}
    (hm : Event.found Z x m ∈ pre) :
    Z = X ∧ m = o.wave ∧ vf.num = o.wave ∧ o.pc = OPc.vouch ∧ o.vouchWave < o.wave := by
  cases eff
  case vouchWrite hpc hc x2 hr hst hpr hlt =>
    simp only [List.mem_singleton, Event.found.injEq] at hm
    obtain ⟨rfl, rfl, rfl⟩ := hm
    exact ⟨rfl, rfl, rfl, hpc, hlt⟩
  case look hpc =>
    simp only [List.mem_append] at hm
    rcases hm with hm | hm
    · split at hm <;> simp at hm
    · split at hm <;> simp at hm
  all_goals simp at hm

/-- A word is added to the record only by the write of a word with a number above the one
before. -/
theorem ObsEff.word_pre {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) {Z : Name} {x : St} {m : Nat}
    (hm : Event.word Z x m ∈ pre) :
    Z = X ∧ m = o.wave ∧ rf.num = o.wave ∧ o.pc = OPc.word ∧ o.rollWave < o.wave := by
  cases eff
  case wordWrite hpc hn x2 hst hpr ha hlt =>
    simp only [List.mem_singleton, Event.word.injEq] at hm
    obtain ⟨rfl, rfl, rfl⟩ := hm
    exact ⟨rfl, rfl, rfl, hpc, hlt⟩
  case look hpc =>
    simp only [List.mem_append] at hm
    rcases hm with hm | hm
    · split at hm <;> simp at hm
    · split at hm <;> simp at hm
  all_goals simp at hm

/-- What a step of an observer adds to the record: a look, a word, or what a look step
adds, the beginning of a stopped cycle last. -/
theorem ObsEff.clock_pre {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    (∃ x, pre = [Event.found X x o.wave] ∧ o.pc = OPc.vouch ∧ o.vouchWave < o.wave)
      ∨ (∃ x, pre = [Event.word X x o.wave])
      ∨ (∃ l1, (∀ e ∈ l1, ∃ x, e = Event.looked X x)
          ∧ (pre = l1 ∨ (pre = l1 ++ [Event.halt X o.wave] ∧ o.pc = OPc.look))) := by
  cases eff
  case vouchWrite hpc hc x hr hs hp hlt => exact Or.inl ⟨x, rfl, hpc, hlt⟩
  case wordWrite hpc hn x hs hp ha hlt => exact Or.inr (Or.inl ⟨x, rfl⟩)
  case look hpc =>
    right; right
    cases hlr : lookRight P s X v with
    | none =>
      refine ⟨[], by simp, ?_⟩
      cases st
      · left; simp
      · right; exact ⟨by simp, hpc⟩
    | some x =>
      refine ⟨[Event.looked X x], fun e he => ⟨x, by simpa using he⟩, ?_⟩
      cases st
      · left; simp
      · right; exact ⟨by simp, hpc⟩
  all_goals exact Or.inr (Or.inr ⟨[], by simp, Or.inl rfl⟩)

/-- One step of the latest life keeps what it holds against its files. -/
theorem Clk.step {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (c : Clk X o (s.waveF X) (s.vouchF X) (s.rollF X) (s.waveF X.tail) s.log)
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    Clk X o2 wf vf rf (s.waveF X.tail) (pre ++ s.log) := by
  obtain ⟨hn, hv, hr, _⟩ := c.num.step P eff
  refine ⟨hn, ?_, ?_⟩
  · intro x m hm
    rcases List.mem_append.mp hm with hm | hm
    · have h := eff.found_pre P hm
      omega
    · have h := c.found x m hm
      omega
  · intro x m hm
    rcases List.mem_append.mp hm with hm | hm
    · have h := eff.word_pre P hm
      omega
    · have h := c.word x m hm
      omega

/-- What stays when the coordinator's wave file does not go down and nothing of `X` is
added to the record. -/
theorem Clk.mono {X : Name} {o : Obs} {wv : Nat} {vf rf : VFile} {ab ab2 : Nat}
    {L L2 : List Event} (c : Clk X o wv vf rf ab L) (hab : ab ≤ ab2)
    (hf : ∀ x m, Event.found X x m ∈ L2 → Event.found X x m ∈ L)
    (hw : ∀ x m, Event.word X x m ∈ L2 → Event.word X x m ∈ L) : Clk X o wv vf rf ab2 L2 :=
  { num :=
      { held := c.num.held
        taken := c.num.taken
        heldUnder := fun h1 h2 => Nat.le_trans (c.num.heldUnder h1 h2) hab
        under := fun h1 => Nat.le_trans (c.num.under h1) hab
        vouch := c.num.vouch
        vouchHeld := c.num.vouchHeld
        roll := c.num.roll
        rollHeld := c.num.rollHeld }
    found := fun x m h => c.found x m (hf x m h)
    word := fun x m h => c.word x m (hw x m h) }

/-- A new life, before its first step, holds nothing against the files. -/
theorem Clk.reborn {X : Name} {o : Obs} {wv : Nat} {vf rf : VFile} {ab : Nat}
    {L : List Event} (c : Clk X o wv vf rf ab L) : Clk X Obs.born wv vf rf ab L :=
  { num :=
      { held := by simp [Obs.born]
        taken := by simp [Obs.born]
        heldUnder := by simp [Obs.born]
        under := c.num.under
        vouch := c.num.vouch
        vouchHeld := by simp [Obs.born]
        roll := c.num.roll
        rollHeld := by simp [Obs.born] }
    found := c.found
    word := c.word }

/-! ### The invariant -/

/-- What the latest life of `X` holds against its files, in a state. -/
abbrev ClockAt (s : State) (X : Name) : Prop :=
  Clk X (s.obs X (s.life X)) (s.waveF X) (s.vouchF X) (s.rollF X) (s.waveF X.tail) s.log

/-- The record: a look has a number above every earlier look of the same observer; and a
cycle begun stopped holds a number not below any earlier look or word of that observer. -/
def QClock (e : Event) (rest : List Event) : Prop :=
  match e with
  | Event.found X _ m => AboveRight P X → ∀ x m2, Event.found X x m2 ∈ rest → m2 < m
  | Event.halt Y w => AboveRight P Y →
      (∀ y m, Event.found Y y m ∈ rest → m ≤ w) ∧ (∀ y m, Event.word Y y m ∈ rest → m ≤ w)
  | _ => True

structure InvClock (s : State) : Prop where
  obs : ∀ X, AboveRight P X → ClockAt s X
  log : LogAll (QClock P) s.log

/-- A change that leaves `X`'s latest life and its files, does not lower its coordinator's
wave file, and adds nothing of `X` to the record. -/
theorem ClockAt.frame {s s2 : State} {X : Name} (c : ClockAt s X)
    (ho : s2.obs X (s2.life X) = s.obs X (s.life X)) (hw : s2.waveF X = s.waveF X)
    (hv : s2.vouchF X = s.vouchF X) (hr : s2.rollF X = s.rollF X)
    (ht : s.waveF X.tail ≤ s2.waveF X.tail)
    (hf : ∀ x m, Event.found X x m ∈ s2.log → Event.found X x m ∈ s.log)
    (hwd : ∀ x m, Event.word X x m ∈ s2.log → Event.word X x m ∈ s.log) : ClockAt s2 X := by
  unfold ClockAt
  rw [ho, hw, hv, hr]
  exact Clk.mono c ht hf hwd

theorem latest_of {s : State} {X : Name} {k : Nat} (hov : P.overlap = false)
    (hg : ObsGuard P s X k) : k = s.life X := by
  rcases hg.latest with hk | hk
  · exact hk
  · rw [hov] at hk; cases hk

/-- One step: the wave file of an observer that does right under coordinators that do
right does not go down. -/
theorem InvClock.wave_up (hov : P.overlap = false) {s s2 : State} {a : Action}
    (inv : InvClock P s) (h : next P s a = some s2) {X : Name} (hX : AboveRight P X) :
    s.waveF X ≤ s2.waveF X := by
  cases next_cases P h with
  | obs Y k v st pr ab h1 =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h1
    have hk := latest_of P hov hg
    subst hk
    simp only [mkObs]
    by_cases hY : X = Y
    · subst hY
      simp only [upd_same]
      exact ((inv.obs X hX).num.step P eff).2.2.2
    · simp [upd_other _ _ hY]
  | work W go c h1 =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h1
    exact Nat.le_refl _
  | restartObs Y hY hg hT h1 => subst h1; exact Nat.le_refl _
  | restartWork W wrote hW h1 => subst h1; exact Nat.le_refl _
  | setWork W f h1 => subst h1; exact Nat.le_refl _
  | setContent W c h1 => subst h1; exact Nat.le_refl _
  | wrongWave Y n hb h1 =>
    subst h1
    have hY : X ≠ Y := by
      intro he
      subst he
      rw [aboveRight_self P hX] at hb
      cases hb
    simp [upd_other _ _ hY]
  | wrongVouch Y f hb h1 => subst h1; exact Nat.le_refl _
  | wrongRoll Y f hb h1 => subst h1; exact Nat.le_refl _

theorem InvClock.step (hov : P.overlap = false) {s s2 : State} {a : Action}
    (inv : InvClock P s) (h : next P s a = some s2) : InvClock P s2 := by
  have hup : ∀ X, AboveRight P X → s.waveF X.tail ≤ s2.waveF X.tail :=
    fun X hX => inv.wave_up P hov h (aboveRight_tail P hX)
  cases next_cases P h with
  | obs Y k v st pr ab h1 =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h1
    have hk := latest_of P hov hg
    subst hk
    constructor
    · intro X hX
      have ht := hup X hX
      by_cases hY : X = Y
      · subst hY
        have c := Clk.step P (inv.obs X hX) eff
        simp only [ClockAt, mkObs, upd_same] at ht ⊢
        exact Clk.mono c ht (fun _ _ hm => hm) (fun _ _ hm => hm)
      · refine ClockAt.frame (inv.obs X hX) ?_ ?_ ?_ ?_ ht ?_ ?_
        · simp [mkObs, upd_other _ _ hY]
        · simp [mkObs, upd_other _ _ hY]
        · simp [mkObs, upd_other _ _ hY]
        · simp [mkObs, upd_other _ _ hY]
        · intro x m hm
          simp only [mkObs] at hm
          rcases List.mem_append.mp hm with hm | hm
          · exact absurd (eff.found_pre P hm).1 hY
          · exact hm
        · intro x m hm
          simp only [mkObs] at hm
          rcases List.mem_append.mp hm with hm | hm
          · exact absurd (eff.word_pre P hm).1 hY
          · exact hm
    · simp only [mkObs]
      rcases eff.clock_pre P with ⟨x, hp, hpc, hlt⟩ | ⟨x, hp⟩ | ⟨l1, hl1, hp⟩
      · rw [hp]
        refine logAll_cons inv.log ?_
        simp only [QClock]
        intro hY x2 m2 hm2
        have c := inv.obs Y hY
        have h5 := c.found x2 m2 hm2
        have h7 := c.num.vouchHeld (by simp [hpc]) (by simp [hpc])
        omega
      · rw [hp]
        exact logAll_cons inv.log (by simp [QClock])
      · have hl : ∀ e ∈ l1, ∀ r, QClock P e r := by
          intro e he r
          obtain ⟨x, rfl⟩ := hl1 e he
          simp [QClock]
        rcases hp with hp | ⟨hp, hpc⟩
        · rw [hp]
          exact logAll_append l1 inv.log hl
        · rw [hp, List.append_assoc, List.singleton_append]
          refine logAll_append l1 (logAll_cons inv.log ?_) hl
          simp only [QClock]
          intro hY
          have c := inv.obs Y hY
          have h1 := c.num.held (by simp [hpc]) (by simp [hpc])
          have h6 := c.num.vouch
          have h9 := c.num.roll
          constructor
          · intro y m hm
            have h5 := c.found y m hm
            omega
          · intro y m hm
            have h8 := c.word y m hm
            omega
  | work W go c h1 =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h1
    constructor
    · intro X hX
      refine ClockAt.frame (inv.obs X hX) rfl rfl rfl rfl (Nat.le_refl _) ?_ ?_
      · intro x m hm
        simp only [mkWork] at hm
        rcases List.mem_append.mp hm with hm | hm
        · exact absurd rfl ((work_pre_not P eff _ hm).1 X x m)
        · exact hm
      · intro x m hm
        simp only [mkWork] at hm
        rcases List.mem_append.mp hm with hm | hm
        · exact absurd rfl ((work_pre_not P eff _ hm).2.1 X x m)
        · exact hm
    · simp only [mkWork]
      rcases eff.pre_cases P with hp | ⟨hp, hpc⟩
      · refine logAll_append pre inv.log ?_
        intro e he r
        rcases hp e he with ⟨Y, i, rfl⟩ | ⟨Y, i, rfl⟩ | ⟨n, x, rfl⟩ | ⟨n, x, rfl⟩ <;>
          simp [QClock]
      · rw [hp]
        exact logAll_cons inv.log (by simp [QClock])
  | restartObs Y hY hg hT h1 =>
    subst h1
    refine ⟨?_, inv.log⟩
    intro X hX
    by_cases hXY : X = Y
    · subst hXY
      have c := Clk.reborn (inv.obs X hX)
      simp only [ClockAt, upd_same]
      exact c
    · refine ClockAt.frame (inv.obs X hX) ?_ rfl rfl rfl (Nat.le_refl _)
        (fun _ _ hm => hm) (fun _ _ hm => hm)
      simp [upd_other _ _ hXY]
  | restartWork W wrote hW h1 => subst h1; exact ⟨inv.obs, inv.log⟩
  | setWork W f h1 => subst h1; exact ⟨inv.obs, inv.log⟩
  | setContent W c h1 => subst h1; exact ⟨inv.obs, inv.log⟩
  | wrongWave Y n hb h1 =>
    subst h1
    refine ⟨?_, inv.log⟩
    intro X hX
    have hXY : X ≠ Y := by
      intro he
      subst he
      rw [aboveRight_self P hX] at hb
      cases hb
    refine ClockAt.frame (inv.obs X hX) rfl ?_ rfl rfl (hup X hX)
      (fun _ _ hm => hm) (fun _ _ hm => hm)
    simp [upd_other _ _ hXY]
  | wrongVouch Y f hb h1 =>
    subst h1
    refine ⟨?_, inv.log⟩
    intro X hX
    have hXY : X ≠ Y := by
      intro he
      subst he
      rw [aboveRight_self P hX] at hb
      cases hb
    refine ClockAt.frame (inv.obs X hX) rfl rfl ?_ rfl (Nat.le_refl _)
      (fun _ _ hm => hm) (fun _ _ hm => hm)
    simp [upd_other _ _ hXY]
  | wrongRoll Y f hb h1 =>
    subst h1
    refine ⟨?_, inv.log⟩
    intro X hX
    have hXY : X ≠ Y := by
      intro he
      subst he
      rw [aboveRight_self P hX] at hb
      cases hb
    refine ClockAt.frame (inv.obs X hX) rfl rfl rfl ?_ (Nat.le_refl _)
      (fun _ _ hm => hm) (fun _ _ hm => hm)
    simp [upd_other _ _ hXY]

theorem invClock_init : InvClock P init := by
  refine ⟨?_, logAll_nil _⟩
  intro X hX
  refine ⟨⟨?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩, ?_, ?_⟩ <;> simp [init, Obs.born]

theorem invClock_reach (hov : P.overlap = false) {s : State} (h : Reach P s) :
    InvClock P s := by
  induction h with
  | init => exact invClock_init P
  | step a _ hs ih => exact ih.step P hov hs

/-! ### The statements -/

/-- The wave file of an observer that does right under coordinators that do right never
goes down. -/
theorem clock_up_reach (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s s2 : State}
    (h : Reach P s) {a : Action} (hs : next P s a = some s2) : s.waveF X ≤ s2.waveF X :=
  (invClock_reach P hov h).wave_up P hov hs hX

/-- And it is never above `T`'s. -/
theorem clock_under_reach (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s) : s.waveF X ≤ s.waveF [] := by
  have inv := invClock_reach P hov h
  induction X with
  | nil => exact Nat.le_refl _
  | cons a A ih =>
    have c := inv.obs (a :: A) hX
    exact Nat.le_trans (c.num.under (by simp)) (ih (aboveRight_tail P hX))

/-- The numbers of its looks rise. -/
theorem clock_order_reach (hov : P.overlap = false) {X : Name} (hX : AboveRight P X) {s : State}
    (h : Reach P s) {pre rest : List Event} {y : St} {m : Nat}
    (hl : s.log = pre ++ Event.found X y m :: rest) {x : St} {m2 : Nat}
    (hm : Event.found X x m2 ∈ rest) : m2 < m := by
  have q := (invClock_reach P hov h).log pre _ rest hl
  simp only [QClock] at q
  exact q hX x m2 hm

/-- When it begins a cycle stopped, no look it recorded before has a number above the one
it holds. -/
theorem halt_vouch_reach (hov : P.overlap = false) {Y : Name} (hY : AboveRight P Y) {s : State}
    (h : Reach P s) {pre rest : List Event} {w : Nat}
    (hl : s.log = pre ++ Event.halt Y w :: rest) {y : St} {m : Nat}
    (hm : Event.found Y y m ∈ rest) : m ≤ w := by
  have q := (invClock_reach P hov h).log pre _ rest hl
  simp only [QClock] at q
  exact (q hY).1 y m hm

/-- And no word it recorded before has a number above the one it holds. -/
theorem halt_word_reach (hov : P.overlap = false) {Y : Name} (hY : AboveRight P Y) {s : State}
    (h : Reach P s) {pre rest : List Event} {w : Nat}
    (hl : s.log = pre ++ Event.halt Y w :: rest) {y : St} {m : Nat}
    (hm : Event.word Y y m ∈ rest) : m ≤ w := by
  have q := (invClock_reach P hov h).log pre _ rest hl
  simp only [QClock] at q
  exact (q hY).2 y m hm

end OneAgent
