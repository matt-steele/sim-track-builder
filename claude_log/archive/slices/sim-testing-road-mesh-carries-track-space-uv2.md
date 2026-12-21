# Sim testing: road mesh carries track-space UV2 (STBG-27, STBG-28)

**Done when:** The loader writes track-space UV2 on the road mesh, and a rendered frame with rubber on the road is in the visual job and shows it (STBG-27). Dust is readable through the Godot bridge, with a test (STBG-28).

**Status:** in progress (one PR, one commit per ticket)

## What exists now

- UV2: `loader/track_space.gd` (engine-free: `prepare` indexes the racing line, `project` gives `s` and `t` for a point, `uv2_for` turns a mesh's vertices into texture coordinates over the road grid). `features/road_uv2.gd` picks the `road` role meshes and `adapter/engine_adapter.gd` (`surface_positions`, `set_surface_uv2`) rewrites the surface. `features/mesh_feature.gd` runs it while it places meshes; `track_builder.gd` passes it the prepared line. No manifest or stats change.
- Frame: `visual/rubber_shot.gd` builds a curved road strip, gives it UV2 with the same add-on code, lays rubber down two wheel paths with a real `StbgFeedback` and draws it, and draws the same road clean. `visual/visual_check.gd` (with `--ui`) checks both pictures against the base and fails if the two differ by less than 1% of the picture (`road_rubber` against `road_clean`). Needs the extension, so it is skipped without it.
- Layer strength: the feature already binds both layers at 1.0 (`ROAD_LAYER_STRENGTH`); the road shows them as soon as it has UV2.
- Dust (STBG-28): `FeedbackSession::dust(class, slip_m)` (class dust times the share of `DUST_FULL_SLIP_M`), bridged as `StbgFeedback.dust(surface_class, slip_m)`; 0 for an unknown class.

## Follow-ups

- Nothing in a live session binds the feedback feature to a loaded road yet; the sim (or the viewer) calls `bind_road` on the road material it gets from the loader.
- No particle effect reads `dust` yet.
- The visual pictures `road_clean` and `road_rubber` are new, so the PR ticks "Changes the picture".
