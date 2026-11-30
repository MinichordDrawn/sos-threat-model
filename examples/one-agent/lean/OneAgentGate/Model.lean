/-
The model of the gate protocol, as definitions. No proofs.

Every definition names the item of `protocol-spec.md` it follows ("spec 4.7"). The model
is general in the number of levels, the width of a ring and `FEW`. Nothing outside core
Lean is imported.

One step of the model (`next`) is one read of one shared file, or one write of one shared
file, by one process, together with whatever that process computes before its next file
operation; or one action of the environment (spec 1).
-/

namespace OneAgent

/-! ### Names and shape (spec 2) -/

/-- Spec 2.1. An observer's name: the digits on the way down to it from the top, written
here from the bottom up. `T` is `[]`, `T1` is `[1]`, `T12` is `[2, 1]`, `T120` is
`[0, 2, 1]`. So the coordinator of a name is its tail, and a member is a digit put in
front. -/
abbrev Name := List Nat

/-- Spec 3.3. A state of a piece of work as a vouch or a work file names it: the step,
and the number for the state. -/
abbrev St := Nat × Nat

/-- Spec 2.3. The two pieces of work. `first` is the world's work; in a tower of one level
it is the one work there is, the counter's. `second` is the agent's work. -/
inductive Work where
  | first
  | second
deriving DecidableEq, Repr

/-- Spec 2.3. What kind of work a work process does: it settles how it takes a step
(spec 5.7, 5.8). -/
inductive Kind where
  | counter
  | world
  | agent
deriving DecidableEq, Repr

/-- The sizes, and who does wrong. `levels` is the number of levels, `width` the number of
members of a ring (3 in the program), `few` is `FEW` (5 in the program). `bad X` says that
observer `X` is one that does wrong (spec 6.4). `overlap` says whether an earlier life of an
observer can go on taking steps after the observer is started again (spec 6.2). -/
structure Params where
  levels : Nat
  width : Nat
  few : Nat
  bad : Name → Bool
  overlap : Bool

variable (P : Params)

/-- Spec 2.1. Is this the name of an observer of the tower? `is_name`. -/
def isObs (X : Name) : Bool :=
  decide (X.length ≤ P.levels) && X.all (fun d => decide (d < P.width))

/-- Spec 2.2. The members of the ring an observer coordinates; none at the bottom.
`members`. -/
def members (X : Name) : List Name :=
  if X.length < P.levels then (List.range P.width).map (fun i => i :: X) else []

/-- Spec 2.3. The work an observer has beneath it or checks itself. `work_of_observer`. -/
def workOf (X : Name) : Option Work :=
  if P.levels < 2 then some Work.first
  else match X.getLast? with
    | none => none
    | some 0 => some Work.first
    | some _ => some Work.second

/-- Spec 2.3. `kind_of`. -/
def kindOf (W : Work) : Kind :=
  if P.levels < 2 then Kind.counter
  else match W with
    | Work.first => Kind.world
    | Work.second => Kind.agent

/-- Spec 2.4. Does this observer check a piece of work itself? It does when it is in a
ring at the bottom: as that ring's coordinator or as one of its members. `base_ring_of`. -/
def checks (X : Name) : Bool :=
  isObs P X && (decide (X.length = P.levels) || decide (X.length + 1 = P.levels))

/-- Spec 2.5. Does this observer give a word (the file kind `roll`)? A coordinator with
work beneath it does. `rolls` in `observer`. -/
def rolls (X : Name) : Bool :=
  isObs P X && decide (X.length < P.levels) && (workOf P X).isSome

/-- Spec 2.6. The heads of the towers that keep a piece of work. `heads_of_work`. -/
def heads (W : Work) : List Name :=
  if P.levels < 2 then
    (match W with
      | Work.first => [[]]
      | Work.second => [])
  else (members P []).filter (fun h => workOf P h == some W)

/-- Spec 2.7. The observers a work process reads at its gate, in the order it reads them:
each head, then that head's members. `gate_of_work`, `ring_four`. -/
def gateList (W : Work) : List Name :=
  (heads P W).flatMap (fun h => h :: (List.range P.width).map (fun i => i :: h))

