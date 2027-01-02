# Finite partition-refinement certificate

This is a proof supplement to the equitable partition experiment, not a new algorithm, a verification of the Rust program, or a physical snow model.

## Result and argument

A class-map equality relation refines another if equality of the finer labels implies equality of the coarser labels. The typed signature contains a horizontal list and a vertical list of optional class labels, each compared by permutation (multiset equality). The special value `none` represents missing neighbors; duplicates remain. An exact round defines its new equality relation by the old equality and typed signature equality.

1. Since each round retains the old class, the new relation refines it. The criterion for a fixed relation is precisely equal signatures inside each current class. Literal numeric class IDs may change; the criterion is equality of partitions.
2. If a stable partition refines the current partition, there exists a projection from each observed finer class to a unique coarser class. Applying that map slot-wise preserves each list's permutation: multiplicity, missing neighbors, and horizontal/vertical distinction are maintained. This yields signature equality in the coarser partition whenever the stable finer labels agree.
3. Thus any stable refinement of the seed stays finer than every successive exact round. At a fixed relation the stage is stable, itself refines the seed, and is coarsest among all stable refinements of the seed. Coarsest means equality-relation inclusion, not the fastest algorithm or smallest possible class set under a specific Grow/Thaw phase sequence.
4. For a finite implementation with at most N distinct observed classes and strictly increasing class count on every nonfixed round, there is a fixed round at index ≤N−initialClassCount. The Lean theorem proves the integer-count growth implication, explicitly assuming the count bound and strict growth rather than formally tying them to the Rust hash table. On a finite grid, exact rounds include old labels and partition each old class into nonempty subclasses. Therefore a strict split increases the distinct class count and the count cannot exceed the number of cells. A final no-split check can add one evaluation round; the Rust code also recognizes the singleton partition directly.

The abstract Lean model works on class maps, typed lists of optional neighbors and permutations. It does not prove that the Rust key interning, sorting, memory capacities or grid representation implement the abstract contracts. The prior implementation's separate certificate checker and numerical tests remain necessary. No new axioms or placeholders; standard Lean axioms only (see log).

## Independent finite enumeration

Python enumerates restricted-growth-string partitions refining each complete seed label partition on the same axial-coordinate grid topology. It checks stability by independent typed neighbor counters rather than the candidate's sorted signatures. For every stable candidate it checks refinement against every stage and projected typed multiplicities where its members are equal; this includes repeated slots and the missing sentinel.

- All 877 seed partitions on the actual radius-1 seven-cell (one-layer) grid; every eligible refinement enumerated.
- Actual 21/35-cell grids with 60 selected seed-group cases plus split and restoration edits; separately eight mirror and mirror-breaking cases. Every compatible refinement enumerated, not all partitions of the large grids. Nontrivial stable horizontal and vertical mirror cases included.
- Total 1,065 conditions, 136,210 eligible candidates, 1,307 stable candidates, 2,520 typed projection checks, maximum six strict rounds.
- Negative tests: actual boundary points with equal *sets* of typed neighbor classes but distinct multiplicities; two interior points with equal untyped neighbor class multisets but one solid neighbor on different axes. Neither deduplication nor axis-blind merging meets this certificate.

No new performance measurement; no claim that every actual local-law sharing opportunity is captured by this sufficient certificate. Changes to initial state or topology invalidate the previous certification unless explicitly rechecked. This covers the finite partition used by the previously tested uniform Grow/Thaw update only, not spatially varying rules.

Reproduction: `python3 audit.py > results/audit.json`; `lean theory/Refinement.lean`. The evidence log is produced by appending `#print axioms PartitionRefinement.<theorem>` for each of the 12 theorem declarations and compiling. The audit uses only the Python standard library.

[Independent exact enumeration and review](independent-review.md).
