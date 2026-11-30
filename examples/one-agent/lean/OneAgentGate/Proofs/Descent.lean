/-
Proofs, fifth part: from a good word down to the looks it rests on, and the bounds of G1
and G2.
-/
import OneAgentGate.Proofs.InvA

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-! ### Names -/

theorem suffix_step {A Z : Name} (h : A <:+ Z) (hl : A.length < Z.length) :
    ∃ i, (i :: A) <:+ Z := by
  obtain ⟨t, rfl⟩ := h
  rcases List.eq_nil_or_concat t with ht | ⟨t2, i, ht⟩
  · subst ht; simp at hl
  · subst ht
    exact ⟨i, t2, by simp⟩

theorem isObs_spec {Z : Name} (h : isObs P Z = true) :
    Z.length ≤ P.levels ∧ ∀ i, i ∈ Z → i < P.width := by
  simp only [isObs, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true] at h
  exact h

theorem isObs_suffix {A Z : Name} (hZ : isObs P Z = true) (h : A <:+ Z) : isObs P A = true := by
  have hz := isObs_spec P hZ
  simp only [isObs, Bool.and_eq_true, decide_eq_true_eq, List.all_eq_true]
  refine ⟨Nat.le_trans h.length_le hz.1, ?_⟩
  intro i hi
  exact hz.2 i (h.subset hi)

theorem digit_lt {i : Nat} {A Z : Name} (hZ : isObs P Z = true) (h : (i :: A) <:+ Z) :
    i < P.width :=
  (isObs_spec P hZ).2 i (h.subset (by simp))

theorem suffix_same_length {A B Z : Name} (hA : A <:+ Z) (hB : B <:+ Z)
    (hl : A.length = B.length) : A = B :=
  (List.suffix_of_suffix_length_le hA hB (Nat.le_of_eq hl)).eq_of_length hl

/-! ### Down from a good word -/

/-- From a good word of `Y`, with nobody doing wrong between `Y` and `Z` or at `Z`: what
`Z` said is good, and no more than `FEW` for every two levels behind, rounded up. -/
theorem descend (L : List Event) : ∀ (δ : Nat) (Y Z : Name) (x : St) (n : Nat),
    Y <:+ Z → Z.length = Y.length + δ → isObs P Z = true →
    (∀ A : Name, A <:+ Z → Y.length < A.length → P.bad A = false) →
    Good P L (P.levels - Y.length) Y x n →
    ∃ m, n ≤ m + P.few * ((δ + 1) / 2) ∧ Good P L (P.levels - Z.length) Z x m := by
  intro δ
  induction δ using Nat.strongRecOn with
  | _ δ ih =>
    intro Y Z x n hYZ hlen hZ hgood hG
    have hzl := (isObs_spec P hZ).1
    match δ, ih, hlen with
    | 0, _, hlen =>
      have hY : Y = Z := hYZ.eq_of_length (by omega)
      subst hY
      exact ⟨n, by omega, hG⟩
    | 1, _, hlen =>
      obtain ⟨i, hi⟩ := suffix_step hYZ (by omega)
      have hZe : i :: Y = Z := hi.eq_of_length (by simp; omega)
      subst hZe
      have hiw := digit_lt P hZ hi
      have hb := hgood (i :: Y) (List.suffix_refl _) (by simp)
      match hh : P.levels - Y.length, hG with
      | 0, _ => simp at hzl; omega
      | 1, hG =>
        simp only [Good] at hG
        obtain ⟨m, hm1, hm2⟩ := hG.2.2 i hiw hb
        have h0 : P.levels - (i :: Y).length = 0 := by simp; omega
        rw [h0]
        simp only [Good]
        exact ⟨m, by simpa using hm1, hm2⟩
      | h + 2, hG =>
        simp only [Good] at hG
        obtain ⟨m, hm1, hm2⟩ := hG.2.1 i hiw hb
        have h0 : P.levels - (i :: Y).length = h + 1 := by simp; omega
        rw [h0]
        exact ⟨m, by simpa using hm1, hm2⟩
    | δ + 2, ih, hlen =>
      obtain ⟨i, hi⟩ := suffix_step hYZ (by omega)
      obtain ⟨j, hj⟩ := suffix_step hi (by simp; omega)
      have hiw := digit_lt P hZ hi
      have hjw := digit_lt P hZ hj
      have hb := hgood (j :: i :: Y) hj (by simp; omega)
      have hjl := hj.length_le
      match hh : P.levels - Y.length, hG with
      | 0, _ => simp at hjl; omega
      | 1, _ => simp at hjl; omega
      | h + 2, hG =>
        simp only [Good] at hG
        obtain ⟨n2, hn1, hn2⟩ := hG.2.2 i j hiw hjw hb
        have h0 : P.levels - (j :: i :: Y).length = h := by simp; omega
        rw [← h0] at hn2
        obtain ⟨m, hm1, hm2⟩ := ih δ (by omega) (j :: i :: Y) Z x n2 hj (by simp; omega) hZ
          (fun A hA hl => hgood A hA (by simp at hl; omega)) hn2
        refine ⟨m, ?_, hm2⟩
        have e : (δ + 2 + 1) / 2 = (δ + 1) / 2 + 1 := by omega
        rw [e, Nat.mul_add, Nat.mul_one]
        omega

