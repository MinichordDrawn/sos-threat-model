/-
Proofs, eighth part: G3. A work never opens its gate on a write of what an observer that
does right says, if it has opened on that write before or has counted it as used.

The invariant (`InvOnce`) says, of each work and each position of its gate list, how the
number it remembers (`used`), what it read at its gate (`copies`), the file as it stands and
the record stand to each other; and of the record, that no opening is on a write that was
opened on or counted as used before (`QOnce`).
-/
import OneAgentGate.Proofs.Own

set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false

namespace OneAgent

variable (P : Params)

/-! ### Lists -/

theorem getElem?_of_lt {α : Type} {l : List α} {p : Nat} (h : p < l.length) :
    ∃ a, l[p]? = some a :=
  ⟨l[p], List.getElem?_eq_getElem h⟩

/-- An element of a zipped list comes from one position of the two lists. -/
theorem mem_zipWith_pos {α β γ : Type} (f : α → β → γ) : ∀ {l : List α} {m : List β} {e : γ},
    e ∈ List.zipWith f l m → ∃ (q : Nat) (a : α) (b : β), l[q]? = some a ∧ m[q]? = some b ∧ e = f a b := by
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
      · exact ⟨0, x, y, by simp, by simp, h⟩
      · obtain ⟨q, a, b, ha, hb, he⟩ := ih h
        exact ⟨q + 1, a, b, by simpa using ha, by simpa using hb, he⟩

/-- What holds of all of a zipped list holds at each position. -/
theorem all_zipWith_pos {α β : Type} (f : α → β → Bool) :
    ∀ {l : List α} {m : List β} {p : Nat} {a : α} {b : β},
      (List.zipWith f l m).all id = true → l[p]? = some a → m[p]? = some b → f a b = true := by
  intro l
  induction l with
  | nil => intro m p a b _ h; simp at h
  | cons x l2 ih =>
    intro m p a b h ha hb
    cases m with
    | nil => simp at hb
    | cons y m2 =>
      simp only [List.zipWith_cons_cons, List.all_cons, id, Bool.and_eq_true] at h
      cases p with
      | zero =>
        simp only [List.getElem?_cons_zero, Option.some.injEq] at ha hb
        subst ha
        subst hb
        exact h.1
      | succ p2 =>
        simp only [List.getElem?_cons_succ] at ha hb
        exact ih h.2 ha hb

theorem foldl_max_ge (l : List Nat) :
    ∀ (a : Nat), a ≤ l.foldl Nat.max a ∧ ∀ n ∈ l, n ≤ l.foldl Nat.max a := by
  induction l with
  | nil => intro a; simp
  | cons x l2 ih =>
    intro a
    simp only [List.foldl_cons]
    have h1 := ih (Nat.max a x)
    have h2 : a ≤ Nat.max a x := Nat.le_max_left a x
    have h3 : x ≤ Nat.max a x := Nat.le_max_right a x
    refine ⟨Nat.le_trans h2 h1.1, ?_⟩
    intro n hn
    simp only [List.mem_cons] at hn
    rcases hn with hn | hn
    · subst hn
      exact Nat.le_trans h3 h1.1
    · exact h1.2 n hn

theorem le_maxOf {l : List Nat} {n : Nat} (h : n ∈ l) : n ≤ maxOf l :=
  (foldl_max_ge l 0).2 n h

/-- The record property for a zipped list put in front of a record. -/
theorem logAll_zipWith {α β : Type} {Q : Event → List Event → Prop} {L : List Event}
    (f : α → β → Event) : ∀ (l : List α) (m : List β), LogAll Q L →
      (∀ (p : Nat) (a : α) (b : β), l[p]? = some a → m[p]? = some b →
        Q (f a b) (List.zipWith f (l.drop (p + 1)) (m.drop (p + 1)) ++ L)) →
      LogAll Q (List.zipWith f l m ++ L) := by
  intro l
  induction l with
  | nil => intro m h _; simpa using h
  | cons x l2 ih =>
    intro m h hq
    cases m with
    | nil => simpa using h
    | cons y m2 =>
      simp only [List.zipWith_cons_cons, List.cons_append]
      refine logAll_cons (ih m2 h ?_) ?_
      · intro p a b ha hb
        have h3 := hq (p + 1) a b (by simpa using ha) (by simpa using hb)
        simpa using h3
      · have h3 := hq 0 x y (by simp) (by simp)
        simpa using h3

/-! ### The gate list names no observer twice -/

theorem heads_length {W : Work} {h : Name} (hh : h ∈ heads P W) :
    h.length = if P.levels < 2 then 0 else 1 := by
  unfold heads at hh
  split at hh
  next hl =>
    simp only [hl, ite_true]
    cases W
    · simp at hh
      subst hh
      rfl
    · simp at hh
  next hl =>
    simp only [hl, ite_false]
    have h1 := (List.mem_filter.mp hh).1
    unfold members at h1
    split at h1
    · simp only [List.mem_map] at h1
      obtain ⟨i, _, rfl⟩ := h1
      rfl
    · simp at h1

theorem heads_nodup (W : Work) : (heads P W).Nodup := by
  unfold heads
  split
  · cases W <;> simp
  · show List.Pairwise (fun a b => a ≠ b) _
    apply List.Pairwise.filter
    unfold members
    split
    · rw [List.pairwise_map]
      exact List.Pairwise.imp (fun hab heq => hab (List.cons.inj heq).1) List.nodup_range
    · simp

