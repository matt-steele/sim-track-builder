# Working in this repository

Track Polish (`blender_plus/` in the Sim Track Builder repository; merged on 18 Dec 2026 from the former `stb-blender_plus` repository, history kept): a Blender-based toolchain that upgrades tracks exported by Sim Track Builder (STB) for Formula Libre and Assetto Corsa 1. Never commit secrets, private links, thread URLs or machine details.

## Start here

The root `CLAUDE.md` governs this folder too: its flow for a slice, PR scripts, reviewer hand-off and
`claude_log/` (Matt, 18 Dec 2026: the Track Polish process docs are deprecated). `docs/PROCESS.md`,
`docs/CONTEXT.md`, `docs/BRIEF.md`, the `docs/DEV-STANDARDS.md` copy, `log/` and `scripts/deliver.sh` are kept
only as history: do not follow them or add to them. Slice notes and decisions go in `claude_log/`, PRs
open with the root `scripts/open-pr.sh`, and `../scripts/context.sh Track Polish` (from the repository
root: `scripts/context.sh Track Polish`) reads the log on a topic. This file keeps what is specific to
the Python and Blender code: its layout, code chores, CI rules, hard rules and architecture. Format
details for AC are in `docs/KN5-GAPS.md` and `claude_log/archive/AC1_FORMAT_NOTES.md`.

## Layout

| Path | What it is |
| --- | --- |
| `contract/` | The pin (`PIN.json`, pointing at `docs/schema/`), the example document and the fixtures (`.stbtrack` sources and AC export zips, built from STB at the commit in `PIN.json`). Never edit the schema here. |
| `src/stb_plus/cli.py` | `stb-plus validate`, `stb-plus inspect`, `stb-plus export`, `stb-plus compat` and `stb-plus ingest`. |
| `scripts/blender/` | `pins.env` (pinned Blender and checksum), `fetch.sh`, `build.sh`, `snapshot.sh`, `preview.sh`, `ui.sh`/`ui.bat` (Blender with the Track Polish panel) and their Blender entry scripts. |
| `assets/packs/` | Style packs (CC0 textures), each with its licence file and `pack.json`; checked by `scripts/checks/licences.py`, rebuilt by `scripts/assets/build_pack.py`. |
| `assets/reference/` | Reference imagery for look development: CC0 or own-work photos by topic (`road`, `kerbs`, `signage`, `terrain`, `vegetation`, ...) and region, links to imagery that may not be committed, and what to look for in each; `manifest.json` checked by `scripts/checks/reference.py` (`--list TOPIC REGION` to draw from it). Matt's own pictures go in `reference/` in the project files, never committed. |
| `assets/library/` | The asset library: `catalogue.json` of material recipes and its CC0 packs (`packs/`); checked by `scripts/checks/library.py` and the licence check. Research behind it in `docs/reference/`. |
| `profiles/` | One compatibility profile per loader (`ac1.json`, `formula_libre.json`): what it reads, each value marked `confirmed` or not. |
| `scripts/` | Chores and repository checks (`scripts/checks/`). |
| `docs/decisions/` | Reversible choices made before the merge, one file per slice (history; new ones follow the root flow). |
| `log/slices/`, `log/threads/`, `log/qa/` | Deprecated history (slice notes, handoff notes, QA reports from before the merge). New notes go in `claude_log/`. |

The categories under `src/stb_plus/` are not listed here (a table here conflicted on every merge): read each folder's `__init__.py` docstring. Each folder is a category with one public entry point (its `__init__.py`); import from that, never from another category's internal files.

## Commands

