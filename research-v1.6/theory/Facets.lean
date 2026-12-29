import Std
namespace FCCS
-- A profile is evaluated against the two separately classified face counts.
def capacity (prism : Nat → Nat) (basal h v : Nat) : Nat := prism h + basal * v
def attach (available cap : Nat) : Nat := min available cap
theorem capNonnegative (p : Nat → Nat) (b h v : Nat) : 0 ≤ capacity p b h v := Nat.zero_le _
theorem attachAvailable (a c : Nat) : attach a c ≤ a := Nat.min_le_left _ _
theorem attachCapacity (a c : Nat) : attach a c ≤ c := Nat.min_le_right _ _
theorem attachMass (a ice cap : Nat) : a - attach a cap + (ice + attach a cap) = a + ice := by
  have := attachAvailable a cap
  omega
theorem sameSignature (p : Nat → Nat) (b h v h' v' : Nat) (hh : h = h') (hv : v = v') :
    capacity p b h v = capacity p b h' v' := by simp [hh,hv]
theorem noContact (p : Nat → Nat) (b : Nat) (h : p 0 = 0) : capacity p b 0 0 = 0 := by simp [capacity,h]
theorem differentFaceCountsMatter : capacity (fun n => 3*n) 1 1 0 ≠ capacity (fun n => 3*n) 1 0 1 := by decide
-- Time-dependent exact sharing: each step must commute with decoding.
def execute (f : P → S → S) (s : S) : List P → S
  | [] => s
  | p::ps => execute f (f p s) ps
theorem historyExact {P S Q : Type} (full : P → S → S) (shared : P → Q → Q)
    (decode : Q → S) (commute : ∀ p q, decode (shared p q) = full p (decode q))
    (ps : List P) (q : Q) :
    decode (execute shared q ps) = execute full (decode q) ps := by
  induction ps generalizing q with
  | nil => rfl
  | cons p ps ih =>
    simp only [execute]
    rw [ih, commute]
-- Multiset / average of the history is not enough for nonlinear state transitions.
theorem historyOrderCounterexample :
    execute (fun (p : Bool) (n : Nat) => if p then n + 1 else n * 2) 1 [true,false] ≠
    execute (fun (p : Bool) (n : Nat) => if p then n + 1 else n * 2) 1 [false,true] := by decide
#print axioms attachMass
#print axioms historyExact
#print axioms historyOrderCounterexample
end FCCS
