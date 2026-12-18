# Export: one schema copy and one set of chore scripts (TP-139, TP-140)

**Done when:** blender_plus has no copy of the schema or of the slice, PR and context chore scripts, and its gates still pass against docs/schema/

**Status:** in review (one PR)

## What exists now

- The schema's one copy is `docs/schema/`; `blender_plus/contract/PIN.json` points at it (path relative to `contract/`) and the hash check stays. `docs/schema/` is part of the `blender` CI area.
- `blender_plus` keeps only the Blender-specific chores: `scripts/deliver.sh` and `stb_plus.chores` (delivery, record, `slice-check`). Slice, PR, context and decision chores are the root `scripts/`.

## Follow-ups

- Fixtures were not regenerated (schema unchanged). The `blender_plus/docs` living docs still mention the removed scripts; they are deprecated and left as history.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
