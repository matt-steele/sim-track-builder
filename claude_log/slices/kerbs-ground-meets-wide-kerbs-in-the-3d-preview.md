# Kerbs: ground meets wide kerbs in the 3D preview (T-177)

**Done when:** in the 3D preview, ground beside a kerb wider than the 2 m shoulder starts level at the kerb's outer edge and grades from there, as the export's land does, so no kerb is partly buried

**Status:** in progress (T-177)

## What exists now

- The preview's ground fit also meets each kerb's outer edge: `terrain_session/kerb_chains.rs`
  (`kerb_chains`) makes one zero-width chain per run of kerb and side, along the outer edge at
  ground height, with the bare frame either side. `terrain_api.rs::take_road` appends them to
  the areas' and pit lane's chains in `set_other_roads`, so a kerb wider than the 2 m shoulder
  is no longer partly buried and the gap between road edge and kerb edge grades level.
- Nothing is saved; it follows the document. Export is untouched.

## Follow-ups

- Terrain curves' seams are still not separate chains in the preview (T-182 follow-up).
- Not measured: the fit's cost on Laguna Seca with default kerbs (each run adds a short chain).
- No visual golden changes expected; if CI shows a diff in `ui_preview_kerbs`, adopt it with `scripts/goldens.sh`.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
