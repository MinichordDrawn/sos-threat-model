/-
Proofs, fourth part: the invariant behind G1, G2 and G5. In every state the model can
reach, what a vouch file or a word file of an observer that does right holds is `Good`; so
is everything read from such a file and still held; and every beginning of a step in the
record was made on good words of the whole gate list, each no more than `FEW` behind the
newest.
-/
import OneAgentGate.Proofs.Local

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-- What the record holds of a beginning of a step: every observer of the gate list that
does right had said that state, in what was recorded before, with a number no more than
`FEW` behind the newest. -/
def QGate (e : Event) (rest : List Event) : Prop :=
  match e with
  | Event.begin W _ x N =>
    ∀ Y, Y ∈ gateList P W → P.bad Y = false →
      ∃ n, N ≤ n + P.few ∧ Good P rest (P.levels - Y.length) Y x n
  | _ => True

structure InvA (s : State) : Prop where
  vouch : ∀ X x, P.bad X = false → (s.vouchF X).st = some x →
    Event.found X x (s.vouchF X).num ∈ s.log
  roll : ∀ X x, P.bad X = false → (s.rollF X).st = some x →
    rolls P X = true ∧ Good P s.log (P.levels - X.length) X x (s.rollF X).num
  obs : ∀ X k, ObsLocal P s.log X (s.obs X k)
  work : ∀ W, WorkLocal P s.log W (s.work W)
  gate : LogAll (QGate P) s.log

theorem invA_init : InvA P init :=
  { vouch := by intro X x _ h; simp [init] at h
    roll := by intro X x _ h; simp [init] at h
    obs := fun X k => obsLocal_born P _ X
    work := fun W => workLocal_born P _ W none 0
    gate := logAll_nil _ }

theorem InvA.says {s : State} (inv : InvA P s) (Y : Name) :
    SaysGood P s.log Y (saysF P s Y) := by
  intro x hx hb
  unfold saysF at hx ⊢
  split at hx
  next hr =>
    simp only [hr, ite_true]
    exact (inv.roll Y x hb hx).2
  next hr =>
    simp only [hr]
    have h0 : P.levels - Y.length = 0 := by
      simp only [saysRoll, decide_eq_true_eq] at hr
      omega
    rw [h0]
    simp only [Good]
    exact inv.vouch Y x hb hx

theorem rolls_spec {X : Name} (h : rolls P X = true) :
    isObs P X = true ∧ X.length < P.levels := by
  simp only [rolls, Bool.and_eq_true, decide_eq_true_eq] at h
  exact ⟨h.1.1, h.1.2⟩

theorem mem_members {X : Name} {i : Nat} (hX : X.length < P.levels) (hi : i < P.width) :
    i :: X ∈ members P X := by
  simp only [members, hX, ite_true, List.mem_map, List.mem_range]
  exact ⟨i, hi, rfl⟩

