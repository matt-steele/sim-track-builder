# Export: hand edits survive a rebuild and reach the kn5 (TP-121)

**Done when:** an override survives a rebuild and reaches the kn5, and a moved physics vertex fails the export check

**Status:** in progress (PR #474; checkpoint below)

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

## Checkpoint (after 3 CI fix loops)

- Host gates and the Windows test are green. The Blender job runs `tests/blender/test_hand_edits.py`: 5 of 7 pass
  (protect, capture, physics move fails, physics override refused, no record).
- Failing: `test_an_override_survives_a_rebuild_and_reaches_the_kn5` and `test_bake_and_export_runs_on_the_edited_scene`.
  The override applies (`applied: [cholla_ridge.kn5/BRIDGE1]`) but the export check says
  `node BRIDGE1 changed or missing`: `output_check.unchanged_node_problems` compares every non-replaced node with the
  source package, so a deliberately overridden node fails it.
- Next step: pass the applied override keys from `_export` (`values["override_report"]`) through `write_package` /
  `export_package` to `output_problems` and skip those nodes in `unchanged_node_problems` (a pure-Python change with a
  host test: overridden node passes, a different changed node still fails). Log it with `slice.sh decision`. Keep
  physics meshes out of that exemption (they are refused earlier). Then re-run the two Blender tests.

## Fix after the checkpoint

- The applied override node names (`overridden_nodes(report)`) ride on `ComposedPackage.overridden` into
  `output_problems(..., overridden=)`, and `unchanged_node_problems` skips them. Only graphics nodes can be applied
  (physics and dummies are refused earlier), so other changed nodes and every physics mesh stay checked.
  Host test: `test_an_overridden_node_may_differ_but_another_may_not`. Decision: exempt only the overridden nodes
  (not the whole file). The two Blender tests need CI to confirm.
