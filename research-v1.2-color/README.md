# Triadic Crystal Color Sharing (TCCS), SCSG v1.2

[日本語の定義・検証資料](README.ja.md) · [MIT License](../LICENSE)

A finite three-color overlay connecting Snow Crystal Sharing Geometry with Color Sharing Geometry. The label (q − r + z) mod 3 is proper for all eight lattice-neighbor directions. A 60° rotation acts by a layer-dependent involution; 120° preserves labels. We prove exact decoding from a rotational representative and the parity of its rotation witness and show why a single global palette permutation cannot realize 60° rotation across the full layered domain. A shared global palette phase is separate from the spatial rotation.

![Proper adjacency coloring](results/captures/fern-lattice.png)

A separate growth-epoch mode visualizes three stages without requiring proper neighbor coloring. Both preserve every input vertex and oriented triangle. Godot changes the shared phase by updating three materials on the identical mesh resource. Physical ice color and aesthetic quality are not formally validated.

Use `python3 reproduce.py --render` with Rust, Lean 4.19, Python 3 and Godot 4.8 (or omit `--render` for the non-rendering gate). The input crystal meshes originate in the fixed v1.0 and v1.1 SCSG releases.
