/-
Proofs, seventh part: a look that was vouched on comes after a look step; and the work's
second reads come before the beginning of its step, in the same cycle.
-/
import OneAgentGate.Proofs.OneStep

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-! ### A look comes after a look step -/

def QLook (e : Event) (rest : List Event) : Prop :=
  match e with
  | Event.found Y x _ => Event.looked Y x ∈ rest
  | _ => True

structure InvLook (s : State) : Prop where
  right : ∀ X k x, (s.obs X k).right = some x → Event.looked X x ∈ s.log
  log : LogAll QLook s.log

theorem ObsEff.right_cases {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    o2.right = o.right ∨ (∀ x, o2.right = some x → Event.looked X x ∈ pre) := by
  cases eff
  case look hpc =>
    right
    intro x hx
    simp only at hx
    rw [hx]
    simp
  all_goals exact Or.inl rfl

theorem ObsEff.found_cases {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) :
    (∃ x, pre = [Event.found X x o.wave] ∧ o.right = some x)
      ∨ (∀ e ∈ pre, ∀ Y x n, e ≠ Event.found Y x n) := by
  cases eff
  case vouchWrite hpc hc x hr hs hp hlt => exact Or.inl ⟨x, rfl, hr⟩
  case look hpc =>
    right
    intro e he
    simp only [List.mem_append] at he
    rcases he with he | he
    · split at he
      · simp only [List.mem_singleton] at he; subst he; simp
      · simp at he
    · split at he
      · simp only [List.mem_singleton] at he; subst he; simp
      · simp at he
  case wordWrite =>
    right
    intro e he
    simp only [List.mem_singleton] at he
    subst he
    simp
  all_goals (right; intro e he; simp at he)

theorem InvLook.step {s s2 : State} {a : Action} (inv : InvLook s) (h : next P s a = some s2) :
    InvLook s2 := by
  cases next_cases P h with
  | obs X k v st pr ab h =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    constructor
    · intro Y j x hx
      simp only [mkObs] at hx ⊢
      by_cases hY : Y = X
      · subst hY
        by_cases hj : j = k
        · subst hj
          simp only [upd_same] at hx
          rcases eff.right_cases P with hr | hr
          · rw [hr] at hx
            exact hmem _ (inv.right Y j x hx)
          · have := hr x hx
            simp [this]
        · simp only [upd_same, upd_other _ _ hj] at hx
          exact hmem _ (inv.right Y j x hx)
      · simp only [upd_other _ _ hY] at hx
        exact hmem _ (inv.right Y j x hx)
    · simp only [mkObs]
      rcases eff.found_cases P with ⟨x, hp, hr⟩ | hp
      · rw [hp]
        exact logAll_cons inv.log (by simp only [QLook]; exact inv.right X k x hr)
      · refine logAll_append pre inv.log ?_
        intro e he r
        cases e <;> simp only [QLook]
        case found Y x n => exact absurd rfl (hp _ he Y x n)
  | work W go c h =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    constructor
    · intro Y j x hx
      exact hmem _ (inv.right Y j x hx)
    · simp only [mkWork]
      refine logAll_append pre inv.log ?_
      intro e he r
      cases e <;> simp only [QLook]
      case found Y x n => exact absurd rfl ((work_pre_not P eff _ he).1 Y x n)
  | restartObs X hX hg hT h =>
    subst h
    refine ⟨?_, inv.log⟩
    intro Y j x hx
    simp only at hx ⊢
    by_cases hY : Y = X
    · subst hY
      by_cases hj : j = s.life Y + 1
      · subst hj
        simp [Obs.born] at hx
      · simp only [upd_same, upd_other _ _ hj] at hx
        exact inv.right Y j x hx
    · simp only [upd_other _ _ hY] at hx
      exact inv.right Y j x hx
  | restartWork W wrote hW h => subst h; exact ⟨inv.right, inv.log⟩
  | setWork W f h => subst h; exact ⟨inv.right, inv.log⟩
  | setContent W c h => subst h; exact ⟨inv.right, inv.log⟩
  | wrongWave X n hb h => subst h; exact ⟨inv.right, inv.log⟩
  | wrongVouch X f hb h => subst h; exact ⟨inv.right, inv.log⟩
  | wrongRoll X f hb h => subst h; exact ⟨inv.right, inv.log⟩

theorem invLook_reach {s : State} (h : Reach P s) : InvLook s := by
  induction h with
  | init => exact ⟨by intro X k x hx; simp [init, Obs.born] at hx, logAll_nil _⟩
  | step a _ hs ih => exact ih.step P hs

/-! ### The second reads come first -/

def QOwn (e : Event) (rest : List Event) : Prop :=
  match e with
  | Event.begin W c x _ =>
    (kindOf P W ≠ Kind.counter → Event.own W c x ∈ rest)
      ∧ (kindOf P W = Kind.world → Event.number W c x ∈ rest)
  | _ => True

/-- What a work that has read its state again holds, in a record `L`. -/
structure WorkOwn (L : List Event) (W : Work) (w : WorkL) : Prop where
  reread : w.pc = WPc.reread → kindOf P W ≠ Kind.counter
  content : w.pc = WPc.content → kindOf P W = Kind.world ∧ Event.own W w.cyc w.cur ∈ L
  mark : w.pc = WPc.mark → kindOf P W ≠ Kind.counter ∧ Event.own W w.cyc w.cur ∈ L
    ∧ (kindOf P W = Kind.world → Event.number W w.cyc w.cur ∈ L)
  count : w.pc = WPc.count → kindOf P W = Kind.counter

structure InvOwn (s : State) : Prop where
  work : ∀ W, WorkOwn P s.log W (s.work W)
  log : LogAll (QOwn P) s.log

theorem WorkOwn.mono {L L2 : List Event} (hL : ∀ e, e ∈ L → e ∈ L2) {W : Work} {w : WorkL}
    (h : WorkOwn P L W w) : WorkOwn P L2 W w :=
  { reread := h.reread
    content := fun hp => ⟨(h.content hp).1, hL _ (h.content hp).2⟩
    mark := fun hp => ⟨(h.mark hp).1, hL _ (h.mark hp).2.1, fun hk => hL _ ((h.mark hp).2.2 hk)⟩
    count := h.count }

theorem workOwn_idle {L : List Event} {W : Work} {w : WorkL} (h : w.pc = WPc.fresh ∨
    w.pc = WPc.idle ∨ w.pc = WPc.gate ∨ w.pc = WPc.store ∨ w.pc = WPc.finish) :
    WorkOwn P L W w := by
  constructor <;> intro hp <;> rcases h with h | h | h | h | h <;> rw [h] at hp <;> cases hp

theorem WorkOwn.step {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre)
    (h : WorkOwn P s.log W w) : WorkOwn P (pre ++ s.log) W w2 := by
  cases eff
  case freshRead hp Y hY =>
    refine workOwn_idle P ?_
    simp only
    split
    · exact Or.inl rfl
    · exact Or.inr (Or.inl rfl)
  case freshDone hp hn => exact workOwn_idle P (Or.inr (Or.inl rfl))
  case idle hp => exact workOwn_idle P (Or.inr (Or.inr (Or.inl rfl)))
  case gateRead hp Y hY => exact workOwn_idle P (Or.inr (Or.inr (Or.inl hp)))
  case decide hp hn =>
    unfold dWork
    split
    · constructor
      · intro hh hk
        simp only [hk] at hh
        cases hh
      · intro hh
        simp only at hh
        split at hh <;> cases hh
      · intro hh
        simp only at hh
        split at hh <;> cases hh
      · intro hh
        simp only at hh
        split at hh
        · assumption
        · cases hh
    · exact workOwn_idle P (Or.inr (Or.inl rfl))
  case reread hp hf =>
    have hk := h.reread hp
    constructor
    · intro hh
      simp only at hh
      split at hh <;> cases hh
    · intro hh
      simp only at hh ⊢
      split at hh
      next hw => exact ⟨hw, by simp⟩
      next => cases hh
    · intro hh
      simp only at hh ⊢
      split at hh
      next hw => cases hh
      next hw =>
        refine ⟨hk, by simp, ?_⟩
        intro hw2
        exact (hw hw2).elim
    · intro hh
      simp only at hh
      split at hh <;> cases hh
  case content hp hf =>
    have hc := h.content hp
    constructor
    · intro hh; cases hh
    · intro hh; cases hh
    · intro _
      simp only
      exact ⟨by rw [hc.1]; simp, by simp [hc.2], fun _ => by simp⟩
    · intro hh; cases hh
  case giveUp hp => exact workOwn_idle P (Or.inr (Or.inl rfl))
  case mark hp hg => exact workOwn_idle P (Or.inr (Or.inr (Or.inr (Or.inl rfl))))
  case store hp => exact workOwn_idle P (Or.inr (Or.inr (Or.inr (Or.inr rfl))))
  case finish hp => exact workOwn_idle P (Or.inr (Or.inl rfl))
  case count hp hg => exact workOwn_idle P (Or.inr (Or.inl rfl))

theorem InvOwn.step {s s2 : State} {a : Action} (inv : InvOwn P s) (h : next P s a = some s2) :
    InvOwn P s2 := by
  cases next_cases P h with
  | obs X k v st pr ab h =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    refine ⟨fun W => (inv.work W).mono P hmem, ?_⟩
    simp only [mkObs]
    refine logAll_append pre inv.log ?_
    intro e he r
    rcases eff.pre_cases P e he with ⟨x, rfl⟩ | ⟨w, rfl⟩ | ⟨x, n, rfl⟩ | ⟨x, n, rfl⟩ <;>
      simp [QOwn]
  | work W go c h =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    constructor
    · intro V
      simp only [mkWork]
      by_cases hV : V = W
      · subst hV
        simp only [upd_same]
        exact WorkOwn.step P eff (inv.work V)
      · simp only [upd_other _ _ hV]
        exact (inv.work V).mono P hmem
    · simp only [mkWork]
      rcases eff.pre_cases P with hp | ⟨hp, hpc⟩
      · refine logAll_append pre inv.log ?_
        intro e he r
        rcases hp e he with ⟨Y, i, rfl⟩ | ⟨Y, i, rfl⟩ | ⟨n, x, rfl⟩ | ⟨n, x, rfl⟩ <;> simp [QOwn]
      · rw [hp]
        refine logAll_cons inv.log ?_
        simp only [QOwn]
        rcases hpc with hpc | hpc
        · have hm := (inv.work W).mark hpc
          exact ⟨fun _ => hm.2.1, hm.2.2⟩
        · have hm := (inv.work W).count hpc
          exact ⟨fun hk => absurd hm hk, fun hk => by rw [hm] at hk; cases hk⟩
  | restartObs X hX hg hT h => subst h; exact ⟨inv.work, inv.log⟩
  | restartWork W wrote hW h =>
    subst h
    refine ⟨?_, inv.log⟩
    intro V
    simp only
    by_cases hV : V = W
    · subst hV
      simp only [upd_same]
      exact workOwn_idle P (Or.inl rfl)
    · simp only [upd_other _ _ hV]
      exact inv.work V
  | setWork W f h => subst h; exact ⟨inv.work, inv.log⟩
  | setContent W c h => subst h; exact ⟨inv.work, inv.log⟩
  | wrongWave X n hb h => subst h; exact ⟨inv.work, inv.log⟩
  | wrongVouch X f hb h => subst h; exact ⟨inv.work, inv.log⟩
  | wrongRoll X f hb h => subst h; exact ⟨inv.work, inv.log⟩

theorem invOwn_reach {s : State} (h : Reach P s) : InvOwn P s := by
  induction h with
  | init => exact ⟨fun W => workOwn_idle P (Or.inl rfl), logAll_nil _⟩
  | step a _ hs ih => exact ih.step P hs

end OneAgent
