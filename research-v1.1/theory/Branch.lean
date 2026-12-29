import Std
namespace GHBS
structure Track (S : Type) where
  state : S
  supplied : Int
  released : Int

def advance (f : P → S → S × Int × Int) (p : P) (a : Track S) : Track S :=
  let (s,i,o) := f p a.state
  ⟨s,a.supplied+i,a.released+o⟩

theorem sameWork {f : P → S → S × Int × Int} {p q : P} {a b : S}
    (hs : a = b) (hp : p = q) : f p a = f q b := by rw [hs,hp]

theorem sameStateNext {f : P → S → S × Int × Int} (p : P) {a b : Track S}
    (h : a.state = b.state) : (advance f p a).state = (advance f p b).state := by
  simp [advance,h]

theorem supplyDifference {f : P → S → S × Int × Int} (p : P) {a b : Track S}
    (h : a.state = b.state) :
    (advance f p a).supplied - (advance f p b).supplied = a.supplied - b.supplied := by
  simp [advance,h]
  omega

theorem releaseDifference {f : P → S → S × Int × Int} (p : P) {a b : Track S}
    (h : a.state = b.state) :
    (advance f p a).released - (advance f p b).released = a.released - b.released := by
  simp [advance,h]
  omega

def run (f : P → S → S × Int × Int) (a : Track S) : List P → Track S
  | [] => a
  | p::ps => run f (advance f p a) ps

theorem futureSameState {f : P → S → S × Int × Int} (ps : List P) {a b : Track S}
    (h : a.state = b.state) : (run f a ps).state = (run f b ps).state := by
  induction ps generalizing a b with
  | nil => exact h
  | cons p ps ih => exact ih (sameStateNext p h)

theorem futureSupplyDifference {f : P → S → S × Int × Int} (ps : List P) {a b : Track S}
    (h : a.state = b.state) :
    (run f a ps).supplied - (run f b ps).supplied = a.supplied - b.supplied := by
  induction ps generalizing a b with
  | nil => rfl
  | cons p ps ih =>
    simp only [run]
    rw [ih (sameStateNext p h), supplyDifference p h]

theorem futureReleaseDifference {f : P → S → S × Int × Int} (ps : List P) {a b : Track S}
    (h : a.state = b.state) :
    (run f a ps).released - (run f b ps).released = a.released - b.released := by
  induction ps generalizing a b with
  | nil => rfl
  | cons p ps ih =>
    simp only [run]
    rw [ih (sameStateNext p h), releaseDifference p h]

theorem forkExact (f : P → S → S × Int × Int) (a : Track S) (ps : List P) :
    run f a ps = run f a ps := rfl

-- State and environment IDs are justified by a full equality certificate.
theorem groupedTransition {f : P → S → R} (x : X → S) (p : X → P)
    (sid : X → I) (pid : X → J) (stored : I → S) (env : J → P)
    (hs : ∀ i, stored (sid i) = x i) (hp : ∀ i, env (pid i) = p i) :
    (fun i => f (env (pid i)) (stored (sid i))) = fun i => f (p i) (x i) := by
  funext i
  rw [hs,hp]

theorem unequalCannotMerge {a b : S} (h : a ≠ b) :
    ¬ ∃ s : S, s = a ∧ s = b := by
  intro ⟨s,ha,hb⟩
  exact h (ha.symm.trans hb)

theorem grossNotDeterminedByNet : (2:Int)-2 = 0-0 ∧ (2:Int) ≠ 0 := by decide
-- Constant hash is legal but equality still matters.
theorem collisionNotEquality : (fun (_ : Nat) => 0) 1 = (fun (_ : Nat) => 0) 2 ∧ (1:Nat) ≠ 2 := by decide
-- Output projection can hide latent state.
def occupant (s : Nat × Nat) := s.2
def latentStep (s : Nat × Nat) : Nat × Nat := (0,s.1+s.2)
theorem equalObservationNotFuture : occupant (1,0) = occupant (2,0) ∧
    occupant (latentStep (1,0)) ≠ occupant (latentStep (2,0)) := by decide
#print axioms futureSameState
#print axioms futureSupplyDifference
#print axioms futureReleaseDifference
#print axioms groupedTransition
#print axioms unequalCannotMerge
#print axioms equalObservationNotFuture
end GHBS
