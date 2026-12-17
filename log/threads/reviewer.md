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

## Open items

- Asset library stack: #32, #38, #39 (and 5/5) still to review, in that order, each based on the one before. Additive: `docs/reference/`, `assets/library/`, a `stb_plus.library` category and new gates.
- Edge materials stack announced green and clean (05:48 UTC): #34 (base main; the `read_png` inflate cap from cycle 1), then #35, #36, #37. #36 touches `build/export.py` after the presets merge.
- Also open from other threads, not yet announced ready: #31 terrain (1/3); scatter and CC0 kerb/barrier materials threads are working.
- Parallel slices keep appending to the end of `docs/DECISIONS.md`, so the second PR to merge usually conflicts there. Send it back for a main merge (keep both sides); never resolve it yourself.
- Proxy limits in reviewer sessions: CI artifacts can't be downloaded; branches auto-delete on merge.
- Not yet seen in a real run: the road, kerbs and barriers in AC. That waits for Matt's supervised test.

## Next

Two stacks are waiting, independent of each other: edge materials #34, #35, #36, #37 (ready now) and asset library #32, #38, #39, 5/5 (pick up when the library thread says it is green). The second stack to merge will likely need a main merge for `docs/DECISIONS.md`.
