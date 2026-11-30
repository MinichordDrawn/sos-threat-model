/- Runs of the model, evaluated: a check that the example statements are about runs the
model has. Not part of the proofs. -/
import OneAgentGate.Claims
open OneAgent

def ob (X : Name) : Action := Action.obs X 0 Verdict.right false true true
def obStopped (X : Name) : Action := Action.obs X 0 Verdict.right true true true
def wk (W : Work) : Action := Action.work W true 7
def rep (n : Nat) (a : Action) : List Action := List.replicate n a

def showRun (P : Params) (as : List Action) : String :=
  match run P init as with
  | none => "run not possible"
  | some s => reprStr (s.log.take 6) ++ "\n waveT=" ++ reprStr (s.waveF []) ++ " len=" ++ reprStr as.length

-- where a run stops being possible
def firstBad (P : Params) (as : List Action) : Option Nat := Id.run do
  let mut s := init
  let mut i := 0
  for a in as do
    match next P s a with
    | some s' => s := s'; i := i + 1
    | none => return some i
  return none

/-! G6 -/
def ringRun (C : Name) : List Action :=
  rep 16 (ob C) ++ rep 12 (ob (0 :: C)) ++ rep 12 (ob (1 :: C)) ++ rep 12 (ob (2 :: C)) ++ rep 10 (ob C)

def edgeRun : List Action :=
  rep 10 (wk Work.first) ++ rep 11 (ob []) ++ [Action.wrongWave [0] 1]
  ++ ringRun [1, 0] ++ ringRun [2, 0]
  ++ rep 5 (ob [0,0,0]) ++ [obStopped [0,0,0]]
  ++ [Action.wrongRoll [0] ⟨some (0,0), 1, 1⟩, Action.wrongRoll [0,0] ⟨some (0,0), 1, 1⟩]
  ++ rep 9 (wk Work.first)

#eval firstBad edgeTower edgeRun
#eval showRun edgeTower edgeRun
#eval (run edgeTower init edgeRun).map (fun s => (s.log.filter (fun e => match e with | Event.found _ _ _ => true | Event.halt _ _ => true | Event.word _ _ _ => true | _ => false)))

/-! tight, two levels -/
def tightRun : List Action :=
  rep 10 (wk Work.first) ++ rep 11 (ob [])
  ++ rep 16 (ob [0]) ++ rep 12 (ob [0,0]) ++ rep 12 (ob [1,0]) ++ rep 12 (ob [2,0])
  ++ rep 30 (ob [])
  ++ rep 11 (ob [0])
  ++ rep 9 (wk Work.first)
#eval firstBad plainTower tightRun
#eval showRun plainTower tightRun
#eval (run plainTower init tightRun).map (fun s => (s.log.filter (fun e => match e with | Event.found _ _ _ => true | Event.word _ _ _ => true | _ => false)))

/-! T wrong -/
def topRun : List Action :=
  [Action.wrongWave [] 5] ++ rep 12 (ob [0]) ++ rep 4 (ob [0])
  ++ [Action.wrongWave [] 1, Action.setWork Work.first ⟨(1, 7), false⟩]
  ++ rep 7 (ob [0])
#eval showRun topWrongTower topRun

/-! three levels, width 1: one look of T000 behind two steps from one state -/
def thin : Params := { levels := 3, width := 1, few := 5, bad := fun _ => false, overlap := false }
def thinRun : List Action :=
  rep 6 (wk Work.first) ++ rep 11 (ob [])
  ++ rep 15 (ob [0]) ++ rep 14 (ob [0,0]) ++ rep 12 (ob [0,0,0]) ++ rep 8 (ob [0,0]) ++ rep 9 (ob [0])
  ++ rep 9 (wk Work.first)
  ++ [Action.setWork Work.first ⟨(0,0), false⟩, Action.setContent Work.first 0]
  ++ rep 6 (ob []) ++ rep 10 (ob [0]) ++ rep 9 (ob [0,0])
  ++ rep 4 (wk Work.first)
  ++ rep 6 (ob []) ++ rep 10 (ob [0]) ++ rep 9 (ob [0,0])
  ++ rep 7 (wk Work.first)
#eval firstBad thin thinRun
#eval (run thin init thinRun).map (fun s => (s.log.filter (fun e => match e with | Event.found _ _ _ => true | Event.begin _ _ _ _ => true | Event.word _ _ _ => true | _ => false)))
#eval thinRun.length

/-! T wrong: G4 without "those above do not do wrong" -/
def obNoAbove (X : Name) : Action := Action.obs X 0 Verdict.right false true false
def g4Run : List Action :=
  rep 10 (wk Work.first) ++ [Action.wrongWave [] 100]
  ++ rep 16 (ob [0]) ++ rep 12 (ob [0,0]) ++ rep 12 (ob [1,0]) ++ rep 12 (ob [2,0]) ++ rep 10 (ob [0])
  ++ rep 5 (wk Work.first)
  ++ [Action.wrongWave [] 3] ++ rep 3 (ob [0])
  ++ [obStopped [0,0]] ++ rep 6 (ob [0,0]) ++ [obStopped [0,0]]
  ++ rep 4 (wk Work.first)
#eval firstBad topWrongTower g4Run
#eval (run topWrongTower init g4Run).map (fun s => (s.log.filter (fun e => match e with | Event.found _ _ _ => true | Event.begin _ _ _ _ => true | Event.halt _ _ => true | _ => false)))
#eval g4Run.length
