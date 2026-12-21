# Track Polish: project brief (revised, v2)

*Historical: the original assignment (16 Dec 2026). Where it differs from `CLAUDE.md` (architecture, V1 offline and packet-only, hard rules) or `docs/PROCESS.md`, those win. In particular V1 uses no open elevation or land-cover fetches.*

## Assignment

Build an open-source toolchain, in its own repository, that takes a track exported by Sim Track Builder (STB) and upgrades its look with a Blender stage: road, kerbs, barriers, terrain, scatter, materials and baked lighting. It outputs a package that loads in **Formula Libre** and in **Assetto Corsa 1 (AC1)**, with an optional Custom Shaders Patch (CSP) overlay.

**Done when (first slice):** one sample track (the Cholla fixture) goes from the published intermediate JSON to a `.blend` in headless Blender on Linux, with the physics meshes untouched, and a written list of what is still missing for a `.kn5` export.

## How the two projects relate

1. **Separate repo, separate project, joined only by a contract.** The Blender project imports no STB editor code and reads no STB internals.
2. **The contract comes first.** It is a versioned intermediate JSON schema plus the `.kn5` physics and visual files, published from `sim-track-builder`, with sample exports as fixtures (`schema/`, `fixtures/`). Nothing else crosses the line.
3. **Schema changes happen only by PR to `sim-track-builder`**, never by editing a copy here. This project may *propose* a change (an issue or note with the field it needs and why). Until the schema is published upstream, `schema/stb-intermediate.schema.json` here is the draft and the fixtures are the reference.
4. **Scope by construction** (details in `SCOPE-RULES.md`): read-only access to `sim-track-builder`, its own `CLAUDE.md`, a copy of the dev bible, and a don't-touch list.
5. **Suite later.** A launcher, then a live link between the editor and Blender over a local socket carrying the same JSON (deltas of the same documents). Not in the first slices, but the design must not block it: stable ids, a message API in the core, ID-keyed hand edits.

## Goals

- Close the visual gap (good geometry, flat noisy surfaces, blown-out sky) within AC1's limits.
- One build works in vanilla AC1 and Formula Libre; CSP is additive config that other loaders ignore.
- Windows and Linux. No ksEditor or other Windows-only tools.
- Low/Medium/High presets from one build; budgets enforced as build failures (numbers set by measuring on a reference mid-range GPU).
- Real-world tracks via open elevation and land-cover data (Copernicus DEM, USGS 3DEP, OSM, Sentinel-2); no restricted aerial imagery.

**Non-goals:** replacing the editor or its physics meshes; Kunos, Megascans or other non-redistributable assets; real-time GI (lighting is baked).

## Fixed decisions

| Topic | Decision |
| --- | --- |
| Source of truth | The editor's export (intermediate JSON + `.kn5`). Blender never writes back to it. |
| Physics | Physics meshes pass through byte-for-byte; the visual road conforms to them within tolerance (default 1 cm, a build failure above). |
| Compatibility | Base package uses stock AC1 shaders and standard files only; CSP lives in `extension/` config. A small compatibility-profile data file per loader, checked by a validator. |
| Core vs Blender | Manifest reading, validation, INI/DDS packing and checks live in a plain library with no `bpy`; the Blender layer is a thin plugin. |
| Assets | CC0 or similarly permissive only (Poly Haven, ambientCG, own work), as separate style packs each with a licence file. |
| Terminology | The simulator is "Formula Libre". Never "AJ". |

## Pipeline (unchanged in spirit from the PDF)

Validate, ingest open data, build base geometry (headless Blender), edges and furniture, terrain and scatter, layered materials, bake AO and contact shadows, optional review point (`.blend` with hand edits in a protected collection keyed by element id), export, validate output. Each stage reads and writes defined artefacts and is cached by an input hash. Chunk the track by distance along the centreline so later live updates rebuild only what changed.

## KN5 writer: a change from the PDF

