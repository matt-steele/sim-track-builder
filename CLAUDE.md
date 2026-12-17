# Working in this repository

Track Polish (`stb-blender_plus`): a Blender-based toolchain that upgrades tracks exported by Sim Track Builder (STB) for Formula Libre and Assetto Corsa 1. Never commit secrets, private links, thread URLs or machine details.

## Start here

Read `docs/BRIEF.md`, `docs/CONTEXT.md`, `docs/SCOPE-RULES.md` and `docs/PROCESS.md`. The engineering standards are the dev bible, `docs/DEV-STANDARDS.md`. Then:

```sh
scripts/context.sh              # these rules plus an index of the log
scripts/context.sh kn5 schema   # plus only the log lines on your topic
```

## Layout

| Path | What it is |
| --- | --- |
| `contract/` | The pinned schema (`PIN.json` + `schema/`), the example document and the fixtures (`.stbtrack` sources and AC export zips, built from STB at the commit in `PIN.json`). Never edit the schema here. |
| `src/stb_plus/core/` | Core library, no `bpy`: kn5 reader and writer, AI and ini readers, package sources (folder or zip), naming rules, surface height queries, DDS encoder and decoder, PNG reader, style packs. |
| `src/stb_plus/contract/` | Pin check and document validation (schema plus rules the schema cannot express). |
| `src/stb_plus/build/` | No `bpy`: road grid from the centreline, conformance to the physics road, physics meshes and their hashes, Tier 2 kerbs and barriers on the physics kerbs and walls, the build plan Blender turns into objects, the road atlas, the road wear maps (rubber from the racing line, marks, cracks, patches, dust) and road material, the polished kn5 and the package export with its output checks. |
| `src/stb_plus/compat/` | No `bpy`: loader compatibility profiles (`profiles/*.json`, one per loader) and the package check against them. |
| `src/stb_plus/ingest/` | No `bpy`: open data for real-world tracks. The track's place and grid, the one network door (`HttpFetcher`, offline `FakeFetcher`), heights and land cover clipped to the grid, the artefact files and their input-hash cache. |
| `src/stb_plus/scatter/` | No `bpy`: rule-based scatter (rocks, shrubs, grass clumps): rules from the scatter pack's `pack.json`, a batched probe of the built ground, seeded tile placement, procedural shapes, merging per kind per chunk and the output check. `build` feeds it the site and puts the meshes in the kn5. |
| `src/stb_plus/csp/` | No `bpy`: the Custom Shaders Patch overlay, `extension/ext_config.ini` (Grass FX, RainFX and sky settings from each material's mesh names), which vanilla AC1 and Formula Libre ignore. |
| `src/stb_plus/props/` | No `bpy`: trackside props. Rules in `props/placement.json`, read from the document's corners, start line and pit lane, fitted on the built ground with the scatter's probe, behind barriers and off every drivable or run-off surface. |
| `src/stb_plus/library/` | No `bpy`: the asset library: material catalogue (recipes on stock AC1 shaders) and its check, pack texture builder, own-work trackside models (mesh generators with low variants). |
| `src/stb_plus/visual/` | No `bpy`: the visual regression check: cameras and flat colours for deterministic pictures, picture comparison (per-channel tolerance, bad-pixel share), the folder check against `tests/visual/goldens/` with a control picture that must fail; what a textured preview of a package draws (`kn5_preview`). |
| `src/stb_plus/runoff/` | No `bpy`: run-off surfaces. Visual copies of the editor's RUNOFF, GRAVEL and SAND meshes in per-surface chart atlases, the macro texture painted for the track (variation, edge wear, dust, ruts, rubber, the painted bands behind the kerbs) and each surface's library material; the service roads draw as one more surface. `build` puts them in the kn5 and hides the physics they draw for. |
| `src/stb_plus/service/` | No `bpy`: service roads. Routed behind the barriers on the outside of the lap (on the editor's ground, clear of every other surface, walls and barriers), laid on that ground, cut into meshes for the run-off to draw, and their own check. Props and scatter keep off them. |
| `src/stb_plus/blender/` | The thin Blender layer (imports `bpy`): objects, Tier 1 materials, AO bake, the build as steps (`steps.py`, run by the headless build and the panel alike) and its checks, and the Track Polish add-on (`addon.py`, `ui_*.py`). Covered by the Blender CI job (build plus add-on smoke test), not by unit tests. |
| `src/stb_plus/panel/` | No `bpy`: what the Blender panel runs and shows: the build as named steps run one at a time (`StepRunner`), the files found from a picked editor export, and the report as panel lines. The build choices themselves (region, bands, preset, stages) are `build.BuildChoices`, shared with the command line (`cli_choices.py`). |
| `src/stb_plus/chores/` | No `bpy`: the repeated chores as code (`python -m stb_plus.chores`): slice names and notes, decision entries, slice deliveries (zip, named copies, record compared with the last delivery) and PR chores through one `gh api` door. Called by `scripts/slice.sh`, `scripts/pr.sh` and `scripts/deliver.sh`. |
| `.claude/skills/` | Project skills that name the chore commands: `ship-pr` (slice start, decisions, PRs until green), `deliver-slice` (build, render, deliver, tracker, feature doc), `review-merge` (reviewer). |
| `src/stb_plus/cli.py` | `stb-plus validate`, `stb-plus inspect`, `stb-plus export`, `stb-plus compat` and `stb-plus ingest`. |
| `scripts/blender/` | `pins.env` (pinned Blender and checksum), `fetch.sh`, `build.sh`, `snapshot.sh`, `preview.sh`, `ui.sh`/`ui.bat` (Blender with the Track Polish panel) and their Blender entry scripts. |
| `assets/packs/` | Style packs (CC0 textures), each with its licence file and `pack.json`; checked by `scripts/checks/licences.py`, rebuilt by `scripts/assets/build_pack.py`. |
| `assets/reference/` | Reference imagery for look development: CC0 or own-work photos by topic (`road`, `kerbs`, `signage`, `terrain`, `vegetation`, ...) and region, links to imagery that may not be committed, and what to look for in each; `manifest.json` checked by `scripts/checks/reference.py` (`--list TOPIC REGION` to draw from it). Matt's own pictures go in `reference/` in the project files, never committed. |
| `assets/library/` | The asset library: `catalogue.json` of material recipes and its CC0 packs (`packs/`); checked by `scripts/checks/library.py` and the licence check. Research behind it in `docs/reference/`. |
| `profiles/` | One compatibility profile per loader (`ac1.json`, `formula_libre.json`): what it reads, each value marked `confirmed` or not. |
| `scripts/` | Chores and repository checks (`scripts/checks/`). |
| `docs/decisions/` | Reversible choices, one file per slice: date, choice, alternatives, why (`scripts/slice.sh decisions` lists them). |
| `log/slices/`, `log/threads/`, `log/qa/` | One note per slice; handoff notes for standing roles; QA reports. |

Each folder under `src/stb_plus/` is a category with one public entry point (its `__init__.py`); import from that, never from another category's internal files.

## Commands

| Chore | Command |
| --- | --- |
| Set up | `python -m pip install -e ".[dev]"` (Python version in `.python-version`) |
| Run every CI gate before pushing | `scripts/check-all.sh` (`--fast` skips tests, `--list` lists gates) |
| Start a slice (checks the name, creates its note) | `scripts/slice.sh new "<Feature>: <outcome>" "<done when>" "<tickets>"` |
| Log a decision under the slice's heading | `scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** <alternatives, why>"` |
| Open a PR with the done-when line and merge order | `scripts/pr.sh open --title "<Feature>: <outcome> (N/M): <what>" --body body.md [--done-when "..."] [--after N] [--base B] [--assignee LOGIN]` |
| Where PRs stand and what to do next | `scripts/pr.sh status <pr>...` (reviewer: `scripts/pr.sh merge <pr>`, `scripts/pr.sh merged-since <handoff pr>`) |
| Deliver a merged slice (build from main, render, zip, copy, record) | `scripts/deliver.sh "<Feature>: <outcome>" --to /mnt/project-files/ [--fixture cholla]` (about 25 min; fixtures in `scripts/deliver.json`) |
| Validate a document | `stb-plus validate path/to/doc.json` |
| Summarise an export | `stb-plus inspect contract/fixtures/ac-export/cholla_ridge_ac.zip` |
| Export the polished AC package | `stb-plus export DOC.json PACKAGE.zip out/` (writes and checks `out/<track id>/`; refuses an existing folder unless `--replace`) |
| Fetch open heights and land cover round a track | `stb-plus ingest DOC.json` (network; cached in `.cache/ingest/` by input hash; live test opt-in with `STB_PLUS_LIVE_INGEST=1`) |
| Render the visual check's pictures and compare | `scripts/blender/snapshot.sh DOC.json out/track.blend out/visual/actual`, then `python -m stb_plus.visual out/visual/actual tests/visual/goldens/cholla_ridge` (needs a GL driver; Mesa llvmpipe on headless Linux) |
| Make or refresh goldens (CI only, never locally) | `scripts/goldens.sh request <pr>`, a few minutes later `scripts/goldens.sh adopt <pr>`, look at them, commit and push |
| Render textured previews of a package (what AC loads, EEVEE) | `scripts/blender/preview.sh DOC.json out/<track id> out/preview [--size 1280x720] [--samples 16]` (aerial plus five chase views; needs a GL driver; about 20 min at 1280x720 on 4 cores) |
| Check a package against the loader profiles | `stb-plus compat PACKAGE [--profile ac1]` (errors on confirmed capabilities, warnings on unconfirmed ones; every export runs it too) |
| Open Blender with the Track Polish panel (pick an export, choose, Build, Export to AC) | `scripts/blender/ui.sh [DOC.json]` (Windows: `scripts\blender\ui.bat`) |
| Build a .blend headlessly | `scripts/blender/build.sh DOC.json PACKAGE.zip out/track.blend [--region R] [--bands B] [--preset P] [--skip STAGE,...]` (fetches the pinned Blender into `.blender/`; `BLENDER=` to use another; also writes the package to `out/<track id>/`, replacing an earlier run's) |

## Rules that CI enforces

- Lint and format (ruff, including docstrings, complexity at most 12, at most 4 parameters, nesting at most 3), strict types (mypy on `src/`), and `bpy` banned outside `stb_plus.blender`.
- Files at most 250 code lines; functions under 50 lines (tests exempt from the function limit).
- Every function runs in a test (`scripts/checks/function_coverage.py`) and line coverage stays at 90% or more.
- The schema in use matches `contract/PIN.json` (`tests/test_contract.py`).
- Never skip or disable a test to get green.

## Hard rules

- `sim-track-builder` is read only: no branches, commits, PRs or comments there. Schema changes only by PR there, made by that project; from here, write a proposal (field, reason, example) for Matt.
- Import no STB code. The only inputs are the schema, the `.kn5` and other AC files, and the fixtures.
- Physics meshes pass through unchanged (hash-checked), except that their `visible` and `renderable` flags may be cleared to hide them (Matt's decision, `docs/decisions/`).
- Open assets only (CC0 or similar), each pack with its licence file. Never include the aerial photo from the Cholla Ridge approval file.
- AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance.
- The simulator is "Formula Libre".

## Flow for a slice

Name it `<Feature>: <outcome>`, state a one-line "done when" in the thread and at the top of its first PR, open small stacked PRs `(N/M)` with "Merge after #N", run `scripts/check-all.sh`, self-review the diff, log reversible choices in `docs/DECISIONS.md`, keep one note per slice in `log/slices/`. Merge commits only.
