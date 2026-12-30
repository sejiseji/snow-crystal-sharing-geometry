# Snow Crystal Sharing Geometry v2.0 — Godot integration research release
[Japanese definition, usage and validation](README.ja.md) · MIT.

[Visual guide, crystal gallery and release definitions in one page](https://sejiseji.github.io/snow-crystal-sharing-geometry/index.en.html) · [Adaptive selection & Godot integration overview](../docs/media/05-adaptive-godot-en.png)

Build `cargo build --release --bin scsg_runtime`, open `game/project.godot` in Godot 4.x, then run. The Godot demo invokes a bounded local Rust batch executable on preset selection, builds ArrayMesh from validated integer surfaces and reuses exact Mesh references across multiple instances. Three presets (single, coupled four-seed, layered); scrub or play recorded discrete snapshots, switch bounded occupancy-set LOD, phase-shift three materials, and place 1/4/16 instances. It is not a per-frame native physics plugin or a calibrated snow model.

81 Lean theorems (individual contracts), 49 Rust tests, 23 valid snapshots × 2 LODs, 622,416 independently checked colored oriented triangles, 3 deterministic JSON payloads and native Godot controls/rendering. Nonmanifold layered tick 190 is excluded and displayed as a refusal. Native Mac tested; mobile, Web, Windows and Linux not verified. Reproduce with `python3 reproduce.py --render`.
