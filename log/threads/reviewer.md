# Reviewer handoff note

Standing role: review PRs in this repository and merge approved ones in stack order under Matt's standing approval (dev bible, "Pull requests and review"). Dev threads open PRs and fix findings; the reviewer never pushes code to a dev branch and never merges its own PR.

## Standing rules

- Bug-focused review of each diff against `docs/DEV-STANDARDS.md` and the definition of done; CI green on the exact head; correct base.
- Merge commits only, pinned to the reviewed head SHA. Merge a stack bottom first; after each merge the next PR is retargeted to `main` (GitHub does this when the base branch auto-deletes).
- Branches delete themselves on merge (repository setting, on since 2026-12-17).
- Findings go back to the thread that opened the PR, by PR number, short and id-only. Hold the merge only for real bugs; send non-blocking notes as follow-ups.
- After merging, check the CI run on `main`.
- Cycle after 15 merges: finish the review in progress, update this note, hand over.

## Cycle 1 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Pipeline: Cholla fixture to headless .blend | #1, #2, #3, #4, #5 | #4 added the follow-ups from review (unique physics names, models at the origin). |
| KN5 export: Cholla polished track to kn5 | #8, #6, #7 | Checked the new road's winding, flags and UVs against the editor's road on Cholla. |
| Tier 1 materials: textured road with baked AO | #9, #10, #11, #12, #14, #13 | #9 went back once: `remove_earlier_export` could delete the source track folder; fixed before merge. |
| Open data ingest: heightmap and land cover | #17 | 1 of 3. |

## Cycle 2 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #21 | Cycle 1's note. |
| CSP overlay: extension config in the polished package | #18, #19, #27 | #27 was the review follow-up: a source package's own `extension/ext_config.ini` is kept, not overwritten. |
| Compatibility: loader profiles checked on every export | #15, #16, #28 | Tested merged with the CSP stack before merging (all tests pass; the CSP file gives only an unconfirmed Formula Libre warning). #28 logged the `ksPerPixelNM_UV2` vs `uvSets` choice. |
| Open data ingest: heightmap and land cover | #20, #25 | Stack complete with cycle 1's #17. Live network test is opt-in (`STB_PLUS_LIVE_INGEST=1`), as the dev bible allows. |
| Edges: procedural kerbs and barriers | #22, #23, #24, #26 | #26 went back once: catch fence posts drew with `wall_armco`, which STB only writes when a track has armco walls (STB `scene/wall.rs` `kinds_used`), so a catch-fence-only track failed its export. Fixed with a test pinning every part to its own kind's material. |
| Presets: Low/Medium/High LODs and budget gates | #29 | Budgets are placeholders until Matt picks a reference GPU (`budgetsConfirmed: false`). |
| Asset library: reference, surfaces and trackside models | #30 | 1 of 5. |

## Cycle 3 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #48 | Cycle 2's note. |
| Edge materials: CC0 kerbs and barriers in the kn5 | #34, #35, #36, #37 | Stack complete. #37 went back once for a `docs/DECISIONS.md` main merge. Follow-up promised: renormalise normal maps after `shrink()` (512 px steel, tyres, fence). The `.blend` v flip was checked: Blender does not flip DDS rows. |
| Asset library: reference, surfaces and trackside models | #32, #38, #39, #47 | Library only, nothing in the build reads it yet. #49 (6/6, shared edge steel plus `build_gantry`) has been reviewed (no findings) and waits on CI. |
| Scatter: rule-based desert rocks, shrubs and grass | #42, #43, #44 | Stack complete. #44 went back twice for main merges (`build/export.py`, `docs/DECISIONS.md`) and picked up the review note: edge barrier vertices are kept clear like walls. Open follow-up: the output check's stock-shader and texture check does not cover the scatter groups yet. |
| Presets: LODs and budget gates (follow-ups) | #41, #50 | #50 fixed a review finding on #41: near/far swaps could blink when the radii differed. The far `lodIn` is now the exact preset distance, so the two variants overlap by the near radius. |
| Terrain: land-cover ground beyond the editor's | #31 | 1 of 3. The concave-border zipper limit is fixed in #54. |

## Cycle 4 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #56 | Cycle 3's note. |
| Asset library: reference, surfaces and trackside models | #49 | Stack complete (6/6). |
| Road surface: photoreal wear maps | #45, #46, #60 | Stack complete. #45's held finding (zero last step on open AI lines) was fixed before this cycle; #60 is the slice note. |
| Terrain: land-cover ground beyond the editor's | #33, #40 | Stack complete with cycle 3's #31. |
| Terrain: horizon and far detail | #54 | Went back once: with concave borders (pockets), the output check's overlap test still used the convex hull, so every pocket triangle counted as "terrain overlap" (repro: U-shaped sheet, 9 of 316 flagged). Fixed with an even-odd test against the border loop, plus a test. |
| Edge materials (follow-up) | #52 | Normal maps renormalised after `shrink()`. |
| Trackside: placed library props | #51, #53, #57 | Stack complete. |
| Run-off surfaces: photoreal gravel, sand and paved run-off | #55 | Single PR; five DECISIONS.md main merges before it landed. |
| QA: visual regression check | #62 | 1 of 3. Review notes applied before merge: `apt-get update` before installing Mesa, and the goldens workflow split into a read-only render job and a push job that runs no PR code. |
| Painted lines: worn edge lines, start line and grid boxes | #63 | 1 of 2; #64 is reviewed and next. |

