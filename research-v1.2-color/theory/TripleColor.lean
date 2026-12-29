import Std
namespace TCCS
def label (q r z : Int) : Int := (q-r+z)%3
theorem labelRange (q r z : Int) : 0 ≤ label q r z ∧ label q r z < 3 := by unfold label; omega
theorem neighbor1 (q r z : Int) : label q r z ≠ label (q+1) r z := by unfold label; omega
theorem neighbor2 (q r z : Int) : label q r z ≠ label q (r+1) z := by unfold label; omega
theorem neighbor3 (q r z : Int) : label q r z ≠ label (q-1) (r+1) z := by unfold label; omega
theorem neighbor4 (q r z : Int) : label q r z ≠ label (q-1) r z := by unfold label; omega
theorem neighbor5 (q r z : Int) : label q r z ≠ label q (r-1) z := by unfold label; omega
theorem neighbor6 (q r z : Int) : label q r z ≠ label (q+1) (r-1) z := by unfold label; omega
theorem neighbor7 (q r z : Int) : label q r z ≠ label q r (z+1) := by unfold label; omega
theorem neighbor8 (q r z : Int) : label q r z ≠ label q r (z-1) := by unfold label; omega
def rotateLabel (z a : Int) : Int := (2*z-a)%3
theorem rotationEquivariance (q r z : Int) :
    label (-r) (q+r) z = rotateLabel z (label q r z) := by unfold label rotateLabel; omega
theorem permInvolution (z a : Int) (ha : 0≤a) (hb : a<3) :
    rotateLabel z (rotateLabel z a) = a := by unfold rotateLabel; omega
theorem rot120Invariant (q r z : Int) : label (-q-r) q z = label q r z := by unfold label; omega
theorem hubFixed (z : Int) : rotateLabel z (label 0 0 z) = label 0 0 z := by unfold rotateLabel label; omega
theorem noFixedC6ProperColor (c : Int → Int → Int → Nat)
    (invariant : ∀ q r z, c (-r) (q+r) z = c q r z)
    (proper : c 1 0 0 ≠ c 0 1 0) : False := by
  have h := invariant 1 0 0
  have hs : c 0 1 0 = c 1 0 0 := by simpa using h
  exact proper hs.symm
-- A layer-independent palette permutation cannot realize the 60° map.
theorem noGlobalRotationMap (f : Int → Int)
    (h : ∀ q r z, f (label q r z) = label (-r) (q+r) z) : False := by
  have a : f 1 = 2 := by simpa [label] using h 1 0 0
  have b : f 1 = 1 := by simpa [label] using h 0 0 1
  omega
-- General three-label obstruction, not peculiar to the chosen formula.
theorem twoFixedColorsForceIdentity (f : Nat → Nat)
    (range : ∀ x, x<3 → f x<3)
    (injective : ∀ x y, f x=f y → x=y)
    (a b : Nat) (ha : a<3) (hb : b<3) (hab : a≠b)
    (fa : f a=a) (fb : f b=b) :
    ∀ x, x<3 → f x=x := by
  intro x hx
  by_cases hxa : x=a
  · rw [hxa,fa]
  by_cases hxb : x=b
  · rw [hxb,fb]
  have fxneA : f x≠a := by intro e; exact hxa (injective x a (e.trans fa.symm))
  have fxneB : f x≠b := by intro e; exact hxb (injective x b (e.trans fb.symm))
  have hr := range x hx
  omega
theorem noGlobalPermutationProper (c : Int → Int → Int → Nat) (f : Nat → Nat)
    (range : ∀ x, x<3 → f x<3)
    (injective : ∀ x y, f x=f y → x=y)
    (cr : ∀ q r z, c q r z<3)
    (equiv : ∀ q r z, f (c q r z)=c (-r) (q+r) z)
    (vertical : c 0 0 0 ≠ c 0 0 1)
    (ring : c 1 0 0 ≠ c 0 1 0) : False := by
  have a : f (c 0 0 0)=c 0 0 0 := by simpa using equiv 0 0 0
  have b : f (c 0 0 1)=c 0 0 1 := by simpa using equiv 0 0 1
  have identity := twoFixedColorsForceIdentity f range injective (c 0 0 0) (c 0 0 1)
    (cr 0 0 0) (cr 0 0 1) vertical a b
  have u : f (c 1 0 0)=c 1 0 0 := identity (c 1 0 0) (cr 1 0 0)
  have v : f (c 1 0 0)=c 0 1 0 := by simpa using equiv 1 0 0
  exact ring (u.symm.trans v)
