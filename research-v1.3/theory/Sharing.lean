import Std
namespace SCSG
variable {X Q G S : Type}
def Invariant (act : G → X → X) (s : X → S) : Prop :=
  ∀ g x, s (act g x) = s x
def Equivariant (act : G → X → X) (step : (X → S) → X → S) : Prop :=
  ∀ s g x, step (fun y => s (act g y)) x = step s (act g x)
theorem invariantStep {act : G → X → X} {step : (X → S) → X → S}
    (equiv : Equivariant act step) {s : X → S} (hs : Invariant act s) :
    Invariant act (step s) := by
  intro g x
  have h : (fun y => s (act g y)) = s := funext (hs g)
  have e := equiv s g x
  rw [h] at e
  exact e.symm
def lift (classOf : X → Q) (a : Q → S) : X → S := fun x => a (classOf x)
def restrict (rep : Q → X) (s : X → S) : Q → S := fun q => s (rep q)
theorem exactLift {act : G → X → X} {classOf : X → Q} {rep : Q → X}
    (orbit : ∀ x, ∃ g, act g (rep (classOf x)) = x)
    {s : X → S} (hs : Invariant act s) :
    lift classOf (restrict rep s) = s := by
  funext x
  obtain ⟨g, hg⟩ := orbit x
  change s (rep (classOf x)) = s x
  calc
    s (rep (classOf x)) = s (act g (rep (classOf x))) := (hs g _).symm
    _ = s x := congrArg s hg
def qstep (classOf : X → Q) (rep : Q → X)
    (step : (X → S) → X → S) (a : Q → S) : Q → S :=
  restrict rep (step (lift classOf a))
theorem oneStep {act : G → X → X} {classOf : X → Q} {rep : Q → X}
    {step : (X → S) → X → S} (equiv : Equivariant act step)
    (orbit : ∀ x, ∃ g, act g (rep (classOf x)) = x)
    (a : Q → S) (h : Invariant act (lift classOf a)) :
    lift classOf (qstep classOf rep step a) = step (lift classOf a) :=
  exactLift orbit (invariantStep equiv h)
def iterate (f : A → A) : Nat → A → A
  | 0, a => a
  | n+1, a => f (iterate f n a)
theorem manySteps {act : G → X → X} {classOf : X → Q} {rep : Q → X}
    {step : (X → S) → X → S} (equiv : Equivariant act step)
    (orbit : ∀ x, ∃ g, act g (rep (classOf x)) = x)
    (a : Q → S) (h : Invariant act (lift classOf a)) (n : Nat) :
    lift classOf (iterate (qstep classOf rep step) n a) =
      iterate step n (lift classOf a) := by
  have inv (k : Nat) : Invariant act (iterate step k (lift classOf a)) := by
    induction k with
    | zero => exact h
    | succ k ih => exact invariantStep equiv ih
  induction n with
  | zero => rfl
  | succ k ih =>
    change lift classOf (qstep classOf rep step (iterate (qstep classOf rep step) k a)) =
      step (iterate step k (lift classOf a))
    have hk : Invariant act (lift classOf (iterate (qstep classOf rep step) k a)) := by rw [ih]; exact inv k
    rw [oneStep equiv orbit _ hk, ih]
theorem refinementExact {R : Type} (parent : R → Q) (child : X → R)
    (coarse : X → Q) (h : ∀ x, parent (child x) = coarse x) (a : Q → S) :
    lift child (fun r => a (parent r)) = lift coarse a := by
  funext x
  change a (parent (child x)) = a (coarse x)
  rw [h]
theorem unequalCannotShare (classOf : X → Q) (s : X → S) (x y : X)
    (same : classOf x = classOf y) (different : s x ≠ s y) :
    ¬ ∃ a : Q → S, lift classOf a = s := by
  intro ⟨a, h⟩
  apply different
  rw [← h]
  change a (classOf x) = a (classOf y)
  rw [same]
theorem pairFluxMass (left right flow : Int) :
    (left + flow) + (right - flow) = left + right := by omega
theorem attachmentMass (vapor ice move : Int) :
    (vapor - move) + (ice + move) = vapor + ice := by omega
theorem freezingMass (vapor ice : Int) :
    0 + (ice + vapor) = vapor + ice := by omega
#print axioms pairFluxMass
#print axioms attachmentMass
#print axioms freezingMass
#print axioms invariantStep
#print axioms exactLift
#print axioms oneStep
#print axioms manySteps
#print axioms refinementExact
#print axioms unequalCannotShare
end SCSG
