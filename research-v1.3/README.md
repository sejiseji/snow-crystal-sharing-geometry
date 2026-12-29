# Environmental Composition Sharing (ECS), SCSG v1.3

[日本語の定義・検証資料](README.ja.md) · [MIT License](../LICENSE)

![Independent vs coupled crystal growth](results/captures/close-1-top.png)

This finite-model extension composes two isolated crystal trajectories in a stationary reference vapor field. It evaluates genuine interactions within the overlap of their causal dependency frontiers, augmented by the dependency frontier of existing exact corrections. Boundary supply and release are corrected separately. Independent geometry union is **not** a physical combined state, and identical occupied cells do not imply equal internal vapor. Cached trajectories save evaluation work for reusable, separated pairs; close or single-use pairs can be slower. The compressed cache is lossless under the declared model bounds.

Run `python3 reproduce.py` or `python3 reproduce.py --render` with the documented toolchain; open `game/project.godot` for the comparison. This is not a calibrated ice-growth simulator.
