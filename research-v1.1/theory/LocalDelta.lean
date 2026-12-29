import Std
namespace LDCS
variable {X S : Type}
def Local (dep : X → X → Prop) (step : (X → S) → X → S) : Prop :=
  ∀ (a b : X → S) x, (∀ y, dep x y → a y = b y) → step a x = step b x
def Frontier (dep : X → X → Prop) (actual base : X → S) (x : X) : Prop :=
  ∃ y, dep x y ∧ actual y ≠ base y
theorem outsideFrontier {dep : X → X → Prop} {step : (X → S) → X → S}
    (locality : Local dep step) (a b : X → S) (x : X)
    (h : ¬ Frontier dep a b x) : step a x = step b x := by
  apply locality a b x
  intro y d
  by_cases e : a y = b y
  · exact e
  · exact False.elim (h ⟨y,d,e⟩)
theorem nextSupport {dep : X → X → Prop} {step : (X → S) → X → S}
    (locality : Local dep step) (a b : X → S) (x : X)
    (h : step a x ≠ step b x) : Frontier dep a b x := by
  classical
  by_cases hn : Frontier dep a b x
  · exact hn
  · exact False.elim (h (outsideFrontier locality a b x hn))
noncomputable def patchStep (dep : X → X → Prop) (step : (X → S) → X → S)
    (a b : X → S) (x : X) : S := by
  classical
  exact if Frontier dep a b x then step a x else step b x
theorem patchExact {dep : X → X → Prop} {step : (X → S) → X → S}
    (locality : Local dep step) (a b : X → S) :
    patchStep dep step a b = step a := by
  classical
  funext x
  unfold patchStep
  split
  · rfl
  · exact (outsideFrontier locality a b x (by assumption)).symm
def decode (base : X → S) (patch : X → Option S) (x : X) : S :=
  (patch x).getD (base x)
noncomputable def encode (a b : X → S) (x : X) : Option S := by
  classical
  exact if a x = b x then none else some (a x)
theorem decodeEncode (a b : X → S) : decode b (encode a b) = a := by
  classical
  funext x
  unfold decode encode
  split
  · rename_i h
    exact h.symm
  · rfl
theorem emptyWhenSame (a b : X → S) (x : X) (h : a x = b x) :
    encode a b x = none := by
  classical
  unfold encode
  simp [h]
theorem patchThenCompress {dep : X → X → Prop} {step : (X → S) → X → S}
    (locality : Local dep step) (a b : X → S) :
    decode (step b) (encode (patchStep dep step a b) (step b)) = step a := by
  rw [decodeEncode,patchExact locality a b]
#print axioms outsideFrontier
#print axioms nextSupport
#print axioms patchExact
#print axioms decodeEncode
#print axioms emptyWhenSame
#print axioms patchThenCompress
end LDCS