## Cycle 5 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #67 | Cycle 4's note. |
| Painted lines: worn edge lines, start line and grid boxes | #64 | Stack complete. The main merge after props (#57) kept both sides in `export.py` and `plan.py`: `with_marks` wraps `with_edges`, then `dressed()`. |
| Terrain: hill crests and report | #65 | Chased the DECISIONS.md conflict three times; held #61 back so it could land. |
| Vegetation: photoreal rocks, shrubs and grass | #58, #59, #61 | Stack complete. |
| QA: pipeline on every fixture | #66 | First visual goldens. Sent back once: its goldens predated props, painted lines and vegetation, and props (`stb_role` "props") had no colour (fallback magenta). Goldens remade on CI after #65 and #61 landed. The visual check now gates every PR. |
| Road conform: road under a bridge keeps its level | #68 | T-69. Follow-up noted, not blocking: a vertex dropped by the 2 m level reach counts as an ordinary conform miss, with no report line saying why. |
| Scatter: packs picked by region | #69, #70, #73 | Stack complete. #69 went back once: `tier2_scatter_temperate/boulder_01.obj` had 26,613 faces against a 900-triangle recipe (the glTF scan was split at UV seams, so the decimate could not collapse it). Fixed by welding before decimating, plus a test holding every rock to 1.25 times its recipe. #73 hides the editor's `TREES_` cards (render flags only) on arid packs and places desert band trees. |
| Export speed and size | #71, #72 | Stack complete. Batched `SurfaceIndex.hits` keeps the old tie-breaks; scatter's `nearest` moved to `scatter/nearest_points.py`; textures no drawn mesh samples become one-block stand-ins (this includes hidden `TREES_` textures after #73). Cholla export byte-identical before #72's size changes. |
| Trackside: grounded and varied props | #74 | Contact shadow decals (`ksPerPixelAlpha`, depth no-write), marshal number and hoarding atlases. |
| Terrain: photoreal ground | #75 | Restyles the editor's ground material ("grass") in place: same index and name, physics records untouched. Checked on all three fixtures that "grass" is used only by GRASS meshes. Replaces `tier2_terrain` with `tier2_terrain_arid` and `tier2_terrain_temperate`, picked with the scatter's region. Terrain has its own UV frame now (closes the 4,096 m wrap follow-up). About 15 MB more textures on Cholla. |

## Open items

- Run-off: painted bands and service roads, #76 (1/1). Waits on new goldens, and probably on a main merge after #74 and #75. Not reviewed yet.
- Matt should know about #75's in-place restyle of the editor's ground material. It's within the hard rule (physics mesh records pass through unchanged and hash-checked; only a material record changes), but it's the first time an editor material is changed. Logged in DECISIONS.md.
- Follow-ups noted, not blocking: the output check's stock-shader and embedded-texture check doesn't cover the scatter or props groups yet; run-off only reads library packs (`pack`), not shared `stylePack` sources; the goldens push job downloads into the existing goldens folder, so a renamed view leaves a stale golden behind; #68's level-reach misses have no report line of their own.
- Visual goldens: any PR that changes the picture must remake them on CI after its last main merge (`scripts/goldens.sh request|adopt`). When two such PRs are open, merge one, then have the other remake its goldens; don't ask both to chase.
- DECISIONS.md: every slice appends at the end, so each merge makes every other open PR conflict there. Merge in the order PRs go green, and when one PR has chased the conflict several times, hold the others until it lands. Send conflicts back; never resolve them yourself.
- Main CI: runs on `main` cancel each other when merges land close together. Check that the newest main run passes. At handoff every finished main run through #73 had passed; #74's and #75's runs were still going.
- CI runners queue 10 to 30 minutes when several threads push at once. Dev threads ping when green, so wait for them rather than scheduling check-ins.
- Proxy limits in reviewer sessions: CI artifacts can't be downloaded; branches auto-delete on merge.
- Not yet seen in a real run: the road, kerbs, barriers, scatter, terrain, props, run-off, painted lines, regional packs and photoreal ground in AC. That waits for Matt's supervised test.

## Next

Review #76 once its goldens are remade and CI is green, then take new PRs as threads announce them.
