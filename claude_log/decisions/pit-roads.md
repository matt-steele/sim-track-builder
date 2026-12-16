# Pit entry and exit road decisions

Reversible choices made while building the pit entry/exit road slice (T-102, T-103), for Matt's review. Own file so parallel threads don't conflict in `DECISIONS.md`.

**Done when:** a pit entry and exit road keeps one static width from its flare until the pit area, tapers into the pit area over a length you set, can leave the track edge at an angle you set, and the export passes `stb-validate`.

## Static-width roads and a taper into the pit area (T-102, 2026-12-15)

- **The cause:** the road's width eased from the merge's width to the body's width over the whole blend, so a narrow entry (or a wide one) tapered evenly all the way. The width now holds at the merge's `widthM` and eases (the same smootherstep) only over `areaTaperM`, the stretch of the blend next to the pit area (the last part of an entry blend, the first part of an exit blend).
- **New field `areaTaperM` per merge, default 20 m, for old files too** (`DEFAULT_AREA_TAPER_M`, the serde default). An old file whose merge width equals its pit area's width (the default) looks identical; one with different widths now holds the road width longer, which is the asked-for default. Alternative: default to the whole blend (the old look), which would keep the complaint.
- **A taper longer than the blend covers the whole blend** (no clamp error), so the old uniform taper is one long slider setting away.
- **Minimum 1 m** (`AREA_TAPER_RANGE_M`), so the road's width never steps.
- **"Width at the merge" is relabelled "Road width (entry/exit road)"** since it now is the road's width, not just the width at one point. No save change.

## Path control: leave angle (T-103, 2026-12-15)

- **What was missing:** the road ran along the track edge for the taper, then took a fixed smooth S to the body; only added blend points could change it. Real pit entries cut away at an angle.
- **New field `leaveDeg` per merge, 0 to 30°, default 0** (so old files are unchanged): the blend's track-end direction is turned that many degrees from the track's heading, away from the track for an entry and back toward it for an exit (mirrored by the merge's side). The pose is changed in `ends.rs`, so the build, the blend point handles and the map all follow with no new code. A non-zero angle leaves a small corner at the taper's end (the road runs straight along the edge, then turns); that reads as the road cutting off the edge. Alternative: also shorten the taper automatically, which would hide the corner but change the meaning of the taper field.
- **Existing controls stay:** the merge handle slides along the track, `taperM` sets how long the road hugs the edge, blend points push the path sideways. The new field appears in the merge inspector from the field table with no Godot change.
- **Not done (could come later):** a draggable tension handle (how long the road holds the track's heading before turning) and a drag handle for the leave angle on the map.
- **New CI-style golden:** `narrow_entry_and_exit_roads_tapering_into_a_wide_pit_area_pass` exports 7 m roads tapering into a 14 m pit area, leaving at 12°, and passes `stb-validate`.

## Longer tapers (T-224, 2026-12-16)

- **Choice:** the three taper settings per merge (along the edge, flare, into the pit area) may be up to 2000 m (was 500) and their sliders reach 1000 m (was 200). Typed values still reach the data limit. Alternative: a blend tension handle; not done because the length limits were what stopped Matt, and tension changes the curve's meaning.
- **Land seams merge near-coincident vertices** (`planar_graph_with`) because long edge tapers crashed the land triangulation. Alternative: skip seams that fail; rejected since that would leave gaps silently.
- **Overshoot is not clamped:** an edge taper longer than the run to the pit body is accepted (the existing tight-blend warning applies). Alternative: clamp or reject; left for a follow-up.
- **Flare is no longer clamped to the taper (T-224):** it continues along the blend and is spent by the blend's far end (eased, so no step into the pit area). Alternative: widen the flare only inside the taper and lengthen the taper; rejected because the taper runs straight along the edge and the visible joint is the blend.