/-! ### The gate list -/

theorem heads_len {W : Work} {h : Name} (hh : h ∈ heads P W) : h.length = headLen P := by
  unfold heads at hh
  unfold headLen
  split at hh
  next hl =>
    simp only [hl, ite_true]
    cases W <;> simp at hh
    subst hh
    rfl
  next hl =>
    simp only [hl, ite_false]
    simp only [List.mem_filter] at hh
    have hm := hh.1
    simp only [members] at hm
    split at hm
    · simp only [List.mem_map, List.mem_range] at hm
      obtain ⟨i, _, rfl⟩ := hm
      rfl
    · simp at hm

theorem head_mem_gate {W : Work} {h : Name} (hh : h ∈ heads P W) : h ∈ gateList P W := by
  simp only [gateList, List.mem_flatMap]
  exact ⟨h, hh, by simp⟩

theorem member_mem_gate {W : Work} {h : Name} {i : Nat} (hh : h ∈ heads P W)
    (hi : i < P.width) : i :: h ∈ gateList P W := by
  simp only [gateList, List.mem_flatMap]
  exact ⟨h, hh, by simp; exact hi⟩

/-! ### The bounds -/

/-- From good words of the whole gate list, each no more than `FEW` behind `N`, down a way
on which nobody does wrong. -/
theorem gate_from {rest : List Event} {W : Work} {x : St} {N : Nat}
    (hq : ∀ Z, Z ∈ gateList P W → P.bad Z = false →
      ∃ n, N ≤ n + P.few ∧ Good P rest (P.levels - Z.length) Z x n)
    {Y : Name} (hY : Under P W Y) (hr : ChainRight P Y) :
    ∃ r, N ≤ r + P.few * lagRight (depth P Y) ∧ Good P rest (P.levels - Y.length) Y x r := by
  obtain ⟨hYo, H, hH, hHY⟩ := hY
  have hHl := heads_len P hH
  by_cases hlen : Y.length = H.length
  · have hYH : H = Y := hHY.eq_of_length hlen.symm
    subst hYH
    obtain ⟨n, hn1, hn2⟩ := hq H (head_mem_gate P hH)
      (hr H (List.suffix_refl _) (by omega))
    refine ⟨n, ?_, hn2⟩
    have hd : depth P H = 0 := by simp [depth, hHl]
    simp only [hd, lagRight]
    omega
  · have hlt : H.length < Y.length := by
      have := hHY.length_le
      omega
    obtain ⟨i, hi⟩ := suffix_step hHY hlt
    have hiw := digit_lt P hYo hi
    obtain ⟨n, hn1, hn2⟩ := hq (i :: H) (member_mem_gate P hH hiw)
      (hr (i :: H) hi (by simp; omega))
    have hil := hi.length_le
    obtain ⟨m, hm1, hm2⟩ := descend P rest (Y.length - (i :: H).length) (i :: H) Y x n hi
      (by simp at hil ⊢; omega) hYo
      (fun A hA hl2 => hr A hA (by simp at hl2; omega)) hn2
    refine ⟨m, ?_, hm2⟩
    have hd : depth P Y = Y.length - (i :: H).length + 1 := by
      simp only [depth, List.length_cons]
      simp at hil
      omega
    have e : lagRight (depth P Y) = (Y.length - (i :: H).length + 1) / 2 + 1 := by
      rw [hd]; rfl
    rw [e, Nat.mul_add, Nat.mul_one]
    omega

theorem gate_good {s : State} (inv : InvA P s) {pre rest : List Event} {W : Work} {c : Nat}
    {x : St} {N : Nat} (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hr : ChainRight P Y) :
    ∃ r, N ≤ r + P.few * lagRight (depth P Y) ∧ Good P rest (P.levels - Y.length) Y x r := by
  have hq := inv.gate pre _ rest hl
  simp only [QGate] at hq
  exact gate_from P hq hY hr

