# Growth History Branch Sharing (GHBS), SCSG v1.1

[日本語の定義・検証資料](README.ja.md) · [MIT License](../LICENSE)

![Twelve generated branch variants](results/captures/gallery-top.png)

This finite-model extension shares identical states and environment contracts across growth histories, and retains separate cumulative reservoir ledgers even after exact state rejoining. It includes an independent Python reference, Rust implementation and Lean lemmas. The 256-branch experiment reduced transition evaluations from 20,480 to 2,630; performance is workload-dependent and can regress when paths diverge from the start. The 14 accepted meshes were regenerated and hash-verified from a clean copy. Natural snow morphology remains uncalibrated.

Run `python3 reproduce.py --render` with the documented tools, or open `game/project.godot`. The original v1.0 tag remains unchanged.
