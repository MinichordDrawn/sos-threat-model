/-
What the theorems are stated with (spec 9.1): where an observer stands under a work's
gate, who does not do wrong, the bounds, and the concrete towers of the examples.
No proofs.
-/
import OneAgentGate.Model

namespace OneAgent

variable (P : Params)

/-- The length of a head's name: `T` itself in a tower of one level, a member of `T`
otherwise (spec 2.6). -/
def headLen : Nat :=
  if P.levels < 2 then 0 else 1

/-- How many levels an observer is below the head of its tower: 0 for the head, 1 for a
member of the head, and so on. -/
def depth (Y : Name) : Nat :=
  Y.length - headLen P

/-- `Y` is an observer in a tower that keeps the work `W`: a head of `W` or an observer
beneath one. (`h <:+ Y` says that the name `h` ends the list `Y`: `Y` is `h` or is
beneath `h`.) -/
def Under (W : Work) (Y : Name) : Prop :=
  isObs P Y = true ∧ ∃ h, h ∈ heads P W ∧ h <:+ Y

/-- `Y` does not do wrong, and neither does any observer on the way down to it from the
head of its tower, the head included. Observers elsewhere, and `T` in a tower of two
levels or more, may do wrong. -/
def ChainRight (Y : Name) : Prop :=
  ∀ A : Name, A <:+ Y → headLen P ≤ A.length → P.bad A = false

/-- `Y` does not do wrong, and neither does any observer above it, up to and with `T`. -/
def AboveRight (Y : Name) : Prop :=
  ∀ A : Name, A <:+ Y → P.bad A = false

/-- At most one observer does wrong. -/
def OneWrong : Prop :=
  ∀ A B : Name, P.bad A = true → P.bad B = true → A = B

/-- The bound, in multiples of `FEW`, for an observer `d` levels below its head when no
observer on the way down to it does wrong. -/
def lagRight (d : Nat) : Nat :=
  d / 2 + 1

/-- The bound, in multiples of `FEW`, for an observer `d` levels below its head when the
observer `q` levels below that head on the way down to it does wrong (`q < d`). -/
def lagPast (d q : Nat) : Nat :=
  (q + 1) / 2 + 1 + (d - q) / 2

/-- The bound, in multiples of `FEW`, for an observer `d` levels below its head when at
most one observer does wrong, wherever it is. -/
def lagOne (d : Nat) : Nat :=
  if d ≤ 1 then 1 else (d + 3) / 2

/-- What a reader holds of an observer `Y` when it has read a vouch or word of `Y` naming
`x` with the number `n`: the record of `Y`'s word if `Y` gives words, of its look if not
(spec 2.8). -/
def said (Y : Name) (x : St) (n : Nat) : Event :=
  if saysRoll P Y then Event.word Y x n else Event.found Y x n

/-! ### The towers of the examples -/

/-- No observer does wrong. -/
def nobody : Name → Bool := fun _ => false

/-- The tower of G6: three levels, rings of three, `FEW` = 5, and two observers doing
wrong: `T0`, the head of the world's tower, and its member `T00`. -/
def edgeTower : Params :=
  { levels := 3, width := 3, few := 5, bad := fun X => X == [0] || X == [0, 0], overlap := false }

/-- The tower of the examples with no fault: two levels, rings of three, `FEW` = 5. -/
def plainTower : Params :=
  { levels := 2, width := 3, few := 5, bad := nobody, overlap := false }

/-- A tower of two levels with rings of three and `FEW` = 5 in which only `T` does wrong. -/
def topWrongTower : Params :=
  { levels := 2, width := 3, few := 5, bad := fun X => X == [], overlap := false }

/-- A tower of three levels with rings of one and `FEW` = 5, no observer doing wrong: `T`,
`T0`, `T00`, `T000`. The program has no ring of one; it is the smallest tower in which the
work does not read the vouch of the observer at the bottom. -/
def thinTower : Params :=
  { levels := 3, width := 1, few := 5, bad := nobody, overlap := false }

/-- A tower of three levels with rings of three and `FEW` = 5, no observer doing wrong: the
program's own shape at three levels. -/
def plainThree : Params :=
  { levels := 3, width := 3, few := 5, bad := nobody, overlap := false }

/-- A tower of four levels with rings of three and `FEW` = 5 in which only `T00` does wrong:
a member of the head `T0` of the world's tower. -/
def oneWrongFour : Params :=
  { levels := 4, width := 3, few := 5, bad := fun X => X == [0, 0], overlap := false }

/-- A tower of two levels with rings of three and `FEW` = 5 in which only the head of the
world's tower, `T0`, does wrong. `T` does right. -/
def headWrongTower : Params :=
  { levels := 2, width := 3, few := 5, bad := fun X => X == [0], overlap := false }

/-- A tower of two levels with rings of three and `FEW` = 5, no observer doing wrong, in which
an earlier life of an observer can go on beside its latest (spec 6.2). -/
def twoLivesTower : Params :=
  { levels := 2, width := 3, few := 5, bad := nobody, overlap := true }

/-- The looks of observer `Y` in a record. -/
def looksOf (Y : Name) (l : List Event) : List Event :=
  l.filter (fun e => match e with
    | Event.found X _ _ => X == Y
    | _ => false)

end OneAgent
