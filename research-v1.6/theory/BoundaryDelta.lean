import Std
namespace SCSG1
-- Local mass accounting including signed reservoir flux.
theorem openMass (v ice inside supplied released frozen : Int) :
    (v + inside + supplied - released - frozen) + (ice + frozen) =
      (v + ice) + inside + supplied - released := by omega
theorem internalPairCancels (v w f : Int) : (v + f) + (w - f) = v + w := by omega
theorem boundedUpdate (v m flux : Int) 
    (fl : -v ≤ flux) (fh : flux ≤ m-v) : 0 ≤ v + flux ∧ v + flux ≤ m := by omega
theorem outgoingBound (v q : Int) (hv : 0 ≤ v) (hq : 16*q ≤ v) :
    8*q ≤ v := by omega
def frontier (dep : X → X → Prop) (a b : X → S) (p q : X → P) (x : X) : Prop :=
  (∃ y, dep x y ∧ a y ≠ b y) ∨ p x ≠ q x
theorem outsideFrontier {dep : X → X → Prop} {a b : X → S} {p q : X → P}
    {updateCell : (X → S) → P → X → R}
    (depends : ∀ x (s t : X → S) k, (∀ y, dep x y → s y = t y) → updateCell s k x = updateCell t k x)
    (x : X) (h : ¬ frontier dep a b p q x) : updateCell a (p x) x = updateCell b (q x) x := by
  have hs : ∀ y, dep x y → a y = b y := by
    intro y hy
    classical
    by_cases he : a y = b y
    · exact he
    · exact False.elim (h (Or.inl ⟨y,hy,he⟩))
  have hp : p x = q x := by
    classical
    by_cases he : p x = q x
    · exact he
    · exact False.elim (h (Or.inr he))
  rw [hp]
  exact depends x a b (q x) hs
-- Recover both state and boundary flow, not just state. R may be a product.
theorem patchExact {dep : X → X → Prop} {a b : X → S} {p q : X → P}
    {updateCell : (X → S) → P → X → R}
    (depends : ∀ x (s t : X → S) k, (∀ y, dep x y → s y = t y) → updateCell s k x = updateCell t k x)
    (dec : ∀ x, Decidable (frontier dep a b p q x)) :
    (fun x => @ite R (frontier dep a b p q x) (dec x) (updateCell a (p x) x) (updateCell b (q x) x)) =
      fun x => updateCell a (p x) x := by
  funext x
  by_cases h : frontier dep a b p q x
  · simp [h]
  · rw [if_neg h, outsideFrontier depends x h]
theorem ledgerOne (base actual : Int) : base + (actual-base) = actual := by omega
def ledger (xs : List (Int × Int)) : Int :=
  (xs.map Prod.fst).sum + (xs.map fun p => p.snd - p.fst).sum
theorem ledgerExact (xs : List (Int × Int)) : ledger xs = (xs.map Prod.snd).sum := by
  induction xs with
  | nil => rfl
  | cons p xs ih =>
    simp only [ledger,List.map_cons,List.sum_cons] at ih ⊢
    omega
-- Counterexample: three-cell implicit solve (scaled by 8).
-- [2,-1,0; -1,3,-1; 0,-1,2] * [5,2,1] = [8,0,0].
theorem implicitNonlocal : 2*5-2 = 8 ∧ (-(5:Int)+3*2-1 = 0) ∧ (-(2:Int)+2*1 = 0) ∧ 5+2+1 = 8 ∧ 1 ≠ 0 := by decide
theorem equalStateNotEqualLedger : ∃ (v old l₁ l₂ : Int), old+l₁ = v ∧ old+10+l₂ = v ∧ l₁ ≠ l₂ := by
  exact ⟨150,160,-10,-20,by decide⟩
#print axioms outsideFrontier
#print axioms patchExact
#print axioms ledgerExact
#print axioms implicitNonlocal
end SCSG1