theorem good_found {L : List Event} {Y : Name} {x : St} {m : Nat} (hc : checks P Y = true)
    (h : Good P L (P.levels - Y.length) Y x m) : Event.found Y x m ∈ L := by
  simp only [checks, Bool.and_eq_true, Bool.or_eq_true, decide_eq_true_eq] at hc
  rcases hc.2 with hl | hl
  · have h0 : P.levels - Y.length = 0 := by omega
    rw [h0] at h
    simpa [Good] using h
  · have h0 : P.levels - Y.length = 1 := by omega
    rw [h0] at h
    simp only [Good] at h
    exact h.2.1

theorem good_word {L : List Event} {Y : Name} {x : St} {m : Nat} (hc : rolls P Y = true)
    (h : Good P L (P.levels - Y.length) Y x m) : Event.word Y x m ∈ L := by
  have hl := (rolls_spec P hc).2
  match hh : P.levels - Y.length, h with
  | 0, _ => omega
  | 1, h => simp only [Good] at h; exact h.1
  | k + 2, h => simp only [Good] at h; exact h.1

theorem chain_found {s : State} (hs : Reach P s) {pre rest : List Event} {W : Work} {c : Nat}
    {x : St} {N : Nat} (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  obtain ⟨r, hr1, hr2⟩ := gate_good P (invA_reach P hs) hl hY hr
  exact ⟨r, good_found P hc hr2, hr1⟩

theorem chain_word {s : State} (hs : Reach P s) {pre rest : List Event} {W : Work} {c : Nat}
    {x : St} {N : Nat} (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : rolls P Y = true) (hr : ChainRight P Y) :
    ∃ m, Event.word Y x m ∈ rest ∧ N ≤ m + P.few * lagRight (depth P Y) := by
  obtain ⟨r, hr1, hr2⟩ := gate_good P (invA_reach P hs) hl hY hr
  exact ⟨r, good_word P hc hr2, hr1⟩

/-- Past one observer that does wrong on the way down. -/
theorem past_found {s : State} (hs : Reach P s) {pre rest : List Event} {W : Work} {c : Nat}
    {x : St} {N : Nat} (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true)
    {A : Name} (hA : A <:+ Y) (hAh : headLen P ≤ A.length) (hAY : A.length < Y.length)
    (hrest : ∀ B : Name, B <:+ Y → headLen P ≤ B.length → B ≠ A → P.bad B = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagPast (depth P Y) (depth P A) := by
  have inv := invA_reach P hs
  have hYo := hY.1
  obtain ⟨_, H, hH, hHY⟩ := hY
  have hHl := heads_len P hH
  by_cases hAl : A.length = headLen P
  · -- the head does wrong: the work reads the head's member itself
    have hAH : A = H := suffix_same_length hA hHY (by omega)
    subst hAH
    have hq := inv.gate pre _ rest hl
    simp only [QGate] at hq
    obtain ⟨i, hi⟩ := suffix_step hHY hAY
    have hiw := digit_lt P hYo hi
    have hil := hi.length_le
    obtain ⟨n, hn1, hn2⟩ := hq (i :: A) (member_mem_gate P hH hiw)
      (hrest (i :: A) hi (by simp; omega) (by intro he; have := congrArg List.length he; simp at this))
    obtain ⟨m, hm1, hm2⟩ := descend P rest (Y.length - (i :: A).length) (i :: A) Y x n hi
      (by simp at hil ⊢; omega) hYo
      (fun B hB hl2 => hrest B hB (by simp at hl2; omega)
        (by intro he; subst he; simp at hl2; omega)) hn2
    refine ⟨m, good_found P hc hm2, ?_⟩
    have hd : depth P Y = Y.length - (i :: A).length + 1 := by
      simp only [depth, List.length_cons]
      simp at hil
      omega
    have hq0 : depth P A = 0 := by simp [depth, hAl]
    have e : lagPast (depth P Y) (depth P A)
        = (Y.length - (i :: A).length + 1) / 2 + 1 := by
      rw [hd, hq0]
      simp only [lagPast]
      omega
    rw [e, Nat.mul_add, Nat.mul_one]
    omega
  · -- a coordinator between does wrong: the one above it reads past it
    cases A with
    | nil => simp at hAl hAh; omega
    | cons a C =>
      have hCA : C <:+ a :: C := List.suffix_cons a C
      have hCY : C <:+ Y := hCA.trans hA
      have hCl : headLen P ≤ C.length := by simp at hAh hAl; omega
      have hHC : H <:+ C := List.suffix_of_suffix_length_le hHY hCY (by omega)
      have hCo := isObs_suffix P hYo hCY
      have hCr : ChainRight P C := by
        intro B hB hBl
        refine hrest B (hB.trans hCY) hBl ?_
        intro he
        subst he
        have := hB.length_le
        simp at this
        omega
      obtain ⟨r, hr1, hr2⟩ := gate_good P inv hl ⟨hCo, H, hH, hHC⟩ hCr
      obtain ⟨g, hg⟩ := suffix_step hA hAY
      have haw := digit_lt P hYo hA
      have hgw := digit_lt P hYo hg
      have hgl := hg.length_le
      have hzl := (isObs_spec P hYo).1
      have hgb : P.bad (g :: a :: C) = false :=
        hrest _ hg (by simp; omega) (by intro he; have := congrArg List.length he; simp at this)
      match hh : P.levels - C.length, hr2 with
      | 0, _ => simp at hgl; omega
      | 1, _ => simp at hgl; omega
      | h + 2, hr2 =>
        simp only [Good] at hr2
        obtain ⟨n2, hn1, hn2⟩ := hr2.2.2 a g haw hgw hgb
        have h0 : P.levels - (g :: a :: C).length = h := by simp; omega
        rw [← h0] at hn2
        obtain ⟨m, hm1, hm2⟩ := descend P rest (Y.length - (g :: a :: C).length) (g :: a :: C)
          Y x n2 hg (by simp at hgl ⊢; omega) hYo
          (fun B hB hl2 => hrest B hB (by simp at hl2; omega)
            (by intro he; subst he; simp at hl2; omega)) hn2
        refine ⟨m, good_found P hc hm2, ?_⟩
        have hdC : depth P C + 1 = depth P (a :: C) := by
          simp only [depth, List.length_cons]; omega
        have hdY : depth P Y = depth P (a :: C) + 1 + (Y.length - (g :: a :: C).length) := by
          simp only [depth, List.length_cons]
          simp at hgl hAh
          omega
        have e : lagPast (depth P Y) (depth P (a :: C))
            = lagRight (depth P C) + 1 + (Y.length - (g :: a :: C).length + 1) / 2 := by
          rw [hdY, ← hdC]
          simp only [lagPast, lagRight]
          omega
        rw [e, Nat.mul_add, Nat.mul_add, Nat.mul_one]
        omega

theorem lagRight_le_lagOne (d : Nat) : lagRight d ≤ lagOne d := by
  simp only [lagRight, lagOne]
  split <;> omega

theorem lagPast_le_lagOne {d q : Nat} (h : q < d) : lagPast d q ≤ lagOne d := by
  simp only [lagPast, lagOne]
  split <;> omega

theorem one_found (hone : OneWrong P) {s : State} (hs : Reach P s) {pre rest : List Event}
    {W : Work} {c : Nat} {x : St} {N : Nat} (hl : s.log = pre ++ Event.begin W c x N :: rest)
    {Y : Name} (hY : Under P W Y) (hc : checks P Y = true) (hg : P.bad Y = false) :
    ∃ m, Event.found Y x m ∈ rest ∧ N ≤ m + P.few * lagOne (depth P Y) := by
  by_cases hch : ChainRight P Y
  · obtain ⟨m, hm1, hm2⟩ := chain_found P hs hl hY hc hch
    exact ⟨m, hm1, Nat.le_trans hm2
      (Nat.add_le_add_left (Nat.mul_le_mul_left _ (lagRight_le_lagOne _)) _)⟩
  · have hex : ∃ A : Name, A <:+ Y ∧ headLen P ≤ A.length ∧ P.bad A = true := by
      apply Classical.byContradiction
      intro hne
      apply hch
      intro A hA hAl
      cases hb : P.bad A with
      | false => rfl
      | true => exact absurd ⟨A, hA, hAl, hb⟩ hne
    obtain ⟨A, hA, hAl, hAb⟩ := hex
    have hAY : A.length < Y.length := by
      have hle := hA.length_le
      by_cases he : A.length = Y.length
      · have := hA.eq_of_length he
        subst this
        rw [hg] at hAb
        cases hAb
      · omega
    obtain ⟨m, hm1, hm2⟩ := past_found P hs hl hY hc hA hAl hAY (by
      intro B hB hBl hne
      cases hb : P.bad B with
      | false => rfl
      | true => exact absurd (hone B A hb hAb) hne)
    have hq : depth P A < depth P Y := by
      simp only [depth]; omega
    exact ⟨m, hm1, Nat.le_trans hm2
      (Nat.add_le_add_left (Nat.mul_le_mul_left _ (lagPast_le_lagOne hq)) _)⟩

end OneAgent
