# Walls and barriers: polished barrier materials (T-291)

**Done when:** polished exports give the editor-built barriers proper materials (galvanised steel rails and posts, black urethane facing with steel bolts, rubber tyres, red and grey diffusion layers), shown by headless renders; the back tyre row shows from behind

**Status:** in review (one PR, commits: editor geometry, then the polish stage)

## What exists now

Editor -> Blender polish scene -> AC and .stbg (TP-FR-45). Blender adds and moves no barrier geometry.

- Editor (`crates/stb-core/src/wall/detail/`): a tyre wall's back row draws every tyre on its back side
  (`Exposure::Facing`), so from behind it is no longer tops only (about 150 more vertices a metre, inside the
  800 budget test). The grey crash layer is now a drawn slab (`blocks.rs` `slab`, `has_detail` includes
  `Crash`), so it can be polished; its box stays as hidden collision. Bolt heads have their own texture
  band (`BOLT_V`) so the polish can tell them from the sheet. `CrashAd` stays a box for now.
- Polish (`blender_plus/src/stb_plus/build/`): `stage_barriers.py` (order 15) runs `kn5_barriers.py` on every
  `WALLDETAIL*` mesh. `barrier_look.py` says what each editor wall material becomes: rails and posts
  `polish_steel` (edges pack steel and normal), tyre wall facing `polish_urethane_black`, bolts `polish_steel`,
  tyres `polish_tyres`, standoffs `polish_urethane_red`, crash `polish_urethane_grey`. A tyre wall mesh splits by
  texture band into one mesh per material (triangles only; vertices and positions are untouched). Steel and
  rubber get position-based UVs (metres, per the pack's `tile_m`) with new tangents. Urethane textures are small
  generated DDS files. The edges pack licence ships when anything was polished.
- Tests: `blender_plus/tests/test_kn5_barriers.py`; Rust tests beside `tyres.rs` and `blocks.rs`.
- Checked by headless EEVEE renders of an exported track with a tyre wall and a two-layer Metal barrier
  (project files `barrier-polish/`): road-side facing with bolts, three-quarter, from behind, layers, rails.

## Follow-ups

- Not run here: the Blender-dependent tests and an AC drive. Matt's AC test window should look at the materials
  (CSP alias `WALLDETAIL` -> WALL still applies).
- `CrashAd` (grey layer with the placeholder ad) and concrete stay boxes with the editor's textures.
- The `.blend` still draws `WALLDETAIL` meshes flat grey; only the kn5 gets the polished materials.
