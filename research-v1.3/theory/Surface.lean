import Std
namespace SDMS
def face (s : X → Bool) (near : X → K → Option X) (x : X) (k : K) : Bool :=
  s x && !(match near x k with | none => false | some y => s y)
def affected (near : X → K → Option X) (a b : X → Bool) (x : X) : Prop :=
  a x ≠ b x ∨ ∃ k y, near x k = some y ∧ a y ≠ b y
theorem unaffectedFace {near : X → K → Option X} {a b : X → Bool}
    (x : X) (k : K) (h : ¬ affected near a b x) : face a near x k = face b near x k := by
  have hx : a x = b x := by
    by_cases h' : a x = b x
    · exact h'
    · exact False.elim (h (Or.inl h'))
  unfold face
  rw [hx]
  cases hn : near x k with
  | none => rfl
  | some y =>
    have hy : a y = b y := by
      by_cases h' : a y = b y
      · exact h'
      · exact False.elim (h (Or.inr ⟨k,y,hn,h'⟩))
    simp [hy]
theorem incrementalExact {near : X → K → Option X} {a b : X → Bool}
    (dec : ∀ x, Decidable (affected near a b x)) :
    (fun x k => @ite Bool (affected near a b x) (dec x) (face b near x k) (face a near x k)) =
      fun x k => face b near x k := by
  funext x k
  by_cases h : affected near a b x
  · simp [h]
  · rw [if_neg h,unaffectedFace x k h]
theorem internalFaceRemoved {s : X → Bool} {near : X → K → Option X}
    {x y : X} {k : K} (h : near x k = some y) (sy : s y = true) : face s near x k = false := by simp [face,h,sy]
theorem exposedFacePresent {s : X → Bool} {near : X → K → Option X}
    {x : X} {k : K} (sx : s x = true) (h : near x k = none) : face s near x k = true := by simp [face,sx,h]
#print axioms unaffectedFace
#print axioms incrementalExact
end SDMS
