# Scope rules and don't-touch list

## Access
| Resource | Access |
| --- | --- |
| `matt-steele/sim-track-builder` | **Read only.** No branch, commit, PR or comment unless Matt asks, or the change is a schema PR (below). |
| The new Blender repo | Read and write. |
| `/mnt/project-files/blender-polish/` | Starter pack. Copy what you need into the new repo; the schema here is a draft until published upstream. |
| Matt's machines and accounts | Never, without asking. |

## The new repo must contain
- Its own `CLAUDE.md` (start command, chore table, CI rules; see `CLAUDE.md` in this pack as the starting text).
- A copy of the dev bible at `docs/DEV-STANDARDS.md`, plus `PROCESS.md`.
- A `contract/` folder holding the pinned schema version and fixtures, with a test that fails if the schema in use differs from the pinned one.

## Rules
1. Import no editor code, Godot code or Rust crate from `sim-track-builder`. The only inputs are the schema, the `.kn5` files and the fixtures.
2. **Schema changes are made only by PR to `sim-track-builder`.** Never edit the schema in the new repo to make something work; write a proposal (field, reason, example) and send it to Matt.
3. Physics meshes (`1.kn5` or equivalent, names `<digits><KEY>…`) are never modified, renamed or regenerated. Compare byte hashes in CI.
4. No Kunos, Megascans or game-extracted content. CC0 or similarly permissive assets only, each pack with its licence file.
5. Never commit the Google aerial photo embedded in the Cholla Ridge approval-track `.stbtrack`, or any file derived from it (site-photo ground textures, maps built from it). The software ships, not tracks: a packet's aerial photo is a transient build input, used fully (including as a ground colour source) when building and testing a track, read from the project files or a local path, and never saved to the repo. Committed fixtures stay photo-free.
6. No secrets, tokens, private links, thread URLs, machine names or paths in the repo.

## Don't-touch list (in `sim-track-builder`)
- Everything: `crates/`, `godot/`, `scripts/`, `.github/`, `presets/`, `claude_log/`, `LICENSE`, `CLAUDE.md`.
- Specifically never: the `.kn5`, `.ai` and `.ini` writers; the editor's save format and its upgrade steps; CI workflows and rulesets; golden images; `claude_log/` notes owned by its threads.
- Allowed, by PR only and on Matt's say: adding the published schema under `docs/schema/`, an `intermediate` exporter command, and fixtures.
