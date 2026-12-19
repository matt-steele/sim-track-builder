# Scope: what the hard rules protect

The rules themselves are the numbered hard rules in `CLAUDE.md`; this file only lists access and the don't-touch areas. Code and tests cite them as "hard rule N".

## Two outputs

Hard rule 9 covers AC1 exports only. `.stbg` packages follow `docs/stbg/` and are checked by `stbg-check`, not by a loader profile. `profiles/formula_libre.json` stays as the provisional check for the `.kn5` Formula Libre loads (AC1 content); it is not a `.stbg` profile, and nothing in `.stbg` work reads it.

## Access

| Resource | Access |
| --- | --- |
| `matt-steele/sim-track-builder` | This repository since 18 Dec 2026 (merged from `stb-blender_plus`, which is deprecated). Hard rules 2 and 7 reworded for one repository. |
| `matt-steele/stb-blender_plus` | Read and write, by PR. |
| `/mnt/project-files/` | Delivery zips, reports, Matt's reference pictures and packet images (transient build inputs, hard rule 5). |
| Matt's machines and accounts | Never without asking (hard rule 8). |

## Don't touch

- In `sim-track-builder`: everything, including its `.kn5`, `.ai` and `.ini` writers, its save format, CI, goldens and `claude_log/`.
- Here: `docs/schema/` and `contract/PIN.json` change only by re-pinning a version published upstream (`tests/test_contract.py`).
- Physics meshes (`1.kn5` or equivalent, names `<digits><KEY>…`): geometry and records unchanged, hash-checked in CI; only the `visible` and `renderable` flags may be cleared to hide them (hard rule 3).
- Committed fixtures stay photo-free (hard rule 5, `tests/test_fixture_packets.py`).