theorem gateList_nodup (W : Work) : (gateList P W).Nodup := by
  unfold gateList
  show List.Pairwise (fun a b => a ≠ b) _
  rw [List.pairwise_flatMap]
  constructor
  · intro hd _
    show List.Pairwise (fun a b => a ≠ b) (hd :: (List.range P.width).map (fun i => i :: hd))
    rw [List.pairwise_cons]
    constructor
    · intro y hy heq
      simp only [List.mem_map] at hy
      obtain ⟨i, _, hi⟩ := hy
      have h3 := congrArg List.length (heq.trans hi.symm)
      simp at h3
    · rw [List.pairwise_map]
      exact List.Pairwise.imp (fun hab heq => hab (List.cons.inj heq).1) List.nodup_range
  · refine List.Pairwise.imp_of_mem ?_ (heads_nodup P W)
    intro h1 h2 hm1 hm2 hne x hx y hy heq
    have l1 := heads_length P hm1
    have l2 := heads_length P hm2
    simp only [List.mem_cons, List.mem_map] at hx hy
    rcases hx with hx | ⟨i, _, hx⟩ <;> rcases hy with hy | ⟨j, _, hy⟩
    · exact hne (hx.symm.trans (heq.trans hy))
    · have h3 := congrArg List.length (hx.symm.trans (heq.trans hy.symm))
      simp only [List.length_cons] at h3
      omega
    · have h3 := congrArg List.length (hx.trans (heq.trans hy))
      simp only [List.length_cons] at h3
      omega
    · exact hne (List.cons.inj (hx.trans (heq.trans hy.symm))).2

/-- The gate list names no observer at two positions. -/
theorem gateList_inj {W : Work} {p q : Nat} {Y : Name} (hp : (gateList P W)[p]? = some Y)
    (hq : (gateList P W)[q]? = some Y) : p = q := by
  have hn := List.pairwise_iff_getElem.mp (gateList_nodup P W)
  obtain ⟨hp1, hp2⟩ := List.getElem?_eq_some_iff.mp hp
  obtain ⟨hq1, hq2⟩ := List.getElem?_eq_some_iff.mp hq
  rcases Nat.lt_trichotomy p q with h | h | h
  · exact absurd (hp2.trans hq2.symm) (hn p q hp1 hq1 h)
  · exact h
  · exact absurd (hq2.trans hp2.symm) (hn q p hq1 hp1 h)

/-! ### What the step that decides the gate does to `used` -/

theorem letGo_get {used : List Nat} {top p u1 : Nat} (h : (letGo used top)[p]? = some u1) :
    ∃ u, used[p]? = some u ∧ ∀ x, x ≤ u → x ≤ top → x ≤ u1 := by
  unfold letGo at h
  split at h
  · rw [List.getElem?_map] at h
    cases hu : used[p]? with
    | none => rw [hu] at h; simp at h
    | some u =>
      rw [hu] at h
      refine ⟨u, rfl, ?_⟩
      intro x h1 h2
      have h3 : Nat.min u top = u1 := by simpa using h
      rw [← h3]
      exact Nat.le_min.mpr ⟨h1, h2⟩
  · exact ⟨u1, h, fun x h1 _ => h1⟩

theorem dUsed1_get {w : WorkL} {p u : Nat} (hu : w.used[p]? = some u) :
    ∃ u1, (dUsed1 w)[p]? = some u1 ∧ ∀ x, x ≤ u → x ≤ maxOf (dNums w) → x ≤ u1 := by
  have hlt : p < (dUsed1 w).length := by
    unfold dUsed1
    rw [letGo_length]
    exact (List.getElem?_eq_some_iff.mp hu).1
  obtain ⟨u1, hu1⟩ := getElem?_of_lt hlt
  have hu2 : (letGo w.used (maxOf (dNums w)))[p]? = some u1 := hu1
  obtain ⟨u0, hu0, hx⟩ := letGo_get hu2
  rw [hu] at hu0
  cases hu0
  exact ⟨u1, hu1, hx⟩

theorem dNums_get {w : WorkL} {p : Nat} {c : VFile} (hc : w.copies[p]? = some c) :
    (dNums w)[p]? = some c.num := by
  simp [dNums, hc]

theorem copy_le_top {w : WorkL} {p : Nat} {c : VFile} (hc : w.copies[p]? = some c) :
    c.num ≤ maxOf (dNums w) := by
  apply le_maxOf
  unfold dNums
  exact List.mem_map.mpr ⟨c, List.mem_iff_getElem?.mpr ⟨p, hc⟩, rfl⟩

theorem dWork_used {s : State} {W : Work} {w : WorkL} {go : Bool} :
    (dWork P s W w go).used = if dMay P s W w = true then dNums w else dUsed2 s W w := by
  have h1 : (dWork P s W w go).used = (dHeld P s W w).used := by
    unfold dWork
    split <;> rfl
  exact h1.trans rfl

theorem dWork_copies {s : State} {W : Work} {w : WorkL} {go : Bool} :
    (dWork P s W w go).copies = w.copies := by
  unfold dWork
  split <;> rfl

