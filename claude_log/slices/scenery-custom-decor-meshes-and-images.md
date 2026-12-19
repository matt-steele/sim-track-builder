# Scenery: Custom decor meshes and images (T-275 T-276 T-277)

**Done when:** A person can load an FBX in the Decor card, place, move and scale it like any item, and it is saved in the track and exported as a graphics-only node; a hoarding or banner can show their own PNG; Blender passes both through untouched.

**Status:** in review (one PR, a commit for each of T-275, T-276 and T-277)

## What exists now

Slice 3 of the Decor design: the person's own FBX meshes and sign pictures.

- **Loading (T-275):** `crates/stb-core/src/scenery/custom/`. `MeshLoader` is the interface a file
  format implements (`loader.rs`, `loader_for(file_name)`); `FbxLoader` (`fbx.rs`, on the `ufbx` crate)
  returns a `CustomMesh` in metres, right-handed, +Y up, with one part per material, merged vertices,
  textures embedded in the file or found beside it kept as PNG, and an `ImportReport` of warnings
  (units that look wrong, textures not found). Limits: 200000 triangles, 64 MiB file, 8 images.
  Decision: `claude_log/decisions/scenery-fbx-parser-is-ufbx.md`.
- **In the track (T-276):** `StructureKind::Custom` (category Custom) with `Structure.asset`; meshes are
  `CustomAsset`s in the document (`editor/custom_assets.rs`, save field `customAssets`, packed in
  `custom/pack.rs`, only those in use, 32 at most). `custom/place.rs` fits a mesh to an item's size,
  turn and base; the export (`scene/custom.rs`) and the 3D preview (`terrain_session/walls.rs`) both use it.
  Export: `STRUCT_custom_<id>_<n>` nodes, graphics only, one material and texture per mesh material.
  Contract: decor entries gain `asset {id,name}`; schema 0.1.4 amended, pin updated.
- **Decor card:** the Custom category has a Load model button (`godot/ui/custom_mesh_picker.gd`, bridge
  `custom_api.rs`, `session/custom.rs`), shows what the file holds, and places the loaded model or another
  copy of one the track holds. The inspector hides kind and collision for a custom item.
- **Sign pictures (T-277):** `SignFace.image` names a `DecorImage` (`custom/decor_image.rs`, save field
  `decorImages`, `editor/decor_images.rs`, 16 at most, PNG or JPEG kept as PNG). A hoarding or banner
  with a picture exports one `sign_panel` mesh (`structure/panel.rs`) textured with it; the lettering is
  kept for when the picture is taken off. Contract: `face.image {id,name}`. The inspector has Use a
  picture and Use lettering buttons (`session/sign_image.rs`).
- **Blender:** untouched. The meshes and pictures are already in the kn5; the schema text says Blender
  keeps them as supplied. Decisions: `claude_log/decisions/scenery-*.md` dated 2026-12-19.

## Follow-ups

- The 3D preview draws custom meshes untextured (shape only); textured preview needs per-item materials.
- Mesh collision (convex splitting) if the person wants cars to hit a custom item.
- More loaders (OBJ, glTF) are one file each behind `MeshLoader`.
- Blender: read `asset` and `face.image` to weather these items (T-273 and STBG-4 own that code).
- Run Auto-place with custom items present: it only touches `auto` items, so they are left alone.
- Track file size: the 64 MiB cap is on the source FBX, not what is stored. A stored mesh is at most 200 000 triangles, about 20 MB of packed vertices (about 27 MB in base64), so 32 assets could reach roughly 0.9 GB in theory; a real prop is well under 1 MB. Follow-up if it matters: a total cap on `customAssets` (for example 256 MB).
