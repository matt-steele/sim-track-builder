# Reviewer handoff note

Standing role: review PRs in this repository and merge approved ones in stack order under Matt's standing approval (`docs/PROCESS.md`, "Reviewer"). Dev threads open PRs and fix findings; the reviewer never pushes code to a dev branch and never merges its own PR.

## Rules

The reviewer's rules (wakes, subscriptions, subagent reviews, messages to dev threads, the safety net, the cycle cap) are in `docs/PROCESS.md`, "Reviewer". This note holds state only: the cycle tables, the safety-net task, open items and working tips.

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

## Cycle 6 (2026-12-17): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #77 | Cycle 5's note. |
| Run-off: painted bands and service roads | #76 | Went back once: `ServiceBuild.problems` duplicated `piece_problems` (an edit had silently missed). Fixed so `problems` only concatenates `piece_problems`. |
| Road conform: build errors say why and where | #78 | Miss stretches by cause (no surface, level reach) in the export and `.blend` reports. |
| Textures: the editor's uncompressed DDS decode | #79 | Byte-wide RGB(A) masks; BC1 and BC3 bytes unchanged. |
| QA: textured previews of the exported package | #81 | `scripts/blender/preview.sh`; a 320x180 smoke render in the Blender job (not goldens). Follow-ups noted: the multilayer mask image is sRGB, not Non-Color; `ksAlphaRef` 0 turns into 0.5. |
| Run-off: band schemes, grounded service roads, marshal access | #80 | Sunk skirts, spurs to marshal posts, worn verges. Follow-ups noted: possible z-fight where a spur runs under the service road's edge; `verge.edge_distance` is brute force. |
| Scatter: temperate trees in the tree bands | #82 | The editor's trees are now hidden only when the document has tree bands. |
| Trackside: braking boards at real distances | #83 | Follow-up noted: the board check's `along` takes the nearest road row in plan, so side-by-side parts of a lap (or a bridge) could match a board to the wrong part. |
| Reference: imagery folder for look development | #84 | CC0 images plus a `reference` gate. |
| Chores: scripted slice delivery and PR chores | #86, #89 | #86 went back once: a printed path used backslashes on Windows. New `scripts/pr.sh status\|merge\|merged-since` and `scripts/deliver.sh`. |
| Fixtures: Larkspur Downs and the exported Cholla packet | #85 | Pin 0.1.3 (published upstream); `contract/fixtures/cholla_ridge_r2/` moved to `contract/fixtures/cholla_ridge/`; goldens remade. |
| Terrain: landscape detail | #87, #88 | Stack complete. #88 loosened one rills test threshold (0.3 to 0.4) after a CI failure, with a new mean check; asked the thread to justify it in the slice note. |

## Cycle 7 (2026-12-17): 10 merges (handed over early on context, not the merge count)

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #90 | Cycle 6's note. |
| Reference: imagery folder | #91 | Private-licence images may name a person instead of a page. |
| Trackside: braking boards at real distances | #92 | Landscape white panel on low feet, bold digits. |
| UI: build a track from the Blender panel | #93 | Went back twice: a stop() that left a worker running, and a Windows path in a test. |
| Terrain: landscape detail | #94 | Rills test now checks stretch, not a 60 m grid share. |
| Process: parallel-safe repo and CI | #95, #96, #97 | Decisions split into `docs/decisions/`; kn5 stages self-register (Cholla bytes identical); visual check compares with the base commit's pictures, no goldens. #97 went back once (`--allow-changes` for a new view). |
| Ground: forest floor and meadow colour | #98 | Follow-ups: `flora` missing from the TerrainLook docstring, a near-vacuous assert in tests/test_terrain_flora.py, canopy recomputed per texture. |
| Braking boards: stand at the track edge | #99 | Follow-up: tie the overhead allowance to the owning board (needs a board-only mesh group). |

Reviews now run in subagents (the diff stays out of your history); you decide and merge.