/-- Spec 2.8. Which file of an observer is read as what it says: its word if it
coordinates a ring, its vouch if it is a member of a ring at the bottom. `says`. -/
def saysRoll (X : Name) : Bool :=
  decide (X.length < P.levels)

/-- Spec 2.9. The observers whose files a coordinator reads for its word, in the order it
reads them: its members, then the members of each of its members. -/
def wordReads (X : Name) : List Name :=
  members P X ++ (members P X).flatMap (members P)

/-! ### What is shared (spec 3) -/

/-- Spec 3.3. What a vouch file or a word file holds: the state it names, or none when it
is taken back or empty; its wave number, which it shows also when taken back; and, for the
theorems only, which write of the file this is (spec 8.2). -/
structure VFile where
  st : Option St
  num : Nat
  inst : Nat
deriving DecidableEq, Repr

/-- Spec 3.5. What a work file holds: the state, and the mark of a step under way. -/
structure WFile where
  st : St
  marked : Bool
deriving DecidableEq, Repr

/-! ### What is kept for the theorems (spec 8) -/

/-- Spec 8.1. The record the theorems are stated on. It changes nothing in the model. -/
inductive Event where
  /-- `looked X x`: a look of observer `X` came to right with the state `x` (spec 4.3). -/
  | looked (X : Name) (x : St)
  /-- `found X x n`: observer `X` ended a look that found state `x` right, in a cycle in
  which it then held wave number `n`, was not stopped and was in time, and it wrote its
  vouch `(x, n)` (spec 4.7). -/
  | found (X : Name) (x : St) (n : Nat)
  /-- `word X x n`: coordinator `X` wrote its word `(x, n)` (spec 4.8). -/
  | word (X : Name) (x : St) (n : Nat)
  /-- `halt X w`: observer `X` began a cycle in which a flag stops it, holding wave number
  `w` (spec 4.4). -/
  | halt (X : Name) (w : Nat)
  /-- `opened W Y i`: work `W` opened its gate on write number `i` of what `Y` says
  (spec 5.6). -/
  | opened (W : Work) (Y : Name) (i : Nat)
  /-- `spent W Y i`: work `W` counted write number `i` of what `Y` says as used without
  opening on it: at the start of a life (spec 5.2) or on finding a state it did not
  write (spec 5.5). -/
  | spent (W : Work) (Y : Name) (i : Nat)
  /-- `own W c x`: in its cycle `c`, after its gate opened, work `W` read its work file
  again and it was `x` with no mark (spec 5.7). -/
  | own (W : Work) (c : Nat) (x : St)
  /-- `number W c x`: in its cycle `c` the world's work read what it keeps and it had the
  number of `x` (spec 5.7). -/
  | number (W : Work) (c : Nat) (x : St)
  /-- `begin W c x N`: in its cycle `c` work `W` began a step from state `x`; `N` is the
  newest wave number among what it read at its gate in that cycle (spec 5.8). -/
  | begin (W : Work) (c : Nat) (x : St) (N : Nat)
deriving DecidableEq, Repr

/-! ### What a process holds (spec 4.1, 5.1) -/

/-- Spec 4.1. Where an observer is in its life: at one of the five file operations of a new
life, or before the file operation of that name in its cycle. -/
inductive OPc where
  | init1
  | init2
  | init3
  | init4
  | init5
  | look
  | wave
  | waveWrite
  | waveBack
  | ahead1
  | ahead2
  | vouch
  | word
deriving DecidableEq, Repr

/-- Spec 4.1. What an observer holds. -/
structure Obs where
  pc : OPc
  /-- `wave`. -/
  wave : Nat
  /-- `vouch_wave`. -/
  vouchWave : Nat
  /-- `standing`. -/
  standing : Bool
  /-- `my_vouch`. -/
  myVouch : Option St
  /-- `roll_wave`. -/
  rollWave : Nat
  /-- `rolling`. -/
  rolling : Bool
  /-- `right`: the state this cycle's look found right, if it found one right. -/
  right : Option St
  /-- `wrong`: this cycle's look found the work wrong. -/
  wrong : Bool
  /-- `stopped`, for this cycle. -/
  stopped : Bool
  /-- `prompt`, for this cycle. -/
  prompt : Bool
  /-- `said`: what it has read for its word so far in this cycle. -/
  copies : List VFile
  /-- In a new life: the vouch file it read named a state, and is still to be taken back. -/
  pend : Bool
