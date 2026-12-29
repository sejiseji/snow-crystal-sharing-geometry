import Std
namespace DMCS
-- Outside interaction, either every single equals baseline on the local input,
-- or exactly one single supplies that entire input. Model the local input as D.
theorem local_same (f : D → C) (base actual : D) (h : actual = base) : f actual = f base := by rw [h]
theorem local_single (f : D → C) (single actual : D) (h : actual = single) : f actual = f single := by rw [h]
def mergeFlux (b : Int) (xs : List Int) := xs.foldl (fun t x => t+x-b) b
theorem merge_zero (b : Int) (xs : List Int) (h : ∀ x ∈ xs, x = b) : xs.foldl (fun t x => t+x-b) b = b := by
 induction xs with
 | nil => rfl
 | cons x xs ih =>
   have hx := h x (by simp)
   simp only [List.foldl_cons,hx,Int.add_sub_cancel]
   apply ih
   intro y hy
   exact h y (by simp [hy])
theorem correction (sum base single actual : Int) : (sum-single+base)+(actual-base) = sum+(actual-single) := by omega
theorem gross_component (old isolated baseline actual k : Int) :
 old-(isolated-k*baseline)+actual = old-isolated+k*baseline+actual := by omega
#print axioms merge_zero
#print axioms gross_component
end DMCS
namespace DMCS
def choose [DecidableEq C] (base : C) : List C → C
 | [] => base
 | x::xs => if x = base then choose base xs else x
theorem choose_all [DecidableEq C] (b : C) (xs : List C) (h : ∀ x ∈ xs, x=b) : choose b xs=b := by
 induction xs with
 | nil => rfl
 | cons x xs ih =>
   have hx := h x (by simp)
   simp [choose,hx]
   apply ih
   intro y hy
   exact h y (by simp [hy])
theorem choose_unique [DecidableEq C] (b s : C) (xs ys : List C)
 (h : ∀ x ∈ xs, x=b) (hy : ∀ y ∈ ys, y=b) : choose b (xs++s::ys)=s := by
 induction xs with
 | nil =>
   simp [choose]
   intro he
   rw [choose_all b ys hy,he]
 | cons x xs ih =>
   have hx:=h x (by simp)
   simp [choose,hx]
   apply ih
   intro y hy'
   exact h y (by simp [hy'])
theorem local_representative_exact [DecidableEq D] (f : D → C) (b s : D) (xs ys : List D)
 (hx : ∀ x ∈ xs, x=b) (hy : ∀ y ∈ ys, y=b) :
 f (choose b (xs++s::ys)) = f s := by rw [choose_unique b s xs ys hx hy]
#print axioms choose_unique
#print axioms local_representative_exact
end DMCS
