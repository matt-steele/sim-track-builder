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