theorem dWork_pc {s : State} {W : Work} {w : WorkL} {go : Bool} :
    (dWork P s W w go).pc ≠ WPc.fresh := by
  unfold dWork
  split
  · intro hh
    simp only at hh
    split at hh <;> cases hh
  · intro hh
    rw [endCycle_pc] at hh
    cases hh

/-- After the step that decides the gate, the number remembered at a position is at least
the number read there; or nothing was recorded and it is at least that number if the
number remembered before was. -/
theorem decide_copy {s : State} {W : Work} {w : WorkL} {p u3 : Nat} {c : VFile}
    (hc : w.copies[p]? = some c)
    (h3 : (if dMay P s W w = true then dNums w else dUsed2 s W w)[p]? = some u3) :
    c.num ≤ u3 ∨ (dPre P s W w = [] ∧ ∃ u, w.used[p]? = some u ∧ (c.num ≤ u → c.num ≤ u3)) := by
  split at h3
  · left
    rw [dNums_get hc] at h3
    cases h3
    exact Nat.le_refl _
  next hm =>
    unfold dUsed2 at h3
    split at h3
    · left
      obtain ⟨a, b, ha, hb, hab⟩ := List.getElem?_zipWith_eq_some.mp h3
      rw [dNums_get hc] at hb
      cases hb
      rw [← hab]
      exact Nat.le_max_right _ _
    next hch =>
      right
      refine ⟨by simp [dPre, hm, hch], ?_⟩
      have h4 : (letGo w.used (maxOf (dNums w)))[p]? = some u3 := h3
      obtain ⟨u, hu, hx⟩ := letGo_get h4
      exact ⟨u, hu, fun hle => hx _ hle (copy_le_top hc)⟩

/-- When the gate opens, the state found was `mine`, and at each position the number read
is above the number remembered. -/
theorem decide_may {s : State} {W : Work} {w : WorkL} (hm : dMay P s W w = true)
    {p u : Nat} {c : VFile} (hc : w.copies[p]? = some c) (hu : w.used[p]? = some u) :
    dChanged s W w = false ∧ ¬ c.num ≤ u := by
  obtain ⟨u1, hu1, hx⟩ := dUsed1_get hu
  unfold dMay at hm
  cases hch : dChanged s W w with
  | true =>
    exfalso
    have hu2 : (dUsed2 s W w)[p]? = some (Nat.max u1 c.num) := by
      have hd : dUsed2 s W w = List.zipWith Nat.max (dUsed1 w) (dNums w) := by
        simp [dUsed2, hch]
      rw [hd]
      exact List.getElem?_zipWith_eq_some.mpr ⟨u1, c.num, hu1, dNums_get hc, rfl⟩
    have hf := isFresh_spec (all_zipWith_pos _ hm hc hu2)
    have h5 : c.num ≤ Nat.max u1 c.num := Nat.le_max_right _ _
    omega
  | false =>
    have hu2 : (dUsed2 s W w)[p]? = some u1 := by
      have hd : dUsed2 s W w = dUsed1 w := by
        simp [dUsed2, hch]
      rw [hd]
      exact hu1
    have hf := isFresh_spec (all_zipWith_pos _ hm hc hu2)
    refine ⟨rfl, fun hle => ?_⟩
    have h5 := hx c.num hle (copy_le_top hc)
    omega

/-- What the step that decides the gate records comes from one position of the gate list
and of what was read. -/
theorem dPre_pos {s : State} {W : Work} {w : WorkL} {e : Event} (he : e ∈ dPre P s W w) :
    ∃ (q : Nat) (Y : Name) (c : VFile), (gateList P W)[q]? = some Y ∧ w.copies[q]? = some c
      ∧ (e = Event.opened W Y c.inst ∨ e = Event.spent W Y c.inst) := by
  simp only [dPre, List.mem_append] at he
  rcases he with he | he
  · split at he
    · obtain ⟨q, a, b, ha, hb, hab⟩ := mem_zipWith_pos _ he
      exact ⟨q, a, b, ha, hb, Or.inl hab⟩
    · simp at he
  · split at he
    · obtain ⟨q, a, b, ha, hb, hab⟩ := mem_zipWith_pos _ he
      exact ⟨q, a, b, ha, hb, Or.inr hab⟩
    · simp at he

theorem dPre_logged {s : State} {W : Work} {w : WorkL} {Y : Name} {i : Nat}
    (h : Event.opened W Y i ∈ dPre P s W w ∨ Event.spent W Y i ∈ dPre P s W w) :
    ∃ (q : Nat) (c : VFile), (gateList P W)[q]? = some Y ∧ w.copies[q]? = some c ∧ i = c.inst := by
  rcases h with h | h
  · obtain ⟨q, Y2, c, hY, hc, he | he⟩ := dPre_pos P h
    · obtain ⟨_, h1, h2⟩ := Event.opened.inj he
      subst h1
      exact ⟨q, c, hY, hc, h2⟩
    · cases he
  · obtain ⟨q, Y2, c, hY, hc, he | he⟩ := dPre_pos P h
    · cases he
    · obtain ⟨_, h1, h2⟩ := Event.spent.inj he
      subst h1
      exact ⟨q, c, hY, hc, h2⟩

/-! ### The invariant -/

