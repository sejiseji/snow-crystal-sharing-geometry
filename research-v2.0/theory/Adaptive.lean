import Std
namespace ACS
def decode (base : X → C) (patch : X → Option C) (x : X) : C := (patch x).getD (base x)
theorem pack_decode [DecidableEq C] (base actual : X → C) (x : X) :
 decode base (fun y => if actual y=base y then none else some (actual y)) x = actual x := by
 by_cases h:actual x=base x <;> simp [decode,h]
theorem choice_exact (direct orbit delta : C) (a : direct=orbit) (b : direct=delta) (m : Nat) :
 (if m=0 then direct else if m=1 then orbit else delta)=direct := by
 rw [←a,←b]
 split <;> simp
theorem threshold_direct (n reps f extra : Nat) (h:n≤reps+4*f+extra) :
 ¬ reps+4*f+extra<n := by omega
theorem threshold_shared (n reps f extra : Nat) (h:reps+4*f+extra<n) : reps+f<n := by omega
#print axioms pack_decode
#print axioms choice_exact
end ACS