/-- A word written by an observer that does right is good. -/
theorem word_good {s : State} (inv : InvA P s) {X : Name} {k : Nat} {x : St}
    (hpc : (s.obs X k).pc = OPc.word)
    (hn : (wordReads P X)[(s.obs X k).copies.length]? = none)
    (hs : (s.obs X k).stopped = false) (hp : (s.obs X k).prompt = true)
    (ha : agree P.few (s.obs X k).wave (wordVals P X (s.obs X k)) = some x) :
    Good P (Event.word X x (s.obs X k).wave :: s.log) (P.levels - X.length) X x
      (s.obs X k).wave := by
  have hloc := inv.obs X k
  have hroll := rolls_spec P (hloc.rolls hpc)
  have hmem : ∀ e, e ∈ s.log → e ∈ Event.word X x (s.obs X k).wave :: s.log := by
    intro e he; simp [he]
  have hspec := agree_spec ha
  have hreads : ∀ Y, Y ∈ wordReads P X → P.bad Y = false →
      ∃ n, (s.obs X k).wave ≤ n + P.few
        ∧ Good P (Event.word X x (s.obs X k).wave :: s.log) (P.levels - Y.length) Y x n := by
    intro Y hY hb
    obtain ⟨c, hc⟩ := zip_cover (length_le_of_getElem?_none hn) hY
    have hc2 := (mem_zip_both hc).2
    have hc3 := hspec c (by simp [wordVals, hc2])
    exact ⟨c.num, hc3.2.1, good_mono P hmem _ _ _ _ (hloc.read Y c hc x hc3.1 hb)⟩
  have hlen := hroll.2
  match hh : P.levels - X.length with
  | 0 => omega
  | 1 =>
    simp only [Good]
    have hck : checks P X = true := by
      simp only [checks, Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq]
      exact ⟨hroll.1, Or.inr (by omega)⟩
    refine ⟨by simp, ?_, ?_⟩
    · have hown := hspec (ownSaid (s.obs X k)) (by simp [wordVals, hck])
      have hst := hown.1
      simp only [ownSaid] at hst
      split at hst
      next hc =>
        simp only [Bool.and_eq_true, beq_iff_eq] at hc
        have hf := hloc.stand x hc.1.1 hst
        have hr : (s.obs X k).right.isSome = true := hc.1.2
        have hw := hloc.atWord hck hpc hr hs hp
        rw [hw] at hf
        exact hmem _ hf
      next => cases hst
    · intro i hi hb
      obtain ⟨n, hn1, hn2⟩ := hreads (i :: X) (by
        simp only [wordReads, List.mem_append]
        exact Or.inl (mem_members P hlen hi)) hb
      have h0 : P.levels - (i :: X).length = 0 := by simp; omega
      rw [h0] at hn2
      simp only [Good] at hn2
      exact ⟨n, hn1, hn2⟩
  | h + 2 =>
    simp only [Good]
    refine ⟨by simp, ?_, ?_⟩
    · intro i hi hb
      obtain ⟨n, hn1, hn2⟩ := hreads (i :: X) (by
        simp only [wordReads, List.mem_append]
        exact Or.inl (mem_members P hlen hi)) hb
      have h0 : P.levels - (i :: X).length = h + 1 := by simp; omega
      rw [h0] at hn2
      exact ⟨n, hn1, hn2⟩
    · intro i j hi hj hb
      obtain ⟨n, hn1, hn2⟩ := hreads (j :: i :: X) (by
        simp only [wordReads, List.mem_append, List.mem_flatMap]
        exact Or.inr ⟨i :: X, mem_members P hlen hi,
          mem_members P (by simp; omega) hj⟩) hb
      have h0 : P.levels - (j :: i :: X).length = h := by simp; omega
      rw [h0] at hn2
      exact ⟨n, hn1, hn2⟩

theorem mem_zipWith_elim {α β γ : Type} (f : α → β → γ) : ∀ {l : List α} {m : List β} {e : γ},
    e ∈ List.zipWith f l m → ∃ a b, a ∈ l ∧ b ∈ m ∧ e = f a b := by
  intro l
  induction l with
  | nil => intro m e h; simp at h
  | cons x l2 ih =>
    intro m e h
    cases m with
    | nil => simp at h
    | cons y m2 =>
      simp only [List.zipWith_cons_cons, List.mem_cons] at h
      rcases h with h | h
      · exact ⟨x, y, by simp, by simp, h⟩
      · obtain ⟨a, b, ha, hb, he⟩ := ih h
        exact ⟨a, b, by simp [ha], by simp [hb], he⟩

