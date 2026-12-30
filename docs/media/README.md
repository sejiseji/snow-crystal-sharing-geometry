# SCSG visual guide / 雪結晶共有幾何 図解資料

This directory adds documentation only for the release whose main commit and fixed v2.0 tag were `e075f9e9b681a2e656a7c3ba4ce3be5d00ecd9c0`. The guides do not replace the individual definitions, code or validation records. All crystal images in the guides are crops of published Godot renders from this repository; no external images or generated crystal illustrations were imported. Diagrams labeled "concept" are original explanatory vector drawings, not measured or simulated outputs.

既存公開版の定義と検証値を図解した資料です。結晶画像はリポジトリ内の公開済みGodot実描画を切り出したものです。外部画像の転載・生成AIによる結晶イラストはありません。「概念図」の部分は独自作図で、測定や計算出力ではありません。物理校正や実機一般性能、新規性の主張を加えるものではありません。

| Guide | English | 日本語 | Model definition and image sources |
|---|---|---|---|
| Framework | [PNG](01-framework-en.png) | [PNG](01-framework-ja.png) | [v1.0](../../README.ja.md), [six variants at common scale](../images/fern-variants.png), v1.1–2.0 release definitions |
| Exact sharing | [PNG](02-exact-sharing-en.png) | [PNG](02-exact-sharing-ja.png) | [v1.0 definition and operation catalog](../../README.ja.md) · conceptual axial-grid diagram |
| History/color/environment | [PNG](03-history-color-environment-en.png) | [PNG](03-history-color-environment-ja.png) | [GHBS](../../research-v1.1/README.md), [12 variants](../../research-v1.1/results/captures/gallery-top.png); [TCCS](../../research-v1.2-color/README.md), [lattice coloring](../../research-v1.2-color/results/captures/fern-lattice.png), [epoch coloring](../../research-v1.2-color/results/captures/fern-epoch.png); [ECS](../../research-v1.3/README.md), [close-pair comparison](../../research-v1.3/results/captures/close-1-top.png) |
| Growth/thaw/LOD | [PNG](04-growth-thaw-lod-en.png) | [PNG](04-growth-thaw-lod-ja.png) | [GTCS](../../research-v1.4/README.md), [growth](../../research-v1.4/results/captures/0480-top.png), [thaw](../../research-v1.4/results/captures/0500-top.png), [regrowth](../../research-v1.4/results/captures/0640-top.png); [DMCS](../../research-v1.5/README.md); [BLCS](../../research-v1.6/README.md), [full](../../research-v1.6/results/captures/0000-top.png), [LOD 8](../../research-v1.6/results/captures/0008-top.png) |
| Adaptive / Godot | [PNG](05-adaptive-godot-en.png) | [PNG](05-adaptive-godot-ja.png) | [ACS](../../research-v1.7/README.ja.md), conceptual mode diagram; [Godot v2.0](../../research-v2.0/README.md), [layered specimen](../../research-v2.0/results/captures/layered-angle.png), [16 mesh instances](../../research-v2.0/results/captures/sixteen-instances.png) |

### Scope / 適用範囲

- GHBS's 256-path transition-count result is a different workload from the pictured 12 variants.
- TCCS's proper adjacency coloring and the growth-epoch visualization are distinct. A common global palette permutation cannot realize all layers' 60° rotation, even though ( c' = (2z-c) \bmod 3 ) is exact at each layer.
- ECS's 597→497 cells is the close two-seed example at 300 steps. Color denotes common (cyan), independent-only (gold) or coupled-only (pink) occupied cells.
- GTCS includes ice-to-vapor, not real liquid-phase physics or inverse time integration. BLCS bounds closed occupied-solid-set distance under the declared scale, not apparent surface or image error.
- ACS's 112.9→49.5 ms is one Mac M4 Pro compute-only measurement, excluding edits, initialization, expansion and drawing. The diagram groups the three exact modes; switching is not necessarily through the middle mode.
- v2.0 is a batch executable invoked from Godot. It has individual-contract Lean theorems, not a full correctness proof of Rust. The demo retains previous v1.1 and v1.2 releases, but it does not integrate the GHBS branch bank or layer-aware rotation decoding; it obtains colors directly from cell coordinates. Rejected meshes are visible as refusals. No real-world physical calibration, FPS or cross-platform guarantees.

既存研究の詳細は、ルート日本語READMEの[物理との接続・重要な限界](../../README.ja.md)と各版の引用資料を参照してください。例えば [Libbrecht, quantitative snow-crystal morphology (2019)](https://arxiv.org/abs/1910.09067) と [Gravner & Griffeath, 3D mesoscopic model (2009)](https://doi.org/10.1103/PhysRevE.79.011601) は既存の結晶成長研究であり、SCSGの有限造形モデルは実測・物理モデルに代わるものではありません。

### Regenerate / 再生成

On macOS with Swift and the original repository image files:

```sh
# repository root
swift docs/media/render.swift
```

Uses CoreGraphics, CoreText and ImageIO; macOS system fonts (Helvetica Neue and Hiragino Sans). No third-party visual assets are added. The script checks each text line fits its allocated width. The PNGs are 1800 × 1240. Crop rectangles and sources are explicit in the script. The guide does not re-run the existing Rust/Lean/Godot scientific tests; see each release's reproducibility script.
