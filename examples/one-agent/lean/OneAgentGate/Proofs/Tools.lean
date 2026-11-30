/-
Proofs, second part: every action written out; lists; the record; and `Good`, what a word
or a vouch of an observer that does right stands for.
-/
import OneAgentGate.Proofs.Basic

namespace OneAgent

variable (P : Params)

/-! ### Every action -/

/-- What an action is, and what it leaves. -/
inductive StepEff (s s' : State) : Prop where
  | obs (X : Name) (k : Nat) (v : Verdict) (st pr ab : Bool)
      (h : obsStep P s X k v st pr ab = some s')
  | work (W : Work) (go : Bool) (c : Nat) (h : workStep P s W go c = some s')
  | restartObs (X : Name) (hX : isObs P X = true) (hg : P.bad X = false) (hT : X ≠ [])
      (h : s' = { s with life := upd s.life X (s.life X + 1)
                         obs := upd s.obs X (upd (s.obs X) (s.life X + 1) Obs.born) })
  | restartWork (W : Work) (wrote : Option St) (hW : gateList P W ≠ [])
      (h : s' = { s with work := upd s.work W (WorkL.born wrote (s.work W).cyc) })
  | setWork (W : Work) (f : WFile) (h : s' = { s with workF := upd s.workF W f })
  | setContent (W : Work) (c : Nat) (h : s' = { s with contentF := upd s.contentF W c })
  | wrongWave (X : Name) (n : Nat) (hb : P.bad X = true)
      (h : s' = { s with waveF := upd s.waveF X n })
  | wrongVouch (X : Name) (f : VFile) (hb : P.bad X = true)
      (h : s' = { s with vouchF := upd s.vouchF X f })
  | wrongRoll (X : Name) (f : VFile) (hb : P.bad X = true)
      (h : s' = { s with rollF := upd s.rollF X f })

theorem next_cases {s s' : State} {a : Action} (h : next P s a = some s') : StepEff P s s' := by
  cases a with
  | obs X k v st pr ab => exact StepEff.obs X k v st pr ab h
  | work W go c => exact StepEff.work W go c h
  | restartObs X =>
    simp only [next] at h
    split at h
    next hc =>
      simp only [Bool.and_eq_true, Bool.not_eq_true', List.isEmpty_eq_false_iff] at hc
      cases h
      exact StepEff.restartObs X hc.1.1 hc.1.2 hc.2 rfl
    next => cases h
  | restartWork W wrote =>
    simp only [next] at h
    split at h
    next => cases h
    next hc =>
      cases h
      exact StepEff.restartWork W wrote (by intro he; rw [he] at hc; simp at hc) rfl
  | setWork W f => simp only [next] at h; cases h; exact StepEff.setWork W f rfl
  | setContent W c => simp only [next] at h; cases h; exact StepEff.setContent W c rfl
  | wrongWave X n =>
    simp only [next] at h
    split at h
    next hc => cases h; exact StepEff.wrongWave X n hc rfl
    next => cases h
  | wrongVouch X f =>
    simp only [next] at h
    split at h
    next hc => cases h; exact StepEff.wrongVouch X f hc rfl
    next => cases h
  | wrongRoll X f =>
    simp only [next] at h
    split at h
    next hc => cases h; exact StepEff.wrongRoll X f hc rfl
    next => cases h

/-! ### Lists -/

theorem mem_zip_snoc {α β : Type} {m : List β} {c : β} :
    ∀ {l : List α} {p : α × β}, p ∈ l.zip (m ++ [c]) →
      p ∈ l.zip m ∨ (l[m.length]? = some p.1 ∧ p.2 = c) := by
  induction m with
  | nil =>
    intro l p h
    cases l with
    | nil => simp at h
    | cons a l2 =>
      simp at h
      right
      subst h
      simp
  | cons b m2 ih =>
    intro l p h
    cases l with
    | nil => simp at h
    | cons a l2 =>
      simp only [List.cons_append, List.zip_cons_cons, List.mem_cons] at h
      rcases h with h | h
      · left; subst h; simp
      · rcases ih h with h3 | ⟨h1, h2⟩
        · left; simp [h3]
        · right; simp [h1, h2]

theorem zip_cover {α β : Type} : ∀ {l : List α} {m : List β} {a : α},
    l.length ≤ m.length → a ∈ l → ∃ b, (a, b) ∈ l.zip m := by
  intro l
  induction l with
  | nil => intro m a _ h; simp at h
  | cons x l2 ih =>
    intro m a hl ha
    cases m with
    | nil => simp at hl
    | cons y m2 =>
      simp only [List.mem_cons] at ha
      rcases ha with ha | ha
      · exact ⟨y, by simp [ha]⟩
      · obtain ⟨b, hb⟩ := ih (by simpa using hl) ha
        exact ⟨b, by simp [hb]⟩

theorem mem_zip_both {α β : Type} : ∀ {l : List α} {m : List β} {a : α} {b : β},
    (a, b) ∈ l.zip m → a ∈ l ∧ b ∈ m := by
  intro l
  induction l with
  | nil => intro m a b h; simp at h
  | cons x l2 ih =>
    intro m a b h
    cases m with
    | nil => simp at h
    | cons y m2 =>
      simp only [List.zip_cons_cons, List.mem_cons, Prod.mk.injEq] at h
      rcases h with ⟨h1, h2⟩ | h
      · simp [h1, h2]
      · have h3 := ih h
        simp [h3.1, h3.2]

theorem length_le_of_getElem?_none {α : Type} {l : List α} {n : Nat} (h : l[n]? = none) :
    l.length ≤ n := by
  simpa using h

/-! ### The record -/

/-- A property of every event of a record together with what was recorded before it. -/
def LogAll (Q : Event → List Event → Prop) (L : List Event) : Prop :=
  ∀ pre e rest, L = pre ++ e :: rest → Q e rest

theorem logAll_nil (Q : Event → List Event → Prop) : LogAll Q [] := by
  intro pre e rest h
  simp at h

theorem logAll_cons {Q : Event → List Event → Prop} {L : List Event} {e : Event}
    (h : LogAll Q L) (he : Q e L) : LogAll Q (e :: L) := by
  intro pre e2 rest heq
  cases pre with
  | nil =>
    simp only [List.nil_append, List.cons.injEq] at heq
    obtain ⟨h1, h2⟩ := heq
    subst h1; subst h2
    exact he
  | cons a pre2 =>
    simp only [List.cons_append, List.cons.injEq] at heq
    exact h pre2 e2 rest heq.2

theorem logAll_append {Q : Event → List Event → Prop} {L : List Event} :
    ∀ (pre : List Event), LogAll Q L → (∀ e ∈ pre, ∀ r, Q e r) → LogAll Q (pre ++ L) := by
  intro pre
  induction pre with
  | nil => intro h _; simpa using h
  | cons a pre2 ih =>
    intro h hq
    exact logAll_cons (ih h (fun e he r => hq e (by simp [he]) r)) (hq a (by simp) _)

/-! ### What a word stands for -/

/-- `Good L h Y x n`: in the record `L`, the observer `Y`, which stands `h` levels above the
members of the rings at the bottom, has said the state `x` with the number `n`, and what it
said rests on what the observers beneath it that do right have said, each no more than
`FEW` behind the one that read it. -/
def Good (L : List Event) : Nat → Name → St → Nat → Prop
  | 0, Y, x, n => Event.found Y x n ∈ L
  | 1, Y, x, r =>
    Event.word Y x r ∈ L ∧ Event.found Y x r ∈ L
      ∧ ∀ i, i < P.width → P.bad (i :: Y) = false →
          ∃ n, r ≤ n + P.few ∧ Event.found (i :: Y) x n ∈ L
  | h + 2, Y, x, r =>
    Event.word Y x r ∈ L
      ∧ (∀ i, i < P.width → P.bad (i :: Y) = false →
          ∃ n, r ≤ n + P.few ∧ Good L (h + 1) (i :: Y) x n)
      ∧ (∀ i j, i < P.width → j < P.width → P.bad (j :: i :: Y) = false →
          ∃ n, r ≤ n + P.few ∧ Good L h (j :: i :: Y) x n)

theorem good_mono {L L2 : List Event} (hL : ∀ e, e ∈ L → e ∈ L2) :
    ∀ h Y x n, Good P L h Y x n → Good P L2 h Y x n := by
  have key : ∀ h, (∀ Y x n, Good P L h Y x n → Good P L2 h Y x n)
      ∧ (∀ Y x n, Good P L (h + 1) Y x n → Good P L2 (h + 1) Y x n) := by
    intro h
    induction h with
    | zero =>
      refine ⟨fun Y x n hg => ?_, fun Y x n hg => ?_⟩
      · simp only [Good] at hg ⊢
        exact hL _ hg
      · simp only [Good] at hg ⊢
        refine ⟨hL _ hg.1, hL _ hg.2.1, fun i hi hb => ?_⟩
        obtain ⟨m, hm1, hm2⟩ := hg.2.2 i hi hb
        exact ⟨m, hm1, hL _ hm2⟩
    | succ h ih =>
      refine ⟨ih.2, fun Y x n hg => ?_⟩
      simp only [Good] at hg ⊢
      refine ⟨hL _ hg.1, fun i hi hb => ?_, fun i j hi hj hb => ?_⟩
      · obtain ⟨m, hm1, hm2⟩ := hg.2.1 i hi hb
        exact ⟨m, hm1, ih.2 _ _ _ hm2⟩
      · obtain ⟨m, hm1, hm2⟩ := hg.2.2 i j hi hj hb
        exact ⟨m, hm1, ih.1 _ _ _ hm2⟩
  intro h
  exact (key h).1

/-- What was read of `Y` is good: if it names a state and `Y` does right, `Y` has said it. -/
def SaysGood (L : List Event) (Y : Name) (v : VFile) : Prop :=
  ∀ x, v.st = some x → P.bad Y = false → Good P L (P.levels - Y.length) Y x v.num

theorem saysGood_mono {L L2 : List Event} (hL : ∀ e, e ∈ L → e ∈ L2) {Y : Name} {v : VFile}
    (h : SaysGood P L Y v) : SaysGood P L2 Y v :=
  fun x hx hb => good_mono P hL _ _ _ _ (h x hx hb)

/-! ### Small facts -/

theorem agree_spec {few wave : Nat} {vals : List VFile} {x : St}
    (h : agree few wave vals = some x) :
    ∀ y ∈ vals, y.st = some x ∧ wave ≤ y.num + few ∧ y.num ≤ wave := by
  unfold agree at h
  split at h
  · cases h
  next v rest =>
    split at h
    · cases h
    next x2 hx2 =>
      split at h
      next hall =>
        cases h
        intro y hy
        have h3 := List.all_eq_true.mp hall y hy
        simpa [and_assoc] using h3
      next => cases h

theorem isFresh_spec {few : Nat} {x : St} {settled : Bool} {newest : Nat} {c : VFile} {u : Nat}
    (h : isFresh few x settled newest c u = true) :
    settled = true ∧ c.st = some x ∧ u < c.num ∧ newest ≤ c.num + few := by
  simpa [isFresh, and_assoc] using h

theorem all_zipWith {α β : Type} (f : α → β → Bool) : ∀ {l : List α} {m : List β},
    (List.zipWith f l m).all id = true → l.length ≤ m.length →
      ∀ a ∈ l, ∃ b ∈ m, f a b = true := by
  intro l
  induction l with
  | nil => intro m _ _ a ha; simp at ha
  | cons x l2 ih =>
    intro m h hl a ha
    cases m with
    | nil => simp at hl
    | cons y m2 =>
      simp only [List.zipWith_cons_cons, List.all_cons, id, Bool.and_eq_true] at h
      simp only [List.mem_cons] at ha
      rcases ha with ha | ha
      · exact ⟨y, by simp, by rw [ha]; exact h.1⟩
      · obtain ⟨b, hb1, hb2⟩ := ih h.2 (by simpa using hl) a ha
        exact ⟨b, by simp [hb1], hb2⟩

end OneAgent
