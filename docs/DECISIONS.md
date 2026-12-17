# Decisions

Reversible choices, newest first under each slice: date, choice, alternatives, why, and what would make us revisit it.

## Pipeline: Cholla fixture to headless .blend

- **2026-12-17: Cholla r2 packet is the slice's working fixture.** Matt supplied a document made by a throwaway `stb-core` probe at `d06b9fd`; it passes the pinned schema unchanged. Kept under `contract/fixtures/cholla_ridge_r2/` with its own AC zip, separate from the `08b5e09` fixtures, so each document sits beside the export it describes. Its schema gap notes are in `docs/proposals/` as proposals only. Revisit when `stb-export intermediate` ships: regenerate and replace.

- **2026-12-17: no interim document generator.** Matt chose to wait for STB's `stb-export intermediate` rather than rebuild a Cholla document from the AC export. Until it lands, the Blender stage is built and tested against `contract/examples/example-minimal.json` and the fixture zips. Revisit: never; superseded when the emitted document arrives.
- **2026-12-17: Python, with numpy as the only runtime dependency of the core.** Blender's own Python (3.13 in 5.2 LTS) bundles numpy, so the core runs unchanged inside Blender and in plain CI. `jsonschema` is optional (CLI, tests, CI) and imported lazily. Alternatives: a Rust core (would mean a binding layer inside Blender). Revisit if a hot path is too slow in numpy.
- **2026-12-17: fixtures committed as zips (about 24 MB).** Simple and offline. Alternatives: Git LFS (extra setup for every clone and agent), downloading at test time (network in CI). Revisit if fixture refreshes make the history heavy.
- **2026-12-17: kn5 nodes keep their raw record bytes.** The reader stores each node's own bytes so a writer can pass physics meshes through byte-for-byte and the check can compare hashes. Alternative: re-encode from parsed values (risks float or padding drift).
- **2026-12-17: tooling.** ruff (lint, format, docstrings, complexity 12, 4 parameters, nesting 3), mypy strict on `src/`, pytest with coverage.py (line floor 90%, every function run, checked from the JSON report), size limits by `scripts/checks/limits.py`. CI runs all gates on Linux and tests on Windows and Python 3.11.
- **2026-12-17: Blender baseline 5.2 LTS** (latest LTS at project start, July 2026), with its bundled Python. Pinned with a checksum when the Blender layer lands.
