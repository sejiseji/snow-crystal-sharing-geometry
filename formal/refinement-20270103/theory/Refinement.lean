import Std
namespace PartitionRefinement
universe u
variable {V : Type u}
abbrev Label (V : Type u) := V → Nat

def Refines (finer coarse : Label V) : Prop :=
  ∀ x y, finer x = finer y → coarse x = coarse y

def Slots (f : Label V) (ns : V → List (Option V)) (x : V) :
    List (Option Nat) := (ns x).map (Option.map f)

def SameSignature (h v : V → List (Option V)) (f : Label V) (x y : V) : Prop :=
  (Slots f h x).Perm (Slots f h y) ∧ (Slots f v x).Perm (Slots f v y)

def Stable (h v : V → List (Option V)) (f : Label V) : Prop :=
  ∀ x y, f x = f y → SameSignature h v f x y

-- A round keys by old class AND both typed multisets. Repeated options
-- are retained; none is not a member of any class.
def ExactRound (h v : V → List (Option V)) (old new : Label V) : Prop :=
  ∀ x y, new x = new y ↔ old x = old y ∧ SameSignature h v old x y

theorem split_refines (h v : V → List (Option V)) (old new : Label V)
    (round : ExactRound h v old new) : Refines new old := by
  intro x y eq
  exact ((round x y).mp eq).1

theorem stable_iff_fixed (h v : V → List (Option V)) (old new : Label V)
    (round : ExactRound h v old new) : Stable h v old ↔ Refines old new := by
  constructor
  · intro stable x y eq
    exact (round x y).mpr ⟨eq,stable x y eq⟩
  · intro fixed x y eq
    exact ((round x y).mp (fixed x y eq)).2

-- Every refinement induces a map on the observed classes. Unused labels
-- may map arbitrarily; the choice has no effect on actual observations.
noncomputable def projection (finer coarse : Label V) (q : Nat) : Nat := by
  classical
  exact if ex : ∃ x, finer x = q then coarse (Classical.choose ex) else 0

theorem projected_label (finer coarse : Label V) (ref : Refines finer coarse)
    (x : V) : projection finer coarse (finer x) = coarse x := by
  unfold projection
  have ex : ∃ y, finer y = finer x := ⟨x,rfl⟩
  rw [dif_pos ex]
  exact ref _ _ (Classical.choose_spec ex)

theorem projected_slots (finer coarse : Label V) (ref : Refines finer coarse)
    (ns : V → List (Option V)) (x : V) :
    (Slots finer ns x).map (Option.map (projection finer coarse)) = Slots coarse ns x := by
  unfold Slots
  rw [List.map_map]
  apply congrArg (fun f => (ns x).map f)
  funext a
  cases a with
  | none => rfl
  | some y => simp [Function.comp_def,projected_label finer coarse ref y]

theorem signature_projection (h v : V → List (Option V)) (finer coarse : Label V)
    (ref : Refines finer coarse) (x y : V)
    (same : SameSignature h v finer x y) : SameSignature h v coarse x y := by
  constructor
  · have p := same.1.map (Option.map (projection finer coarse))
    rwa [projected_slots finer coarse ref h x,projected_slots finer coarse ref h y] at p
  · have p := same.2.map (Option.map (projection finer coarse))
    rwa [projected_slots finer coarse ref v x,projected_slots finer coarse ref v y] at p

theorem finer_stays_finer (h v : V → List (Option V)) (stable old new : Label V)
    (st : Stable h v stable) (ref : Refines stable old)
    (round : ExactRound h v old new) : Refines stable new := by
  intro x y eq
  exact (round x y).mpr ⟨ref x y eq, signature_projection h v stable old ref x y (st x y eq)⟩

theorem all_stages (h v : V → List (Option V)) (stage : Nat → Label V)
    (rounds : ∀ t, ExactRound h v (stage t) (stage (t+1)))
    (stable : Label V) (st : Stable h v stable)
    (seed : Refines stable (stage 0)) (t : Nat) : Refines stable (stage t) := by
  induction t with
  | zero => exact seed
  | succ t ih => exact finer_stays_finer h v stable (stage t) (stage (t+1)) st ih (rounds t)

theorem refines_trans (a b c : Label V) (ab : Refines a b) (bc : Refines b c) :
    Refines a c := fun x y eq => bc x y (ab x y eq)

theorem stage_refines_seed (h v : V → List (Option V)) (stage : Nat → Label V)
    (rounds : ∀ t, ExactRound h v (stage t) (stage (t+1))) (t : Nat) :
    Refines (stage t) (stage 0) := by
  induction t with
  | zero => exact fun _ _ eq => eq
  | succ t ih => exact refines_trans _ _ _ (split_refines h v _ _ (rounds t)) ih

-- A fixed stage is coarsest among all stable refinements of the seed,
-- provided the stages are exact rounds. "Coarsest" means inclusion of
-- equality classes, not minimum computation time or optimality for a phase.
theorem coarsest_stable (h v : V → List (Option V)) (stage : Nat → Label V)
    (rounds : ∀ t, ExactRound h v (stage t) (stage (t+1)))
    (t : Nat) (fixed : Refines (stage t) (stage (t+1))) :
    Stable h v (stage t) ∧ Refines (stage t) (stage 0) ∧
    (∀ stable, Stable h v stable → Refines stable (stage 0) → Refines stable (stage t)) := by
  exact ⟨(stable_iff_fixed h v _ _ (rounds t)).mpr fixed, stage_refines_seed h v stage rounds t,
    fun stable st seed => all_stages h v stage rounds stable st seed t⟩

-- Integer-counting termination contract. The executable algorithm checks
-- actual distinct class counts; this theorem assumes strict increase on
-- every nonfixed round and a finite upper bound, not cardinality of a program.
theorem strict_growth (count : Nat → Nat) (steps : Nat)
    (rise : ∀ t, t < steps → count t < count (t+1)) :
    count 0 + steps ≤ count steps := by
  induction steps with
  | zero => simp
  | succ s ih =>
    have earlier := ih (fun t lt => rise t (by omega))
    have last := rise s (by omega)
    omega

theorem termination_bound (count : Nat → Nat) (limit : Nat) (fixed : Nat → Prop)
    (bounded : ∀ t, count t ≤ limit)
    (rise : ∀ t, ¬ fixed t → count t < count (t+1)) :
    ∃ t, t ≤ limit-count 0 ∧ fixed t := by
  classical
  by_cases no : ∃ t, t ≤ limit-count 0 ∧ fixed t
  · exact no
  exfalso
  have b0 := bounded 0
  have grow : ∀ t, t < (limit-count 0)+1 → count t < count (t+1) := by
    intro t lt
    apply rise
    intro yes
    exact no ⟨t,by omega,yes⟩
  have lower := strict_growth count ((limit-count 0)+1) grow
  have upper := bounded ((limit-count 0)+1)
  omega

end PartitionRefinement
