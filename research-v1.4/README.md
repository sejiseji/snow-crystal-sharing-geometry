# Growth–Thaw Crystal Sharing (GTCS), SCSG v1.4
[Japanese definition, scope and figures](README.ja.md)

Adds a synchronous bounded **ice-to-vapor** operation to the original finite integer growth model; not liquid-phase physics or a time-inverse. A solid/non-solid edge transfers the minimum of the rate, one sixteenth of source ice, and one sixteenth of destination vapor headroom. All edge transfers use the old state. Non-solid residual ice can thaw locally after diffusion. Grow retains the original rule. Boundary flow and internal mass balance remain exact; the C6 quotient is applicable under invariant conditions. Simultaneous occupancy births/deaths update only incident boundary faces. Extinction without spontaneous nucleation and boundary-contact mesh refusal are retained counterexamples.

9 additional Lean theorems, 7 Rust tests, 51,870 independent Python state comparisons, 114 gross boundary ledgers, 5 accepted meshes and 10 native Godot captures. No physical calibration. Reproduce: `python3 reproduce.py --render` (Rust, Lean, Python 3, Godot 4.x).
