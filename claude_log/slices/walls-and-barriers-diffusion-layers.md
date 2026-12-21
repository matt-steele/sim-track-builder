# Walls and barriers: diffusion layers

**Done when:** A Metal barrier can have 1 to 3 energy diffusion layers (red standoffs, grey crash layers, optional generic ad surface) in the editor, 3D preview and export

**Status:** merged (PR to be numbered by the opening script; one PR)

## What exists now

- A road wall of kind `armco` (shown as "Metal barrier") has `layers` (0 to 3, `MAX_LAYERS`) and `ad`, saved only when set. `Wall::thickness_m()` adds 0.9 m a layer, so tree scatter, auto-place, the path and the fit follow.
- `wall::split_wall` (`wall/layers.rs`) cuts a layered wall into parts: rails at the back, then per layer a grey crash block (0.6 m) in front of red standoffs (0.3 m). `WallLook` (`wall/look.rs`) names every drawable look; a `WallKind` converts into one.
- Textures are in `texture/diffusion.rs` (red standoffs with alpha gaps, grey crash, crash with a placeholder striped ad on its sides). No real brands or text.
- The export (`scene/wall.rs`) and the 3D preview (`terrain_session/walls.rs`, `shading_view.rs`) draw the same parts, with one material per look.
- Editor: `Editor::set_wall_layers`, session `set_wall_layers`, inspector (`godot/ui/wall_inspector.gd`) layer picker and ad switch. Changing to another kind drops layers.

## Follow-ups

- Layers on walls drawn by map points (they are centred on their line, so they need a placement rule).
- The Blender packet does not carry layers (Blender draws no walls); add them if it ever does.
- Each layer adds two collision-and-draw meshes per wall; watch the track budget on long layered runs.
