/-
Proofs, sixth part: the statements about one step (what a write number is, what adds a
look or a word to the record, what a look step sees, what the work's second reads see).
-/
import OneAgentGate.Proofs.InvA

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

theorem pre_unique {L pre pre2 : List Event} {M : List Event} (h1 : M = pre ++ L)
    (h2 : M = pre2 ++ L) : pre = pre2 :=
  List.append_cancel_right (h1.symm.trans h2)

/-- An action that is not a step of an observer or of a work leaves the record. -/
theorem next_other_log {s s2 : State} {a : Action} (h : next P s a = some s2)
    (ho : ∀ X k v st pr ab, a ≠ Action.obs X k v st pr ab)
    (hw : ∀ W go c, a ≠ Action.work W go c) : s2.log = s.log := by
  cases a with
  | obs X k v st pr ab => exact absurd rfl (ho X k v st pr ab)
  | work W go c => exact absurd rfl (hw W go c)
  | restartObs X => simp only [next] at h; split at h <;> cases h; rfl
  | restartWork W wrote => simp only [next] at h; split at h <;> cases h; rfl
  | setWork W f => simp only [next] at h; cases h; rfl
  | setContent W c => simp only [next] at h; cases h; rfl
  | wrongWave X n => simp only [next] at h; split at h <;> cases h; rfl
  | wrongVouch X f => simp only [next] at h; split at h <;> cases h; rfl
  | wrongRoll X f => simp only [next] at h; split at h <;> cases h; rfl

theorem not_mem_of_same {L pre : List Event} (h : L = pre ++ L) : pre = [] := by
  have h2 := congrArg List.length h
  simp at h2
  exact h2

/-! ### G3: what a write number is -/

theorem instance_step {s s2 : State} {a : Action} (hs : next P s a = some s2) {Y : Name}
    (hg : P.bad Y = false) :
    (s2.vouchF Y = s.vouchF Y ∨ (s2.vouchF Y).inst = (s.vouchF Y).inst + 1)
      ∧ (s2.rollF Y = s.rollF Y ∨ (s2.rollF Y).inst = (s.rollF Y).inst + 1) := by
  cases next_cases P hs with
  | obs X k v st pr ab h =>
    obtain ⟨_, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h
    simp only [mkObs]
    by_cases hY : Y = X
    · subst hY
      simp only [upd_same]
      constructor
      · rcases eff.vouch_cases P with hv | hv | ⟨x, hv, _⟩
        · exact Or.inl hv
        · exact Or.inr hv.2
        · exact Or.inr (by rw [hv]; rfl)
      · rcases eff.roll_cases P with hv | hv | ⟨x, hv, _⟩
        · exact Or.inl hv
        · exact Or.inr hv.2
        · exact Or.inr (by rw [hv]; rfl)
    · simp [upd_other _ _ hY]
  | work W go c h =>
    obtain ⟨_, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h
    simp [mkWork]
  | restartObs X hX hg2 hT h => subst h; exact ⟨Or.inl rfl, Or.inl rfl⟩
  | restartWork W wrote hW h => subst h; exact ⟨Or.inl rfl, Or.inl rfl⟩
  | setWork W f h => subst h; exact ⟨Or.inl rfl, Or.inl rfl⟩
  | setContent W c h => subst h; exact ⟨Or.inl rfl, Or.inl rfl⟩
  | wrongWave X n hb h => subst h; exact ⟨Or.inl rfl, Or.inl rfl⟩
  | wrongVouch X f hb h =>
    subst h
    have hY : Y ≠ X := by intro he; subst he; rw [hg] at hb; cases hb
    simp [upd_other _ _ hY]
  | wrongRoll X f hb h =>
    subst h
    have hY : Y ≠ X := by intro he; subst he; rw [hg] at hb; cases hb
    simp [upd_other _ _ hY]

/-! ### What a step of a work adds is never a look, a word or a look step -/

theorem work_pre_not {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre) :
    ∀ e ∈ pre, (∀ Y x n, e ≠ Event.found Y x n) ∧ (∀ Y x n, e ≠ Event.word Y x n)
      ∧ (∀ Y x, e ≠ Event.looked Y x) := by
  intro e he
  rcases eff.pre_cases P with hp | ⟨hp, _⟩
  · rcases hp e he with ⟨Y, i, rfl⟩ | ⟨Y, i, rfl⟩ | ⟨n, x, rfl⟩ | ⟨n, x, rfl⟩ <;> simp
  · rw [hp] at he
    simp only [List.mem_singleton] at he
    subst he
    simp

/-! ### G4: what adds a look or a word to the record -/

theorem again_vouch {s s2 : State} {a : Action} (hs : next P s a = some s2)
    {pre : List Event} (hp : s2.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.found Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.vouch ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).right = some x ∧ (s.obs Y k).wave = n := by
  cases a with
  | obs X k v st pr ab =>
    obtain ⟨_, o2, vf, rf, wf, pre2, rfl, eff⟩ := obsStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    cases eff
    case vouchWrite hpc hc x2 hr hst hpr hlt =>
      simp only [List.mem_singleton, Event.found.injEq] at hl
      obtain ⟨rfl, rfl, rfl⟩ := hl
      exact ⟨k, v, st, pr, ab, rfl, hpc, hst, hpr, hr, rfl⟩
    case look hpc =>
      simp only [List.mem_append] at hl
      rcases hl with hl | hl
      · split at hl <;> simp at hl
      · split at hl <;> simp at hl
    all_goals simp at hl
  | work W go c =>
    obtain ⟨_, w2, wf, cf, pre2, rfl, eff⟩ := workStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    exact absurd rfl ((work_pre_not P eff _ hl).1 Y x n)
  | restartObs X =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | restartWork W wrote =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setWork W f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setContent W c =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongWave X m =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongVouch X f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongRoll X f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl

theorem again_word {s s2 : State} {a : Action} (hs : next P s a = some s2)
    {pre : List Event} (hp : s2.log = pre ++ s.log)
    {Y : Name} {x : St} {n : Nat} (hl : Event.word Y x n ∈ pre) :
    ∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs Y k v st pr ab
      ∧ (s.obs Y k).pc = OPc.word ∧ (s.obs Y k).stopped = false ∧ (s.obs Y k).prompt = true
      ∧ (s.obs Y k).wave = n ∧ (checks P Y = true → (s.obs Y k).right = some x) := by
  cases a with
  | obs X k v st pr ab =>
    obtain ⟨_, o2, vf, rf, wf, pre2, rfl, eff⟩ := obsStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    cases eff
    case wordWrite hpc hn x2 hst hpr ha hlt =>
      simp only [List.mem_singleton, Event.word.injEq] at hl
      obtain ⟨rfl, rfl, rfl⟩ := hl
      refine ⟨k, v, st, pr, ab, rfl, hpc, hst, hpr, rfl, ?_⟩
      intro hck
      have hown := (agree_spec ha) (ownSaid (s.obs Y k)) (by simp [wordVals, hck])
      have h1 := hown.1
      simp only [ownSaid] at h1
      split at h1
      next hc =>
        simp only [Bool.and_eq_true, beq_iff_eq] at hc
        rw [hc.2, h1]
      next => cases h1
    case look hpc =>
      simp only [List.mem_append] at hl
      rcases hl with hl | hl
      · split at hl <;> simp at hl
      · split at hl <;> simp at hl
    all_goals simp at hl
  | work W go c =>
    obtain ⟨_, w2, wf, cf, pre2, rfl, eff⟩ := workStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    exact absurd rfl ((work_pre_not P eff _ hl).2.1 Y x n)
  | restartObs X =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | restartWork W wrote =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setWork W f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setContent W c =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongWave X m =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongVouch X f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongRoll X f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl

/-! ### What a look step sees -/

theorem lookRight_spec {s : State} {X : Name} {v : Verdict} {x : St}
    (h : lookRight P s X v = some x) :
    ∃ W, workOf P X = some W ∧ s.workF W = { st := x, marked := false } := by
  unfold lookRight at h
  split at h
  · split at h
    next W hW =>
      split at h
      · cases h
      next hm =>
        cases h
        refine ⟨W, hW, ?_⟩
        cases hf : s.workF W with
        | mk st marked =>
          rw [hf] at hm
          simp at hm
          simp [hm]
    next => cases h
  · cases h

theorem looked_step {s s2 : State} {a : Action} (hs : next P s a = some s2)
    {pre : List Event} (hp : s2.log = pre ++ s.log) {X : Name} {x : St}
    (hl : Event.looked X x ∈ pre) :
    (∃ (k : Nat) (v : Verdict) (st pr ab : Bool), a = Action.obs X k v st pr ab
        ∧ (s.obs X k).pc = OPc.look)
      ∧ ∃ W, workOf P X = some W ∧ s.workF W = { st := x, marked := false } := by
  cases a with
  | obs Y k v st pr ab =>
    obtain ⟨_, o2, vf, rf, wf, pre2, rfl, eff⟩ := obsStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    cases eff
    case look hpc =>
      simp only [List.mem_append] at hl
      rcases hl with hl | hl
      · split at hl
        next x2 hx2 =>
          simp only [List.mem_singleton, Event.looked.injEq] at hl
          obtain ⟨rfl, rfl⟩ := hl
          exact ⟨⟨k, v, st, pr, ab, rfl, hpc⟩, lookRight_spec P hx2⟩
        next => simp at hl
      · split at hl <;> simp at hl
    all_goals simp at hl
  | work W go c =>
    obtain ⟨_, w2, wf, cf, pre2, rfl, eff⟩ := workStep_nf P hs
    have hpp : pre = pre2 := pre_unique hp rfl
    subst hpp
    exact absurd rfl ((work_pre_not P eff _ hl).2.2 X x)
  | restartObs Y =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | restartWork W wrote =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setWork W f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | setContent W c =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongWave Y m =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongVouch Y f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl
  | wrongRoll Y f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2] at hp
    rw [not_mem_of_same hp] at hl
    simp at hl

