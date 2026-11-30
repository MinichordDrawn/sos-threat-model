/-
Proofs, first part: a step of the model written out as what it changes.

`obsStep_nf` and `workStep_nf` say that a step of an observer or of a work process leaves
the state as `mkObs` or `mkWork` builds it, from one of the listed effects (`ObsEff`,
`WorkEff`). Every later proof goes through these two.
-/
import OneAgentGate.Claims

namespace OneAgent

variable (P : Params)

/-! ### `upd` -/

@[simp] theorem upd_same {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) :
    upd f a b a = b := by
  simp [upd]

theorem upd_other {α β : Type} [DecidableEq α] (f : α → β) {a a' : α} (b : β) (h : a' ≠ a) :
    upd f a b a' = f a' := by
  simp [upd, h]

theorem upd_apply {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) (x : α) :
    upd f a b x = if x = a then b else f x := rfl

@[simp] theorem upd_self {α β : Type} [DecidableEq α] (f : α → β) (a : α) :
    upd f a (f a) = f := by
  funext x
  by_cases h : x = a
  · subst h; simp [upd]
  · simp [upd, h]

/-! ### An observer's step -/

/-- The state after a step of life `k` of observer `X`. -/
def mkObs (s : State) (X : Name) (k : Nat) (o' : Obs) (vf rf : VFile) (wf : Nat)
    (pre : List Event) : State :=
  { s with
    obs := upd s.obs X (upd (s.obs X) k o')
    vouchF := upd s.vouchF X vf
    rollF := upd s.rollF X rf
    waveF := upd s.waveF X wf
    log := pre ++ s.log }

/-- What the look step holds as found right. -/
def lookRight (s : State) (X : Name) (v : Verdict) : Option St :=
  if checks P X then
    match v, workOf P X with
    | Verdict.right, some W => if (s.workF W).marked then none else some (s.workF W).st
    | _, _ => none
  else none

/-- Where an observer goes after its vouch step. -/
def pcAfter (X : Name) : OPc :=
  if rolls P X then OPc.word else OPc.look

/-- The values a coordinator agrees on. -/
def wordVals (X : Name) (o : Obs) : List VFile :=
  o.copies ++ (if checks P X then [ownSaid o] else [])

/-- Every way a step of an observer can go: what it holds after, its vouch file, its word
file, its wave file, and what is added to the record. -/
inductive ObsEff (s : State) (X : Name) (o : Obs) (v : Verdict) (st pr : Bool) :
    Obs → VFile → VFile → Nat → List Event → Prop where
  | init1 (h : o.pc = OPc.init1) :
      ObsEff s X o v st pr { o with pc := OPc.init2, wave := s.waveF X }
        (s.vouchF X) (s.rollF X) (s.waveF X) []
  | init2 (h : o.pc = OPc.init2) :
      ObsEff s X o v st pr
        { o with pc := OPc.init3, vouchWave := (s.vouchF X).num, standing := false,
                 myVouch := none, pend := checks P X && (s.vouchF X).st.isSome }
        (s.vouchF X) (s.rollF X) (s.waveF X) []
  | init3 (h : o.pc = OPc.init3) :
      ObsEff s X o v st pr { o with pc := OPc.init4, pend := false }
        (if o.pend then takenBack (s.vouchF X) o.vouchWave else s.vouchF X)
        (s.rollF X) (s.waveF X) []
  | init4 (h : o.pc = OPc.init4) :
      ObsEff s X o v st pr { o with pc := OPc.init5, rollWave := (s.rollF X).num, rolling := false }
        (s.vouchF X) (s.rollF X) (s.waveF X) []
  | init5 (h : o.pc = OPc.init5) :
      ObsEff s X o v st pr { o with pc := OPc.look } (s.vouchF X)
        (if rolls P X then takenBack (s.rollF X) o.rollWave else s.rollF X) (s.waveF X) []
  | look (h : o.pc = OPc.look) :
      ObsEff s X o v st pr
        { o with pc := OPc.wave, right := lookRight P s X v,
                 wrong := checks P X && decide (v = Verdict.wrong),
                 stopped := st, prompt := pr, copies := [] }
        (s.vouchF X) (s.rollF X) (s.waveF X)
        ((match lookRight P s X v with
          | some x => [Event.looked X x]
          | none => []) ++ (if st then [Event.halt X o.wave] else []))
  | count (h : o.pc = OPc.wave) (hX : X = []) (hp : o.prompt = true) (hs : o.stopped = false) :
      ObsEff s X o v st pr { o with pc := OPc.waveBack, wave := o.wave + 1 }
        (s.vouchF X) (s.rollF X) (o.wave + 1) []
  | waveSkip (h : o.pc = OPc.wave) :
      ObsEff s X o v st pr { o with pc := OPc.waveBack } (s.vouchF X) (s.rollF X) (s.waveF X) []
  | waveTake (h : o.pc = OPc.wave) (a : Nat) (A : Name) (hX : X = a :: A) (hp : o.prompt = true)
      (ht : s.waveF A < o.wave ∨ (o.wave < s.waveF A ∧ o.stopped = false)) :
      ObsEff s X o v st pr { o with pc := OPc.waveWrite, wave := s.waveF A }
        (s.vouchF X) (s.rollF X) (s.waveF X) []
  | waveWrite (h : o.pc = OPc.waveWrite) :
      ObsEff s X o v st pr { o with pc := OPc.waveBack } (s.vouchF X) (s.rollF X) o.wave []
  | waveBack (h : o.pc = OPc.waveBack) :
      ObsEff s X o v st pr { o with pc := OPc.ahead1 } (s.vouchF X) (s.rollF X) o.wave []
  | ahead1Fix (h : o.pc = OPc.ahead1) (hc : checks P X = true) (hlt : o.wave < o.vouchWave) :
      ObsEff s X o v st pr
        { o with pc := OPc.ahead2, vouchWave := o.wave - 1, standing := false, myVouch := none }
        (takenBack (s.vouchF X) (o.wave - 1)) (s.rollF X) (s.waveF X) []
  | ahead1Skip (h : o.pc = OPc.ahead1) (hn : ¬ (checks P X = true ∧ o.wave < o.vouchWave)) :
      ObsEff s X o v st pr { o with pc := OPc.ahead2 } (s.vouchF X) (s.rollF X) (s.waveF X) []
  | ahead2Fix (h : o.pc = OPc.ahead2) (hc : rolls P X = true) (hlt : o.wave < o.rollWave) :
      ObsEff s X o v st pr { o with pc := OPc.vouch, rollWave := o.wave - 1, rolling := false }
        (s.vouchF X) (takenBack (s.rollF X) (o.wave - 1)) (s.waveF X) []
  | ahead2Skip (h : o.pc = OPc.ahead2) (hn : ¬ (rolls P X = true ∧ o.wave < o.rollWave)) :
      ObsEff s X o v st pr { o with pc := OPc.vouch } (s.vouchF X) (s.rollF X) (s.waveF X) []
  | vouchWrite (h : o.pc = OPc.vouch) (hc : checks P X = true) (x : St) (hr : o.right = some x)
      (hs : o.stopped = false) (hp : o.prompt = true) (hlt : o.vouchWave < o.wave) :
      ObsEff s X o v st pr
        { o with pc := pcAfter P X, vouchWave := o.wave, standing := true, myVouch := some x }
        (naming (s.vouchF X) x o.wave) (s.rollF X) (s.waveF X) [Event.found X x o.wave]
  | vouchBack (h : o.pc = OPc.vouch) (hc : checks P X = true) (hst : o.standing = true)
      (hsw : o.stopped = true ∨ o.wrong = true)
      (hn : ∀ x, o.right = some x →
        ¬ (o.stopped = false ∧ o.prompt = true ∧ o.vouchWave < o.wave)) :
      ObsEff s X o v st pr { o with pc := pcAfter P X, standing := false, myVouch := none }
        (takenBack (s.vouchF X) o.vouchWave) (s.rollF X) (s.waveF X) []
  | vouchSkip (h : o.pc = OPc.vouch)
      (hn : checks P X = true → ∀ x, o.right = some x →
        ¬ (o.stopped = false ∧ o.prompt = true ∧ o.vouchWave < o.wave)) :
      ObsEff s X o v st pr { o with pc := pcAfter P X } (s.vouchF X) (s.rollF X) (s.waveF X) []
  | wordRead (h : o.pc = OPc.word) (Y : Name) (hY : (wordReads P X)[o.copies.length]? = some Y) :
      ObsEff s X o v st pr { o with copies := o.copies ++ [saysF P s Y] }
        (s.vouchF X) (s.rollF X) (s.waveF X) []
  | wordWrite (h : o.pc = OPc.word) (hn : (wordReads P X)[o.copies.length]? = none) (x : St)
      (hs : o.stopped = false) (hp : o.prompt = true)
      (ha : agree P.few o.wave (wordVals P X o) = some x) (hlt : o.rollWave < o.wave) :
      ObsEff s X o v st pr { o with pc := OPc.look, rollWave := o.wave, rolling := true }
        (s.vouchF X) (naming (s.rollF X) x o.wave) (s.waveF X) [Event.word X x o.wave]
  | wordBack (h : o.pc = OPc.word) (hn : (wordReads P X)[o.copies.length]? = none)
      (hr : o.rolling = true) :
      ObsEff s X o v st pr { o with pc := OPc.look, rolling := false }
        (s.vouchF X) (takenBack (s.rollF X) o.rollWave) (s.waveF X) []
  | wordSkip (h : o.pc = OPc.word) (hn : (wordReads P X)[o.copies.length]? = none) :
      ObsEff s X o v st pr { o with pc := OPc.look } (s.vouchF X) (s.rollF X) (s.waveF X) []

/-- What lets a life of an observer take a step. -/
structure ObsGuard (s : State) (X : Name) (k : Nat) : Prop where
  isObs : isObs P X = true
  good : P.bad X = false
  le : k ≤ s.life X
  latest : k = s.life X ∨ P.overlap = true

theorem obsStep_nf {s s' : State} {X : Name} {k : Nat} {v : Verdict} {st pr ab : Bool}
    (h : obsStep P s X k v st pr ab = some s') :
    ObsGuard P s X k ∧ ∃ o' vf rf wf pre,
      s' = mkObs s X k o' vf rf wf pre ∧ ObsEff P s X (s.obs X k) v st pr o' vf rf wf pre := by
  unfold obsStep at h
  split at h
  next hg =>
    have hg' : ObsGuard P s X k := by
      simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq, Bool.or_eq_true] at hg
      exact ⟨hg.1.1.1, hg.1.1.2, hg.1.2, hg.2⟩
    refine ⟨hg', ?_⟩
    simp only [] at h
    split at h
    · -- init1
      cases h
      exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.init1 (by assumption)⟩
    · -- init2
      cases h
      exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.init2 (by assumption)⟩
    · -- init3
      cases h
      refine ⟨_, _, _, _, _, ?_, ObsEff.init3 (by assumption)⟩
      split <;> simp [mkObs]
    · -- init4
      cases h
      exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.init4 (by assumption)⟩
    · -- init5
      cases h
      refine ⟨_, _, _, _, _, ?_, ObsEff.init5 (by assumption)⟩
      split <;> simp [mkObs]
    · -- look
      cases h
      refine ⟨_, _, _, _, _, ?_, ObsEff.look (by assumption)⟩
      cases st <;> simp [mkObs, lookRight] <;> exact ⟨rfl, rfl⟩
    · -- wave
      split at h
      · split at h
        next hc =>
          cases h
          simp only [Bool.and_eq_true, Bool.not_eq_true'] at hc
          exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.count (by assumption) rfl hc.1 hc.2⟩
        next =>
          cases h
          exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveSkip (by assumption)⟩
      · split at h
        next hc =>
          simp only [Bool.and_eq_true] at hc
          split at h
          next ht =>
            cases h
            simp only [Bool.or_eq_true, decide_eq_true_eq, Bool.and_eq_true, Bool.not_eq_true'] at ht
            exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveTake (by assumption) _ _ rfl hc.1 ht⟩
          next =>
            cases h
            exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveSkip (by assumption)⟩
        next =>
          cases h
          exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveSkip (by assumption)⟩
    · -- waveWrite
      cases h
      exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveWrite (by assumption)⟩
    · -- waveBack
      cases h
      exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.waveBack (by assumption)⟩
    · -- ahead1
      split at h
      next hc =>
        cases h
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hc
        exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.ahead1Fix (by assumption) hc.1 hc.2⟩
      next hc =>
        cases h
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hc
        exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.ahead1Skip (by assumption) hc⟩
    · -- ahead2
      split at h
      next hc =>
        cases h
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hc
        exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.ahead2Fix (by assumption) hc.1 hc.2⟩
      next hc =>
        cases h
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hc
        exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.ahead2Skip (by assumption) hc⟩
    · -- vouch
      split at h
      next hck =>
        split at h
        next x hr =>
          split at h
          next hc =>
            cases h
            simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq] at hc
            exact ⟨_, _, _, _, _, by simp [mkObs, pcAfter],
              ObsEff.vouchWrite (by assumption) hck x hr hc.1.1 hc.1.2 hc.2⟩
          next hc =>
            simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq] at hc
            split at h
            next hb =>
              cases h
              simp only [Bool.and_eq_true, Bool.or_eq_true] at hb
              refine ⟨_, _, _, _, _, by simp [mkObs, pcAfter],
                ObsEff.vouchBack (by assumption) hck hb.1 hb.2 ?_⟩
              intro y hy hh
              rw [hr] at hy
              cases hy
              exact hc ⟨⟨hh.1, hh.2.1⟩, hh.2.2⟩
            next =>
              cases h
              refine ⟨_, _, _, _, _, by simp [mkObs, pcAfter], ObsEff.vouchSkip (by assumption) ?_⟩
              intro _ y hy hh
              rw [hr] at hy
              cases hy
              exact hc ⟨⟨hh.1, hh.2.1⟩, hh.2.2⟩
        next hr =>
          split at h
          next hb =>
            cases h
            simp only [Bool.and_eq_true, Bool.or_eq_true] at hb
            refine ⟨_, _, _, _, _, by simp [mkObs, pcAfter],
              ObsEff.vouchBack (by assumption) hck hb.1 hb.2 ?_⟩
            intro y hy
            rw [hr] at hy
            cases hy
          next =>
            cases h
            refine ⟨_, _, _, _, _, by simp [mkObs, pcAfter], ObsEff.vouchSkip (by assumption) ?_⟩
            intro _ y hy
            rw [hr] at hy
            cases hy
      next hck =>
        cases h
        refine ⟨_, _, _, _, _, by simp [mkObs, pcAfter], ObsEff.vouchSkip (by assumption) ?_⟩
        intro hh
        exact absurd hh hck
    · -- word
      split at h
      next Y hY =>
        cases h
        exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.wordRead (by assumption) Y hY⟩
      next hY =>
        split at h
        next x ha =>
          split at h
          next hlt =>
            cases h
            split at ha
            next hc =>
              simp only [Bool.and_eq_true, Bool.not_eq_true'] at hc
              exact ⟨_, _, _, _, _, by simp [mkObs],
                ObsEff.wordWrite (by assumption) hY x hc.1 hc.2 ha hlt⟩
            next => cases ha
          next =>
            cases h
            exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.wordSkip (by assumption) hY⟩
        next =>
          split at h
          next hr =>
            cases h
            exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.wordBack (by assumption) hY hr⟩
          next =>
            cases h
            exact ⟨_, _, _, _, _, by simp [mkObs], ObsEff.wordSkip (by assumption) hY⟩
  next => cases h

/-! ### A work process's step -/

/-- The state after a step of work process `W`. -/
def mkWork (s : State) (W : Work) (w' : WorkL) (wf : WFile) (cf : Nat) (pre : List Event) : State :=
  { s with
    work := upd s.work W w'
    workF := upd s.workF W wf
    contentF := upd s.contentF W cf
    log := pre ++ s.log }

/-- The numbers shown by what was read at the gate. -/
def dNums (w : WorkL) : List Nat := w.copies.map (fun f => f.num)

/-- `used` after letting go. -/
def dUsed1 (w : WorkL) : List Nat := letGo w.used (maxOf (dNums w))

/-- The state found is not `mine`. -/
def dChanged (s : State) (W : Work) (w : WorkL) : Bool := !(w.mine == some (s.workF W).st)

/-- `used` after a state that is not `mine` is found. -/
def dUsed2 (s : State) (W : Work) (w : WorkL) : List Nat :=
  if dChanged s W w then List.zipWith Nat.max (dUsed1 w) (dNums w) else dUsed1 w

/-- The newest number among what names a state. -/
def dNewest (w : WorkL) : Nat :=
  maxOf ((w.copies.filter (fun c => c.st.isSome)).map (fun c => c.num))

/-- The gate is open. -/
def dMay (s : State) (W : Work) (w : WorkL) : Bool :=
  (List.zipWith (isFresh P.few (s.workF W).st (!(s.workF W).marked) (dNewest w)) w.copies
    (dUsed2 s W w)).all id

/-- What the work holds after the gate is decided, before it goes on or ends its cycle. -/
def dHeld (s : State) (W : Work) (w : WorkL) : WorkL :=
  { w with used := if dMay P s W w then dNums w else dUsed2 s W w,
           mine := some (s.workF W).st, cur := (s.workF W).st, newest := dNewest w }

/-- What the work holds after the step that decides the gate. -/
def dWork (s : State) (W : Work) (w : WorkL) (go : Bool) : WorkL :=
  if dMay P s W w && go then
    { dHeld P s W w with pc := (match kindOf P W with
                                 | Kind.counter => WPc.count
                                 | _ => WPc.reread) }
  else endCycle (dHeld P s W w)

/-- What the step that decides the gate adds to the record. -/
def dPre (s : State) (W : Work) (w : WorkL) : List Event :=
  (if dMay P s W w then List.zipWith (fun Y c => Event.opened W Y c.inst) (gateList P W) w.copies
   else [])
  ++ (if dChanged s W w then List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) w.copies
      else [])

/-- Every way a step of a work process can go: what it holds after, its work file, what it
keeps, and what is added to the record. -/
inductive WorkEff (s : State) (W : Work) (w : WorkL) (go : Bool) (c : Nat) :
    WorkL → WFile → Nat → List Event → Prop where
  | freshRead (h : w.pc = WPc.fresh) (Y : Name) (hY : (gateList P W)[w.used.length]? = some Y) :
      WorkEff s W w go c
        { w with used := w.used ++ [(saysF P s Y).num],
                 pc := if w.used.length + 1 < (gateList P W).length then WPc.fresh else WPc.idle }
        (s.workF W) (s.contentF W) [Event.spent W Y (saysF P s Y).inst]
  | freshDone (h : w.pc = WPc.fresh) (hn : (gateList P W)[w.used.length]? = none) :
      WorkEff s W w go c { w with pc := WPc.idle } (s.workF W) (s.contentF W) []
  | idle (h : w.pc = WPc.idle) :
      WorkEff s W w go c { w with pc := WPc.gate, copies := [], cyc := w.cyc + 1 }
        (s.workF W) (s.contentF W) []
  | gateRead (h : w.pc = WPc.gate) (Y : Name) (hY : (gateList P W)[w.copies.length]? = some Y) :
      WorkEff s W w go c { w with copies := w.copies ++ [saysF P s Y] }
        (s.workF W) (s.contentF W) []
  | decide (h : w.pc = WPc.gate) (hn : (gateList P W)[w.copies.length]? = none) :
      WorkEff s W w go c (dWork P s W w go) (s.workF W) (s.contentF W) (dPre P s W w)
  | reread (h : w.pc = WPc.reread) (hf : s.workF W = { st := w.cur, marked := false }) :
      WorkEff s W w go c
        { w with pc := (match kindOf P W with
                        | Kind.world => WPc.content
                        | _ => WPc.mark) }
        (s.workF W) (s.contentF W) [Event.own W w.cyc w.cur]
  | content (h : w.pc = WPc.content) (hf : s.contentF W = w.cur.2) :
      WorkEff s W w go c { w with pc := WPc.mark } (s.workF W) (s.contentF W)
        [Event.number W w.cyc w.cur]
  | giveUp (h : w.pc = WPc.reread ∨ w.pc = WPc.content ∨ w.pc = WPc.mark ∨ w.pc = WPc.count) :
      WorkEff s W w go c (endCycle w) (s.workF W) (s.contentF W) []
  | mark (h : w.pc = WPc.mark) (hg : go = true) :
      WorkEff s W w go c { w with pc := WPc.store, next := c } { st := w.cur, marked := true }
        (s.contentF W) [Event.begin W w.cyc w.cur w.newest]
  | store (h : w.pc = WPc.store) :
      WorkEff s W w go c { w with pc := WPc.finish } (s.workF W) w.next []
  | finish (h : w.pc = WPc.finish) :
      WorkEff s W w go c (endCycle { w with wrote := some (w.cur.1 + 1, w.next) })
        { st := (w.cur.1 + 1, w.next), marked := false } (s.contentF W) []
  | count (h : w.pc = WPc.count) (hg : go = true) :
      WorkEff s W w go c (endCycle { w with wrote := some (w.cur.1 + 1, c) })
        { st := (w.cur.1 + 1, c), marked := false } (s.contentF W)
        [Event.begin W w.cyc w.cur w.newest]

theorem workStep_nf {s s' : State} {W : Work} {go : Bool} {c : Nat}
    (h : workStep P s W go c = some s') :
    gateList P W ≠ [] ∧ ∃ w' wf cf pre,
      s' = mkWork s W w' wf cf pre ∧ WorkEff P s W (s.work W) go c w' wf cf pre := by
  unfold workStep at h
  simp only [] at h
  split at h
  · cases h
  next hg =>
    refine ⟨by intro he; rw [he] at hg; simp at hg, ?_⟩
    split at h
    · -- fresh
      split at h
      next Y hY =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.freshRead (by assumption) Y hY⟩
      next hY =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.freshDone (by assumption) hY⟩
    · -- idle
      cases h
      exact ⟨_, _, _, _, by simp [mkWork], WorkEff.idle (by assumption)⟩
    · -- gate
      split at h
      next Y hY =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.gateRead (by assumption) Y hY⟩
      next hY =>
        refine ⟨_, _, _, _, ?_, WorkEff.decide (by assumption) hY⟩
        change (if (dMay P s W (s.work W) && go) = true then
            some { s with
              work := upd s.work W { dHeld P s W (s.work W) with
                pc := (match kindOf P W with
                       | Kind.counter => WPc.count
                       | _ => WPc.reread) }
              log := if dMay P s W (s.work W) = true then
                  List.zipWith (fun Y c => Event.opened W Y c.inst) (gateList P W) (s.work W).copies
                    ++ (if dChanged s W (s.work W) = true then
                          List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) (s.work W).copies
                            ++ s.log
                        else s.log)
                else (if dChanged s W (s.work W) = true then
                        List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) (s.work W).copies
                          ++ s.log
                      else s.log) }
          else
            some { s with
              work := upd s.work W (endCycle (dHeld P s W (s.work W)))
              log := if dMay P s W (s.work W) = true then
                  List.zipWith (fun Y c => Event.opened W Y c.inst) (gateList P W) (s.work W).copies
                    ++ (if dChanged s W (s.work W) = true then
                          List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) (s.work W).copies
                            ++ s.log
                        else s.log)
                else (if dChanged s W (s.work W) = true then
                        List.zipWith (fun Y c => Event.spent W Y c.inst) (gateList P W) (s.work W).copies
                          ++ s.log
                      else s.log) }) = some s' at h
        cases hm : dMay P s W (s.work W) <;> cases go <;> cases hch : dChanged s W (s.work W) <;>
          simp [hm, hch] at h <;> subst h <;> simp [mkWork, dWork, dPre, hm, hch] <;> rfl
    · -- reread
      split at h
      next hf =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork] <;> rfl, WorkEff.reread (by assumption) hf⟩
      next =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.giveUp (Or.inl (by assumption))⟩
    · -- content
      split at h
      next hf =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.content (by assumption) hf⟩
      next =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.giveUp (Or.inr (Or.inl (by assumption)))⟩
    · -- mark
      split at h
      next hgo =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.mark (by assumption) hgo⟩
      next =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork],
          WorkEff.giveUp (Or.inr (Or.inr (Or.inl (by assumption))))⟩
    · -- store
      cases h
      exact ⟨_, _, _, _, by simp [mkWork], WorkEff.store (by assumption)⟩
    · -- finish
      cases h
      exact ⟨_, _, _, _, by simp [mkWork], WorkEff.finish (by assumption)⟩
    · -- count
      split at h
      next hgo =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork], WorkEff.count (by assumption) hgo⟩
      next =>
        cases h
        exact ⟨_, _, _, _, by simp [mkWork],
          WorkEff.giveUp (Or.inr (Or.inr (Or.inr (by assumption))))⟩

end OneAgent
