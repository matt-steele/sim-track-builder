# Pit lane in 3D, road offset and markings decisions

Reversible choices made while building T-132, T-135 and T-136, for Matt's review. Own file so parallel threads don't conflict in `DECISIONS.md`.

**Done when:** the pit lane draws in the 3D preview; each pit entry and exit road has a draggable left/right offset where it joins the pit area; hot pit lane, secondary lane and pit box markings can be adjusted and export to AC; and the export passes `stb-validate`.

## T-132: the pit lane in the 3D preview (2026-12-15)

- **The cause:** the preview built only the main road, kerbs, walls, areas and land; the pit lane was only ever built by the export.
- **One builder for both:** the lane's road is made by `pit::pit_lane_scene`, which `pit_export` now calls and which `Editor::pit_scene` calls for the preview, on the same road heights, so preview and export cannot drift. The preview draws it with `road_arrays` (the main road's strip builder) in the road material, as the export gives `PIT` meshes the road material.
- **Raised 3 cm in the preview** (`PIT_PREVIEW_RAISE_M`) so it never z-fights the ground tiles. The export's own lift (2 cm) is unchanged. Alternative: match the export exactly and accept flicker.
- **A lane that does not build or cannot be exported is simply not drawn** (as walls and kerbs that no longer fit are), the map's warnings say why.
- **Not in 3D yet:** pit boxes and, from T-136, the markings. Boxes are positions, not geometry, in the export too.

## T-135: where the entry and exit roads meet the pit area (2026-12-15)

- **New field `areaOffsetM` per merge, metres, default 0, -50 to 50** (positive left of the driving direction; the serde default, so old files are unchanged). The road meets the pit area that far off the area's centre line.
- **Edge alignment:** with a road narrower than the area, an offset of `±(area half width - road half width)` lines the road's edge up with that edge of the area. The road's width and centre ease together over `areaTaperM`, so that edge stays on the area's edge while the other side widens. Alternative: a one-click "align left/right" button; the slider and handle can reach it, and the numbers differ per width, so a button can come later.
- **How it is built:** the blend's end pose at the area is moved sideways by the offset (`ends.rs`, so the blend point handles follow), and over the width-easing stretch the road slides back to the centre (an entry) or out from it (an exit) by the same smootherstep as the width (`settled_into_area`). Zero offset builds exactly as before (tested).
- **Draggable on the map:** a pink dot per end (`entry_area`, `exit_area`), set 8 m back along the road from the area so it never sits under the body's start handle. Dragging it across the road sets the offset (held to its range). Selecting it shows that end's inspector, which also has the slider. The body's start handle is unchanged and still sits on the area's centre.
- **Limit:** the edge lies on the area's edge exactly at the area; just before it, the blend's own S-curve still bends, so over the taper the edge is within a few decimetres of it (tested to 0.3 m on the default geometry). A longer, straighter approach (blend points) makes it exact.

## T-136: lane and box markings (2026-12-15)

- **What is painted:** a **yellow line where the hot pit lane ends** (the fast lane next to the track), a **white line where the secondary lane ends** (the working lane beside it), and a **white outline round each pit box**. The hot lane is measured from the lane's edge on the track side (opposite the garages, `boxes.side`); the secondary lane follows it. Lines run along the body only, not the entry and exit roads. Alternative: paint the lines the whole length; the roads taper and flare, so a fixed offset would wander.
- **New `markings` settings on the pit lane** (saved as `markings`, all in metres): `lineWidthM` (0.15 default, 0 to 0.5), `hotLaneM` (4), `secondaryLaneM` (3), `boxLengthM` (6) and `boxWidthM` (3.5). **A zero turns that marking off, and a line width of zero turns all of them off.** There is no separate on/off switch: the field table has no toggle control, and a zero is easy to read on the slider labels. A new pit lane starts painted; **files saved before markings existed have none** (serde default), so they export as before.
- **Export:** thin quads on the lane's surface, 1.5 cm above it, made by `pit::pit_paint` on the exported lane (so crowned lanes carry their paint), written as **visual-only meshes named `MARKS<n>`**: no physics id, no surface key, so AC draws them but neither collides with nor grips differently on them, and they add nothing to `surfaces.ini`. One solid-colour 16 px DDS and material per colour used (`paint_yellow`, `paint_white`), appended after the scene's own, the way walls are. Alternative: paint as a texture on the lane (needs lane UVs along a variable-width lane and a texture per pit lane) or as alpha decals.
- **Not verified in AC yet.** The meshes follow the `AC1_FORMAT_NOTES` rule that physics id 0 or none is visual, and `stb-validate` passes with and without paint. A supervised look in AC (paint visible, no z-fighting at distance, no effect on grip) is for Matt's test window.
- **3D preview draws the same quads**, in the same paint colours (`paint_yellow`, `paint_white` parts), lifted with the lane.
- **Colours are fixed** (yellow for the hot lane line, white for the rest); picking colours can come later.
- **The lane card has grown to 17 rows;** the five markings sit at its end. A card of its own for them is a UI follow-up.
- **Box outlines are centred on the car's spot** (half the lane's half width toward the garages), so with a wide lane and the default 3.5 m box the outline is a car-sized rectangle straight along the lane. They follow the lane's surface at each corner, so on a tight body curve the rectangle is straight between its corners.
