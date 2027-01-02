import Std
namespace SCSGSubgroups

-- Exact finite-state, ordinary Euclidean axial coordinates; no physical or performance theorem.
def rot (x : Int × Int) : Int × Int := (-x.2, x.1 + x.2)
def power (g : X → X) : Nat → X → X
  | 0, x => x
  | n+1, x => power g n (g x)
def Invariant (g : X → X) (f : X → C) : Prop := ∀ x, f (g x) = f x

theorem rot_six (x : Int × Int) : power rot 6 x = x := by
  rcases x with ⟨q,r⟩
  simp [power,rot]
  omega

theorem rot_one_fixed (x : Int × Int) (h : rot x = x) : x=(0,0) := by
  rcases x with ⟨q,r⟩
  simp [rot] at h
  apply Prod.ext <;> simp <;> omega

theorem rot_two_fixed (x : Int × Int) (h : power rot 2 x = x) : x=(0,0) := by
  rcases x with ⟨q,r⟩
  simp [power,rot] at h
  apply Prod.ext <;> simp <;> omega

theorem rot_three_fixed (x : Int × Int) (h : power rot 3 x = x) : x=(0,0) := by
  rcases x with ⟨q,r⟩
  simp [power,rot] at h
  apply Prod.ext <;> simp <;> omega

theorem invariant_power (g : X → X) (f : X → C) (h : Invariant g f) (n : Nat) (x : X) :
    f (power g n x) = f x := by
  induction n generalizing x with
  | zero => rfl
  | succ n ih =>
    simp only [power]
    exact (ih (g x)).trans (h x)

theorem invariant_two_three (g : X → X) (f : X → C)
    (h2 : Invariant (power g 2) f) (h3 : Invariant (power g 3) f) :
    Invariant g f := by
  intro x
  exact (h2 (g x)).symm.trans (h3 x)

-- If a synchronous update is equivariant under the declared generator, the
-- whole-state equality is preserved, including arbitrary global phase changes
-- provided each step satisfies precisely that equivariance premise.
theorem invariant_step {g : X → X} {f : X → C} (next : (X → C) → X → C)
    (eqv : ∀ a x, next (fun y => a (g y)) x = next a (g x))
    (h : Invariant g f) : Invariant g (next f) := by
  intro x
  have hfun : (fun y => f (g y)) = f := funext h
  rw [← eqv f x,hfun]

def ClassInvariant (classOf : X → Q) (f : X → C) : Prop :=
  ∀ x y, classOf x = classOf y → f x = f y

def decode (classOf : X → Q) (a : Q → C) : X → C := fun x => a (classOf x)
def pack (rep : Q → X) (f : X → C) : Q → C := fun q => f (rep q)

theorem pack_decode (classOf : X → Q) (rep : Q → X) (f : X → C)
    (sectionInv : ∀ q, classOf (rep q) = q) (h : ClassInvariant classOf f) (x : X) :
    decode classOf (pack rep f) x = f x := by
  exact h (rep (classOf x)) x (sectionInv (classOf x))

theorem decode_class_invariant (classOf : X → Q) (a : Q → C) :
    ClassInvariant classOf (decode classOf a) := by
  intro x y h
  simp [decode,h]

theorem decode_refinement {coarse : X → A} {fine : X → B} (map : B → A) (a : A → C)
    (nested : ∀ x, coarse x = map (fine x)) (x : X) :
    decode fine (a ∘ map) x = decode coarse a x := by
  simp [decode,nested]

theorem nested_class_invariant {coarse : X → A} {fine : X → B}
    (map : B → A) (f : X → C) (nested : ∀ x, coarse x = map (fine x))
    (h : ClassInvariant coarse f) : ClassInvariant fine f := by
  intro x y eq
  apply h x y
  rw [nested x,nested y,eq]

def applyEdit (old : X → C) (patch : X → Option C) (x : X) : C :=
  (patch x).getD (old x)

-- An orbit not touched by any patch keeps its old exact value. Checking all
-- members of each touched orbit suffices; no hidden unchecked differences.
theorem edit_affected_orbit {classOf : X → Q} {old : X → C} (patch : X → Option C)
    (oldInv : ClassInvariant classOf old)
    (affected : ∀ x y, classOf x = classOf y →
      (patch x ≠ none ∨ patch y ≠ none) → applyEdit old patch x = applyEdit old patch y) :
    ClassInvariant classOf (applyEdit old patch) := by
  intro x y h
  by_cases hx : patch x = none
  · by_cases hy : patch y = none
    · simp [applyEdit,hx,hy,oldInv x y h]
    · exact affected x y h (Or.inr hy)
  · exact affected x y h (Or.inl hx)