/-- Work `W` has opened on write number `i` of what `Y` says, or counted it as used. -/
def logged (L : List Event) (W : Work) (Y : Name) (i : Nat) : Prop :=
  Event.opened W Y i ∈ L ∨ Event.spent W Y i ∈ L

theorem logged_append {pre L : List Event} {W : Work} {Y : Name} {i : Nat}
    (h : logged (pre ++ L) W Y i) :
    logged L W Y i ∨ Event.opened W Y i ∈ pre ∨ Event.spent W Y i ∈ pre := by
  unfold logged at h ⊢
  rcases h with h | h
  · rcases List.mem_append.mp h with h1 | h1
    · exact Or.inr (Or.inl h1)
    · exact Or.inl (Or.inl h1)
  · rcases List.mem_append.mp h with h1 | h1
    · exact Or.inr (Or.inr h1)
    · exact Or.inl (Or.inr h1)

/-- What the record holds of an opening: the work had not opened on that write of what that
observer says, nor counted it as used, if the observer does right. -/
def QOnce (e : Event) (rest : List Event) : Prop :=
  match e with
  | Event.opened W Y i =>
    P.bad Y = false → Event.opened W Y i ∉ rest ∧ Event.spent W Y i ∉ rest
  | _ => True

/-- What is true of what work `W` holds, in a record `L`, with `F` what each observer says
as the files stand. All of it is about observers of the gate list that do right. -/
structure WorkOnce (L : List Event) (F : Name → VFile) (W : Work) (w : WorkL) : Prop where
  /-- A new life has read nothing at its gate. -/
  born : w.pc = WPc.fresh → w.copies = []
  /-- If the write the file now holds is in the record, its number is not above `used`. -/
  file : ∀ (p : Nat) (Y : Name) (u : Nat), (gateList P W)[p]? = some Y → w.used[p]? = some u → P.bad Y = false →
    logged L W Y (F Y).inst → (F Y).num ≤ u
  /-- If the write that was read is in the record, its number is not above `used`. -/
  copy : ∀ (p : Nat) (Y : Name) (c : VFile) (u : Nat), (gateList P W)[p]? = some Y → w.copies[p]? = some c → w.used[p]? = some u →
    P.bad Y = false → logged L W Y c.inst → c.num ≤ u
  /-- No write in the record is later than the one the file holds. -/
  top : ∀ (Y : Name) (i : Nat), P.bad Y = false → logged L W Y i → i ≤ (F Y).inst
  /-- What was read is a write no later than the one the file holds, and is that one if it
  has its number. -/
  held : ∀ (p : Nat) (Y : Name) (c : VFile), (gateList P W)[p]? = some Y → w.copies[p]? = some c → P.bad Y = false →
    c.inst ≤ (F Y).inst ∧ (c.inst = (F Y).inst → c = F Y)
  /-- No write in the record is later than the one that was read. -/
  under : ∀ (p : Nat) (Y : Name) (c : VFile) (i : Nat), (gateList P W)[p]? = some Y → w.copies[p]? = some c → P.bad Y = false →
    logged L W Y i → i ≤ c.inst

structure InvOnce (s : State) : Prop where
  work : ∀ W, WorkOnce P s.log (saysF P s) W (s.work W)
  log : LogAll (QOnce P) s.log

/-- The files change: each file of an observer that does right stays or has its next write. -/
theorem WorkOnce.files {L : List Event} {F F2 : Name → VFile} {W : Work} {w : WorkL}
    (h : WorkOnce P L F W w)
    (hF : ∀ Y, P.bad Y = false → F2 Y = F Y ∨ (F2 Y).inst = (F Y).inst + 1) :
    WorkOnce P L F2 W w := by
  refine ⟨h.born, ?_, h.copy, ?_, ?_, h.under⟩
  · intro p Y u hY hu hb hl
    rcases hF Y hb with he | he
    · rw [he] at hl ⊢
      exact h.file p Y u hY hu hb hl
    · have h3 := h.top Y _ hb hl
      omega
  · intro Y i hb hl
    have h3 := h.top Y i hb hl
    rcases hF Y hb with he | he
    · rw [he]
      exact h3
    · omega
  · intro p Y c hY hc hb
    have h1 := h.held p Y c hY hc hb
    rcases hF Y hb with he | he
    · rw [he]
      exact h1
    · exact ⟨by omega, by intro h4; omega⟩

/-- The record grows by nothing of this work, and the work holds the same `used` and the
same reads. -/
theorem WorkOnce.same {L L2 : List Event} {F : Name → VFile} {W : Work} {w w2 : WorkL}
    (h : WorkOnce P L F W w) (hu : w2.used = w.used) (hc : w2.copies = w.copies)
    (hpc : w2.pc = WPc.fresh → w2.copies = [])
    (hL : ∀ (Y : Name) (i : Nat), logged L2 W Y i → logged L W Y i) :
    WorkOnce P L2 F W w2 := by
  refine ⟨hpc, ?_, ?_, ?_, ?_, ?_⟩
  · intro p Y u hY hu2 hb hl
    rw [hu] at hu2
    exact h.file p Y u hY hu2 hb (hL _ _ hl)
  · intro p Y c u hY hc2 hu2 hb hl
    rw [hu] at hu2
    rw [hc] at hc2
    exact h.copy p Y c u hY hc2 hu2 hb (hL _ _ hl)
  · intro Y i hb hl
    exact h.top Y i hb (hL _ _ hl)
  · intro p Y c hY hc2 hb
    rw [hc] at hc2
    exact h.held p Y c hY hc2 hb
  · intro p Y c i hY hc2 hb hl
    rw [hc] at hc2
    exact h.under p Y c i hY hc2 hb (hL _ _ hl)

