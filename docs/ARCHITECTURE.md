# Architecture (one page)

Read with `REQUIREMENTS.md` (what and why, by id) and `CLAUDE.md` (how we work). For build commands, the
module map and a feature-finding guide, see [`CODEBASE.md`](CODEBASE.md).

## The product

Sim Track Builder (STB) is a desktop tool that lays a track out top-down with real dimensions, shapes it in
3D, and exports it for **Assetto Corsa (AC1)** and for **Formula Libre**, a Godot-based simulator. The editor
builds all geometry; Blender only polishes it (TP-FR-45).

## Layers

```text
godot/ (GDScript UI)  --gdext-->  crates/stb-godot  -->  crates/stb-core (engine-free)  -->  files
```

| Layer | Where | Rule |
| --- | --- | --- |
| UI | `godot/ui/`, `godot/main.gd` | GDScript on Godot Control nodes. Defaults, ranges and ids come from Rust, never copied (NFR-18). |
| Bridge | `crates/stb-godot/src/*_api.rs` | Only converts types. Exempt from Rust coverage by name. |
| Core | `crates/stb-core/` | Engine-free: layout, surfaces, meshes, terrain, the `.kn5`, `.ai` and `.ini` writers. One serializable track spec is the single source of truth. |
| CLI and checks | `crates/stb-cli`, `crates/stb-validate`, `crates/stb-stbg` | Headless export, re-reading every export, `.stbg` packing and checking. |
| Track Polish | `blender_plus/` (Python, headless Blender) | Reads only the schema, AC files and a command line, never editor code. |
| Legacy web app | `src/`, `e2e/`, Vite | Reference until the Godot editor reaches parity (T-056); do not add to it. |

## How a track becomes files

```text
.stbtrack  -->  editor export  -->  intermediate JSON + height grid (docs/schema/)
                                          |
                          headless Blender (blender_plus): ground-truth .blend, polish, bake
                                          |                              |
                              .kn5 package for AC           Godot-bound data --> headless Godot tool --> .stbg
```

- **Quick export**: the editor writes an AC folder directly (no Blender, no polish), also the fallback when
  Blender is missing. `stb-core::export` builds it in memory, `export::verify` re-reads it, then it is written.
- **Polished export** (TP-FR-41 to TP-FR-47): File > Export runs the pinned headless Blender as a child
  process, then the `.kn5` writer or the Godot `.stbg` tool, with per-stage progress and cancel.
- **Formats**: `.stbtrack` (save), `stb-intermediate` JSON (editor to Blender, versioned in `docs/schema/`),
  AC track folder with `.kn5` v6 (notes in `claude_log/archive/AC1_FORMAT_NOTES.md`), `.stbg` (`docs/stbg/`).

## Tests and gates

Every function has a unit test (Rust 100% function and 90% line coverage, GDScript `test_<script>.gd`, shell
`test-<lib>.sh`). `scripts/check-all.sh` runs the same gates as CI; the Godot, web and Blender gates join
when their files change. The visual job compares editor and track pictures with the PR's base; nothing
visual is committed. AC and Formula Libre driving tests happen on Matt's PC, supervised, never without asking.

## Where history lives

`claude_log/archive/` is frozen: old status, decisions (`decisions/`), slice notes (`slices/`), designs and
spikes. Search it with `scripts/context.sh <word>`. Open work is in GitHub Issues. New reversible choices go
in `claude_log/archive/decisions/<slug>.md` via `scripts/slice.sh decision`.
