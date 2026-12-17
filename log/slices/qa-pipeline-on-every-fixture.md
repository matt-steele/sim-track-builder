# QA: pipeline on every fixture

**Done when:** every fixture has been run through the pipeline from main with the findings in `log/qa/` and the tracker, and CI compares deterministic pictures of the Cholla build with CI-made goldens, failing on a deliberately wrong picture.

**Tickets:** T-68 (visual check), findings T-69 to T-75. Requirements NFR-21 (proposed, added to the requirements doc), NFR-9.

## State

1. Done: all three fixtures run from main `87b48e0` (and `33d84f6`); report `log/qa/2026-12-17-fixtures.md`; renders in the project files under `qa/`; tickets T-69 to T-75 in the tracker.
2. PR 1/2 (#62): `stb_plus.visual`, `stb_plus.blender.snapshot`, `scripts/blender/snapshot.sh`, composite action `build-cholla`, workflow `visual-goldens.yml`, `scripts/goldens.sh`; the CI check runs with `--allow-missing`.
3. PR 2/2 (after #62 is on main): `scripts/goldens.sh request <pr>`, adopt, look, commit the three goldens, drop `--allow-missing` from `ci.yml`.

## Handoff

- Aurelia has no intermediate document (T-73, waiting on Matt). The QA-only document method is in the report; rerun it when the fixtures change, and do not trust its kerb, barrier or conform results.
- Renders of a kn5 (not the `.blend`) need a small kn5-to-Blender loader; QA used a throwaway one. If renders become a regular deliverable, a `stb_plus.blender` preview module from the kn5 would save every thread writing its own.
- Software GL on Linux: `libegl1` and `libgl1-mesa-dri`. EEVEE at 1280x720 takes about 2 minutes a view on 4 cores; Workbench pictures take under a second.