/-- A new life of the work. -/
theorem workOnce_born {L : List Event} {F : Name → VFile} {W : Work} {w : WorkL}
    (h : WorkOnce P L F W w) (wrote : Option St) (cyc : Nat) :
    WorkOnce P L F W (WorkL.born wrote cyc) := by
  refine ⟨fun _ => rfl, ?_, ?_, h.top, ?_, ?_⟩
  · intro p Y u _ hu
    simp [WorkL.born] at hu
  · intro p Y c u _ hc
    simp [WorkL.born] at hc
  · intro p Y c _ hc
    simp [WorkL.born] at hc
  · intro p Y c i _ hc
    simp [WorkL.born] at hc

/-- What an observer says after a step: as before, or the next write of that file. -/
theorem says_step {s s2 : State} {a : Action} (hs : next P s a = some s2) {Y : Name}
    (hg : P.bad Y = false) :
    saysF P s2 Y = saysF P s Y ∨ (saysF P s2 Y).inst = (saysF P s Y).inst + 1 := by
  have h := instance_step P hs hg
  unfold saysF
  split
  · exact h.2
  · exact h.1

/-- A step of a work records no opening and no use by another work. -/
theorem WorkEff.other {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre) {V : Work} (hV : V ≠ W) (Y : Name) (i : Nat) :
    Event.opened V Y i ∉ pre ∧ Event.spent V Y i ∉ pre := by
  rcases eff.pre_cases P with hp | ⟨hp, _⟩
  · constructor
    · intro hm
      rcases hp _ hm with ⟨Y2, i2, he⟩ | ⟨Y2, i2, he⟩ | ⟨n, x, he⟩ | ⟨n, x, he⟩
      · cases he
      · exact hV (Event.opened.inj he).1
      · cases he
      · cases he
    · intro hm
      rcases hp _ hm with ⟨Y2, i2, he⟩ | ⟨Y2, i2, he⟩ | ⟨n, x, he⟩ | ⟨n, x, he⟩
      · exact hV (Event.spent.inj he).1
      · cases he
      · cases he
      · cases he
  · rw [hp]
    simp