The PDF assumed the pipeline would reuse "the repository's existing writer". The writer is Rust (`stb-core`, `kn5`, under a proprietary licence, see open question 7) and is not a library this project may link. **Decision: the visual `.kn5` is written by this project's own writer, tested against the fixtures' `.kn5` files** (the format is documented in `claude_log/archive/AC1_FORMAT_NOTES.md` upstream). Physics `.kn5` and `data/` files are copied from the editor's export.

## First spike

1. Read the Cholla fixture's intermediate JSON; validate it against the schema.
2. Import into headless Blender; rebuild the road from the centreline, conforming to the physics mesh; Tier 1 materials; AO bake.
3. Write a `.kn5` with the project's writer; run the fixtures' checks (round trip, names, surface keys).
4. Compare against the editor's own export in the AC test window (Matt's PC, supervised, never without asking).

Tiers after: (1) layered asphalt/ground, AO, sky, CSP overlay; (2) procedural kerbs/barriers, rule-based scatter, land-cover terrain; (3) hero assets, regional packs; (4) AI-assisted textures, LODs, preset tuning. Each tier ends with a budget check and before/after.

## Risks (short list)

Writer gaps (multiple UV sets, vertex colours, LODs, many materials), Formula Libre reading less than vanilla AC1, visual road drifting from physics, memory and draw-call limits, asset licensing creeping in, slow CPU-only bakes, hand edits lost on rebuild. Mitigations as in the PDF: compatibility profile and validator, hard height tolerance, merged scatter, CC0 policy with a CI licence check, stage caching, ID-keyed overrides.

## Open questions and reversible choices (record answers in `docs/decisions/`)

*Choices made here, change freely:*

1. **Schema home upstream:** proposed `docs/schema/stb-intermediate/<version>/schema.json` plus `crates/stb-core/src/export/intermediate/` for the emitter and `stb-export intermediate` as the command; fixtures under `crates/stb-validate/tests/fixtures/` already exist. Alternatives: a dedicated `schema/` crate; a separate third repo (rejected: three repos to keep in step).
2. **Schema is resolved, not just the `.stbtrack`:** the `.stbtrack` holds only layout intent (elements, fractions, offsets). Blender needs the centreline frames the Rust core computes, so the intermediate JSON carries both, and the editor does not need to re-implement geometry in Python.
3. **Own KN5 writer** (see above) rather than binding to the Rust one. Alternative: publish `stb-core`'s writer as a crate or Python wheel.
4. **Fixtures:** Cholla Ridge (the repo's photo-free test fixture, *not* the approval-track file, whose ground is built from a Google aerial) and Aurelia cape and hillclimb, as `.stbtrack` plus AC export zips.
5. **Blender baseline:** latest LTS at project start, Python as bundled with it; pin and document.
6. **Compatibility profile for Formula Libre** is unknown. First task in the spike is to ask Matt what it reads (shaders, UV sets, vertex colours, LODs, extension files).

*Needs Matt:*

7. **Licence conflict.** `sim-track-builder` is "All rights reserved" (proprietary). An open-source toolchain can consume its published JSON and fixtures, but cannot copy its code. Fixtures and schema need an explicit licence grant when published upstream. Pick this project's licence (MIT/Apache-2.0 core, GPL-compatible plugin).
8. Repository name (`trackforge` was a placeholder), reference GPU and target frame rate, draft-update latency target and longest supported track.
9. Live-link first release: companion Blender window (assumed) or embedded. Bundle Blender or download a pinned release.
10. Whether the fixtures' use of Aurelia and Cholla in a public repo is fine (they are fictional test tracks; the Cholla Ridge approval file with the aerial stays out).

## What changed from the PDF

See the report with this pack; in short: separate repo and contract-first; native "JSON manifest" replaced by the published intermediate schema, based on what the editor really exports; scope rules and don't-touch list; KN5 writer reuse corrected; live link and launcher deferred to a suite phase; process rules for the new project's own threads added.
