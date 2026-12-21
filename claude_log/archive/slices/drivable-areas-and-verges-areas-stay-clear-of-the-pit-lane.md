# Drivable areas and verges: areas stay clear of the pit lane (T-212 T-213)

**Done when:** Cholla Ridge (photo removed), exported with its saved areas, with default areas, and with a verge band along the pit lane's ramps, passes stb-validate with no ground-gaps errors

**Status:** merged (PR #308)

## What exists now

- **The cause** (T-213 and the ramp case of T-212): areas are anchored to the main track only, so an area can lie over the pit lane. Over the lane its surface is at its own height, a few centimetres off the lane's (up to a metre on a ramp). The land's seams then crossed: the pit lane's edge was split at the point where an area's outer edge crosses it, and took the area's height, which left a sliver of land climbing 6 cm. Cholla Ridge's default gravel and asphalt cross the pit entry; a verge band does the same along the ramps.
- **The fix** is that the lane's ground belongs to the lane. `AreaOutline::cutout` (`ground/outline.rs`, layer `CUTOUT_LAYER`) makes a road's ring an outline that is triangulated with the areas but left out of the mesh (`footprint::classify`), so each area ends exactly on the lane's edge, on the lane's own vertices and heights, which stay fixed. `ground_mesh_around(outlines, roads)` (`ground/cluster.rs`) adds a cutout for each road an area's box reaches.
- **Rings and seams come from the land's own code**: `open_road_rings` and `open_road_seams` (`ground/land/sources/open.rs`) are the stretches of the lane on the ground (not on a deck), as `add_open_road` holds them. `Editor::with_ground` cuts the rings out; `with_land` calls `LandSources::add_areas_beside`, which does not add an area edge a second time where it runs along one of the lane's seams (`land/sources/along.rs`). The chord across a stretch's end at a deck is not a seam, so the area's edge there still is.
- **CI:** `cholla-pit-circuit.stbtrack` (Cholla Ridge with its photo removed; the aerial was the only thing taken out) is exported as saved and with default areas by `scripts/validate-exports.sh`, and `tests/golden_pit_areas.rs` does the same in `cargo test`, plus a verge band along the ramp (fails on main, passes now).

## Follow-ups

- **T-221, Gaps where a bridge deck ends** (not caused by areas): a land-only gap of up to 9 cm at the end of the pit bridge on flat natural ground (the Cholla save without its imported ground, no areas at all, shows it; with the import it is clean). A verge band reaching the deck's end shows it too, up to 1 m beside the land's drop at the end tie. Its cause is the land's tie at the deck end (`land/decks.rs`), so it needs its own slice.
- The cutout does not follow a pit lane's camber or flare any differently from the lane's own mesh: it is built from the same frames.
