# Independent SCSG typed equitable review

**PASS for the fixed-grid uniform-phase finite integer model, not general physical model or deployment.** Pins: upstream 4ecd3ca39d24ad9475b3b048be7894d02122f703; candidate lib.rs SHA256 19444a0dd3b4e879980c3f811a91f092b61d69ec7179323392f93cd62ada42e3; check.rs 3b1f7ac32db9fa108f75ffc854df5f6fbe12082e8c2ec652009f5dfbf368ac1c; Equitable.lean 03e5dc468f93a2524e603ef73df195793e0f79c7180d072479ed590cac34c6be.

## Correctness and scope
Initial key full vapor+ice, not just mass/solid flag. Refinement preserves old class plus separately sorted 6 horizontal and 2 vertical slot IDs, duplicates/missing sentinel retained. Grid budget 500,000 ensures sentinel and class indices safe. No merging during one refinement run; unchanged class count means stable partition. Representative chosen in class; all original cells independently certified equal state and signature. Grow uses H/V solid counts, integer diffusion, reservoir boundary flux and threshold freeze; Thaw uses old-state bounded edge transfer, residual thaw, reservoir. Both symmetric inside each typed slot list. Every step uses supplied global valid phase. Per-site profiles, directional laws within H/V, mutable topology, invalid states, approximation, material physics excluded. Local per-frame integer bounds safe at current grid budget (mass <94e9, gross each <33e9); arbitrary long external ledger accumulation separate.

Separate gross each scaled by actual class multiplicity; mass likewise. Full expansion still needed for observation/rendering unless separately certified. Edit validates entire patch first, rejects duplicates/range/invalid cells, reconstructs full state and recertifies, replaces only on success. Full recertification cost, no local update gain claim. Invalid phase returns before mutation; no internal phase clock.

Lean4.19.0 all 8 named declarations compiled, axiom audit propext/Quot.sound or none. Abstract proof assumes already canonicalized typed signature and exact grouping, not a verified Rust sorting/refinement or local permutation-invariance proof. Per-class gross sum assumes member list correct multiplicity; global accounting requires each member exactly once. Source audit verifies real Grow/Thaw rule order-insensitivity as above.

## Independent executable
Separate crate equitable-review: explicit axial coordinate direct local update + upstream reversible::step + candidate, debug and release identical. 192 fixtures (r1..6, layers0/1/2/4, extreme state values, seed/uniform/dense/mirror/z-reflection), varied valid profiles/rate/reservoir on alternate Grow/Thaw. 3456 frames, 1,772,928 vapor/ice scalar comparisons, 1152 edits, 2880 invalid transaction/phase rejection assertions, 403 frames both gross channels positive, 162 initial compressed. All PASS. Debug uses upstream validity/mass assertions. Commands cargo run --offline [--release].
H/V omission counterexample: same center, one horizontal vs vertical solid neighbor gives 38*SCALE vs 1*SCALE attachment. Net-only gross misses both channels: opposite low/high boundary cells, reservoir MAX/2, supplied=released=20,480 net0, candidate separately correct. Missing slots matter in open phase even if identical center/neighbors under closed phase; per-site different rules also invalidate certificate.

## Benchmark audit
41,197 grid cells, six repeats, methods rotated, identical final states/cumulative gross, author additionally compares every step. 50,263,992 is scalar components repeated per frame, not independent scenarios. Setup excludes prebuilt Grid, topology, subgroup plans; separate topology mean 1.829ms. Hot excludes expansion/render, includes direct validity scan vs candidate relying on certified valid invariant. These are algorithm stepping measurements, not identical pure-kernel benchmark. Payload excludes shared grid, transient hash/scratch/allocator costs, not peak memory.

Median setup/hot/combined milliseconds (6 repeats):
- Dense C1 direct 0.020/48.105/48.125, equitable 3.930/46.784/50.713; no compression.
- Dense mirror direct 47.654 hot, equitable 20,813 classes, 4.714/23.260/27.901.
- Dense z direct 47.128 hot, equitable 22,183, 4.276/24.696/28.927.
- Dense mirror+z direct 45.511 hot, equitable 11,207, 3.484/12.212/15.608 before topology; clear measured improvement.
- Dense C6 both 6877 classes, subgroup 0.054/8.185/8.237, equiv 3.098/7.456/10.545; no horizon win.
- Uniform seed subgroup 6877 classes 0.055/3.869/3.922, equiv 2023 19.464/1.141/20.612. Beyond C6 and better hot, worse combined than subgroup at 96 steps.
- Sparse edited initial state, 12 steps: direct 2.959 hot, equiv 11,319 classes 56.911/0.802/57.728; setup dominates. Not repeated-edit benchmark.
All candidate state+topology capacity bytes exceed direct state-only 1,318,304; e.g. uniform 1,620,656, mirror+z 2,245,168; subgroup prebuild includes all 3 plans. No universal speed/memory claim.

Recommendation: keep existing direct/subgroup defaults; this is a useful certificate for nonrotational stable or persistent situations, not universal replacement. Whole pipeline/graphics, peak memory, actual edit rate, dynamic selector and horizon crossover remain untested. No public changes.

Publication normalized trailing whitespace only; independent numerical source logic unchanged.