## Cycle 8 (2026-12-17): 9 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #102 | Cycle 7's note. |
| Ground: forest canopy | #100 | Went back once: Medium and High budgets unverified. The budget gate counts the whole package whatever the preset, so passing on Low covers all three. Follow-ups: a band with no `mix` or `densityPerHa` gets zero trees; `place.py` reuses one draw for land-cover and band thinning (latent). |
| Road wear: rubber follows load | #101 | Went back once: turn==0 put both wheels on one spot. |
| Process: Blender-first plan docs | #105 | Docs only. |
| Run-off: remove painted bands | #103 | Kerbs now draw the editor's `kerb.dds` with wear and rubber (`build/kerb_composite.py`). Follow-ups: stale "painted kerb" wording in `kerbs.py`, weak wear test bound, no test of the `plan.py` wiring. |
| Road wear: real g-loads | #104 | Went back once: loads were placed by index times spacing, not racing-line position (up to 29 m drift). Cholla's `aerialPhoto` metadata is back (no image). |
| Chores: Windows CR fix | #106 | `tr -d '\r'` on Python output in `deliver.sh`. |
| Catch fence: steady in the distance | #107 | Far fence gets denser then vanishes (a pop, not a fade); check in AC. |
| Scene export: kn5 from the Game collection (1/2) | #108 | PR 2 must hash the package read back from disk, since models read from Game have `raw=b""`. |
| Follow-ups and fixes | #110, #111, #112, #114, #115 | #110: kerb fallback and tests (#103). #111: G-load lookup safe at bridges and hairpins; went back once (open roads had no hairpin guard). #112: BC3 check for chain-link (#107). #114: scene-export test as its own CI job; also fixed main, which #111 and #113 had turned red between them (a patched name moved): two green PRs can break main together, so check the newest main run after merging two PRs close together. #115: blend-size note. |
| Scene export: kn5 from the Game collection (2/2) | #113 | Physics hash check proven non-vacuous. |

## Cycle 9 (2026-12-18): 18 merges (over the new cap of 15)

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #118 | Cycle 8's note. |
| Import: every packet input in the scene (T-115) | #116, #120, #123 | #120 levels the side vector and checks READERS against what stages read; #123 guards zero or vertical sides and shares one `left_vector`. |
| Scene export: baked AO through Game (T-130) | #117, #119 | #119: Game holds every kn5, shared `road_look`, per-fixture CI matrix with a 45-minute timeout. |
| Terrain: displacement and erosion (T-116) | #121, #122, #124, #131, #132, #133 | Erosion is zero inside the border hull and clamped. #124 went back once (Blender's vector maths node type is `VECT_MATH`); #132 once (a 50-line function). The relief normal map goes only into the `.blend` (no stock shader slot). |
| Blend size: Game shares scene images and meshes | #125 | Went back once: it committed `.blender` as a symlink to a machine path, which also broke the Blender fetch in CI. |
| Chores | #126, #127, #134 | #126: `pr.sh` judges only the newest run per check. #127: mypy targets 3.13; `deliver.sh` refuses without the terrain artefact (`--no-terrain`). #134: the Gates job restores the cached Blender (download.blender.org returns 403 to runners). |
| Bake pipeline (T-117) | #128, #135 | #135: Blender bakes the road's three kn5 atlas textures; `stb-plus export` still ships the composed ones (divergence to log in decisions in 3/3). The byte-identity test is now circular on bake content; `tests/blender/test_bake_road.py` checks content on a synthetic road. |

## Cycle 10 (2026-12-18): 15 merges