theorem triangleNeedsThree (a b c : Nat) (ha : a<2) (hb : b<2) (hc : c<2)
    (hab : a≠b) (hac : a≠c) (hbc : b≠c) : False := by omega
def phase (a p : Int) := (a+p)%3
theorem phaseInjective (a b p : Int) (ha : 0≤a ∧ a<3) (hb : 0≤b ∧ b<3)
    (h : phase a p = phase b p) : a=b := by unfold phase at h; omega
theorem phasePreservesDistinct (a b p : Int) (ha : 0≤a ∧ a<3) (hb : 0≤b ∧ b<3)
    (h : a≠b) : phase a p ≠ phase b p := by
  intro he
  exact h (phaseInjective a b p ha hb he)
def flat (q r _z : Int) := (q-r)%3
theorem phaseStatesDistinct (label p q : Int) (hp : 0≤p ∧ p<3) (hq : 0≤q ∧ q<3)
    (h : p≠q) : phase label p ≠ phase label q := by
  intro he
  unfold phase at he
  omega
theorem flatRuleFailsVertically (q r z : Int) : flat q r z = flat q r (z+1) := rfl
def epoch (early middle final : Bool) : Option Nat :=
  if !final then none else if early then some 0 else if middle then some 1 else some 2
theorem earlyClassStable (m : Bool) : epoch true m true = some 0 := by cases m <;> decide
theorem middleClassStable : epoch false true true = some 1 := by decide
theorem newClass : epoch false false true = some 2 := by decide
theorem commonPrefixLabel (a b : Bool) : epoch a b true = epoch a b true := rfl
#print axioms neighbor1
#print axioms neighbor8
#print axioms rotationEquivariance
#print axioms noFixedC6ProperColor
#print axioms triangleNeedsThree
#print axioms phaseInjective
#print axioms noGlobalPermutationProper
end TCCS
namespace TCCS
def rotN : Nat → Int × Int → Int × Int
  | 0, p => p
  | n+1, p => let a := rotN n p; (-a.2,a.1+a.2)
def decode (z a : Int) (k : Nat) : Int := if k%2=0 then a else rotateLabel z a

theorem orbitDecode (q r z : Int) (k : Nat) :
    label (rotN k (q,r)).1 (rotN k (q,r)).2 z = decode z (label q r z) k := by
  induction k with
  | zero => rfl
  | succ k ih =>
    simp only [rotN]
    rw [rotationEquivariance, ih]
    by_cases h : k%2=0
    · have h' : (k+1)%2 ≠ 0 := by omega
      simp [decode,h,h']
    · have h' : (k+1)%2 = 0 := by omega
      simp only [decode,if_neg h,if_pos h']
      exact permInvolution z (label q r z) (labelRange q r z).1 (labelRange q r z).2

theorem witnessDecode (q r z x y : Int) (k : Nat) (w : rotN k (q,r)=(x,y)) :
    decode z (label q r z) k = label x y z := by
  have h := orbitDecode q r z k
  rw [w] at h
  exact h.symm

theorem multipleWitnessesAgree (q r z x y : Int) (k l : Nat)
    (a : rotN k (q,r)=(x,y)) (b : rotN l (q,r)=(x,y)) :
    decode z (label q r z) k = decode z (label q r z) l := by
  rw [witnessDecode q r z x y k a,witnessDecode q r z x y l b]

theorem decodeThenPhase (q r z x y p : Int) (k : Nat) (w : rotN k (q,r)=(x,y)) :
    phase (decode z (label q r z) k) p = phase (label x y z) p := by
  rw [witnessDecode q r z x y k w]

theorem rotationWithSharedPhase (q r z p : Int) :
    phase (label (-r) (q+r) z) p = (2*z+2*p-phase (label q r z) p)%3 := by
  unfold label phase
  omega
#print axioms orbitDecode
#print axioms multipleWitnessesAgree
#print axioms decodeThenPhase
#print axioms rotationWithSharedPhase
end TCCS
