import Std
namespace BLCS
-- A one-step parent of every removed leaf survives that round.
def Retained (old next : X → Prop) : Prop := ∀ x, next x → old x
def Cover (d : X → X → Nat) (old next : X → Prop) (k : Nat) : Prop :=
 ∀ x, old x → ∃ y, next y ∧ d x y ≤ k
theorem retain_trans {a b c : X → Prop} (h : Retained a b) (g : Retained b c) : Retained a c :=
 fun x hx => h x (g x hx)
theorem cover_comp {d : X → X → Nat} {a b c : X → Prop} {k l : Nat}
 (triangle : ∀ x y z, d x z ≤ d x y + d y z)
 (h : Cover d a b k) (g : Cover d b c l) : Cover d a c (k+l) := by
 intro x hx
 obtain ⟨y,hy,dy⟩:=h x hx
 obtain ⟨z,hz,dz⟩:=g y hy
 exact ⟨z,hz,Nat.le_trans (triangle x y z) (Nat.add_le_add dy dz)⟩
theorem unit_cover {d : X → X → Nat} {a b : X → Prop}
 (diag : ∀ x,d x x=0) (parent : ∀ x,a x → ¬ b x → ∃ y,b y ∧ d x y ≤ 1) : Cover d a b 1 := by
 intro x hx
 by_cases h:b x
 · exact ⟨x,h,by simp [diag]⟩
 · exact parent x hx h
theorem no_component_loss {d : X → X → Nat} {a b : X → Prop} {k : Nat} (h : Cover d a b k) (x : X) (hx : a x) : ∃ y,b y := by
 obtain ⟨y,hy,_⟩:=h x hx
 exact ⟨y,hy⟩
theorem restore {a b removed : X → Prop} (h : ∀ x, a x ↔ b x ∨ removed x) (x : X) : a x ↔ b x ∨ removed x := h x
#print axioms cover_comp
#print axioms unit_cover
end BLCS
