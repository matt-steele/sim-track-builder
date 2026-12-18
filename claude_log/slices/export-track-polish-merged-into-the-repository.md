# Export: Track Polish merged into the repository (TP-138, TP-139)

**Done when:** blender_plus/ holds the former stb-blender_plus repository with history, its gates run from this repository's CI, and the File > Export pipeline is specified in the requirements and tracker

**Status:** in review (one PR; see the PR for its number)

## What exists now

- `blender_plus/` is the former `stb-blender_plus` repository, merged with its history (`git subtree add`, 18 Dec 2026). Its own docs are there: `blender_plus/CLAUDE.md` (rules and commands), `docs/PROCESS.md`, `log/`.
- CI: `.github/workflows/blender-plus.yml` (jobs run only when the `blender` area changed, `scripts/lib/areas.sh`) and the composite action `.github/actions/build-cholla`. Local: `scripts/check-all.sh --only blender` (or `cd blender_plus && scripts/check-all.sh`).
- Target flow (requirements TP-FR-41 to TP-FR-47, tracker TP-138 to TP-146, STBG-22): File > Export picks .kn5, .stbg or both. A common stage writes the Blender Toolkit packet, runs headless Blender and writes the ground-truth .blend and report. Then .kn5 runs the headless kn5 package, and .stbg runs the headless Godot plus tool (not built yet, STBG-22).
- Rules reworded for one repository: blender_plus hard rules 1, 2 and 7 (TP-NFR-1, TP-NFR-2).

## Follow-ups

- TP-140: remove `blender_plus/contract/schema` (a copy of `docs/schema/`) and regenerate the fixtures with `stb-export`.
- TP-139: merge the duplicate chores (`blender_plus/scripts/pr.sh`, `slice.sh`, `.claude/skills`) into the root ones; one `claude_log` index.
- TP-141 to TP-146: the editor side of File > Export; STBG-22: the Godot plus tool.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