/-- One step of a work keeps `WorkOnce` for that work. -/
theorem WorkOnce.step {s : State} {W : Work} {w : WorkL} {go : Bool} {c : Nat}
    {w2 : WorkL} {wf : WFile} {cf : Nat} {pre : List Event}
    (eff : WorkEff P s W w go c w2 wf cf pre)
    (hloc : WorkLocal P s.log W w)
    (h : WorkOnce P s.log (saysF P s) W w) :
    WorkOnce P (pre ++ s.log) (saysF P s) W w2 := by
  have hsame : ∀ (w3 : WorkL) (pre2 : List Event), w3.used = w.used → w3.copies = w.copies →
      w3.pc ≠ WPc.fresh → (∀ Y i, Event.opened W Y i ∉ pre2 ∧ Event.spent W Y i ∉ pre2) →
      WorkOnce P (pre2 ++ s.log) (saysF P s) W w3 := by
    intro w3 pre2 hu hc hpc hpre
    exact h.same P hu hc (fun hh => absurd hh hpc) (fun Y i hl => by
      rcases logged_append hl with h1 | h1 | h1
      · exact h1
      · exact absurd h1 (hpre Y i).1
      · exact absurd h1 (hpre Y i).2)
  cases eff
  case freshRead hp Y0 hY0 =>
    have hc0 : w.copies = [] := h.born hp
    have hnew : ∀ Y i, logged ([Event.spent W Y0 (saysF P s Y0).inst] ++ s.log) W Y i →
        logged s.log W Y i ∨ (Y = Y0 ∧ i = (saysF P s Y0).inst) := by
      intro Y i hl
      rcases logged_append hl with h1 | h1 | h1
      · exact Or.inl h1
      · simp at h1
      · have h2 := Event.spent.inj (List.mem_singleton.mp h1)
        exact Or.inr h2.2
    refine ⟨fun _ => hc0, ?_, ?_, ?_, ?_, ?_⟩
    · intro p Y u hY hu hb hl
      have hu2 : (w.used ++ [(saysF P s Y0).num])[p]? = some u := hu
      by_cases hlt : p < w.used.length
      · rw [List.getElem?_append_left hlt] at hu2
        rcases hnew _ _ hl with h1 | ⟨h1, _⟩
        · exact h.file p Y u hY hu2 hb h1
        · subst h1
          have h3 := gateList_inj P hY hY0
          omega
      · have hlen := (List.getElem?_eq_some_iff.mp hu2).1
        simp only [List.length_append, List.length_singleton] at hlen
        have hpe : p = w.used.length := by omega
        subst hpe
        rw [hY0] at hY
        cases hY
        simp at hu2
        omega
    · intro p Y c2 u hY hc
      have hc2 : w.copies[p]? = some c2 := hc
      rw [hc0] at hc2
      simp at hc2
    · intro Y i hb hl
      rcases hnew _ _ hl with h1 | ⟨h1, h2⟩
      · exact h.top Y i hb h1
      · subst h1
        subst h2
        exact Nat.le_refl _
    · intro p Y c2 hY hc
      have hc2 : w.copies[p]? = some c2 := hc
      rw [hc0] at hc2
      simp at hc2
    · intro p Y c2 i hY hc
      have hc2 : w.copies[p]? = some c2 := hc
      rw [hc0] at hc2
      simp at hc2
  case freshDone hp hn => exact hsame _ _ rfl rfl (by simp) (by intro Y i; simp)
  case idle hp =>
    refine ⟨fun hh => by simp at hh, h.file, ?_, h.top, ?_, ?_⟩
    · intro p Y c2 u hY hc
      simp at hc
    · intro p Y c2 hY hc
      simp at hc
    · intro p Y c2 i hY hc
      simp at hc
  case gateRead hp Y0 hY0 =>
    refine ⟨?_, h.file, ?_, h.top, ?_, ?_⟩
    · intro hh
      have hh2 : w.pc = WPc.fresh := hh
      rw [hp] at hh2
      cases hh2
    · intro p Y c2 u hY hc hu hb hl
      have hc2 : (w.copies ++ [saysF P s Y0])[p]? = some c2 := hc
      by_cases hlt : p < w.copies.length
      · rw [List.getElem?_append_left hlt] at hc2
        exact h.copy p Y c2 u hY hc2 hu hb hl
      · have hlen := (List.getElem?_eq_some_iff.mp hc2).1
        simp only [List.length_append, List.length_singleton] at hlen
        have hpe : p = w.copies.length := by omega
        subst hpe
        rw [hY0] at hY
        cases hY
        simp at hc2
        subst hc2
        exact h.file _ _ u hY0 hu hb hl
    · intro p Y c2 hY hc hb
      have hc2 : (w.copies ++ [saysF P s Y0])[p]? = some c2 := hc
      by_cases hlt : p < w.copies.length
      · rw [List.getElem?_append_left hlt] at hc2
        exact h.held p Y c2 hY hc2 hb
      · have hlen := (List.getElem?_eq_some_iff.mp hc2).1
        simp only [List.length_append, List.length_singleton] at hlen
        have hpe : p = w.copies.length := by omega
        subst hpe
        rw [hY0] at hY
        cases hY
        simp at hc2
        subst hc2
        exact ⟨Nat.le_refl _, fun _ => rfl⟩
    · intro p Y c2 i hY hc hb hl
      have hc2 : (w.copies ++ [saysF P s Y0])[p]? = some c2 := hc
      by_cases hlt : p < w.copies.length
      · rw [List.getElem?_append_left hlt] at hc2
        exact h.under p Y c2 i hY hc2 hb hl
      · have hlen := (List.getElem?_eq_some_iff.mp hc2).1
        simp only [List.length_append, List.length_singleton] at hlen
        have hpe : p = w.copies.length := by omega
        subst hpe
        rw [hY0] at hY
        cases hY
        simp at hc2
        subst hc2
        exact h.top _ i hb hl
  case decide hp hn =>
    have hle := length_le_of_getElem?_none hn
    have hce : w.copies.length = (gateList P W).length := by
      have h3 := hloc.copiesLe
      omega
    have hue : w.used.length = (gateList P W).length := hloc.usedEq (by simp [hp])
    have hnew : ∀ Y i, logged (dPre P s W w ++ s.log) W Y i →
        logged s.log W Y i
          ∨ ∃ (q : Nat) (c3 : VFile), (gateList P W)[q]? = some Y ∧ w.copies[q]? = some c3 ∧ i = c3.inst := by
      intro Y i hl
      rcases logged_append hl with h1 | h1 | h1
      · exact Or.inl h1
      · exact Or.inr (dPre_logged P (Or.inl h1))
      · exact Or.inr (dPre_logged P (Or.inr h1))
    have hcopy : ∀ (p : Nat) (Y : Name) (c2 : VFile) (u3 : Nat), (gateList P W)[p]? = some Y → w.copies[p]? = some c2 →
        (if dMay P s W w = true then dNums w else dUsed2 s W w)[p]? = some u3 →
        P.bad Y = false → logged (dPre P s W w ++ s.log) W Y c2.inst → c2.num ≤ u3 := by
      intro p Y c2 u3 hY hc hu3 hb hl
      rcases decide_copy P hc hu3 with hle2 | ⟨hpre, u, hu, himp⟩
      · exact hle2
      · rw [hpre] at hl
        exact himp (h.copy p Y c2 u hY hc hu hb hl)
    refine ⟨fun hh => absurd hh (dWork_pc P), ?_, ?_, ?_, ?_, ?_⟩
    · intro p Y u3 hY hu3 hb hl
      rw [dWork_used P] at hu3
      obtain ⟨c2, hc⟩ := getElem?_of_lt (l := w.copies) (p := p) (by
        have h3 := (List.getElem?_eq_some_iff.mp hY).1
        omega)
      have hk := h.held p Y c2 hY hc hb
      have hcf : c2 = saysF P s Y := by
        rcases hnew _ _ hl with h1 | ⟨q, c3, hq, hc3, hi⟩
        · have h3 := h.under p Y c2 _ hY hc hb h1
          exact hk.2 (by omega)
        · have hqp := gateList_inj P hq hY
          subst hqp
          rw [hc] at hc3
          cases hc3
          exact hk.2 hi.symm
      rw [← hcf] at hl ⊢
      exact hcopy p Y c2 u3 hY hc hu3 hb hl
    · intro p Y c2 u3 hY hc hu3 hb hl
      rw [dWork_copies P] at hc
      rw [dWork_used P] at hu3
      exact hcopy p Y c2 u3 hY hc hu3 hb hl
    · intro Y i hb hl
      rcases hnew _ _ hl with h1 | ⟨q, c3, hq, hc3, hi⟩
      · exact h.top Y i hb h1
      · have h3 := (h.held q Y c3 hq hc3 hb).1
        omega
    · intro p Y c2 hY hc hb
      rw [dWork_copies P] at hc
      exact h.held p Y c2 hY hc hb
    · intro p Y c2 i hY hc hb hl
      rw [dWork_copies P] at hc
      rcases hnew _ _ hl with h1 | ⟨q, c3, hq, hc3, hi⟩
      · exact h.under p Y c2 i hY hc hb h1
      · have hqp := gateList_inj P hq hY
        subst hqp
        rw [hc] at hc3
        cases hc3
        omega
  case reread hp hf =>
    exact hsame _ _ rfl rfl (by simp only; split <;> simp) (by intro Y i; simp)
  case content hp hf => exact hsame _ _ rfl rfl (by simp) (by intro Y i; simp)
  case giveUp hp => exact hsame _ _ rfl rfl (by simp [endCycle]) (by intro Y i; simp)
  case mark hp hg => exact hsame _ _ rfl rfl (by simp) (by intro Y i; simp)
  case store hp => exact hsame _ _ rfl rfl (by simp) (by intro Y i; simp)
  case finish hp => exact hsame _ _ rfl rfl (by simp [endCycle]) (by intro Y i; simp)
  case count hp hg => exact hsame _ _ rfl rfl (by simp [endCycle]) (by intro Y i; simp)