/-- What a step of a work process can add to the record. -/
theorem WorkEff.pre_cases {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre) :
    (∀ e ∈ pre, (∃ Y i, e = Event.spent W Y i) ∨ (∃ Y i, e = Event.opened W Y i)
        ∨ (∃ n x, e = Event.own W n x) ∨ (∃ n x, e = Event.number W n x))
      ∨ (pre = [Event.begin W w.cyc w.cur w.newest] ∧ (w.pc = WPc.mark ∨ w.pc = WPc.count)) := by
  cases eff
  case mark hp hg => exact Or.inr ⟨rfl, Or.inl hp⟩
  case count hp hg => exact Or.inr ⟨rfl, Or.inr hp⟩
  case decide hp hn =>
    left
    intro e he
    simp only [dPre, List.mem_append] at he
    rcases he with he | he
    · split at he
      · obtain ⟨a, b, _, _, hab⟩ := mem_zipWith_elim _ he
        exact Or.inr (Or.inl ⟨_, _, hab⟩)
      · simp at he
    · split at he
      · obtain ⟨a, b, _, _, hab⟩ := mem_zipWith_elim _ he
        exact Or.inl ⟨_, _, hab⟩
      · simp at he
  case freshRead hp Y hY =>
    left; intro e he
    simp only [List.mem_singleton] at he
    exact Or.inl ⟨_, _, he⟩
  case reread hp hf =>
    left; intro e he
    simp only [List.mem_singleton] at he
    exact Or.inr (Or.inr (Or.inl ⟨_, _, he⟩))
  case content hp hf =>
    left; intro e he
    simp only [List.mem_singleton] at he
    exact Or.inr (Or.inr (Or.inr ⟨_, _, he⟩))
  all_goals (left; intro e he; simp at he)

