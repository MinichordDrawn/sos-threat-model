/-
Proofs, third part: what one step of one process keeps true of what that process holds.
-/
import OneAgentGate.Proofs.Tools

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-! ### What a step of an observer does to its files and the record -/

theorem ObsEff.vouch_cases {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    vf = s.vouchF X ∨ (vf.st = none ∧ vf.inst = (s.vouchF X).inst + 1)
      ∨ ∃ x, vf = naming (s.vouchF X) x o.wave ∧ pre = [Event.found X x o.wave] := by
  cases eff <;> first
    | exact Or.inl rfl
    | exact Or.inr (Or.inl ⟨rfl, rfl⟩)
    | exact Or.inr (Or.inr ⟨_, rfl, rfl⟩)
    | (split
       · exact Or.inr (Or.inl ⟨rfl, rfl⟩)
       · exact Or.inl rfl)

theorem ObsEff.roll_cases {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    rf = s.rollF X ∨ (rf.st = none ∧ rf.inst = (s.rollF X).inst + 1)
      ∨ ∃ x, rf = naming (s.rollF X) x o.wave ∧ pre = [Event.word X x o.wave]
          ∧ o.pc = OPc.word ∧ (wordReads P X)[o.copies.length]? = none
          ∧ o.stopped = false ∧ o.prompt = true
          ∧ agree P.few o.wave (wordVals P X o) = some x := by
  cases eff <;> first
    | exact Or.inl rfl
    | exact Or.inr (Or.inl ⟨rfl, rfl⟩)
    | exact Or.inr (Or.inr ⟨_, rfl, rfl, by assumption, by assumption, by assumption,
        by assumption, by assumption⟩)
    | (split
       · exact Or.inr (Or.inl ⟨rfl, rfl⟩)
       · exact Or.inl rfl)

/-- What a step of an observer can add to the record. -/
theorem ObsEff.pre_cases {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    ∀ e ∈ pre, (∃ x, e = Event.looked X x) ∨ (∃ w, e = Event.halt X w)
      ∨ (∃ x n, e = Event.found X x n) ∨ (∃ x n, e = Event.word X x n) := by
  cases eff
  case look =>
    intro e he
    simp only [List.mem_append] at he
    rcases he with he | he
    · split at he
      · simp only [List.mem_singleton] at he
        exact Or.inl ⟨_, he⟩
      · simp at he
    · split at he
      · simp only [List.mem_singleton] at he
        exact Or.inr (Or.inl ⟨_, he⟩)
      · simp at he
  case vouchWrite =>
    intro e he
    simp only [List.mem_singleton] at he
    exact Or.inr (Or.inr (Or.inl ⟨_, _, he⟩))
  case wordWrite =>
    intro e he
    simp only [List.mem_singleton] at he
    exact Or.inr (Or.inr (Or.inr ⟨_, _, he⟩))
  all_goals (intro e he; simp at he)

/-! ### What an observer holds -/

/-- What is true of what one life of observer `X` holds, in a record `L`. -/
structure ObsLocal (L : List Event) (X : Name) (o : Obs) : Prop where
  /-- A vouch it holds as standing was recorded as a look. -/
  stand : ∀ x, o.standing = true → o.myVouch = some x → Event.found X x o.vouchWave ∈ L
  /-- After the step that takes back a vouch whose number is ahead, none is ahead. -/
  notAhead : checks P X = true → (o.pc = OPc.ahead2 ∨ o.pc = OPc.vouch) → o.vouchWave ≤ o.wave
  /-- At its word, in a cycle in which it could vouch, its vouch has the number it holds. -/
  atWord : checks P X = true → o.pc = OPc.word → o.right.isSome = true → o.stopped = false →
    o.prompt = true → o.vouchWave = o.wave
  /-- Only an observer that gives a word comes to its word. -/
  rolls : o.pc = OPc.word → rolls P X = true
  /-- What it has read for its word is good. -/
  read : ∀ Y c, (Y, c) ∈ (wordReads P X).zip o.copies → SaysGood P L Y c

theorem ObsLocal.mono {L L2 : List Event} (hL : ∀ e, e ∈ L → e ∈ L2) {X : Name} {o : Obs}
    (h : ObsLocal P L X o) : ObsLocal P L2 X o :=
  { stand := fun x h1 h2 => hL _ (h.stand x h1 h2)
    notAhead := h.notAhead
    atWord := h.atWord
    rolls := h.rolls
    read := fun Y c hc => saysGood_mono P hL (h.read Y c hc) }

theorem obsLocal_born (L : List Event) (X : Name) : ObsLocal P L X Obs.born :=
  { stand := by intro x h; simp [Obs.born] at h
    notAhead := by intro _ h; simp [Obs.born] at h
    atWord := by intro _ h; simp [Obs.born] at h
    rolls := by intro h; simp [Obs.born] at h
    read := by intro Y c h; simp [Obs.born] at h }

theorem pcAfter_word {X : Name} (h : pcAfter P X = OPc.word) : rolls P X = true := by
  unfold pcAfter at h
  split at h
  · assumption
  · cases h

theorem pcAfter_ne {X : Name} : pcAfter P X ≠ OPc.ahead2 ∧ pcAfter P X ≠ OPc.vouch := by
  unfold pcAfter
  split <;> simp

/-- One step of an observer keeps `ObsLocal`, in a record that holds what the step adds. -/
theorem ObsLocal.step {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event} {L : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre)
    (hpre : ∀ e, e ∈ pre → e ∈ L)
    (hsays : ∀ Y, SaysGood P L Y (saysF P s Y))
    (h : ObsLocal P L X o) : ObsLocal P L X o2 := by
  obtain ⟨h1, h2, h3, h4, h5⟩ := h
  cases eff
  case init1 hp => exact ⟨h1, by simp [hp], by simp [hp], by simp [hp], h5⟩
  case init2 hp => exact ⟨by simp, by simp, by simp, by simp, h5⟩
  case init3 hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case init4 hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case init5 hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case look hp => exact ⟨h1, by simp, by simp, by simp, by simp⟩
  case count hp hX hpr hs => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case waveSkip hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case waveTake hp a A hX hpr ht => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case waveWrite hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case waveBack hp => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case ahead1Fix hp hc hlt =>
    exact ⟨by simp, by intro _ _; simp only; omega, by simp, by simp, h5⟩
  case ahead1Skip hp hn =>
    refine ⟨h1, ?_, by simp, by simp, h5⟩
    intro hc _
    simp only
    have h6 : ¬ o.wave < o.vouchWave := fun hlt => hn ⟨hc, hlt⟩
    omega
  case ahead2Fix hp hc hlt =>
    exact ⟨h1, by intro hc2 _; exact h2 hc2 (Or.inl hp), by simp, by simp, h5⟩
  case ahead2Skip hp hn =>
    exact ⟨h1, by intro hc2 _; exact h2 hc2 (Or.inl hp), by simp, by simp, h5⟩
  case vouchWrite hp hc x hr hs hpr hlt =>
    refine ⟨?_, ?_, by simp, ?_, h5⟩
    · intro y _ hy
      simp only [Option.some.injEq] at hy
      subst hy
      exact hpre _ (by simp)
    · intro _ hh
      simp only at hh
      rcases hh with hh | hh
      · exact absurd hh (pcAfter_ne P).1
      · exact absurd hh (pcAfter_ne P).2
    · intro hh
      exact pcAfter_word P hh
  case vouchBack hp hc hst hsw hn =>
    refine ⟨by simp, ?_, ?_, ?_, h5⟩
    · intro _ hh
      simp only at hh
      rcases hh with hh | hh
      · exact absurd hh (pcAfter_ne P).1
      · exact absurd hh (pcAfter_ne P).2
    · intro hc2 _ hr hs hpr
      simp only at hr hs hpr ⊢
      have hle := h2 hc2 (Or.inr hp)
      cases hrr : o.right with
      | none => rw [hrr] at hr; simp at hr
      | some x =>
        have h6 := hn x hrr
        have h7 : ¬ o.vouchWave < o.wave := fun hlt => h6 ⟨hs, hpr, hlt⟩
        omega
    · intro hh
      exact pcAfter_word P hh
  case vouchSkip hp hn =>
    refine ⟨h1, ?_, ?_, ?_, h5⟩
    · intro _ hh
      simp only at hh
      rcases hh with hh | hh
      · exact absurd hh (pcAfter_ne P).1
      · exact absurd hh (pcAfter_ne P).2
    · intro hc _ hr hs hpr
      simp only at hr hs hpr ⊢
      have hle := h2 hc (Or.inr hp)
      cases hrr : o.right with
      | none => rw [hrr] at hr; simp at hr
      | some x =>
        have h6 := hn hc x hrr
        have h7 : ¬ o.vouchWave < o.wave := fun hlt => h6 ⟨hs, hpr, hlt⟩
        omega
    · intro hh
      exact pcAfter_word P hh
  case wordRead hp Y hY =>
    refine ⟨h1, by simp [hp], ?_, ?_, ?_⟩
    · intro hc _ hr hs hpr
      exact h3 hc hp hr hs hpr
    · intro _
      exact h4 hp
    · intro Z c hc
      simp only at hc
      rcases mem_zip_snoc hc with hc2 | ⟨hc2, hc3⟩
      · exact h5 Z c hc2
      · simp only at hc2 hc3
        rw [hY] at hc2
        cases hc2
        rw [hc3]
        exact hsays Y
  case wordWrite hp hn x hs hpr ha hlt => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case wordBack hp hn hr => exact ⟨h1, by simp, by simp, by simp, h5⟩
  case wordSkip hp hn => exact ⟨h1, by simp, by simp, by simp, h5⟩

/-! ### What a work process holds -/

theorem letGo_length (used : List Nat) (top : Nat) : (letGo used top).length = used.length := by
  unfold letGo
  split <;> simp

theorem dUsed2_length {s : State} {W : Work} {w : WorkL} {n : Nat} (hu : w.used.length = n)
    (hc : w.copies.length = n) : (dUsed2 s W w).length = n := by
  unfold dUsed2 dUsed1 dNums
  split <;> simp [letGo_length, hu, hc]

/-- What is true of what work process `W` holds, in a record `L`. -/
structure WorkLocal (L : List Event) (W : Work) (w : WorkL) : Prop where
  /-- What it has read at its gate is good. -/
  read : ∀ Y c, (Y, c) ∈ (gateList P W).zip w.copies → SaysGood P L Y c
  /-- After its gate opened and before it ends the cycle: everything it read names the state
  it found, each no more than `FEW` behind the newest. -/
  opened : (w.pc = WPc.reread ∨ w.pc = WPc.content ∨ w.pc = WPc.mark ∨ w.pc = WPc.count) →
    w.copies.length = (gateList P W).length
      ∧ ∀ c ∈ w.copies, c.st = some w.cur ∧ w.newest ≤ c.num + P.few
  usedLe : w.used.length ≤ (gateList P W).length
  usedEq : w.pc ≠ WPc.fresh → w.used.length = (gateList P W).length
  copiesLe : w.copies.length ≤ (gateList P W).length

theorem WorkLocal.mono {L L2 : List Event} (hL : ∀ e, e ∈ L → e ∈ L2) {W : Work} {w : WorkL}
    (h : WorkLocal P L W w) : WorkLocal P L2 W w :=
  { read := fun Y c hc => saysGood_mono P hL (h.read Y c hc)
    opened := h.opened
    usedLe := h.usedLe
    usedEq := h.usedEq
    copiesLe := h.copiesLe }

theorem workLocal_born (L : List Event) (W : Work) (wrote : Option St) (cyc : Nat) :
    WorkLocal P L W (WorkL.born wrote cyc) :=
  { read := by intro Y c h; simp [WorkL.born] at h
    opened := by intro h; simp [WorkL.born] at h
    usedLe := by simp [WorkL.born]
    usedEq := by intro h; simp [WorkL.born] at h
    copiesLe := by simp [WorkL.born] }

theorem endCycle_pc (w : WorkL) : (endCycle w).pc = WPc.idle := rfl
theorem endCycle_used (w : WorkL) : (endCycle w).used = w.used := rfl
theorem endCycle_copies (w : WorkL) : (endCycle w).copies = w.copies := rfl

theorem workLocal_end {L : List Event} {W : Work} {w : WorkL}
    (hr : ∀ Y c, (Y, c) ∈ (gateList P W).zip w.copies → SaysGood P L Y c)
    (hu : w.used.length = (gateList P W).length)
    (hc : w.copies.length ≤ (gateList P W).length) : WorkLocal P L W (endCycle w) :=
  { read := hr
    opened := by intro h; simp [endCycle_pc] at h
    usedLe := by rw [endCycle_used]; omega
    usedEq := by intro _; rw [endCycle_used]; exact hu
    copiesLe := hc }

/-- One step of a work process keeps `WorkLocal`. -/
theorem WorkLocal.step {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event} {L : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre)
    (hsays : ∀ Y, SaysGood P L Y (saysF P s Y))
    (h : WorkLocal P L W w) : WorkLocal P L W w2 := by
  obtain ⟨h1, h2, h3, h4, h5⟩ := h
  cases eff
  case freshRead hp Y hY =>
    have hlt : w.used.length < (gateList P W).length := by
      have := List.getElem?_eq_some_iff.mp hY
      exact this.1
    refine ⟨h1, ?_, by simp; omega, ?_, h5⟩
    · intro hh
      simp only at hh
      split at hh <;> simp at hh
    · intro hh
      simp only at hh ⊢
      split at hh
      · simp at hh
      · simp; omega
  case freshDone hp hn =>
    have hle := length_le_of_getElem?_none hn
    exact ⟨h1, by simp, h3, by intro _; simp only; omega, h5⟩
  case idle hp =>
    exact ⟨by simp, by simp, h3, by intro _; exact h4 (by simp [hp]), by simp⟩
  case gateRead hp Y hY =>
    have hlt : w.copies.length < (gateList P W).length := by
      have := List.getElem?_eq_some_iff.mp hY
      exact this.1
    refine ⟨?_, by simp [hp], h3, by intro _; exact h4 (by simp [hp]), by simp; omega⟩
    intro Z d hd
    simp only at hd
    rcases mem_zip_snoc hd with hd2 | ⟨hd2, hd3⟩
    · exact h1 Z d hd2
    · simp only at hd2 hd3
      rw [hY] at hd2
      cases hd2
      rw [hd3]
      exact hsays Y
  case decide hp hn =>
    have hle := length_le_of_getElem?_none hn
    have hce : w.copies.length = (gateList P W).length := by omega
    have hue : w.used.length = (gateList P W).length := h4 (by simp [hp])
    have hu2 : (dUsed2 s W w).length = (gateList P W).length := dUsed2_length hue hce
    have hhu : (dHeld P s W w).used.length = (gateList P W).length := by
      simp only [dHeld]
      split
      · simp [dNums, hce]
      · exact hu2
    unfold dWork
    split
    next hc =>
      simp only [Bool.and_eq_true] at hc
      refine ⟨h1, ?_, by simp only; omega, by intro _; exact hhu, h5⟩
      intro _
      refine ⟨hce, ?_⟩
      intro d hd
      have hall := all_zipWith _ hc.1 (by omega) d hd
      obtain ⟨u, _, hu⟩ := hall
      have hs := isFresh_spec hu
      exact ⟨hs.2.1, hs.2.2.2⟩
    next => exact workLocal_end P h1 hhu h5
  case reread hp hf =>
    refine ⟨h1, fun _ => h2 (Or.inl hp), h3, by intro _; exact h4 (by simp [hp]), h5⟩
  case content hp hf =>
    refine ⟨h1, fun _ => h2 (Or.inr (Or.inl hp)), h3, by intro _; exact h4 (by simp [hp]), h5⟩
  case giveUp hp =>
    refine workLocal_end P h1 (h4 ?_) h5
    rcases hp with hp | hp | hp | hp <;> simp [hp]
  case mark hp hg =>
    exact ⟨h1, by simp, h3, by intro _; exact h4 (by simp [hp]), h5⟩
  case store hp =>
    exact ⟨h1, by simp, h3, by intro _; exact h4 (by simp [hp]), h5⟩
  case finish hp =>
    exact workLocal_end P h1 (h4 (by simp [hp])) h5
  case count hp hg =>
    exact workLocal_end P h1 (h4 (by simp [hp])) h5

end OneAgent
