# T-054 spike: Gizmo3D and Terrain3D (2026-12-15)

**Question:** should the elevation and depth mode use the Gizmo3D addon for 3D handles and the Terrain3D addon for terrain, or our own code?

**Answer:** use our own code for both. Both addons are MIT and both run on Godot 4.7.2, so the license and engine version aren't the problem. The problem is that neither fits a tool where the Rust core is the source of truth and the viewport has to show what gets exported. Our replacements are in PRs 1/3 and 2/3.

## How each was tried

Both were run in throwaway Godot 4.7.2 projects (Linux, headless, Compatibility renderer, the same as our app). Nothing from either addon is in the repo.

### Gizmo3D (chrisizeful/Gizmo3D, last commit 2026-09-10)

- **License:** MIT. Much of it is ported from Godot's own editor gizmo code, so Godot's MIT notice comes along too. Fine for a wide release, with both notices included.
- **Ran on 4.7.2:** yes, once the project had been imported. It relies on global `class_name` types (`SelectedItem`, `EditData`, `GizmoHelper`). Those need the editor's import step to build the class cache, and our project skips that step because `--import` aborts with our extension loaded (see `crates/README.md`).
- **Memory:** `SelectedItem` and `EditData` extend `Object`, not `RefCounted`, and are never freed. Every `select()` leaks an object, and so does each gizmo. The verbose exit report showed 5 leaked instances after a single select/deselect.
- **Fit:** it is a general move/rotate/scale gizmo for `Node3D` transforms. Elevation mode needs one-direction handles (height along Y, camber about the road's direction) that write numbers into the Rust model, not node transforms. We would have had to override its edit hooks and keep a shadow node for every handle.
- **Code standards:** the whole gizmo is one 1,632-line GDScript file with no tests. Our limits are 250 lines a file and 50 a function, with a test for every function. Vendoring it would have needed a standing exemption.

**Replacement:** `stb-core::handle` (ray, `AxisDrag`, `RingDrag` behind `DragConstraint`, sphere picking, snapping) and `godot/ui/preview3d/height_handle.gd`, which only draws. Together that's about 200 lines of Rust and 70 of GDScript, all tested.

### Terrain3D (TokisanGames/Terrain3D v1.1.0-stable, `compatibility_minimum = 4.5`)

- **License:** MIT. Fine for a wide release.
- **Ran on 4.7.2:** yes. The release zip couldn't be downloaded from the sandbox, so it was built from source (godot-cpp, scons, about 15 minutes on 4 cores). It loaded, imported a heightmap at runtime, `set_height` worked, and `bake_mesh` worked.
- **Size:** the Linux debug library alone is 18 MB. It would add a second native binary per platform next to our Rust extension, and its own docs say its macOS release binaries are unsigned and get quarantined.
- **Export mismatch:** it draws a clipmap with its own shader. `bake_mesh(0)` on a 512 × 512 m area gave one 263,169-vertex mesh, four times the kn5 limit of 65,535. The viewport would show a different surface from the one we write to the `.kn5` (VIZ-7 asks for the exact export meshes), and we would still need our own chunking.
- **Second source of truth:** heights would live in Terrain3D's region data as well as in whatever the core exports, and the two would need syncing on every edit. Its sculpting tools are editor plugins; at runtime it only offers an API, so we would build our own brushes either way.

**Replacement:** `stb-core::terrain`, which covers the heightfield, brushes, conform-to-road, raycast and kn5 tiles under the vertex limit, with `tiles_near` for incremental rebuilds. The Godot preview draws exactly those tiles.

## What the prototype shows

PR 2/3 adds a **3D preview** next to the map. The ground round the track comes from the Rust core and always meets the road. Click the ground to place a handle, and drag its knob to raise or lower the ground. Only the tiles a drag touches are rebuilt. Edits are non-destructive: the core keeps the sculpted "natural" ground and fits it to the current road every time, so moving the road never loses sculpting.

![3D preview](../../docs/images/t054-3d-preview.png)

_(From a local Linux run under Xvfb with the Compatibility renderer.)_

## Follow-ups this feeds

- **T-018 (3D view of the export meshes):** draw the export's real ribbon meshes (road, grass) instead of the preview's strip, and add the ground tiles to the export (MESH-4, T-028).
- **T-016 and T-017 (elevation, camber):** road samples get real heights and bank angles. Height handles use `AxisDrag` on element ends, and camber uses `RingDrag` about the road direction. The conform step already takes the road's height.
- **T-029 (fast rebuild):** `tiles_near` already limits rebuilds. Moving conform and meshing off the UI thread is next.
- Terrain edits need undo and saving in `.stbtrack` before the preview leaves spike status.
- **Revisit Terrain3D only if** we need terrain far larger or finer than a few km² at 1 m (clipmap LOD rendering). Even then it would be a display layer fed from the Rust heightfield through its image import, never the data store.
