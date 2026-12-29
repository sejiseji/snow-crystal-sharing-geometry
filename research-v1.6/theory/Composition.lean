import Std
namespace ECS
variable {X S O : Type}
def merge [DecidableEq S] (b l r : X → S) (x : X) : S := if l x = b x then r x else l x
def influence (dep : X → X → Prop) (b a : X → S) (x : X) : Prop :=
  ∃ y, dep x y ∧ a y ≠ b y
theorem noInfluence {dep : X → X → Prop} {b a : X → S} {x : X}
    (h : ¬influence dep b a x) (y : X) (hy : dep x y) : a y = b y := by
  classical
  by_cases e : a y = b y
  · exact e
  · exact False.elim (h ⟨y,hy,e⟩)
theorem mergeReadsRight [DecidableEq S] {dep : X → X → Prop} {b l r : X → S} {x : X}
    (h : ¬ influence dep b l x) : ∀ y, dep x y → merge b l r y = r y := by
  intro y hy
  simp [merge,noInfluence h y hy]
theorem mergeReadsLeft [DecidableEq S] {dep : X → X → Prop} {b l r : X → S} {x : X}
    (h : ¬ influence dep b r x) : ∀ y, dep x y → merge b l r y = l y := by
  intro y hy
  unfold merge
  by_cases e : l y = b y
  · rw [if_pos e,noInfluence h y hy,e]
  · rw [if_neg e]

-- A local update output can contain both new state and reservoir flow.
theorem localChoice [DecidableEq S] {dep : X → X → Prop} {b l r a : X → S} (x : X)
    (step : (X → S) → X → O)
    (locality : ∀ s t x, (∀ y, dep x y → s y = t y) → step s x = step t x)
    (hactual : ∀ y, dep x y → a y = merge b l r y)
    (hsep : ¬ (influence dep b l x ∧ influence dep b r x)) :
    (step a x = step l x ∧ step r x = step b x) ∨
    (step a x = step r x ∧ step l x = step b x) := by
  classical
  by_cases hl : influence dep b l x
  · have hr : ¬influence dep b r x := fun h => hsep ⟨hl,h⟩
    apply Or.inl
    constructor
    · apply locality
      intro y hy
      exact (hactual y hy).trans (mergeReadsLeft hr y hy)
    · apply locality
      exact noInfluence hr
  · apply Or.inr
    constructor
    · apply locality
      intro y hy
      exact (hactual y hy).trans (mergeReadsRight hl y hy)
    · apply locality
      exact noInfluence hl

theorem mergedStateOutside [DecidableEq S] {dep : X → X → Prop} {b l r a : X → S} (x : X)
    (step : (X → S) → X → S)
    (locality : ∀ s t x, (∀ y, dep x y → s y = t y) → step s x = step t x)
    (hactual : ∀ y, dep x y → a y = merge b l r y)
    (hsep : ¬ (influence dep b l x ∧ influence dep b r x)) :
    step a x = merge (step b) (step l) (step r) x := by
  rcases localChoice x step locality hactual hsep with h|h
  · rcases h with ⟨ha,hr⟩
    rw [ha]
    unfold merge
    by_cases e : step l x = step b x
    · rw [if_pos e,hr,e]
    · rw [if_neg e]
  · rcases h with ⟨ha,hl⟩
    rw [ha]
    simp [merge,hl]

def candidate [DecidableEq S] (dep : X → X → Prop) (b l r a : X → S) (x : X) : Prop :=
  (influence dep b l x ∧ influence dep b r x) ∨ influence dep (merge b l r) a x

theorem patchExact [DecidableEq S] {dep : X → X → Prop} {b l r a : X → S}
    (step : (X → S) → X → S)
    (locality : ∀ s t x, (∀ y, dep x y → s y = t y) → step s x = step t x)
    (dec : ∀ x, Decidable (candidate dep b l r a x)) :
    (fun x => @ite S (candidate dep b l r a x) (dec x) (step a x)
      (merge (step b) (step l) (step r) x)) = step a := by
  funext x
  by_cases h : candidate dep b l r a x
  · simp [h]
  · rw [if_neg h]
    symm
    apply mergedStateOutside x step locality
    · exact noInfluence (fun h' => h (Or.inr h'))
    · exact fun h' => h (Or.inl h')
theorem fluxOutside {a b l r : Int}
    (h : (a=l ∧ r=b) ∨ (a=r ∧ l=b)) : a=l+r-b := by
  rcases h with h|h <;> omega
theorem fluxReplace (total l r b actual : Int) :
    total - (l+r-b) + actual = total-l-r+b+actual := by omega
-- Even a zero net flux may hide nonzero gross exchange; both ledgers matter.
theorem netDoesNotDetermineGross : (8:Int)-8=0-0 ∧ (8:Int)≠0 := by decide
-- Non-linearity: independent inputs below a threshold can jointly cross it.
def threshold (x : Nat) := if x ≥ 3 then 1 else 0
theorem nonlinearCounterexample : threshold 2 + threshold 2 ≠ threshold (2+2) := by decide
#print axioms patchExact
#print axioms localChoice
#print axioms fluxOutside
end ECS