/-- The step that decides the gate keeps the record property. -/
theorem once_decide {s : State} {W : Work} {w : WorkL} (hg : gateList P W ≠ [])
    (hce : w.copies.length = (gateList P W).length)
    (hue : w.used.length = (gateList P W).length)
    (h : WorkOnce P s.log (saysF P s) W w) (hlog : LogAll (QOnce P) s.log) :
    LogAll (QOnce P) (dPre P s W w ++ s.log) := by
  cases hm : dMay P s W w with
  | false =>
    have hpre : dPre P s W w = (if dChanged s W w = true then
        List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) w.copies else []) := by
      simp [dPre, hm]
    rw [hpre]
    refine logAll_append _ hlog ?_
    intro e he r
    split at he
    · obtain ⟨a, b, _, _, hab⟩ := mem_zipWith_elim _ he
      rw [hab]
      simp [QOnce]
    · simp at he
  | true =>
    have hpos : 0 < (gateList P W).length := by
      cases hgl : gateList P W with
      | nil => exact absurd hgl hg
      | cons _ _ => simp
    have hch : dChanged s W w = false := by
      obtain ⟨c0, hc0⟩ := getElem?_of_lt (l := w.copies) (p := 0) (by omega)
      obtain ⟨u0, hu0⟩ := getElem?_of_lt (l := w.used) (p := 0) (by omega)
      exact (decide_may P hm hc0 hu0).1
    have hpre : dPre P s W w
        = List.zipWith (fun Y c => Event.opened W Y c.inst) (gateList P W) w.copies := by
      simp [dPre, hm, hch]
    rw [hpre]
    refine logAll_zipWith (fun Y c => Event.opened W Y c.inst) (gateList P W) w.copies hlog ?_
    intro p Y c2 hY hc
    show P.bad Y = false → _ ∧ _
    intro hb
    obtain ⟨u, hu⟩ := getElem?_of_lt (l := w.used) (p := p) (by
      have h3 := (List.getElem?_eq_some_iff.mp hY).1
      omega)
    have hnot := (decide_may P hm hc hu).2
    have hold : ¬ logged s.log W Y c2.inst := fun hl => hnot (h.copy p Y c2 u hY hc hu hb hl)
    constructor
    · intro hmem
      rcases List.mem_append.mp hmem with h1 | h1
      · obtain ⟨q, a, b, ha, hb2, hab⟩ := mem_zipWith_pos _ h1
        have hab2 : Event.opened W Y c2.inst = Event.opened W a b.inst := hab
        have h2 := (Event.opened.inj hab2).2.1
        subst h2
        rw [List.getElem?_drop] at ha
        have h3 := gateList_inj P ha hY
        omega
      · exact hold (Or.inl h1)
    · intro hmem
      rcases List.mem_append.mp hmem with h1 | h1
      · obtain ⟨q, a, b, ha, hb2, hab⟩ := mem_zipWith_pos _ h1
        have hab2 : Event.spent W Y c2.inst = Event.opened W a b.inst := hab
        cases hab2
      · exact hold (Or.inr h1)

