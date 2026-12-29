import Std
namespace GameMesh
def col (q r z : Int) := (q-r+z)%3
theorem range_color (q r z : Int) : 0 ≤ col q r z ∧ col q r z < 3 := by unfold col; omega
theorem phase_keeps_distinct (a b p : Int) (ha : 0≤a ∧ a<3) (hb : 0≤b ∧ b<3) (h:a≠b) :
 (a+p)%3 ≠ (b+p)%3 := by omega
theorem horizontal1 (q r z : Int) : col (q+1) r z ≠ col q r z := by unfold col; omega
theorem horizontal2 (q r z : Int) : col q (r+1) z ≠ col q r z := by unfold col; omega
theorem horizontal3 (q r z : Int) : col (q-1) (r+1) z ≠ col q r z := by unfold col; omega
theorem vertical (q r z : Int) : col q r (z+1) ≠ col q r z := by unfold col; omega
theorem phase_geometry (mesh : G) (palette : P) (other : P) : (mesh,palette).1=(mesh,other).1 := by rfl
#print axioms phase_keeps_distinct
#print axioms horizontal3
end GameMesh