deriving DecidableEq, Repr

/-- Spec 5.1. Where a work process is: reading at the start of a life, between cycles, at
its gate, or before the file operation of that name in its step. -/
inductive WPc where
  | fresh
  | idle
  | gate
  | reread
  | content
  | mark
  | store
  | finish
  | count
deriving DecidableEq, Repr

/-- Spec 5.1. What a work process holds. -/
structure WorkL where
  pc : WPc
  /-- `used`, one number for each observer of the gate list read so far. -/
  used : List Nat
  /-- `said`: what it has read at its gate so far in this cycle. -/
  copies : List VFile
  /-- `mine`. -/
  mine : Option St
  /-- What `world::wrote` would give: the state this process itself last wrote, not yet
  taken into `mine`. -/
  wrote : Option St
  /-- `gate.step`, `gate.hash`: its own state as read at the gate in this cycle. -/
  cur : St
  /-- `gate.wave`: the newest wave number among what it read in this cycle. -/
  newest : Nat
  /-- The number of the state the step under way leads to. -/
  next : Nat
  /-- Spec 8.3. How many cycles this work has begun, over all its lives. For the theorems
  only. -/
  cyc : Nat
deriving DecidableEq, Repr

/-- Everything: what each process holds, the shared files, and the record. -/
structure State where
  /-- What each life of each observer holds. Lives are numbered from nought. -/
  obs : Name → Nat → Obs
  /-- Spec 6.2. The number of each observer's latest life. -/
  life : Name → Nat
  work : Work → WorkL
  /-- Spec 3.1. `wave/X`. -/
  waveF : Name → Nat
  /-- Spec 3.3. `vouch/X`. -/
  vouchF : Name → VFile
  /-- Spec 3.4. `roll/X`. -/
  rollF : Name → VFile
  /-- Spec 3.5. `work/W`. -/
  workF : Work → WFile
  /-- Spec 3.6. What the work keeps beside its work file, as its number. -/
  contentF : Work → Nat
  /-- Spec 8.1. The record, newest first. -/
  log : List Event

/-! ### Small tools -/

/-- A function changed at one place. -/
def upd {α β : Type} [DecidableEq α] (f : α → β) (a : α) (b : β) : α → β :=
  fun x => if x = a then b else f x

/-- The largest of a list of numbers, nought for none. -/
def maxOf (l : List Nat) : Nat :=
  l.foldl Nat.max 0

/-- A file taken back with a number: the next write of that file. -/
def takenBack (f : VFile) (n : Nat) : VFile :=
  { st := none, num := n, inst := f.inst + 1 }

/-- A file written naming a state with a number: the next write of that file. -/
def naming (f : VFile) (x : St) (n : Nat) : VFile :=
  { st := some x, num := n, inst := f.inst + 1 }

/-- Spec 2.8. What observer `Y` says, as the files stand. -/
def saysF (s : State) (Y : Name) : VFile :=
  if saysRoll P Y then s.rollF Y else s.vouchF Y

/-! ### An observer (spec 4) -/

/-- Spec 4.2. What a new life of an observer holds before its first step. -/
def Obs.born : Obs :=
  { pc := OPc.init1, wave := 0, vouchWave := 0, standing := false, myVouch := none,
    rollWave := 0, rolling := false, right := none, wrong := false, stopped := false,
    prompt := false, copies := [], pend := false }

/-- What a look can come to. -/
inductive Verdict where
  | right
  | wait
  | wrong
deriving DecidableEq, Repr

/-- Spec 4.8. Do these all name one state, each with a number no more than `few` behind
`wave` and not ahead of it? Then that state. -/
def agree (few wave : Nat) (vals : List VFile) : Option St :=
  match vals with
  | [] => none
  | v :: _ =>
    match v.st with
    | none => none
    | some x =>
      if vals.all (fun y => y.st == some x && decide (wave ≤ y.num + few) && decide (y.num ≤ wave))
      then some x else none

