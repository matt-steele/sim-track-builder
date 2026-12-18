# Export: hand edits survive a rebuild and reach the kn5 (TP-121)

**Done when:** an override survives a rebuild and reaches the kn5, and a moved physics vertex fails the export check

**Status:** in progress (one PR, one commit per step)

## What exists now

- Hand edits live in the protected collection `STB overrides (protected)` (never renders or bakes). Panel
  button "Protect selected for editing" copies a Game mesh object there (`blender/overrides.py`, `protect`);
  the person edits the copy. An override is keyed by the kn5 file and node name; edge meshes carry their
  editor element id in the name (`polish_<kind>_<element>_...`), so the key is stable across rebuilds.
- Pure side (`src/stb_plus/overrides/`): `Override` (whole replacement mesh), `apply_overrides` (replaces the
  node's mesh in the composed models; refuses physics meshes, dummies and repeated keys, which fail the build;
  an orphan, whose element is gone, is kept and reported only).
- A rebuild (`blender/steps.py` `_scene`) captures the collection first (open file, or the `.blend` an earlier
  headless run left), empties the scene, restores it; `_game` applies the overrides before Game is realised, so
  the written kn5 holds them. The report has `overrides` (applied, orphaned, problems).
- Bake and export (phases 4 and 5 = the bakes, then compose, Game, save, check, export) from an edited
  `.blend`: `steps.edited_steps` (read, scene inputs, plan, adopt the edited kerbs and barriers, then those
  steps). Panel "Bake and export", or `scripts/blender/export.sh EDITED.blend` (entry `export_blend.py`). The
  build saves a record of its inputs in the scene (`panel/record.py`, property `stb_build`).
- A moved physics vertex fails twice: `pipeline.verify` ("vertices moved") for the scene's physics objects, and
  the export's passthrough check ("physics mesh X changed") for one moved in Game and written
  (`tests/test_hand_edit_export.py`).
- Tests: `tests/test_overrides.py`, `test_panel_record.py`, `test_hand_edit_export.py` (host);
  `tests/blender/test_hand_edits.py` (Blender, CI only: this slice was written without a local Blender).

## Follow-ups

- Normals and tangents of an edited override keep the vertices' attributes (new vertices get up and along);
  recomputing them from the edited geometry, and carrying UV edits, are not done.
- Edits to generated road chunks reach the kn5 only through an override (the plan composes the road); edits to
  kerbs and barriers objects, scatter and terrain are read back as before.
- An editor-side button for Protect (and listing orphaned overrides to delete) is the panel's only UI so far.
