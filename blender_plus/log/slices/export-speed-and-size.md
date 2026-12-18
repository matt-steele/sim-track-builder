# Export speed and size: faster export, smaller kn5

**Done when:** Cholla r2's `stb-plus export` takes about half the time with a byte-identical output folder (T-72), and its kn5 is smaller with no visible change, its size shown in the export report (T-71).

**Tickets:** T-72 (height lookup 37% of export time), T-71 (kn5 105 to 215 MB). From the fixture QA (`/mnt/project-files/qa/qa_report_2026-12-17.md`).

**Stack:** #71 (speed, byte-identical), then PR 2 (size), merge after #71.

## Measured on main at 053ba5f (4 cores, Cholla r2 with the ingest artefact)

| | Before | After |
| --- | --- | --- |
| `stb-plus export` wall time | 116 s | 57 s (PR 1); 58 s (PR 2) |
| kn5 size | 148.0 MB | 135.4 MB (PR 2) |
| Output folder | | PR 1: byte-identical. PR 2: identical except 11 textures |

Profile before (cProfile, 135 s): `SurfaceIndex.hit` 34 s (conform 15, coverage check 12, kerbs), DDS encode 30 s, scatter `nearest` 27 s, texture decode in checks 10 s, wear maps 14 s. After: DDS encode 21 s and wear maps 13 s are the largest left.

kn5 before: textures 100 MB (road AO 22.4, maps 11.2, wear normal 11.2, run-off 3 x 5.6), vertices 41 MB (scatter 26), indices 7 MB. No duplicate vertices in any scatter mesh.

## Status

- PR 1: batched `SurfaceIndex.hits`; conform, kerbs, kerb cover and coverage check use it; cell-based exact `nearest`; flat DDS blocks skip the axis search; `check_dds` in the output checks.
- PR 2: wear normal map without its top level (-8.4 MB); textures only hidden meshes use become one-block stand-ins (-4.2 MB); `kn5Bytes` and `trimmedTextureBytes` in the report.

## Notes

- `scripts/check-all.sh` types gate fails locally on numpy 2.5's stubs with mypy's `python_version = "3.11"` (also on main); `mypy --python-version 3.13` passes.
- Not done: halving the road maps (visible gloss loss), low-detail rock variants (more bytes), merging `GroundProbe` into `SurfaceIndex`.
- For the AC test window: textures that only hidden meshes sample are one-block grey stand-ins. Once the desert trees slice (#73) hides the editor's `TREES_` cards, their textures are trimmed too. Intended; if a hidden mesh ever shows grey in AC, this is why.