| Chore | Command |
| --- | --- |
| Set up | `python -m pip install -e ".[dev]"` (Python version in `.python-version`) |
| Run every CI gate before pushing | `scripts/check-all.sh` (`--fast` skips tests, `--list` lists gates) |
| Slices, decisions, PRs and reviews | The repository's own scripts from the root (`scripts/slice.sh`, `scripts/open-pr.sh`, `scripts/pr-stack.sh`, `scripts/context.sh`); the root `CLAUDE.md` table is the one list. This folder no longer has its own copies (TP-139). |
| Validate a document | `stb-plus validate path/to/doc.json` |
| Summarise an export | `stb-plus inspect contract/fixtures/ac-export/cholla_ridge_ac.zip` |
| Export the polished AC package | `stb-plus export DOC.json PACKAGE.zip out/` (writes and checks `out/<track id>/`; refuses an existing folder unless `--replace`) |
| Fetch open heights and land cover round a track (not used by V1 builds, which are offline and packet-only) | `stb-plus ingest DOC.json` (network; cached in `.cache/ingest/` by input hash; live test opt-in with `STB_PLUS_LIVE_INGEST=1`) |
| Render the visual check's pictures and compare | `scripts/blender/snapshot.sh DOC.json out/track.blend out/visual/actual`, then `python -m stb_plus.visual out/visual/actual out/visual/base` (CI renders the base commit's pictures; no goldens are committed) (needs a GL driver; Mesa llvmpipe on headless Linux) |
| Render textured previews of a package (what AC loads, EEVEE) | `scripts/blender/preview.sh DOC.json out/<track id> out/preview [--size 1280x720] [--samples 16]` (aerial plus five chase views; needs a GL driver; about 20 min at 1280x720 on 4 cores) |
| Check a package against the loader profiles | `stb-plus compat PACKAGE [--profile ac1]` (errors on confirmed capabilities, warnings on unconfirmed ones; every export runs it too) |
| Open Blender with the Track Polish panel (pick an export, choose, Build, Export to AC) | `scripts/blender/ui.sh [DOC.json]` (Windows: `scripts\blender\ui.bat`) |
| Build a .blend headlessly | `scripts/blender/build.sh DOC.json PACKAGE.zip out/track.blend [--region R] [--preset P] [--skip STAGE,...] [--stbg]` (`--stbg` also writes `out/<track id>.stbg-handoff/` for `stbg-pack`, from the same Game collection as the kn5; fetches the pinned Blender into `.blender/`; `BLENDER=` to use another; also writes the package to `out/<track id>/`, replacing an earlier run's) |

## Rules that CI enforces

- Lint and format (ruff, including docstrings, complexity at most 12, at most 4 parameters, nesting at most 3), strict types (mypy on `src/`), and `bpy` banned outside `stb_plus.blender`.
- Files at most 250 code lines; functions under 50 lines (tests exempt from the function limit). Python only: Geometry Nodes and shader node groups follow the node-group contract rule in the dev bible instead.
- Every function runs in a test (`scripts/checks/function_coverage.py`) and line coverage stays at 90% or more.
- The schema in use matches `contract/PIN.json` (`tests/test_contract.py`).
- Never skip or disable a test to get green.

## Hard rules

Numbered so code and tests can cite them ("hard rule 3"); `docs/SCOPE-RULES.md` lists what they protect.

1. Import no editor code (Rust, Godot or the legacy web app). The only inputs are the schema, the `.kn5` and other AC files, the fixtures, and what the editor passes on the command line (the editor runs this project headless from File > Export). Reworded at the merge (TP-NFR-1).
2. The schema is published in `docs/schema/` at the repository root; there is no copy here (removed in TP-140); `contract/PIN.json` points at it and holds its hash, and it changes only by re-pinning a published version. Schema changes are made in `docs/schema/` by a PR that bumps the version and updates the editor's exporter, this reader and the fixtures together (TP-NFR-2, reworded at the merge).
3. Physics meshes pass through unchanged (hash-checked), except that their `visible` and `renderable` flags may be cleared to hide them (Matt's decision, `docs/decisions/`).
4. Open assets only (CC0 or similar), each pack with its licence file. No Kunos, Megascans or game-extracted content.
5. Never commit the aerial photo from the Cholla Ridge approval file, or anything derived from it. Packet images (aerial photos) are transient build inputs: use them fully when building and testing, read from the project files or a local path, never saved to the repo.
6. No secrets, tokens, private links, thread URLs, machine names or paths in the repo.
7. One repository now: changes outside `blender_plus/` (the editor, its CI, `claude_log/`) are allowed when the slice needs them, in their own commits and with the editor's rules (root `CLAUDE.md`). Reworded at the merge; was "sim-track-builder is read only".
8. Matt's machines and accounts: never without asking. AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance.
9. The simulator is "Formula Libre". For AC1 exports (`.kn5` and the AC files), build to the AC1 spec; Formula Libre stays provisional there. For `.stbg` exports (the Godot-native package, spec in `docs/stbg/`) the rule does not apply: the spec is `docs/stbg/0.1.0/FORMAT.md`, `stbg-check` is the gate, and no AC1 limit (shaders, UV sets, texture sides, LODs) is assumed.

## Architecture (Matt, 17 Dec 2026)

- The editor's kn5 and Blender Toolkit packet is the ground truth entering the tool. Once imported, the Blender scene is the ground truth; the upgraded kn5 and an editable `.blend` are both exported from it, headless. Plan: the Blender-first architecture plan in the project files; slices T-114 to T-122 in the tracker.
- V1 is offline only: use the data in the packet (no remote elevation or land-cover fetches). Track types: A to B, closed circuits, editor-exported bridges. Regions: Desert, Temperate, Forest, Mountain (City after V2). Target: a mid-grade PC with Kunos's AC1 recommendations, LODs wherever AC1 supports them.
- Universality is a hard rule: no process, stage or check may be specific to Cholla, Larkspur or any fixture. Library assets, packs, look packages and presets may be. Where data is missing (no heightmap, no racing line), take the next-best source in the packet and report the lower fidelity; never fail the build for it.
- Binaries (node-group and material `.blend` libraries, packs) live in one dedicated area so they can move to Git LFS or Perforce later.

## Flow for a slice

The root `CLAUDE.md` flow and the `ship-slice` skill (`.claude/skills/` at the repository root). The
`blender` gate of the root `scripts/check-all.sh` runs this folder's gates. Merge commits only.
