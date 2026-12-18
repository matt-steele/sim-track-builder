# Working in this repository

Track Polish (`blender_plus/` in the Sim Track Builder repository; merged on 18 Dec 2026 from the former `stb-blender_plus` repository, history kept): a Blender-based toolchain that upgrades tracks exported by Sim Track Builder (STB) for Formula Libre and Assetto Corsa 1. Never commit secrets, private links, thread URLs or machine details.

## Start here

Read `docs/PROCESS.md` (the operating rulebook: "Every thread" plus your role's section; it also says which file wins when two disagree). Read the dev bible, `docs/DEV-STANDARDS.md`, by the section your task needs; `docs/CONTEXT.md` for AC formats. Then:

```sh
scripts/context.sh              # these rules plus an index of the log
scripts/context.sh kn5 schema   # plus only the log lines on your topic
```

## Layout

| Path | What it is |
| --- | --- |
| `contract/` | The pinned schema (`PIN.json` + `schema/`), the example document and the fixtures (`.stbtrack` sources and AC export zips, built from STB at the commit in `PIN.json`). Never edit the schema here. |
| `.claude/skills/` | Project skills that name the chore commands: `ship-pr` (dev thread), `review-merge` (reviewer), `deliver-slice` (batch wrap-up). They name commands; the rules are in `docs/PROCESS.md`. |
| `src/stb_plus/cli.py` | `stb-plus validate`, `stb-plus inspect`, `stb-plus export`, `stb-plus compat` and `stb-plus ingest`. |
| `scripts/blender/` | `pins.env` (pinned Blender and checksum), `fetch.sh`, `build.sh`, `snapshot.sh`, `preview.sh`, `ui.sh`/`ui.bat` (Blender with the Track Polish panel) and their Blender entry scripts. |
| `assets/packs/` | Style packs (CC0 textures), each with its licence file and `pack.json`; checked by `scripts/checks/licences.py`, rebuilt by `scripts/assets/build_pack.py`. |
| `assets/reference/` | Reference imagery for look development: CC0 or own-work photos by topic (`road`, `kerbs`, `signage`, `terrain`, `vegetation`, ...) and region, links to imagery that may not be committed, and what to look for in each; `manifest.json` checked by `scripts/checks/reference.py` (`--list TOPIC REGION` to draw from it). Matt's own pictures go in `reference/` in the project files, never committed. |
| `assets/library/` | The asset library: `catalogue.json` of material recipes and its CC0 packs (`packs/`); checked by `scripts/checks/library.py` and the licence check. Research behind it in `docs/reference/`. |
| `profiles/` | One compatibility profile per loader (`ac1.json`, `formula_libre.json`): what it reads, each value marked `confirmed` or not. |
| `scripts/` | Chores and repository checks (`scripts/checks/`). |
| `docs/decisions/` | Reversible choices, one file per slice: date, choice, alternatives, why (`scripts/slice.sh decisions` lists them). |
| `log/slices/`, `log/threads/`, `log/qa/` | One note per slice; handoff notes for standing roles; QA reports. |

The categories under `src/stb_plus/` are not listed here (a table here conflicted on every merge): `scripts/context.sh` and `python -m stb_plus.chores layout` print them, one row per folder, from each `__init__.py` docstring. Each folder is a category with one public entry point (its `__init__.py`); import from that, never from another category's internal files.

## Commands

| Chore | Command |
| --- | --- |
| Set up | `python -m pip install -e ".[dev]"` (Python version in `.python-version`) |
| Run every CI gate before pushing | `scripts/check-all.sh` (`--fast` skips tests, `--list` lists gates) |
| Start a slice (checks the name, creates its note) | `scripts/slice.sh new "<Feature>: <outcome>" "<done when>" "<tickets>"` |
| Log a decision under the slice's heading | `scripts/slice.sh decision "<Feature>: <outcome>" "<choice>.** <alternatives, why>"` |
| Open a PR with the done-when line and merge order | `scripts/pr.sh open --title "<Feature>: <outcome> (N/M): <what>" --body body.md [--done-when "..."] [--after N] [--base B] [--assignee LOGIN]` |
| Where PRs stand and what to do next | `scripts/pr.sh status <pr>...` (reviewer: `scripts/pr.sh merge <pr>`, `scripts/pr.sh merged-since <handoff pr>`) |
| Deliver the batch (wrap-up thread only: build from main, zip, copy, record; `--renders` adds pictures) | `scripts/deliver.sh "<Feature>: <outcome>" --to /mnt/project-files/ [--fixture cholla]` (about 4 min; fixtures in `scripts/deliver.json`) |
| Validate a document | `stb-plus validate path/to/doc.json` |
| Summarise an export | `stb-plus inspect contract/fixtures/ac-export/cholla_ridge_ac.zip` |
| Export the polished AC package | `stb-plus export DOC.json PACKAGE.zip out/` (writes and checks `out/<track id>/`; refuses an existing folder unless `--replace`) |
| Fetch open heights and land cover round a track (not used by V1 builds, which are offline and packet-only) | `stb-plus ingest DOC.json` (network; cached in `.cache/ingest/` by input hash; live test opt-in with `STB_PLUS_LIVE_INGEST=1`) |
| Render the visual check's pictures and compare | `scripts/blender/snapshot.sh DOC.json out/track.blend out/visual/actual`, then `python -m stb_plus.visual out/visual/actual out/visual/base` (CI renders the base commit's pictures; no goldens are committed) (needs a GL driver; Mesa llvmpipe on headless Linux) |
| Render textured previews of a package (what AC loads, EEVEE) | `scripts/blender/preview.sh DOC.json out/<track id> out/preview [--size 1280x720] [--samples 16]` (aerial plus five chase views; needs a GL driver; about 20 min at 1280x720 on 4 cores) |
| Check a package against the loader profiles | `stb-plus compat PACKAGE [--profile ac1]` (errors on confirmed capabilities, warnings on unconfirmed ones; every export runs it too) |
| Open Blender with the Track Polish panel (pick an export, choose, Build, Export to AC) | `scripts/blender/ui.sh [DOC.json]` (Windows: `scripts\blender\ui.bat`) |
| Build a .blend headlessly | `scripts/blender/build.sh DOC.json PACKAGE.zip out/track.blend [--region R] [--preset P] [--skip STAGE,...]` (fetches the pinned Blender into `.blender/`; `BLENDER=` to use another; also writes the package to `out/<track id>/`, replacing an earlier run's) |

## Rules that CI enforces

- Lint and format (ruff, including docstrings, complexity at most 12, at most 4 parameters, nesting at most 3), strict types (mypy on `src/`), and `bpy` banned outside `stb_plus.blender`.
- Files at most 250 code lines; functions under 50 lines (tests exempt from the function limit). Python only: Geometry Nodes and shader node groups follow the node-group contract rule in the dev bible instead.
- Every function runs in a test (`scripts/checks/function_coverage.py`) and line coverage stays at 90% or more.
- The schema in use matches `contract/PIN.json` (`tests/test_contract.py`).
- Never skip or disable a test to get green.

## Hard rules

Numbered so code and tests can cite them ("hard rule 3"); `docs/SCOPE-RULES.md` lists what they protect.

1. Import no editor code (Rust, Godot or the legacy web app). The only inputs are the schema, the `.kn5` and other AC files, the fixtures, and what the editor passes on the command line (the editor runs this project headless from File > Export). Reworded at the merge (TP-NFR-1).
2. The schema is published in `docs/schema/` at the repository root; `contract/schema/` here is a byte copy kept until TP-140 removes it, and changes only by re-pinning a published version. Schema changes are made in `docs/schema/` by a PR that bumps the version and updates the editor's exporter, this reader and the fixtures together (TP-NFR-2, reworded at the merge).
3. Physics meshes pass through unchanged (hash-checked), except that their `visible` and `renderable` flags may be cleared to hide them (Matt's decision, `docs/decisions/`).
4. Open assets only (CC0 or similar), each pack with its licence file. No Kunos, Megascans or game-extracted content.
5. Never commit the aerial photo from the Cholla Ridge approval file, or anything derived from it. Packet images (aerial photos) are transient build inputs: use them fully when building and testing, read from the project files or a local path, never saved to the repo.
6. No secrets, tokens, private links, thread URLs, machine names or paths in the repo.
7. One repository now: changes outside `blender_plus/` (the editor, its CI, `claude_log/`) are allowed when the slice needs them, in their own commits and with the editor's rules (root `CLAUDE.md`). Reworded at the merge; was "sim-track-builder is read only".
8. Matt's machines and accounts: never without asking. AC and Formula Libre tests happen on Matt's PC, supervised and agreed in advance.
9. The simulator is "Formula Libre". Build to the AC1 spec; Formula Libre stays provisional.

## Architecture (Matt, 17 Dec 2026)

- The editor's kn5 and Blender Toolkit packet is the ground truth entering the tool. Once imported, the Blender scene is the ground truth; the upgraded kn5 and an editable `.blend` are both exported from it, headless. Plan: the Blender-first architecture plan in the project files; slices T-114 to T-122 in the tracker.
- V1 is offline only: use the data in the packet (no remote elevation or land-cover fetches). Track types: A to B, closed circuits, editor-exported bridges. Regions: Desert, Temperate, Forest, Mountain (City after V2). Target: a mid-grade PC with Kunos's AC1 recommendations, LODs wherever AC1 supports them.
- Universality is a hard rule: no process, stage or check may be specific to Cholla, Larkspur or any fixture. Library assets, packs, look packages and presets may be. Where data is missing (no heightmap, no racing line), take the next-best source in the packet and report the lower fidelity; never fail the build for it.
- Binaries (node-group and material `.blend` libraries, packs) live in one dedicated area so they can move to Git LFS or Perforce later.

## Flow for a slice

`docs/PROCESS.md`, "Dev thread" (skill `ship-pr`). Merge commits only.
