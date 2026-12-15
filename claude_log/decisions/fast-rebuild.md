# Fast mesh rebuild decisions (T-029)

Reversible choices for the fast mesh rebuild slice (MESH-5), for Matt's review. Kept in its own file so parallel threads don't conflict.

Done when: a 5 km circuit with elevation, profile slices, drivable areas and land terrain exports in under 1 s, checked by a timed CI step, with the road and every other mesh except the land byte-identical to before.

## Where the time went (2026-12-15)

Profiled with callgrind on the terrain circuit stretched to a 4.8 km lap (10.6 billion instructions, about 0.8 s on the cloud machine):

- **29%: `Layout::position_of`** scanned every 0.25 m sample (20,000 on a 5 km lap) for every boundary sample of every area and every check that asks where a point lies on the track.
- **About 25%: the land triangulation's in-circle test** fell back to its slow exact path (with a 9 KB buffer cleared each time) on almost every grid cell, because the four corners of a square grid cell lie on one circle.
- **About 8%: procedural textures**, made and encoded on every export though they depend only on their size.

After the slice: 6.1 billion instructions (43% fewer). Wall time on the cloud machine, best of 5: 700 ms before, 560 to 590 ms after, including writing the 16 MB `.kn5`, which the instruction count barely sees.

## Choices

- **A uniform grid over the layout's samples answers `position_of`**, exactly as the scan did: the smallest squared distance, the lowest sample index among ties (a closed lap's last sample repeats its first). It searches square rings of cells outwards and stops once every unseen cell is strictly farther than the best sample, less a hair of slack for rounding. Cells are at least 8 m, grown so a grid has at most 65,536 cells. Measured: every fixture and preset exports byte-identical to before, and the tests compare it with the scan at 3,000 points on and off a circuit. Alternatives: a k-d tree (more code for the same answer), or walking along the lap from a hint (fast but can lock onto the wrong leg of a hairpin). Reverse: `layout/nearest.rs`.
- **The grid is built on first use and kept inside `Layout`** (a `OnceLock`), so every caller (export, area checks, clearance, the Godot sessions) speeds up without change. Cloning a layout starts the copy with an empty grid and the grid never counts in equality. Rule this adds: a layout's `samples` must not change after it is built (nothing does; one test truncates a fresh layout before any lookup). A ranged search (a drag window) still scans its few samples. Alternative: pass an index to each caller, which touches files the road mesh slice (T-025) is changing.
- **The land's grid is staggered: odd rows move half a spacing east.** Spacing, extent and point count are unchanged; triangles become near-equilateral instead of right-angled pairs, and no four neighbouring points share an empty circle, so the triangulation stays on its fast path. The land's triangles and the odd rows' positions change; the road, areas, pit lane, markers and AI lines don't. Every fixture still passes `stb-validate`, including `ground-gaps`. Alternatives: a tiny deterministic jitter (fast but leaves meaningless noise in the mesh), or building the open land as grid triangles directly and only triangulating near seams (fastest, but much more code). Reverse: `ROW_SHIFT` in `ground/land.rs`. The square circuit's two render goldens were refreshed: 0.3% of pixels moved, all along the road's edges where the land meets it (checked locally with the CI's Godot and software GL; the other goldens are untouched).
- **The five surface textures are made once per size and kept** (`export/textures.rs`), one slot per kind, so live re-export after each edit (T-051) reuses them. Sides above 1,024 px aren't kept (a 4,096 px texture with mips is 89 MB); kept textures are at most about 28 MB. The `stb-export` command runs once, so only the app gains. Reverse: `MAX_CACHED_SIDE`.
- **New CI step "Export time budget (T-029)"** in the AC1 export validator job: `scripts/time-export.sh` exports `large-circuit.stbtrack` five times. A best run over the 1,000 ms requirement (`EXPORT_BUDGET_MS`) warns; over 1,500 ms (`EXPORT_FAIL_MS`) it fails. The best of five, because runner noise only ever adds time. CI measured 687 ms (runs 687 to 855 ms), so the reviewer asked for headroom against a slow shared runner rather than failing at 1 s. The time includes writing the files. The fixture is the terrain circuit with 1,150 m straights and the profiled circuit's slices (a 4,788 m lap), and it is validated with the other exports.
- **Not done here: incremental (per-stage) rebuilds.** The background export (T-051) already keeps the editor responsive, and the whole 5 km export is now about half the budget. Caching stages between exports (for example the land when only the racing line changed) can follow if live re-export feels slow on Matt's machines.

## Found on the way

- **A long drivable area can leave gaps.** On the terrain circuit stretched to 5 km, the "Grass verge" area (690 m long, one point 15 m out and 2 m up) gives 818 `ground-gaps` errors of up to 1 m. It fails the same way on `main`, so it isn't caused by this slice. The timing fixture keeps the verge at its original 150 m. Logged as a tracker follow-up; fixed by T-088 ([`ground-gaps.md`](ground-gaps.md)).