theorem refine_and_edit {coarse : X → A} {fine : X → B}
    (map : B → A) (old : X → C) (patch : X → Option C)
    (nested : ∀ x, coarse x=map (fine x))
    (oldInv : ClassInvariant coarse old)
    (affected : ∀ x y, fine x = fine y →
      (patch x ≠ none ∨ patch y ≠ none) → applyEdit old patch x = applyEdit old patch y) :
    ClassInvariant fine (applyEdit old patch) :=
  edit_affected_orbit patch (nested_class_invariant map old nested oldInv) affected

-- A local signature comprises center, horizontal and vertical neighbor class
-- multisets including missing neighbors, and rule/phase. This abstracts the
-- implementation's signature checker, not a formal proof of its Rust code.
theorem quotient_local
    (classOf : X → Q) (rep : Q → X) (sig : X → L) (rule : L → C × (Int × Int))
    (sectionInv : ∀ q, classOf (rep q)=q)
    (sameSig : ∀ x y, classOf x = classOf y → sig x=sig y) (x : X) :
    rule (sig x) = rule (sig (rep (classOf x))) := by
  rw [sameSig x (rep (classOf x)) (sectionInv (classOf x)).symm]

-- Both gross directions of the boundary ledger add by orbit multiplicity.
theorem constant_sum (xs : List X) (f : X → Int) (v : Int)
    (h : ∀ x ∈ xs, f x=v) : (xs.map f).sum = (xs.length : Int) * v := by
  induction xs with
  | nil => simp
  | cons x xs ih =>
    have hx : f x=v := h x (by simp)
    have ht : ∀ y ∈ xs, f y=v := by
      intro y hy
      exact h y (by simp [hy])
    simp only [List.map_cons,List.sum_cons,List.length_cons,hx,ih ht]
    rw [Int.ofNat_succ,Int.add_mul]
    simp [Int.add_comm]

theorem sum_append_int (xs ys : List Int) : (xs++ys).sum=xs.sum+ys.sum := by
  induction xs with
  | nil => simp
  | cons x xs ih => simp [List.sum_cons,ih,Int.add_assoc]

theorem partition_sum (groups : List (List X)) (f : X → Int) (v : List X → Int)
    (h : ∀ xs ∈ groups, ∀ x ∈ xs, f x=v xs) :
    (groups.flatten.map f).sum = (groups.map fun xs => (xs.length : Int)*v xs).sum := by
  induction groups with
  | nil => simp
  | cons xs groups ih =>
    have hx : ∀ x ∈ xs, f x=v xs := h xs (by simp)
    have ht : ∀ ys ∈ groups, ∀ x ∈ ys, f x=v ys := by
      intro ys hy x hx
      exact h ys (by simp [hy]) x hx
    rw [List.flatten_cons,List.map_append,sum_append_int,List.map_cons,List.sum_cons,constant_sum xs f (v xs) hx,ih ht]

theorem gross_ledger (groups : List (List X)) (flow : X → Int × Int)
    (repFlow : List X → Int × Int)
    (h : ∀ xs ∈ groups, ∀ x ∈ xs, flow x=repFlow xs) :
    ((groups.flatten.map fun x => (flow x).1).sum,
     (groups.flatten.map fun x => (flow x).2).sum) =
    ((groups.map fun xs => (xs.length : Int)*(repFlow xs).1).sum,
     (groups.map fun xs => (xs.length : Int)*(repFlow xs).2).sum) := by
  apply Prod.ext
  · exact partition_sum groups (fun x => (flow x).1) (fun xs => (repFlow xs).1)
      (fun xs hxs x hx => congrArg Prod.fst (h xs hxs x hx))
  · exact partition_sum groups (fun x => (flow x).2) (fun xs => (repFlow xs).2)
      (fun xs hxs x hx => congrArg Prod.snd (h xs hxs x hx))

#print axioms rot_six
#print axioms rot_one_fixed
#print axioms rot_two_fixed
#print axioms rot_three_fixed
#print axioms invariant_power
#print axioms invariant_two_three
#print axioms invariant_step
#print axioms pack_decode
#print axioms decode_class_invariant
#print axioms decode_refinement
#print axioms nested_class_invariant
#print axioms edit_affected_orbit
#print axioms refine_and_edit
#print axioms quotient_local
#print axioms constant_sum
#print axioms sum_append_int
#print axioms partition_sum
#print axioms gross_ledger
end SCSGSubgroups
