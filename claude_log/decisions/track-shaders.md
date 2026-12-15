# Track shader decisions (T-057)

Reversible choices made while building our own track shaders and the AC mapping for Formula Libre (T-057, EXP-2, VIZ-7), for Matt's review. Mapping and maths: [`docs/shaders/AC_MAPPING.md`](../../docs/shaders/AC_MAPPING.md).

## T-057 1/3: the mapping (2026-12-15)

- **Two shader families, not one per AC shader.** Mugello uses 13 AC shaders; all but `ksMultilayer*` share the per-pixel lighting model and differ in which extra maps they bind, so one "lit" body with optional normal, maps and detail textures covers them, and `ksMultilayer*` gets its own (mask plus four tiled layers). Unknown AC shaders fall back to lit so a third-party track always draws. Alternative: a shader per AC name; more files to keep in step for little visible gain.
- **Alpha by file, not by uniform**: opaque, `_cutout` and `_blend` variants per family, chosen from the material's blend mode and alpha test flag (alpha to coverage draws as cutout). Why: Godot fixes the blend pipeline when a shader compiles. Each variant is a 5-line file that sets a define and includes the family body, so there is one copy of the maths.
- **The mapping lives in `stb-core::shading`**, not in GDScript, so the uniform names, defaults and shader paths come from one place (NFR-18) and Formula Libre's headless loader (Rust or not) can follow the same table. The preview asks for the exact material the export writes for each surface (`scene::surface_material`), so the two cannot drift.
- **Defaults for missing properties are Mugello's most common values** (ambient and diffuse 0.4, specular 0, exponent 10).
- **Properties and samplers we do not read are listed (`TrackShading::ignored`)** rather than dropped silently, so a viewer can report them. Not mapped yet: multilayer and `MultiMap_NMDetail` detail normal maps, `ksFlags` waving, `ksGrass` variation, `ksTree` wind, car-only `MultiMap` settings.

## T-057 2/3: the shaders (2026-12-15)

- **AC's lighting through Godot's hooks**: `ksAmbient` scales ambient light via `AO` (with `AO_LIGHT_AFFECT = 0`, so the sun is untouched), the sun's diffuse and Blinn-Phong specular are in `light()`, and fresnel feeds Godot's `SPECULAR` so the environment reflection is used. Why: it stays a normal spatial shader, so shadows, fog and Formula Libre's own lights keep working. Alternative: an unshaded shader doing all lighting itself; it would lose shadows.
- **`ksEmissive` is multiplied by the albedo**, as AC does for lit signs. **`txMaps` red scales the highlight and green its sharpness** (an approximation of `ksPerPixelMultiMap`; blue, reflection, is not used yet).
- **A track sky shader** (horizon to zenith gradient, darker ground below the horizon, a sun disc following the first directional light) is the environment shader for now; its colours are uniforms so they can follow a time of day later (ENV-4).
- **Preview textures are made in Rust and copied once** (`TrackShaders.texture_rgba`), at the export's default 512 px, with mip maps. Materials and textures are cached by part and texture name and shared by every preview (a static set: at most five textures, about 7 MB), so redrawing never rebuilds them.

## T-057 3/3: the preview (2026-12-15)

- **The 3D preview draws road, land and drivable areas with the track shaders** and the sky shader; handles and knobs keep their flat unshaded colours so they stand out. The sun is 1.6 times Godot's default and the ambient light a pale blue at 0.9, so the exported `ksDiffuse 0.6` road reads at about the brightness it has in AC. Tune in `preview_view.gd`'s constants.
- **The visual check's track renders stay flat-coloured** (`render_scene.rs`), as T-060 chose for stable goldens; a new editor shot, `ui_preview_3d`, covers the shaded preview instead.
- **Seen in the new shot**: the land's grass repeats visibly every 8 m from a distance. That is the export's own procedural texture and tiling, so it belongs to the texture library work (T-027, MESH-3), not here.