theorem InvOnce.step {s s2 : State} {a : Action} (invA : InvA P s) (inv : InvOnce P s)
    (h : next P s a = some s2) : InvOnce P s2 := by
  cases next_cases P h with
  | obs X k v st pr ab h2 =>
    obtain ⟨hg, o2, vf, rf, wf, pre, rfl, eff⟩ := obsStep_nf P h2
    constructor
    · intro W
      have h3 : WorkOnce P (pre ++ s.log) (saysF P s) W (s.work W) :=
        (inv.work W).same P rfl rfl (inv.work W).born (fun Y i hl => by
          rcases logged_append hl with h1 | h1 | h1
          · exact h1
          · rcases eff.pre_cases P _ h1 with ⟨x, hx⟩ | ⟨x, hx⟩ | ⟨x, n, hx⟩ | ⟨x, n, hx⟩ <;>
              cases hx
          · rcases eff.pre_cases P _ h1 with ⟨x, hx⟩ | ⟨x, hx⟩ | ⟨x, n, hx⟩ | ⟨x, n, hx⟩ <;>
              cases hx)
      exact h3.files P (fun Y hb => says_step P h hb)
    · show LogAll (QOnce P) (pre ++ s.log)
      refine logAll_append pre inv.log ?_
      intro e he r
      rcases eff.pre_cases P e he with ⟨x, rfl⟩ | ⟨w, rfl⟩ | ⟨x, n, rfl⟩ | ⟨x, n, rfl⟩ <;>
        simp [QOnce]
  | work W go c h2 =>
    obtain ⟨hg, w2, wf, cf, pre, rfl, eff⟩ := workStep_nf P h2
    constructor
    · intro V
      by_cases hV : V = W
      · subst hV
        have h3 := WorkOnce.step P eff (invA.work V) (inv.work V)
        have h4 := h3.files P (fun Y hb => says_step P h hb)
        simp only [mkWork, upd_same]
        exact h4
      · have h3 : WorkOnce P (pre ++ s.log) (saysF P s) V (s.work V) :=
          (inv.work V).same P rfl rfl (inv.work V).born (fun Y i hl => by
            rcases logged_append hl with h1 | h1 | h1
            · exact h1
            · exact absurd h1 (eff.other P hV Y i).1
            · exact absurd h1 (eff.other P hV Y i).2)
        have h4 := h3.files P (fun Y hb => says_step P h hb)
        simp only [mkWork, upd_other _ _ hV]
        exact h4
    · show LogAll (QOnce P) (pre ++ s.log)
      cases eff
      case decide hp hn =>
        have hloc := invA.work W
        have hle := length_le_of_getElem?_none hn
        have hce : (s.work W).copies.length = (gateList P W).length := by
          have h3 := hloc.copiesLe
          omega
        have hue := hloc.usedEq (by simp [hp])
        exact once_decide P hg hce hue (inv.work W) inv.log
      all_goals
        refine logAll_append _ inv.log ?_
        intro e he r
        first
          | (have he2 := List.mem_singleton.mp he
             subst he2
             simp [QOnce])
          | (simp at he)
  | restartObs X hX hg hT h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩
  | restartWork W wrote hW h2 =>
    subst h2
    constructor
    · intro V
      have h3 := (inv.work V).files P (fun Y hb => says_step P h hb)
      by_cases hV : V = W
      · subst hV
        have h4 := workOnce_born P h3 wrote (s.work V).cyc
        simp only [upd_same]
        exact h4
      · simp only [upd_other _ _ hV]
        exact h3
    · exact inv.log
  | setWork W f h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩
  | setContent W c h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩
  | wrongWave X n hb h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩
  | wrongVouch X f hb h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩
  | wrongRoll X f hb h2 =>
    subst h2
    exact ⟨fun W => (inv.work W).files P (fun Y hb => says_step P h hb), inv.log⟩

theorem invOnce_init : InvOnce P init := by
  constructor
  · intro W
    refine ⟨fun _ => rfl, ?_, ?_, ?_, ?_, ?_⟩
    · intro p Y u _ hu
      simp [init, WorkL.born] at hu
    · intro p Y c u _ hc
      simp [init, WorkL.born] at hc
    · intro Y i _ hl
      simp [logged, init] at hl
    · intro p Y c _ hc
      simp [init, WorkL.born] at hc
    · intro p Y c i _ hc
      simp [init, WorkL.born] at hc
  · exact logAll_nil _

theorem invOnce_reach {s : State} (h : Reach P s) : InvOnce P s := by
  induction h with
  | init => exact invOnce_init P
  | step a hr hs ih => exact ih.step P (invA_reach P hr) hs

/-! ### G3 -/

/-- A work never opens its gate on a write of what an observer that does right says, if it
has opened on that write before or has counted it as used. -/
theorem once_reach {s : State} (h : Reach P s) {pre rest : List Event} {W : Work} {Y : Name} {i : Nat}
    (hl : s.log = pre ++ Event.opened W Y i :: rest) (hg : P.bad Y = false) :
    Event.opened W Y i ∉ rest ∧ Event.spent W Y i ∉ rest := by
  have h1 : QOnce P (Event.opened W Y i) rest := (invOnce_reach P h).log pre _ rest hl
  exact h1 hg

end OneAgent
