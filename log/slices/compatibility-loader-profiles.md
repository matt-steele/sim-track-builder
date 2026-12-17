# Compatibility: loader profiles checked on every export

**Done when:** `profiles/ac1.json` and a provisional `profiles/formula_libre.json` load and validate, `stb-plus compat PACKAGE` checks a package against them (shaders, UV sets, vertex colours, LODs, models.ini, extension files), and every export runs that check, with Formula Libre's unconfirmed values reported as warnings rather than failures until Matt confirms them (T-11).

**Tickets:** T-26 (profiles and their loader), T-27 (package check, `stb-plus compat`, export hook). Requirements FR-14, FR-22, FR-24, NFR-4, NFR-12.

**Stack:** #15 then #16, both merged 17 Dec.

1. `profiles/` (AC1 confirmed, Formula Libre provisional) and the `stb_plus.compat` loader that refuses unknown, missing or mistyped fields (T-26).
2. What a package uses, the check against each profile, `stb-plus compat`, and one call in `output_problems` so every export fails on a confirmed mismatch (T-27).

## Status

- PR 1: both profiles load; every shader in the four fixture exports is in the Formula Libre list, which is a subset of the AC1 list, which covers every shader the road's output check accepts.
- PR 2: `stb-plus compat` passes all four fixture exports and the polished Cholla r2 export with no findings against either profile. A non-stock shader is an AC1 error (and fails the export); a stock shader past the editor's four, LOD distances, a second model or `extension/` files are Formula Libre warnings only. Proven on altered packages in `tests/test_compat_check.py`.

## For Matt (T-11)

Matt, 17 Dec: unknown, build only to the AC spec for now. AC1 is the only profile that fails an export; Formula Libre's stays a guess (every value `confirmed: false`, warnings only). When it is known, say for Formula Libre:

- which AC1 shaders it draws (the editor uses `ksPerPixel`, `ksPerPixelMultiMap_NMDetail`, `ksMultilayer_fresnel_nm`, `ksTree`), and whether the detail blend matches AC1;
- whether it reads `models.ini` (more than one kn5) and each mesh's LOD distances;
- whether it ignores, reads or chokes on files under `extension/` (CSP config).

Each answer is one edit in `profiles/formula_libre.json`: set the value and `confirmed: true`.
