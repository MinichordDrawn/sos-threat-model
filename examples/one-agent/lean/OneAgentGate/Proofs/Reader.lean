/-
Proofs, an extra: a second reader of a gate list. Every word in the record, of an observer
that does right, is `Good`; so whoever has read, of every observer of a gate list, a vouch
or word naming one state with a number no more than `FEW` behind some `N`, has the bound of
G2 from `N`.
-/
import OneAgentGate.Proofs.Descent
import OneAgentGate.Proofs.OneStep

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-- Every word in the record is good. (Only observers that do right record words.) -/
def InvWord (s : State) : Prop :=
  ∀ Y x r, Event.word Y x r ∈ s.log → Good P s.log (P.levels - Y.length) Y x r

/-- A word among what a step of an observer adds is the word that step writes. -/
theorem ObsEff.word_from {s : State} {X : Name} {o : Obs} {v : Verdict} {st pr : Bool}
    {o2 : Obs} {vf rf : VFile} {wf : Nat} {pre : List Event}
    (eff : ObsEff P s X o v st pr o2 vf rf wf pre) {Z : Name} {y : St} {n : Nat}
    (hm : Event.word Z y n ∈ pre) :
    Z = X ∧ n = o.wave ∧ pre = [Event.word X y o.wave] ∧ o.pc = OPc.word
      ∧ (wordReads P X)[o.copies.length]? = none ∧ o.stopped = false ∧ o.prompt = true
      ∧ agree P.few o.wave (wordVals P X o) = some y := by
  cases eff
  case wordWrite hpc hn x hs hp ha hlt =>
    simp only [List.mem_singleton, Event.word.injEq] at hm
    obtain ⟨rfl, rfl, rfl⟩ := hm
    exact ⟨rfl, rfl, rfl, hpc, hn, hs, hp, ha⟩
  case look hpc =>
    simp only [List.mem_append] at hm
    rcases hm with hm | hm
    · split at hm <;> simp at hm
    · split at hm <;> simp at hm
  all_goals simp at hm

theorem InvWord.step {s s2 : State} {a : Action} (invA : InvA P s) (inv : InvWord P s)
    (h : next P s a = some s2) : InvWord P s2 := by
  cases next_cases P h with
  | obs X k v st pr ab h =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    intro Y x r hw
    simp only [mkObs, List.mem_append] at hw ⊢
    rcases hw with hw | hw
    · obtain ⟨rfl, rfl, hp, hpc, hn, hs, hpr, ha⟩ := ObsEff.word_from P eff hw
      rw [hp]
      exact word_good P invA hpc hn hs hpr ha
    · exact good_mono P hmem _ _ _ _ (inv Y x r hw)
  | work W go c h =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h
    have hmem : ∀ e, e ∈ s.log → e ∈ pre ++ s.log := by intro e he; simp [he]
    intro Y x r hw
    simp only [mkWork, List.mem_append] at hw ⊢
    rcases hw with hw | hw
    · exact absurd rfl ((work_pre_not P eff _ hw).2.1 Y x r)
    · exact good_mono P hmem _ _ _ _ (inv Y x r hw)
  | restartObs X hX hg hT h => subst h; exact inv
  | restartWork W wrote hW h => subst h; exact inv
  | setWork W f h => subst h; exact inv
  | setContent W c h => subst h; exact inv
  | wrongWave X n hb h => subst h; exact inv
  | wrongVouch X f hb h => subst h; exact inv
  | wrongRoll X f hb h => subst h; exact inv

theorem invWord_reach {s : State} (h : Reach P s) : InvWord P s := by
  induction h with
  | init => intro Y x r hw; simp [init] at hw
  | step a hr hs ih => exact ih.step P (invA_reach P hr) hs