/-- Spec 4.8. A coordinator's own vouch as it counts for its word: it names a state only
if this cycle's look found that very state right and its vouch for it stands. -/
def ownSaid (o : Obs) : VFile :=
  { st := if o.standing && o.right.isSome && (o.right == o.myVouch) then o.myVouch else none,
    num := o.vouchWave, inst := 0 }

/-- The next step of life `k` of observer `X`. `v`, `stopped`, `prompt` are what its look,
its flags and its clock come to in this cycle, used at the look step (spec 4.3, 4.4).
`above` is whether it finds its coordinator right, used at the wave (spec 4.5). Only the
latest life takes steps, unless earlier lives can go on (spec 6.2). -/
def obsStep (s : State) (X : Name) (k : Nat) (v : Verdict) (stopped prompt above : Bool) :
    Option State :=
  if isObs P X && !P.bad X && decide (k ≤ s.life X) && (decide (k = s.life X) || P.overlap) then
    let o := s.obs X k
    let put (o' : Obs) : Name → Nat → Obs := upd s.obs X (upd (s.obs X) k o')
    match o.pc with
    | OPc.init1 =>
      -- spec 4.2, 1: it takes its wave number from its own wave file
      some { s with obs := put { o with pc := OPc.init2, wave := s.waveF X } }
    | OPc.init2 =>
      -- spec 4.2, 2: it takes the number of its vouch from its own vouch file
      let f := s.vouchF X
      some { s with obs := put { o with pc := OPc.init3, vouchWave := f.num, standing := false,
                                        myVouch := none, pend := checks P X && f.st.isSome } }
    | OPc.init3 =>
      -- spec 4.2, 2: and takes back a vouch that named a state
      some { s with
        obs := put { o with pc := OPc.init4, pend := false }
        vouchF := if o.pend then upd s.vouchF X (takenBack (s.vouchF X) o.vouchWave) else s.vouchF }
    | OPc.init4 =>
      -- spec 4.2, 3: it takes the number of its word from its own word file
      some { s with obs := put { o with pc := OPc.init5, rollWave := (s.rollF X).num, rolling := false } }
    | OPc.init5 =>
      -- spec 4.2, 3: and takes its word back
      some { s with
        obs := put { o with pc := OPc.look }
        rollF := if rolls P X then upd s.rollF X (takenBack (s.rollF X) o.rollWave) else s.rollF }
    | OPc.look =>
      -- spec 4.3: the look. It finds a state right only if the work file holds that state
      -- with no mark at this moment. Spec 4.4: `stopped` and `prompt` for this cycle.
      let right : Option St :=
        if checks P X then
          match v, workOf P X with
          | Verdict.right, some W => if (s.workF W).marked then none else some (s.workF W).st
          | _, _ => none
        else none
      let wrong : Bool := checks P X && decide (v = Verdict.wrong)
      some { s with
        obs := put { o with pc := OPc.wave, right := right, wrong := wrong,
                            stopped := stopped, prompt := prompt, copies := [] }
        log := (match right with
                | some x => [Event.looked X x]
                | none => [])
               ++ (if stopped then Event.halt X o.wave :: s.log else s.log) }
    | OPc.wave =>
      -- spec 4.5: the wave.
      match X with
      | [] =>
        -- the top observer counts
        if o.prompt && !o.stopped then
          some { s with
            obs := put { o with pc := OPc.waveBack, wave := o.wave + 1 }
            waveF := upd s.waveF X (o.wave + 1) }
        else some { s with obs := put { o with pc := OPc.waveBack } }
      | _ :: A =>
        -- any other observer reads its coordinator's number
        if o.prompt && above then
          let t := s.waveF A
          if decide (t < o.wave) || (decide (o.wave < t) && !o.stopped) then
            some { s with obs := put { o with pc := OPc.waveWrite, wave := t } }
          else some { s with obs := put { o with pc := OPc.waveBack } }
        else some { s with obs := put { o with pc := OPc.waveBack } }
    | OPc.waveWrite =>
      -- spec 4.5: it writes the number it took
      some { s with
        obs := put { o with pc := OPc.waveBack }
        waveF := upd s.waveF X o.wave }
    | OPc.waveBack =>
      -- spec 4.5: its wave file is made to hold the number it holds
      some { s with
        obs := put { o with pc := OPc.ahead1 }
        waveF := upd s.waveF X o.wave }
    | OPc.ahead1 =>
      -- spec 4.6: a vouch whose number is ahead of the number it holds is taken back
      if checks P X && decide (o.wave < o.vouchWave) then
        some { s with
          obs := put { o with pc := OPc.ahead2, vouchWave := o.wave - 1,
                              standing := false, myVouch := none }
          vouchF := upd s.vouchF X (takenBack (s.vouchF X) (o.wave - 1)) }
      else some { s with obs := put { o with pc := OPc.ahead2 } }
    | OPc.ahead2 =>
      -- spec 4.6: the same for its word
      if rolls P X && decide (o.wave < o.rollWave) then
        some { s with
          obs := put { o with pc := OPc.vouch, rollWave := o.wave - 1, rolling := false }
          rollF := upd s.rollF X (takenBack (s.rollF X) (o.wave - 1)) }
      else some { s with obs := put { o with pc := OPc.vouch } }
    | OPc.vouch =>
      -- spec 4.7: the vouch
      let pc' := if rolls P X then OPc.word else OPc.look
      if checks P X then
        match o.right with
        | some x =>
          if !o.stopped && o.prompt && decide (o.vouchWave < o.wave) then
            some { s with
              obs := put { o with pc := pc', vouchWave := o.wave, standing := true,
                                  myVouch := some x }
              vouchF := upd s.vouchF X (naming (s.vouchF X) x o.wave)
              log := Event.found X x o.wave :: s.log }
          else if o.standing && (o.stopped || o.wrong) then
            some { s with
              obs := put { o with pc := pc', standing := false, myVouch := none }
              vouchF := upd s.vouchF X (takenBack (s.vouchF X) o.vouchWave) }
          else some { s with obs := put { o with pc := pc' } }
        | none =>
          if o.standing && (o.stopped || o.wrong) then
            some { s with
              obs := put { o with pc := pc', standing := false, myVouch := none }
              vouchF := upd s.vouchF X (takenBack (s.vouchF X) o.vouchWave) }
          else some { s with obs := put { o with pc := pc' } }
      else some { s with obs := put { o with pc := pc' } }
    | OPc.word =>
      -- spec 4.8: the word. First the reads, one a step.
      let rs := wordReads P X
      match rs[o.copies.length]? with
      | some Y =>
        some { s with obs := put { o with copies := o.copies ++ [saysF P s Y] } }
      | none =>
        -- all are read: it agrees or not, and writes
        let vals := o.copies ++ (if checks P X then [ownSaid o] else [])
        let agreed : Option St := if !o.stopped && o.prompt then agree P.few o.wave vals else none
        match agreed with
        | some x =>
          if o.rollWave < o.wave then
            some { s with
              obs := put { o with pc := OPc.look, rollWave := o.wave, rolling := true }
              rollF := upd s.rollF X (naming (s.rollF X) x o.wave)
              log := Event.word X x o.wave :: s.log }
          else some { s with obs := put { o with pc := OPc.look } }
        | none =>
          if o.rolling then
            some { s with
              obs := put { o with pc := OPc.look, rolling := false }
              rollF := upd s.rollF X (takenBack (s.rollF X) o.rollWave) }
          else some { s with obs := put { o with pc := OPc.look } }
  else none

/-! ### A work process (spec 5) -/

/-- Spec 5.2. What a new life of a work process holds before its first step. `wrote` is
what a look for a begun step left in `world::wrote`, if it wrote; `cyc` goes on. -/
def WorkL.born (wrote : Option St) (cyc : Nat) : WorkL :=
  { pc := WPc.fresh, used := [], copies := [], mine := none, wrote := wrote, cur := (0, 0),
    newest := 0, next := 0, cyc := cyc }

/-- Spec 5.9. The end of a cycle: a state this process wrote in the cycle becomes `mine`. -/
def endCycle (w : WorkL) : WorkL :=
  { w with pc := WPc.idle, mine := (match w.wrote with
                                    | some x => some x
                                    | none => w.mine), wrote := none }

/-- Spec 5.4. Letting go: no remembered number stays above the highest number shown. -/
def letGo (used : List Nat) (top : Nat) : List Nat :=
  if used.any (fun u => decide (top < u)) then used.map (fun u => Nat.min u top) else used

/-- Spec 5.6. Is what was read from one observer fresh for the state `x`? -/
def isFresh (few : Nat) (x : St) (settled : Bool) (newest : Nat) (c : VFile) (u : Nat) : Bool :=
  settled && (c.st == some x) && decide (u < c.num) && decide (newest ≤ c.num + few)

/-- The next step of work process `W`. `go` is whether it goes on where the source lets it
stop for a reason outside the model (nothing to do, `still()` false: spec 5.8). `c` is the
number of the state its step leads to, used when it begins a step. -/
def workStep (s : State) (W : Work) (go : Bool) (c : Nat) : Option State :=
  let gl := gateList P W
  if gl.isEmpty then none else
    let w := s.work W
    match w.pc with
    | WPc.fresh =>
      -- spec 5.2: a new life takes what it finds as used up, one read a step
      match gl[w.used.length]? with
      | some Y =>
        let f := saysF P s Y
        some { s with
          work := upd s.work W { w with used := w.used ++ [f.num],
                                        pc := if w.used.length + 1 < gl.length then WPc.fresh else WPc.idle }
          log := Event.spent W Y f.inst :: s.log }
      | none => some { s with work := upd s.work W { w with pc := WPc.idle } }
    | WPc.idle =>
      -- a cycle begins
      some { s with work := upd s.work W { w with pc := WPc.gate, copies := [], cyc := w.cyc + 1 } }
    | WPc.gate =>
      match gl[w.copies.length]? with
      | some Y =>
        -- spec 5.3: the gate reads, one a step
        some { s with work := upd s.work W { w with copies := w.copies ++ [saysF P s Y] } }
      | none =>
        -- spec 5.4: letting go
        let nums := w.copies.map (fun f => f.num)
        let used1 := letGo w.used (maxOf nums)
        -- spec 5.5: its own state, read after the gate
        let f := s.workF W
        let x := f.st
        let changed : Bool := !(w.mine == some x)
        let used2 := if changed then List.zipWith Nat.max used1 nums else used1
        let log1 := if changed then (List.zipWith (fun Y c => Event.spent W Y c.inst) gl w.copies) ++ s.log else s.log
        -- spec 5.6: fresh, and open
        let newest := maxOf ((w.copies.filter (fun c => c.st.isSome)).map (fun c => c.num))
        let may : Bool := (List.zipWith (isFresh P.few x (!f.marked) newest) w.copies used2).all id
        let used3 := if may then nums else used2
        let log2 := if may then (List.zipWith (fun Y c => Event.opened W Y c.inst) gl w.copies) ++ log1 else log1
        let w' := { w with used := used3, mine := some x, cur := x, newest := newest }
        if may && go then
          some { s with
            work := upd s.work W { w' with pc := (match kindOf P W with
                                                  | Kind.counter => WPc.count
                                                  | _ => WPc.reread) }
            log := log2 }
        else some { s with work := upd s.work W (endCycle w'), log := log2 }
    | WPc.reread =>
      -- spec 5.7: it reads its work file again
      if s.workF W = { st := w.cur, marked := false } then
        some { s with
          work := upd s.work W { w with pc := (match kindOf P W with
                                               | Kind.world => WPc.content
                                               | _ => WPc.mark) }
          log := Event.own W w.cyc w.cur :: s.log }
      else some { s with work := upd s.work W (endCycle w) }
    | WPc.content =>
      -- spec 5.7: the world works the number out again from what it keeps
      if s.contentF W = w.cur.2 then
        some { s with
          work := upd s.work W { w with pc := WPc.mark }
          log := Event.number W w.cyc w.cur :: s.log }
      else some { s with work := upd s.work W (endCycle w) }
    | WPc.mark =>
      -- spec 5.8: the step begins with the write of the mark
      if go then
        some { s with
          work := upd s.work W { w with pc := WPc.store, next := c }
          workF := upd s.workF W { st := w.cur, marked := true }
          log := Event.begin W w.cyc w.cur w.newest :: s.log }
      else some { s with work := upd s.work W (endCycle w) }
    | WPc.store =>
      -- spec 5.8: what it keeps is written
      some { s with
        work := upd s.work W { w with pc := WPc.finish }
        contentF := upd s.contentF W w.next }
    | WPc.finish =>
      -- spec 5.8: the new state is written, and the cycle ends
      some { s with
        work := upd s.work W (endCycle { w with wrote := some (w.cur.1 + 1, w.next) })
        workF := upd s.workF W { st := (w.cur.1 + 1, w.next), marked := false } }
    | WPc.count =>
      -- spec 5.8: the counter's step is one write, with no mark
      if go then
        some { s with
          work := upd s.work W (endCycle { w with wrote := some (w.cur.1 + 1, c) })
          workF := upd s.workF W { st := (w.cur.1 + 1, c), marked := false }
          log := Event.begin W w.cyc w.cur w.newest :: s.log }
      else some { s with work := upd s.work W (endCycle w) }

/-! ### The environment, and all steps (spec 6) -/

/-- Everything that can happen in one step. -/
inductive Action where
  /-- The next step of life `k` of an observer that does not do wrong (spec 4). -/
  | obs (X : Name) (k : Nat) (v : Verdict) (stopped prompt above : Bool)
  /-- The next step of a work process (spec 5). -/
  | work (W : Work) (go : Bool) (c : Nat)
  /-- Spec 6.2. An observer other than `T` is started again: its next life begins. -/
  | restartObs (X : Name)
  /-- Spec 6.2. A work process is ended and started again. -/
  | restartWork (W : Work) (wrote : Option St)
  /-- Spec 6.3. A work file is written by a process other than its work process. -/
  | setWork (W : Work) (f : WFile)
  /-- Spec 6.3. What a work keeps is written by a process other than its work process. -/
  | setContent (W : Work) (c : Nat)
  /-- Spec 6.4. A file of an observer that does wrong comes to hold any value. -/
  | wrongWave (X : Name) (n : Nat)
  | wrongVouch (X : Name) (f : VFile)
  | wrongRoll (X : Name) (f : VFile)

/-- One step of the model, where the action can be taken. -/
def next (s : State) : Action → Option State
  | Action.obs X k v st pr ab => obsStep P s X k v st pr ab
  | Action.work W go c => workStep P s W go c
  | Action.restartObs X =>
    if isObs P X && !P.bad X && !X.isEmpty then
      some { s with
        life := upd s.life X (s.life X + 1)
        obs := upd s.obs X (upd (s.obs X) (s.life X + 1) Obs.born) }
    else none
  | Action.restartWork W wrote =>
    if (gateList P W).isEmpty then none
    else some { s with work := upd s.work W (WorkL.born wrote (s.work W).cyc) }
  | Action.setWork W f => some { s with workF := upd s.workF W f }
  | Action.setContent W c => some { s with contentF := upd s.contentF W c }
  | Action.wrongWave X n => if P.bad X then some { s with waveF := upd s.waveF X n } else none
  | Action.wrongVouch X f => if P.bad X then some { s with vouchF := upd s.vouchF X f } else none
  | Action.wrongRoll X f => if P.bad X then some { s with rollF := upd s.rollF X f } else none

/-- Spec 7. The start: every file empty, every work file at step nought, every process
at the beginning of its first life, nothing recorded. -/
def init : State :=
  { obs := fun _ _ => Obs.born
    life := fun _ => 0
    work := fun _ => WorkL.born none 0
    waveF := fun _ => 0
    vouchF := fun _ => { st := none, num := 0, inst := 0 }
    rollF := fun _ => { st := none, num := 0, inst := 0 }
    workF := fun _ => { st := (0, 0), marked := false }
    contentF := fun _ => 0
    log := [] }

/-- The states the model can reach. -/
inductive Reach : State → Prop where
  | init : Reach init
  | step {s s' : State} (a : Action) : Reach s → next P s a = some s' → Reach s'

/-- A run of steps, one after another; none if one of them cannot be taken. -/
def run (s : State) : List Action → Option State
  | [] => some s
  | a :: as =>
    match next P s a with
    | some s' => run s' as
    | none => none

end OneAgent
