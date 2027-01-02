# Conditional extension beyond cyclic subgroup sharing

**Result.** Colored equitable partition refinement can preserve the exact finite Grow/Thaw model and both gross reservoir ledgers beyond the C6/C3/C2/C1 restriction. This is an application of established equitable partition / color-refinement methods, not a novel partition algorithm or physical snow-crystal model.

## Definition and eligibility
For the fixed bounded Grid, initial label consists of the complete pair of integer vapor and ice values (not mass alone, rounded values or solid/non-solid only). Each round assigns a label by the tuple of prior label, sorted six horizontal neighbor labels and sorted two vertical neighbor labels. Missing slots are represented by a distinguished sentinel; repeated labels remain repeated. This is monotone refinement: an unchanged number of classes means no previous class split; a singleton partition is trivially stable. The implementation then independently checks the initial observations and final typed signatures against each representative. This is a sufficient condition, not a claim that the partition is minimal for a particular phase schedule.

The synchronous rule is uniform over all cells. For each phase it distinguishes the center's solid eligibility, counts horizontal/vertical solid neighbors in Grow separately, computes each individual integer division before summing, preserves missing-neighbor reservoir exchange, and uses exact bounded integer arithmetic. Thaw computes outgoing/incoming transfers and separate gross supply/release before the final local thaw. Within each typed signature, permutations leave those operations unchanged; hence identical complete representative states give identical successor states and local ledgers. Each class contributes its local ledger multiplied by its full cardinality. Iteration preserves the certificate for any sequence of valid uniform phases. Invalid inputs/phases are rejected; arbitrary per-cell overrides and changed topology are not certified. Edits require validated transactional reconstruction of the partition from the actual complete patched state, including explicit re-certification before any merging. This implementation does not claim cheap local recertification.

The Lean file proves the abstract certificate implications once the canonical typed local signatures are provided. It does not verify the Rust code or derive the original model's physical validity. The actual rule transcription is checked against the existing v2.0 full-grid reference using complete per-step states and both gross ledgers.

## Evidence and limitations
On one Mac, six interleaved independent runs per method, same 41,197-cell grid and 96 phases (sparse edit case 12). The displayed times are medians in ms; setup includes state/partition cost, not separately built topology. Topology mean 1.83ms, 1,318,304 bytes for new fixed grid adjacency. Prior subgroup topology payload is 2,100,220 bytes. Persistent candidate payload includes class map, representative adjacency, multiplicities and double buffers, but excludes hashed temporary refinement workspace, external grid, allocator overhead and topology; direct payload only double buffers. No claim of lower total memory. Hot excludes final full expansion equally in direct/subgroup/candidate timings and excludes the candidate's up-front topology. Full expansion verification is performed outside timing.

| Fixture | Direct / subgroup / general classes | Direct hot | Subgroup hot | General setup + hot |
|---|---:|---:|---:|---:|
| Dense C1 | 41197 / 41197 / 41197 | 48.105 | 47.915 | 3.930 + 46.784 |
| Dense horizontal reflection | 41197 / 41197 / 20813 | 47.654 | 47.681 | 4.714 + 23.260 |
| Dense vertical reflection | 41197 / 41197 / 22183 | 47.128 | 47.410 | 4.276 + 24.696 |
| Dense both reflections | 41197 / 41197 / 11207 | 45.511 | 45.820 | 3.484 + 12.212 |
| Dense C6 | 41197 / 6877 / 6877 | 45.945 | 8.185 | 3.098 + 7.456 |
| Uniform seed | 41197 / 6877 / 2023 | 24.213 | 3.869 | 19.464 + 1.141 |
| Single sparse edit | 41197 / 41197 / 11319 | 2.959 | 3.023 | 56.911 + 0.802 |

The two-reflection fixture yields about 3.7x hot-loop speedup over direct, but setup moderates this. Most demonstrated gains arise from additional reflection symmetry; this is not evidence for general asymmetric workloads. Uniform seed has genuine additional quotient classes beyond rotational groups but loses on total time to the subgroup method for this horizon. Dense C1 and sparse edit are negative end-to-end cases: prefer existing direct/subgroup method. Sparse edit needed 56 refinement rounds (2,307,032 cell inspections). No GPU/FPS or physical claim.

240 small cases across 5 radii, 3 layer counts, 4 rotational families and 4 reflection variants, 24 phases with actual edits; 7 dense/sparse full-grid cases also independently compared every phase. Total 50,263,992 integer state values matched, with gross supply/release and mass checks. Bench timings additionally check final state and cumulative gross ledgers. Invalid duplicate and out-of-bounds edits leave state unchanged. A constructed pair with identical center vapor and one solid neighbor differs in growth when that neighbor is horizontal versus vertical: axis-blind signatures are insufficient. The code does not use per-step scans of all original cells while using a certified fixed quotient.

Run from this folder: `cargo run --release --bin check > results/check.csv`; `lean theory/Equitable.lean`. The Cargo paths reference the existing v2.0 and v2.1 directories. Recorded data are not portable speed guarantees.

[Independent review and reproduction](independent-review/independent-review.md).
