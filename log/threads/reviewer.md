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

## Open items

- Reviewed with no findings, waiting on CI or a main merge: #64 (painted lines 2/2, after #63), #65 (terrain hill crests and report, T-76/T-74).
- Vegetation: #58, then #59, then #61, reviewed, nothing blocking. Props (#57) landed first, so #61's terrain re-scatter had to keep clear of the props' footprints too; that fix is in (8118c06, with `test_the_terrain_scatter_keeps_clear_of_the_props_footprints`) and reviewed. Merge in order once green.
- QA goldens PR (2/3) follows #62; `scripts/goldens.sh request|adopt` make the goldens on CI.
- Follow-ups noted, not blocking: the output check's stock-shader and embedded-texture check doesn't cover the scatter or props groups yet; terrain UVs use the editor's 4096 m frame, so terrain beyond it would wrap the mask and macro (fine on Cholla); run-off only reads library packs (`pack`), not shared `stylePack` sources; the goldens push job downloads into the existing goldens folder, so a renamed view leaves a stale golden behind.
- DECISIONS.md: every slice appends at the end, so each merge makes every other open PR conflict there. That cost roughly one CI round per PR per merge this cycle. Merge in the order PRs go green, and when one stack has chased the conflict several times, let it go next. Send conflicts back; never resolve them yourself.
- Main CI: runs on `main` cancel each other when merges land close together. Check that the newest main run passes. At handoff the newest finished run (#55's merge) passed; #57's and #63's runs were still queued, so check those first.
- CI runners queued 20 to 40 minutes this cycle. Re-check on a timer, don't poll.
- Proxy limits in reviewer sessions: CI artifacts can't be downloaded; branches auto-delete on merge.
- Not yet seen in a real run: the road, kerbs, barriers, scatter, terrain, props, run-off and painted lines in AC. That waits for Matt's supervised test.

## Next

Merge whatever is green in the open items, in stack order (#64; #65; #58, #59, #61). Then take new PRs as threads announce them.
