# Terrain: ground colour and tarmac ground

**Done when:** Matt can pick a tarmac ground and a ground colour in the Terrain card, and both show in the 3D preview and the AC export (a tarmac land grips like the road).

**Status:** merged (PR #458)

## What exists now

- Tarmac is `GroundMaterial::Tarmac` (`texture/ground_material.rs`); its land exports as `Surface::Tarmac` (key `TARMAC`, road grip, counts for laps) via `SceneSpec.land_surface`.
- The ground colour is `groundColour` (`rrggbb`, saved only when picked), held with the material as a `GroundLook`; the detail is tinted to it (`GroundLook::detail`). The preview follows `TrackSession.ground_look()` (`material#rrggbb`).
- UI: `godot/ui/terrain_ground_material.gd` (picker applies on popup close, unchanged closes are ignored).

## Follow-ups

- The preview's flat colour tables (`export/preview.rs`, `render_scene.rs`) have no TARMAC entry, so it draws default grey there.
- Check in AC that a tarmac land drives with road grip (queued for the AC test window).

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