theorem record_grows_step {s s2 : State} {a : Action} (h : next P s a = some s2) :
    ∃ pre, s2.log = pre ++ s.log := by
  cases next_cases P h with
  | obs X k v st pr ab h =>
    obtain ⟨_, o2, vf, rf, wf, pre, rfl, _⟩ := obsStep_nf P h
    exact ⟨pre, rfl⟩
  | work W go c h =>
    obtain ⟨_, w2, wf, cf, pre, rfl, _⟩ := workStep_nf P h
    exact ⟨pre, rfl⟩
  | restartObs X hX hg hT h => subst h; exact ⟨[], rfl⟩
  | restartWork W wrote hW h => subst h; exact ⟨[], rfl⟩
  | setWork W f h => subst h; exact ⟨[], rfl⟩
  | setContent W c h => subst h; exact ⟨[], rfl⟩
  | wrongWave X n hb h => subst h; exact ⟨[], rfl⟩
  | wrongVouch X f hb h => subst h; exact ⟨[], rfl⟩
  | wrongRoll X f hb h => subst h; exact ⟨[], rfl⟩

/-- What a file of an observer that does right says has been recorded. -/
theorem read_recorded_reach {s : State} (h : Reach P s) {Y : Name} (hg : P.bad Y = false)
    {x : St} (hx : (saysF P s Y).st = some x) :
    said P Y x (saysF P s Y).num ∈ s.log := by
  have inv := invA_reach P h
  unfold saysF at hx ⊢
  unfold said
  split at hx
  next hr =>
    simp only [hr, ite_true]
    have h3 := inv.roll Y x hg hx
    exact good_word P h3.1 h3.2
  next hr =>
    simp only [hr]
    exact inv.vouch Y x hg hx

/-- The bound of G2 for any reader of a gate list. -/
theorem reader_bound_reach {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  have invW := invWord_reach P h
  have hq : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ Good P s.log (P.levels - Z.length) Z x n := by
    intro Z hZ hb
    obtain ⟨n, hn1, hn2⟩ := hread Z hZ hb
    refine ⟨n, hn1, ?_⟩
    unfold said at hn2
    split at hn2
    next hs => exact invW Z x n hn2
    next hs =>
      have h0 : P.levels - Z.length = 0 := by
        simp only [saysRoll, decide_eq_true_eq] at hs
        omega
      rw [h0]
      simpa [Good] using hn2
  obtain ⟨r, hr1, hr2⟩ := gate_from P hq hY hr
  exact ⟨r, good_found P hc hr2, hr1⟩

/-- Steps only add to the record, over a whole run of them. -/
theorem run_log {s : State} : ∀ (as : List Action) {s2 : State},
    run P s as = some s2 → ∃ pre, s2.log = pre ++ s.log := by
  intro as
  induction as generalizing s with
  | nil =>
    intro s2 hr
    simp only [run, Option.some.injEq] at hr
    subst hr
    exact ⟨[], rfl⟩
  | cons a rest ih =>
    intro s2 hr
    simp only [run] at hr
    split at hr
    next s3 hs3 =>
      obtain ⟨p1, h1⟩ := record_grows_step P hs3
      obtain ⟨p2, h2⟩ := ih hr
      exact ⟨p2 ++ p1, by rw [h2, h1, List.append_assoc]⟩
    next => cases hr

/-- A reader that read each file of a gate list at a moment of its own. -/
theorem reader_reads_reach {s : State} (h : Reach P s) {W : Work} {x : St} {N : Nat}
    (hread : ∀ Z, Z ∈ gateList P W → ∃ (t : State) (as : List Action), Reach P t
      ∧ run P t as = some s ∧ (saysF P t Z).st = some x ∧ N ≤ (saysF P t Z).num + P.few) :
    (∀ Z, Z ∈ gateList P W → P.bad Z = false → ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log)
      ∧ ∀ Y, Under P W Y → checks P Y = true → ChainRight P Y →
          ∃ m, Event.found Y x m ∈ s.log ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  have h1 : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ said P Z x n ∈ s.log := by
    intro Z hZ hb
    obtain ⟨t, as, ht, hrun, hx, hn⟩ := hread Z hZ
    obtain ⟨pre, hpre⟩ := run_log P as hrun
    refine ⟨(saysF P t Z).num, hn, ?_⟩
    rw [hpre]
    exact List.mem_append_right _ (read_recorded_reach P ht hb hx)
  exact ⟨h1, fun Y hY hc hr => reader_bound_reach P h h1 hY hc hr⟩

end OneAgent
