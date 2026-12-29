# Snow Crystal Sharing Geometry (SCSG) v1.0

[日本語](README.ja.md) · [MIT License](LICENSE)

![Generated fern crystal](results/captures/group10-top.png)

A finite, deterministic integer-lattice research prototype for generating game-ready 3D crystal meshes. It combines exact rotational sharing, facet-conditioned growth, reservoir mass accounting, sparse state/environment corrections, safe fallback to direct evaluation, and incremental exposed-face updates. It is not a calibrated physical snow growth solver. No claim of scientific novelty, patentability, or real-world prediction is made.

See [Japanese research definition and evidence](README.ja.md). The Rust library is dependency-free. Run `python3 reproduce.py` with Cargo, Lean 4.19, and Python 3 available; use `--render` with Godot 4.8 to reproduce native previews and interaction tests. Environment variables CARGO, LEAN and GODOT can specify the executables. Open `game/project.godot` to inspect the accepted meshes, play discrete growth stages, rotate/zoom, or instantiate 64 copies using one shared mesh. Failed geometry and clipped-domain examples are deliberately not included in the viewer.

The 1D diffusion check includes a negative result: increasing resolution at the prototype's fixed integer scale increases error. It is not evidence of calibrated physical morphology. Released under the [MIT License](LICENSE). Previous versions and existing games are unchanged.
