import Std
namespace RCGS
def transfer (i v r cap : Int) : Int := min r (min (i / 16) ((cap-v)/16))
theorem transfer_nonneg (i v r cap : Int) (hi : 0 ≤ i) (hv : v ≤ cap) (hr : 0 ≤ r) : 0 ≤ transfer i v r cap := by
  unfold transfer
  omega
theorem transfer_ice (i v r cap : Int) : transfer i v r cap ≤ i / 16 := by
  unfold transfer
  omega
theorem transfer_capacity (i v r cap : Int) : transfer i v r cap ≤ (cap-v)/16 := by
  unfold transfer
  omega
theorem pair_conservation (i v f : Int) : (i-f)+(v+f)=i+v := by omega
theorem phase_conservation (i v a : Int) : (i-a)+(v+a)=i+v := by omega
theorem eight_out (i a b c d e f g h : Int)
    (hi : 0 ≤ i) (ha : a ≤ i/16) (hb : b ≤ i/16) (hc : c ≤ i/16) (hd : d ≤ i/16)
    (he : e ≤ i/16) (hf : f ≤ i/16) (hg : g ≤ i/16) (hh : h ≤ i/16) :
    0 ≤ i-a-b-c-d-e-f-g-h := by omega
theorem eight_in (v cap a b c d e f g h : Int) (hv : v ≤ cap)
    (ha : a ≤ (cap-v)/16) (hb : b ≤ (cap-v)/16) (hc : c ≤ (cap-v)/16) (hd : d ≤ (cap-v)/16)
    (he : e ≤ (cap-v)/16) (hf : f ≤ (cap-v)/16) (hg : g ≤ (cap-v)/16) (hh : h ≤ (cap-v)/16) :
    v+a+b+c+d+e+f+g+h ≤ cap := by omega
theorem thaw_bounded (i v r cap : Int) (hi : 0 ≤ i) (hv : 0 ≤ v) (hc : v ≤ cap) (hr : 0 ≤ r) :
    let a := min r (min i (cap-v))
    0 ≤ i-a ∧ 0 ≤ v+a ∧ v+a ≤ cap := by
  dsimp
  omega
theorem thaw_monotone (i a : Int) (h : 0 ≤ a) : i-a ≤ i := by omega
#print axioms transfer_nonneg
#print axioms eight_out
#print axioms eight_in
#print axioms thaw_bounded
end RCGS
