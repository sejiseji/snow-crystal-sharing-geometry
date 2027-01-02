import Std
namespace SCSGEquitable
universe u v w
variable {V : Type u} {Q : Type v} {C : Type w}

def decode (classOf : V → Q) (state : Q → C) : V → C :=
  fun i => state (classOf i)

-- Missing slots are represented separately by none. Two lists preserve the
-- horizontal/vertical distinction. Their order is canonicalized by the
-- executable checker; the abstract proof assumes equality of these lists.
def view (state : Q → C) (ns : List (Option Q)) :
    List (Option C) := ns.map (Option.map state)

def cert (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) : Prop :=
  ∀ i, h i = h (rep (classOf i)) ∧ v i = v (rep (classOf i))

def direct (classOf : V → Q) (h v : V → List (Option Q))
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (i : V) : C × (Int × Int) :=
  rule (state (classOf i)) (view state (h i)) (view state (v i))

def packed (_classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q))
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (q : Q) : C × (Int × Int) :=
  rule (state q) (view state (h (rep q))) (view state (v (rep q)))

theorem local_exact (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) (ok : cert classOf rep h v)
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (i : V) :
    direct classOf h v rule state i = packed classOf rep h v rule state (classOf i) := by
  unfold direct packed
  rw [(ok i).1,(ok i).2]

theorem next_exact (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) (ok : cert classOf rep h v)
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) :
    (fun i => (direct classOf h v rule state i).1) =
    decode classOf (fun q => (packed classOf rep h v rule state q).1) := by
  funext i
  rw [decode,local_exact classOf rep h v ok]

def pack (rep : Q → V) (f : V → C) : Q → C := fun q => f (rep q)

theorem initial_exact (classOf : V → Q) (rep : Q → V) (f : V → C)
    (equalState : ∀ i, f i = f (rep (classOf i))) :
    decode classOf (pack rep f) = f := by
  funext i
  exact (equalState i).symm

-- With a fixed certificate, the same equalities apply at every uniform phase.
theorem next_invariant (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) (ok : cert classOf rep h v)
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (i j : V) (eq : classOf i = classOf j) :
    direct classOf h v rule state i = direct classOf h v rule state j := by
  rw [local_exact classOf rep h v ok,local_exact classOf rep h v ok,eq]

-- Refinement includes previous class: equal new signatures cannot merge
-- previously distinct classes. No claim of optimality for this local law.
theorem refinement_no_merge {L : Type} (old : V → Q) (sig : V → L)
    (i j : V) (eq : (old i, sig i) = (old j, sig j)) : old i = old j :=
  congrArg Prod.fst eq

-- Each ledger direction can be accumulated over a full list of members.
theorem constant_sum (xs : List V) (f : V → Int) (a : Int)
    (same : ∀ x ∈ xs, f x = a) :
    (xs.map f).sum = ((xs.length : Int))*a := by
  induction xs with
  | nil => simp
  | cons x xs ih =>
    have hx := same x (by simp)
    have ht : ∀ y ∈ xs, f y = a := fun y hy => same y (by simp [hy])
    simp only [List.map_cons,List.sum_cons,List.length_cons,hx,ih ht]
    rw [Int.ofNat_succ,Int.add_mul]
    simp [Int.add_comm]

theorem gross_supplied (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) (ok : cert classOf rep h v)
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (xs : List V) (q : Q)
    (same : ∀ i ∈ xs, classOf i = q) :
    (xs.map (fun i => (direct classOf h v rule state i).2.1)).sum =
      (xs.length : Int)*(packed classOf rep h v rule state q).2.1 := by
  apply constant_sum
  intro i hi
  rw [local_exact classOf rep h v ok,same i hi]

theorem gross_released (classOf : V → Q) (rep : Q → V)
    (h v : V → List (Option Q)) (ok : cert classOf rep h v)
    (rule : C → List (Option C) → List (Option C) → C × (Int × Int))
    (state : Q → C) (xs : List V) (q : Q)
    (same : ∀ i ∈ xs, classOf i = q) :
    (xs.map (fun i => (direct classOf h v rule state i).2.2)).sum =
      (xs.length : Int)*(packed classOf rep h v rule state q).2.2 := by
  apply constant_sum
  intro i hi
  rw [local_exact classOf rep h v ok,same i hi]

end SCSGEquitable
