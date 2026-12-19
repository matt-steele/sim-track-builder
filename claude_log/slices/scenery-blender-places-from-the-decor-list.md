# Scenery: Blender places from the Decor list (T-273)

**Done when:** Blender places every trackside prop from the contract's decor list with no placement rules of its own, the old placement code and its tests are gone, and signs stay as the editor drew them.

**Status:** in review (one PR, a commit for each step); write "merged (PR #N)" in this PR before it merges.

## What exists now

- `blender_plus/src/stb_plus/props/decor.py` turns each contract `decor` item whose kind has library art
  (grandstand, gantry, marshalPost, cone, lightPole) into a `PlacedProp`: yaw is minus `rotationDeg`, the
  model's plan box centre lands on the item centre, base on the item's `position` y. A grandstand is stretched to
  the item's width, height and depth; the gantry is built to the item's width; the rest keep the model's size.
- `build_props(document, s, edges, site)` (`props/run.py`) uses that list only. Each prop keeps the item's
  `meshes`; the export hides those drawn boxes (`package_compose.hidden_meshes`), as it does for trees.
- Kinds with no library art (building, wall, tyreStack, custom) and all signs (brakingBoard, hoarding, banner)
  stay as the editor drew them. Marshal spurs read the posts from the decor-placed props.
- Deleted: `props/{place,slots,track,config}.py`, `placement.json`, the fitting half of `fit.py`
  (`Footprint` stays), `board_problems`, `verge_site`/`Sites`, and their tests. Fixed values moved to
  `props/settings.py`. `props/decor_footprint.py` is the footprint sampler shared with the scatter keep-out.
- The output check now warns (not fails) for a prop low over a drivable surface: the editor owns placement.

## Follow-ups

- Sign drawing (`library/{glyphs,signs,hoardings}.py`, the `distance_board_*` and `hoarding` models, the
  catalogue's generated atlases) is now unused by placement but stays: the marshal post's number panel still
  draws from the same atlas code. Delete once the marshal post number comes from the editor too.
- Weathering of the editor's sign faces (`face`, `face.image`) is not built; they pass through untouched.
- Cholla Ridge comparison against the old Blender output needs a Blender run (not available here).