/-! ### G5: what the work's second reads see -/

theorem dPre_mem {s : State} {W : Work} {w : WorkL} {e : Event} (he : e ∈ dPre P s W w) :
    (∃ Y i, e = Event.spent W Y i) ∨ (∃ Y i, e = Event.opened W Y i) := by
  simp only [dPre, List.mem_append] at he
  rcases he with he | he
  · split at he
    · obtain ⟨a, b, _, _, hab⟩ := mem_zipWith_elim _ he
      exact Or.inr ⟨_, _, hab⟩
    · simp at he
  · split at he
    · obtain ⟨a, b, _, _, hab⟩ := mem_zipWith_elim _ he
      exact Or.inl ⟨_, _, hab⟩
    · simp at he

theorem reads_step {s s2 : State} {a : Action} (hs : next P s a = some s2)
    {W : Work} {c : Nat} {x : St} :
    (s2.log = Event.own W c x :: s.log → s.workF W = { st := x, marked := false })
      ∧ (s2.log = Event.number W c x :: s.log → s.contentF W = x.2) := by
  cases a with
  | obs Y k v st pr ab =>
    obtain ⟨_, o2, vf, rf, wf, pre2, rfl, eff⟩ := obsStep_nf P hs
    constructor
    · intro h
      have h3 : (mkObs s Y k o2 vf rf wf pre2).log = [Event.own W c x] ++ s.log := by simpa using h
      have hpp : [Event.own W c x] = pre2 := pre_unique h3 rfl
      have hm := eff.pre_cases P (Event.own W c x) (by rw [← hpp]; simp)
      simp at hm
    · intro h
      have h3 : (mkObs s Y k o2 vf rf wf pre2).log = [Event.number W c x] ++ s.log := by
        simpa using h
      have hpp : [Event.number W c x] = pre2 := pre_unique h3 rfl
      have hm := eff.pre_cases P (Event.number W c x) (by rw [← hpp]; simp)
      simp at hm
  | work V go d =>
    obtain ⟨_, w2, wf, cf, pre2, rfl, eff⟩ := workStep_nf P hs
    constructor
    · intro h
      have h3 : (mkWork s V w2 wf cf pre2).log = [Event.own W c x] ++ s.log := by simpa using h
      have hpp : [Event.own W c x] = pre2 := pre_unique h3 rfl
      cases eff
      case reread hpc hf =>
        simp only [List.cons.injEq, Event.own.injEq, and_true] at hpp
        obtain ⟨rfl, _, rfl⟩ := hpp
        exact hf
      case decide hpc hn =>
        have hm := dPre_mem P (e := Event.own W c x) (by rw [← hpp]; simp)
        simp at hm
      all_goals simp at hpp
    · intro h
      have h3 : (mkWork s V w2 wf cf pre2).log = [Event.number W c x] ++ s.log := by
        simpa using h
      have hpp : [Event.number W c x] = pre2 := pre_unique h3 rfl
      cases eff
      case content hpc hf =>
        simp only [List.cons.injEq, Event.number.injEq, and_true] at hpp
        obtain ⟨rfl, _, rfl⟩ := hpp
        exact hf
      case decide hpc hn =>
        have hm := dPre_mem P (e := Event.number W c x) (by rw [← hpp]; simp)
        simp at hm
      all_goals simp at hpp
  | restartObs Y =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | restartWork V wrote =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | setWork V f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | setContent V d =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | wrongWave Y m =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | wrongVouch Y f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h
  | wrongRoll Y f =>
    have h2 := next_other_log P hs (by intros; simp) (by intros; simp)
    rw [h2]
    constructor <;> intro h <;> simpa using congrArg List.length h

end OneAgent
