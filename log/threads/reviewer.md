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

## Open items

- Terrain: #33, then #40, then #54 (horizon and far detail, with the concave-border fix and a U-shaped test). Each needs a main merge now that #31 is in; the terrain thread says it will do that when asked.
- Road surface wear: #45 (1/2) was held for a bug. On an open line, the zero last step blew the loads up to about 1e8 g. The fix is in (head 3ca7764, with two tests) and has been reviewed; merge once CI is green. Then #46.
- Asset library #49: reviewed, merge when green.
- Edge materials follow-up PR (normal renormalise) expected from that thread.
- Main CI: runs on `main` cancel each other when merges land close together, so only the newest one finishes. Check that the newest main run passes, not every merge's run.
- CI runners queue for 10 to 30 minutes when several threads push at once. Re-check, don't poll.
- Parallel slices keep appending to the end of `docs/DECISIONS.md`, and every stack after the first conflicts there. Send it back for a main merge (keep both sides); never resolve it yourself.
- Proxy limits in reviewer sessions: CI artifacts can't be downloaded; branches auto-delete on merge.
- Not yet seen in a real run: the road, kerbs, barriers, scatter and terrain in AC. That waits for Matt's supervised test.

## Next

Ready or nearly ready, independent of each other: #49 (library), #45 then #46 (road wear), and #33, #40, #54 (terrain, after a main merge). Ask for the main merge before reviewing each stack's next PR.
