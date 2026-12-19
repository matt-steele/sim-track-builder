# Export: semantic tags on every exported object (STBG-5)

**Done when:** Every object in the Game collection carries semantic tags (role, physics surface id, static or dynamic, mass, LOD group), and the AC node name written to the kn5 is rebuilt from them, with unchanged exports byte-identical.

**Status:** in review (one PR)

## What exists now

- `blender_plus/src/stb_plus/scene/tags.py` (no Blender): `SemanticTags` (role, label, surface, physics_id, dynamic, mass, lod_group), `tags_from_node`, `ac_name`, `validate`, record converters.
- `blender/game.py` tags every Game object (`stb_tags` ID property); `blender/game_read.py` names each kn5 node with `ac_name(tags)`, so retagging renames the node. Names the tags cannot rebuild stay whole (visual label), so exports are byte-identical.
- LOD group is the mesh's `lod_in-lod_out` range; dynamic and mass are static and 0 until a writer sets them.
- Tests: `tests/test_scene_tags.py` (every fixture name round-trips), `tests/blender/test_game_tags.py`.

## Follow-ups

- STBG-6 (placement layer) and STBG-9 (.stbg writer) set dynamic and mass and read the tags; T-273 (Decor cut-over) tags its objects the same way.
