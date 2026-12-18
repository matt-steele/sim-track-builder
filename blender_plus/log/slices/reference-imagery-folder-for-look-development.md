# Reference: imagery folder for look development

**Done when:** `assets/reference/` holds CC0 reference photos by topic and region and link-only entries for imagery we may not copy, each saying what to look for, checked by a reference gate in CI, and `reference/` in the project files is ready for Matt's own pictures.

**Tickets:** T-90. Requirements FR-25, NFR-5. From Matt's note of 17 Dec ("add a folder area that allows us to add reference to draw from").

**Stack:** one PR.

1. `stb_plus.library` reference reader and check, `scripts/checks/reference.py` (gate and `--list`), `scripts/assets/build_reference.py`, 16 seeded CC0 photos (terrain, road, vegetation, barriers for arid and temperate) and 14 links (signage, kerbs, barriers, run-off, road, buildings).

## Status

- PR 1: open.

## Follow-ups

- Kerbs, signage and run-off have links only: add CC0 or own-work photos of real circuits when a source is reachable (braking boards for the signage ticket from Matt's note 1).
- Threads styling terrain (Matt's note 3) start from `--list terrain arid` and `--list terrain temperate`.
