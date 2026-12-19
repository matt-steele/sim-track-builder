# Scenery: Decor card with categories and editable signs (T-267, T-268, T-269, T-270)

**Done when:** Every structure in an existing track opens as a Decor item, new items (structures, signs, marshal furniture, lights) can be placed, moved, edited and deleted in the Decor card, sign text is edited with a live preview, and the export contract lists every item in a decor array with the structure kinds unchanged.

**Status:** merged (this PR; slices 2 and 3 of the Decor design follow)

## What exists now

Design note: Decor dialog, placement moves into the editor (slice 1 of 3). Placement of
signs, marshal furniture and lights belongs to the editor; Blender only beautifies.

- **Model:** a decor item is the existing `Structure` (`crates/stb-core/src/scenery/structure.rs`),
  now with `origin` (hand or auto), `locked` and an optional sign `face`. `StructureKind` has 11
  kinds in `DecorCategory` groups (structures, signs, marshals, lighting; custom has no kinds yet).
  Small kinds' boxes are in `scenery/structure/parts/small.rs`.
- **Save:** items are written to the `decor` field; a file with only the old `structures` field is
  read as is and migrates when saved. New fields are left out of the save at their defaults.
- **Edits:** any hand edit makes an item `hand` (Auto-place, in slice 2, only regenerates unlocked
  `auto` items); locking does not change origin. Face typing is one merged undo step.
- **Sign lettering:** stroke digits ported from `blender_plus/.../glyphs.py` plus capitals and a few
  marks (`scenery/glyphs/`); the editor draws the preview from the same strokes (`ui/sign_preview.gd`).
  Rendering the face into a texture for export and removing Blender's own sign drawing is slice 2.
- **UI:** the Structures card became the Decor card (`ui/structure_panel.gd`, category and kind
  pickers) and the inspector gained lock, origin and the sign section (`ui/structure_inspector.gd`).
- **Contract:** `decor` array in schema 0.1.4 (optional; same entries as `structures` plus
  `category`, `origin`, `locked`, `face`). `structures` still lists the four structure kinds only.

## Follow-ups

- Slice 2: Auto-place rules in Rust, Blender cut-over, face textures in the export (Blender
  currently ignores `decor`; new kinds appear in the `.kn5` as plain `STRUCT_` boxes).
- Slice 3: custom FBX meshes and images (the Custom category is listed but empty).
- The keep-out of scatter around decor footprints (design choice 2) is slice 2 with Blender.
