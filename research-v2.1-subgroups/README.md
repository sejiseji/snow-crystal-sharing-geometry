# Snow Crystal Sharing Geometry v2.1 candidate: exact rotational subgroup refinement (PCS)
[日本語](README.ja.md) · [MIT License](LICENSE)

**Conclusion: if sixfold symmetry fails but exact threefold or twofold symmetry remains, use its subgroup quotient.** In a dense artificial state of 41,197 cells over 96 steps, the existing adaptive method selected direct computation, whereas threefold and twofold sharing reduced local evaluations to about one-third and one-half. Measured medians were 45.99→18.34 ms and 45.55→26.53 ms. Fully asymmetric and sparse-difference cases do not benefit; this is a conditional addition to, not a replacement for, the existing methods. It is a finite integer model, not a law of natural snow-crystal symmetry, growth or morphology, and no mathematical novelty is claimed.

![Refinement of exact rotational state classes](docs/subgroups.svg)

## 1. Problem and definition

The [existing v2.0](../research-v2.0/README.md) ACS switches between full C6 rotational orbits, local differences and direct calculation. This candidate addresses dense C6 differences that retain exact C3 or C2 symmetry. Partial-symmetry Crystal Sharing (PCS) is a research identifier.

For axial coordinates `x=(q,r,z)`, define `R(q,r,z)=(-r,q+r,z)`, `R^6=id`. The vertical layer is unchanged. Subgroups are `H_d=<R^d>` for `d∈{1,2,3,6}`. A state is the ordered integer pair (vapor, ice); eligibility requires **exact equality of both integers at all members**.

`[x]_d={R^(kd)x | k=0,...,6/d−1}`. Choose the lexicographically smallest coordinate as representative. Pack/decode through class_d and rep_d. Outside the axis each orbit has 6/d members; on the axis each has one. For N cells and L axial cells, representative count is `L+(N−L)d/6`.

When `d|d'`, the finer partition refines the coarse one: `class_d = map ◦ class_d'`. The new representatives can be read directly from the old packed state without changing observations. C3 and C2 do not contain one another. Invariance under both implies C6 invariance because `s(Rx)=s(R³x)=s(x)`, applying R²-invariance at Rx.

### Synchronous step
Use the existing grid, bounded state, spatially uniform time-varying Grow/Thaw phase and reservoir boundary. At every site verify equality to the representative's horizontal and vertical **neighbor-class multisets** separately, including missing neighbors. The present local rule is permutation-invariant within these direction groups. If the state is invariant and all local signatures agree, a single local evaluation per representative reconstructs the complete next state. Multiply each representative's supplied and released boundary flows by its orbit size and sum each gross ledger separately, not merely net exchange.

### External edits and refinement
Validate every ID and state, rejecting duplicate IDs or invalid values before mutation. External edits are not physical steps; report their explicit mass delta. Test only subgroups refining the current one. For every touched finer orbit, check all real post-edit values for equality. Untouched finer orbits were already equal by nesting. Select the largest verified subgroup and construct its representatives directly from the old packed state. When the existing subgroup remains valid, update only touched representatives. Rejection preserves state.

Coarsening or switching between the incomparable C3 and C2 subgroups requires explicit full-state equality recertification. Approximate agreement, the same shape or mass, or matching observations in a snapshot are not sufficient without that recertification. Exact equality of the complete current state is sufficient for future sharing under the same spatially uniform deterministic update law when it remains equivariant under the subgroup. If uniform evolution from a certified C3 state also becomes C2-invariant, it is C6-invariant and strongest-subgroup recertification selects C6. After an external edit breaks C3, refinement goes to C1; full recertification can subsequently choose C2 if it is exact and C6/C3 are not. Automatic integration with ACS's cost-based switching is not implemented.

## 2. Evidence

### Evaluation counts and measured runtime
41,197 cells (radius 32, 13 layers), including 13 axial cells. Seven interleaved repetitions per method, medians in milliseconds; all final full states and gross ledgers agreed on every repetition. Hot timing excludes topology construction, initial packing, verification decoding and rendering. Evaluation counts are logical local-rule calls.