theorem InvA.step {s s2 : State} {a : Action} (inv : InvA P s) (h : next P s a = some s2) :
    InvA P s2 := by
  have hsays := inv.says P
  cases next_cases P h with
  | obs X k v st pr ab h =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    have hpre : ∀ e, e ∈ pre → e ∈ pre ++ s.log := by intro e he; simp [he]
    refine ⟨?_, ?_, ?_, ?_, ?_⟩
    · intro Y x hb hst
      simp only [mkObs] at hst ⊢
      by_cases hY : Y = X
      · subst hY
        simp only [upd_same] at hst ⊢
        rcases eff.vouch_cases P with hv | hv | ⟨x2, hv, hp⟩
        · rw [hv] at hst ⊢
          exact hmem _ (inv.vouch Y x hb hst)
        · rw [hv.1] at hst; cases hst
        · rw [hv] at hst ⊢
          simp only [naming, Option.some.injEq] at hst ⊢
          subst hst
          rw [hp]
          simp
      · simp only [upd_other _ _ hY] at hst ⊢
        exact hmem _ (inv.vouch Y x hb hst)
    · intro Y x hb hst
      simp only [mkObs] at hst ⊢
      by_cases hY : Y = X
      · subst hY
        simp only [upd_same] at hst ⊢
        rcases eff.roll_cases P with hv | hv | ⟨x2, hv, hp, hpc, hn, hs, hpr, ha⟩
        · rw [hv] at hst ⊢
          have h3 := inv.roll Y x hb hst
          exact ⟨h3.1, good_mono P hmem _ _ _ _ h3.2⟩
        · rw [hv.1] at hst; cases hst
        · rw [hv] at hst ⊢
          simp only [naming, Option.some.injEq] at hst ⊢
          subst hst
          rw [hp]
          exact ⟨(inv.obs Y k).rolls hpc, word_good P inv hpc hn hs hpr ha⟩
      · simp only [upd_other _ _ hY] at hst ⊢
        have h3 := inv.roll Y x hb hst
        exact ⟨h3.1, good_mono P hmem _ _ _ _ h3.2⟩
    · intro Y j
      simp only [mkObs]
      by_cases hY : Y = X
      · subst hY
        by_cases hj : j = k
        · subst hj
          simp only [upd_same]
          exact ObsLocal.step P eff hpre (fun Z => saysGood_mono P hmem (hsays Z))
            ((inv.obs Y j).mono P hmem)
        · simp only [upd_same, upd_other _ _ hj]
          exact (inv.obs Y j).mono P hmem
      · simp only [upd_other _ _ hY]
        exact (inv.obs Y j).mono P hmem
    · intro W
      exact (inv.work W).mono P hmem
    · simp only [mkObs]
      refine logAll_append pre inv.gate ?_
      intro e he r
      rcases eff.pre_cases P e he with ⟨x, rfl⟩ | ⟨w, rfl⟩ | ⟨x, n, rfl⟩ | ⟨x, n, rfl⟩ <;>
        simp [QGate]
  | work W go c h =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    refine ⟨?_, ?_, ?_, ?_, ?_⟩
    · intro Y x hb hst
      exact hmem _ (inv.vouch Y x hb hst)
    · intro Y x hb hst
      have h3 := inv.roll Y x hb hst
      exact ⟨h3.1, good_mono P hmem _ _ _ _ h3.2⟩
    · intro Y j
      exact (inv.obs Y j).mono P hmem
    · intro V
      simp only [mkWork]
      by_cases hV : V = W
      · subst hV
        simp only [upd_same]
        exact WorkLocal.step P eff (fun Z => saysGood_mono P hmem (hsays Z))
          ((inv.work V).mono P hmem)
      · simp only [upd_other _ _ hV]
        exact (inv.work V).mono P hmem
    · simp only [mkWork]
      rcases eff.pre_cases P with hp | ⟨hp, hpc⟩
      · refine logAll_append pre inv.gate ?_
        intro e he r
        rcases hp e he with ⟨Y, i, rfl⟩ | ⟨Y, i, rfl⟩ | ⟨n, x, rfl⟩ | ⟨n, x, rfl⟩ <;> simp [QGate]
      · rw [hp]
        refine logAll_cons inv.gate ?_
        simp only [QGate]
        intro Y hY hb
        have hloc := inv.work W
        obtain ⟨hlen, hall⟩ := hloc.opened (by
          rcases hpc with hpc | hpc
          · exact Or.inr (Or.inr (Or.inl hpc))
          · exact Or.inr (Or.inr (Or.inr hpc)))
        obtain ⟨d, hd⟩ := zip_cover (Nat.le_of_eq hlen.symm) hY
        have hd2 := hall d (mem_zip_both hd).2
        exact ⟨d.num, hd2.2, hloc.read Y d hd _ hd2.1 hb⟩
  | restartObs X hX hg hT h =>
    subst h
    refine ⟨inv.vouch, inv.roll, ?_, inv.work, inv.gate⟩
    intro Y j
    simp only
    by_cases hY : Y = X
    · subst hY
      by_cases hj : j = s.life Y + 1
      · subst hj
        simp only [upd_same]
        exact obsLocal_born P _ Y
      · simp only [upd_same, upd_other _ _ hj]
        exact inv.obs Y j
    · simp only [upd_other _ _ hY]
      exact inv.obs Y j
  | restartWork W wrote hW h =>
    subst h
    refine ⟨inv.vouch, inv.roll, inv.obs, ?_, inv.gate⟩
    intro V
    simp only
    by_cases hV : V = W
    · subst hV
      simp only [upd_same]
      exact workLocal_born P _ V _ _
    · simp only [upd_other _ _ hV]
      exact inv.work V
  | setWork W f h =>
    subst h
    exact ⟨inv.vouch, inv.roll, inv.obs, inv.work, inv.gate⟩
  | setContent W c h =>
    subst h
    exact ⟨inv.vouch, inv.roll, inv.obs, inv.work, inv.gate⟩
  | wrongWave X n hb h =>
    subst h
    exact ⟨inv.vouch, inv.roll, inv.obs, inv.work, inv.gate⟩
  | wrongVouch X f hb h =>
    subst h
    refine ⟨?_, inv.roll, inv.obs, inv.work, inv.gate⟩
    intro Y x hg hst
    simp only at hst ⊢
    by_cases hY : Y = X
    · subst hY
      rw [hb] at hg
      cases hg
    · simp only [upd_other _ _ hY] at hst ⊢
      exact inv.vouch Y x hg hst
  | wrongRoll X f hb h =>
    subst h
    refine ⟨inv.vouch, ?_, inv.obs, inv.work, inv.gate⟩
    intro Y x hg hst
    simp only at hst ⊢
    by_cases hY : Y = X
    · subst hY
      rw [hb] at hg
      cases hg
    · simp only [upd_other _ _ hY] at hst ⊢
      exact inv.roll Y x hg hst

theorem invA_reach {s : State} (h : Reach P s) : InvA P s := by
  induction h with
  | init => exact invA_init P
  | step a _ hs ih => exact ih.step P hs

end OneAgent