| Slice | PRs merged | Notes |
| --- | --- | --- |
| Reviewer handoff | #136, #139 | Cycle 9's note; #139 trimmed this note to state only. |
| Process: one rulebook for every thread | #137 | `docs/PROCESS.md` is the rulebook. Effort 3 = Opus high (Matt's own message). |
| Blend size: Game shares the remaining scene meshes (T-133) | #138 | Road AO differs on ~0.02% of pixels (scatter back faces now kept). |
| Bake pipeline (T-117) | #140, #143, #146 | Stack complete. #146 went back once: node-group output contract missing. Graph hashing of the `.blend` library is its slice note's Next 6. |
| Edges and props: baked detail from node groups | #141 | High tiles stay 10 km under (0,0) in the `.blend`. |
| Vegetation: scatter in Geometry Nodes with LODs (T-118) | #142, #144, #148 | Stack complete. #144 went back once: it claimed a terrain-ground test it didn't have. Green convention for card normals and `ksAlphaRef` with `ksPerPixelAT_NM` need Matt's AC check. |
| Edges and props: kerbs and barriers from node groups (T-120) | #145 | 1/2. Went back once: output contract, dropped profile tests. `stb-plus export` without Blender ships no kerbs (logged). |
| Road surface: lines and wear as a baked layered material (T-119) | #147, #149, #151 | Stack complete. #147 went back once: a repeated row made a fake corner (arctan2(0,0)), and the curvature fallback was silent (now `wear.loads` in the report). |

## Safety net

Cycle 10's task: `trig_01PGFNGyybi8VpAJix9xfPJu`, hourly at :15, bound to the reviewer session. Re-create it for the new reviewer session (`create_trigger`) and delete the old one.

## Open items

- Open at handoff: #150 (T-120 2/2, barriers from node groups): reviewed, no blocking findings; it was behind main (dirty) at handoff, merge once its thread merges main and CI is green. Check the newest main run after every merge.
- Review bar applied this cycle: every new node group declares an input and output contract (name, type, range, default) checked in CI; dropped tests need equivalent replacements; a PR body claim (a test, a fallback report) must match the diff.
- `scripts/pr.sh merge` waits for `mergeable_state` to settle; if it says `unknown`, retry after about 20 seconds.
- Run review subagents in a `git worktree` each (never check out in the shared clone) when two run at once.
- Follow-ups noted, not blocking: the output check's stock-shader and embedded-texture check doesn't cover the scatter or props groups; run-off only reads library packs, not shared `stylePack` sources; #68's level-reach misses have no report line of their own; #81's mask colour space and `ksAlphaRef` 0; #80's spur/road overlap z-fight risk; #83's `along` on side-by-side track; #99's board-only overhead allowance; #98's flora docstring and vacuous assert; #121 a long point-to-point shape field's memory (now capped); #128/#135 bake follow-ups (preset limit into `capped_side`, `as_one` leak on join failure, duplicate `BAKE_MARGIN_PX`); #133 `relief_px` unused until the bake reads it; #141 TAU docstring and in-function import in `edges.py`; #142/#144 `_instances` under-counts duplicated points; #146 library gate checks inputs, not the graph; #148 `fit_square`/`card_normals` untested; #149 output contracts have no range/default; #150 export without Blender ships no barriers or kerbs with no note.
- Matt should know about #75's in-place restyle of the editor's ground material (within the hard rule; logged in decisions).
- Visual check: a PR compares with its base commit's pictures; one whose body ticks `- [x] Changes the picture` passes with the diffs uploaded (look at them; a blank render would pass too). Push after ticking, since editing the body does not rerun CI. No goldens to remake.
- Decisions are one file per slice in `docs/decisions/` now, so merges no longer conflict there.
- Stacks: after the bottom PR merges, GitHub retargets the next one to `main`. Wait for `mergeable_state` to settle, then merge pinned to the same head.
- Main CI: runs on `main` cancel each other when merges land close together; check the newest run passes. A main run saves the base-picture cache the next PRs compare with.
- Proxy limits: CI artifacts can't be downloaded (read job logs with `gh api repos/.../actions/jobs/<id>/logs`).
- Not yet seen in a real run: everything since the first kn5, in AC. That waits for Matt's supervised test.

## Next

Merge this note's PR, then #150, then take new PRs as they open.