| Artificial condition and steps | Direct | Existing ACS | Subgroup candidate | ACS→candidate evaluations |
|---|---:|---:|---:|---:|
| Dense C6, 96 | 45.469 | **7.513** | 8.935 | 660,192→660,192 |
| Dense C3, 96 | 47.177 | 45.991 | **18.339** | 3,954,912→1,319,136 |
| Dense C2, 96 | 46.111 | 45.547 | **26.534** | 3,954,912→1,978,080 |
| Dense C1, 96 | 45.716 | 45.050 | 45.584 | 3,954,912→3,954,912 |
| One asymmetric C1 site, 12 | 4.970 | **0.853** | 4.880 | 82,918→494,364 |

- Dense C3 and C2: measured hot speedups over ACS 2.51× and 1.72×, specifically when ACS chose direct and the candidate retained exact partial symmetry.
- **Counterexamples:** C6 is faster with ACS and a one-site difference is much faster with the existing sparse path. Dense C1 is approximately tied. This is not a universal replacement.
- Cold construction of all three candidate plans: 7.381 ms median, versus 2.831 ms for the old C6 quotient. Candidate initial packing 0.047–0.074 ms. Direct needs no extra quotient. Single-step superiority is not claimed.
- C6/C3/C2 representative counts 6,877/13,741/20,605, double-buffer Cell allocation capacities 220,064/439,712/659,360 bytes, versus direct's 1,318,304 bytes. **Persistent capacities of the three plan arrays separately cost 2,100,220 bytes.** This is not lower total memory for a single state. The underlying grid, temporary storage, object overhead, RSS and rendering are separate; ACS total memory was not measured.
- Linearly extrapolating the median hot difference, estimated cold break-even over direct is about 25 steps (C3) and 37 (C2). Not a speed guarantee outside the measured workload.
- Geometric price (mean width × label capacity), actual storage, evaluation count and wall time are separate. Exact integer equality is not evidence of spectral tensor price or physical communication or GPU cost.

### Formal and independent verification
- [Subgroups.lean](theory/Subgroups.lean): 18 theorems, including R^6, axis fixed points, invariant update, C2+C3 invariance, pack/decode, refinement, touched-orbit editing, local signatures and integer multiplicity accounting. Lean 4.19; standard axioms only. This is not a formal verification of all Rust code or physical behavior.
- Re-ran 12 existing Lean files (112 theorem declarations) from v2.0 and TripleColor and the existing Rust 49 tests. Five new Rust tests include 15 grids × four groups × three seeds × 24 phases, staged edits, invalid input and nonuniform-environment counterexample.
- Separate Python full-grid oracle: 14 conditions, 896 steps, 427,264 exact state values and 1,792 gross flow values agreed. Independently checked 13,352 orbit sizes and 13,352 local neighbor signatures across all 14 fixtures. The existing direct and ACS paths also agreed. Actual C6→C3/C2→C1→explicit recertification to C6 paths observed.
- [Oracle](results/oracle.json), [benchmark including all raw repeats](results/benchmark.json), [Lean](results/lean.log), [baseline](results/baseline-summary.json).

## 3. Limitations and counterexamples
- Phase is spatially uniform. A one-site asymmetric reservoir profile breaks invariance and the boundary ledger in the included counterexample. Nonuniform thaw rates may break internal antisymmetric exchange too and are outside scope.
- Every step assumes the same declared coordinate system, fixed grid, declared local rule and full state. Missing neighbors and horizontal/vertical signature distinctions are indispensable; no generic multi-stage or implicit solver claim.
- Continuous models, real snow material properties, realism of generated snow morphology, rendering or Godot/FPS not measured. Artificial finite equivalence only.
- Full recertification wall time, edit-time wall clock, lazy subgroup construction, and integration with the sparse-difference policy are future work. Input vector order must be Grid.points() order.

## 4. Reproduction
Requirements: Rust (no external crates; path dependency on existing v2.0), standard Python 3, Lean 4.19. From repository root:

```sh
cd research-v2.1-subgroups
./reproduce.sh
./reproduce.sh --benchmark
```

Set `LEAN` and `CARGO` as needed. Synthetic fixtures are regenerated and checked against a separate Python full-grid oracle. Wall times vary by environment. Source baseline: public commit `300dd6c36d0c930c0e02850bafa9aed91e62ff60`; existing implementation unchanged.

[Independent review and exhaustive tests](independent-review/review.md).
