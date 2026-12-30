# Snow Crystal Sharing Geometry (SCSG)

**Latest v2.0:** [Godot integration release and startup](research-v2.0/README.md) · [Fixed tag](https://github.com/sejiseji/snow-crystal-sharing-geometry/tree/v2.0). The root code and base specification retain v1.0. Extensions are in separate directories.


[日本語](README.ja.md) · [MIT License](LICENSE)

**[Visual guide, crystal gallery and release definitions in one page](https://sejiseji.github.io/snow-crystal-sharing-geometry/index.en.html)**

## Visual guide (v1.0–v2.0)

Five diagrams explain how the finite crystal model shares rotation, histories, color, environment and meshes.

![Framework and roadmap](docs/media/01-framework-en.png)

- [Exact rotational sharing and six core operations](docs/media/02-exact-sharing-en.png)
- [History, color and environment](docs/media/03-history-color-environment-en.png)
- [Growth, thaw and bounded LOD](docs/media/04-growth-thaw-lod-en.png)
- [Adaptive selection and Godot integration](docs/media/05-adaptive-godot-en.png)

Crystal images are crops of existing verified Godot captures; vector diagrams are conceptual. Physical calibration and performance generalization are not established. [Sources and reproduction](docs/media/README.md).

## Crystal gallery (v1.0)

Actual Godot renders of the verified meshes, not generated illustrations.

![Six fern-style crystal variants at the same scale](docs/images/fern-variants.png)

| Fern-like crystal | Column-like crystal |
| --- | --- |
| ![Fern](docs/images/fern.png) | ![Column](docs/images/column.png) |
| Layered crystal | Plate-to-column growth |
| ![Layered](docs/images/layered.png) | ![Plate to column](docs/images/plate-to-column.png) |

[Thin plate](docs/images/thin-plate.png) · [All v1.0 models](game/models) · [Reproducible v1.0 tag](https://github.com/sejiseji/snow-crystal-sharing-geometry/tree/v1.0)

Each individual image is fitted to the frame; the six-variant gallery uses a common scale.

A finite, deterministic integer-lattice research prototype for generating game-ready 3D crystal meshes. It combines exact rotational sharing, facet-conditioned growth, reservoir mass accounting, sparse state/environment corrections, safe fallback to direct evaluation, and incremental exposed-face updates. It is not a calibrated physical snow growth solver. No claim of scientific novelty, patentability, or real-world prediction is made.

See [Japanese research definition and evidence](README.ja.md). The Rust library is dependency-free. Run `python3 reproduce.py` with Cargo, Lean 4.19, and Python 3 available; use `--render` with Godot 4.8 to reproduce native previews and interaction tests. Environment variables CARGO, LEAN and GODOT can specify the executables. Open `game/project.godot` to inspect the accepted meshes, play discrete growth stages, rotate/zoom, or instantiate 64 copies using one shared mesh. Failed geometry and clipped-domain examples are deliberately not included in the viewer.

The 1D diffusion check includes a negative result: increasing resolution at the prototype's fixed integer scale increases error. It is not evidence of calibrated physical morphology. Released under the [MIT License](LICENSE). Previous versions and existing games are unchanged.


## Extension v1.1: Growth History Branch Sharing (GHBS)

![Twelve crystal variants grown from the same first 240 simulation steps](docs/images/v1.1-preview.png)

The first 240 simulation steps are identical and subsequent conditions vary. The verified [v1.1 implementation, definitions, tests and meshes](research-v1.1/README.md) are now available under MIT. The fixed v1.0 tag is unchanged.

## Extension v1.2: Triadic Crystal Color Sharing (TCCS)

[Three-color lemma, layer-aware rotational decoding, implementation and validation](research-v1.2-color/README.md). Geometry remains invariant; a layer-dependent 60° color involution allows exact decoding, and a shared palette phase changes only three material assignments. The growth-epoch mode is a separate visual contract.

| Proper adjacency coloring | Growth-epoch coloring |
| --- | --- |
| ![Three-color](research-v1.2-color/results/captures/fern-lattice.png) | ![Growth epochs](research-v1.2-color/results/captures/fern-epoch.png) |


## Extension v1.3: Environmental Composition Sharing (ECS)

[Definitions, implementation and validation](research-v1.3/README.md). Reuses isolated crystal trajectories and recomputes exact interaction regions in a shared stationary vapor environment. Equal visible shape can conceal different vapor states; dense interactions can reverse the performance benefit.

![Independent versus coupled crystal growth](research-v1.3/results/captures/close-1-top.png)

## v1.4 Growth–Thaw Crystal Sharing
[Definition, validation and native mesh gallery](research-v1.4/README.md). Adds finite ice-to-vapor transfer and bidirectional surface delta updates; not physical calibration or time reversal.

## v1.5 Dynamic Multi-Crystal Composition Sharing
[Definition and results](research-v1.5/README.md): nonstationary common baseline, fixed subsets, exact correction and explicit negative timing examples.

## v1.6 Bounded Leaf Crystal Sharing
[Definition and LOD gallery](research-v1.6/README.md): bounded occupied-solid-set distance, component preservation, and exact reconstruction from retained data.

## v1.7 Adaptive Crystal Sharing
[Exact mode switching and performance boundaries](research-v1.7/README.md).

## v2.0 Godot integration research release
[Run the actual Rust–Godot demo and review validation](research-v2.0/README.md). Native validated mesh generation, discrete growth/thaw playback, bounded LOD, color phase and shared mesh instances.
