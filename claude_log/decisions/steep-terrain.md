# Terrain on steep roads (T-110)

Reversible choices for Matt's review. Own file so parallel threads don't conflict.

Done when: the 3D preview's ground meets the road edge on a steep climb with no gap, and a steep circuit exports and passes `stb-validate` in CI.

## What was wrong (2026-12-15)

- Matt's note: with extreme elevation changes, terrain separates from the track and leaves a gap.
- **Found in the 3D preview's ground** (`terrain::conform_to_road`), not the export. A node under the road is covered by two neighbouring road segments near their joint. The tie-break written for bridges ("where both cover the node, the lower road wins") picked the lower neighbour, so the ground sat below the road by up to the rise between two samples: about 1 m on a 45% grade with 5 m samples (measured at the road edge). Flat roads never showed it.
- **The export was not at fault.** Its land shares the road's own edge vertices; a 40 m climb with ~40% grades exported with no `ground-gaps` errors before and after this change. If a gap still shows in an exported model (AC or Formula Libre), send the track and a screenshot: this fix would not touch it.

## Choices

- **Neighbouring segments are one road:** where two segments cover a node and are neighbours (same or adjacent index, including a closed loop's last and first), the nearer centre line wins. Non-neighbours still take the lower road (bridges unchanged). Alternative: compare heights with a clearance threshold (a steep road's own neighbours differ by metres, so a threshold is fragile). Reverse: `conform::closer`.
- **New fixture `steep-circuit.stbtrack`** (120 m straights, one point 40 m up, grades near 40%): `scripts/validate-exports.sh` exports and validates it; the golden test `a_steep_circuit_exports_with_its_ground_meeting_the_road` expects `ground-gaps` to pass and the road-shape grade warning (over 20%).
- **One PR, two commits** (this session may push only its own branch): commit 1 is the fix and its unit tests, commit 2 the fixture, CI export and these notes.

## Tried and dropped: slope-limited blend for the export land

"Clean tangent" could also mean the land should not fall away as a cliff beside a road far above the natural ground (today: its height over a 2 m shoulder plus 20 m blend, so a 40 m road drops at about 1:0.5). Widening the blend with the height difference (about 1.5 x drop / 0.6 slope, up to 100 m) was built and worked on one road, but on a circuit it made the land jump between two roads at different heights across the infield: the land takes the **nearest** seam's height, so where the blend reaches past the midline between two roads the height steps (`ground-gaps` found 52 steps of 5 to 13 cm and a 20 m wall of triangles). It needs a continuous way to combine several seams (for example a distance-weighted average of their offsets) rather than the nearest one, which also fixes smaller versions of the same step between close roads today. Left out; logged as a follow-up for Matt to prioritise.

## Follow-ups

- Land beside a road far above or below the natural ground is a steep embankment; make it gentler with a seam-combining blend (above). The same nearest-seam step exists today between roads closer than about 44 m at different heights.
- The preview's ground and the export's land are two builds of the same idea (a 4 m grid conformed to the road, and a triangulation sharing the road's vertices). Drawing the export's land in the preview would remove this class of mismatch.

## T-127: a gentle embankment from a continuous multi-seam blend (2026-12-15)

Done when: terrain beside a very high road (and between roads at different heights) meets the road with no gap and falls away gently with no height steps, in both the 3D preview and the export, and a steep circuit passes `stb-validate`.

- **One shared blend, `terrain::blend`:** both the export's land (`ground::land`) and the preview's heightfield (`terrain::conform`) now call `BlendAccumulator`, so they cannot drift apart. Each seam in reach pulls the ground by its offset (seam height minus natural ground), held through the shoulder then eased out. Alternative: keep the nearest seam only (the step the earlier attempt hit).
- **Seams combine by inverse-distance weighting.** Beside a seam the weighting is sharp (exponent 6), so the nearest seam dominates and the ground meets it cleanly; past the shoulder it eases (over 10 m) to exponent 1, which makes the ground between two parallel roads a straight line from one height to the other. A single exponent could not do both: a low one pulled a steep road's shoulder 10 cm off its own neighbouring segment, a high one dropped most of the height difference within a few metres at the midline. Reverse: `SHARP_EXPONENT`, `SMOOTH_EXPONENT`, `CROSSFADE_M` in `terrain/blend.rs`.
- **The blend widens with the height difference:** width = 1.5 x offset / slope, clamped between 20 m (the old blend) and 100 m, with a target grade of 0.6 (about 31 degrees, `DEFAULT_MAX_SLOPE`). A 40 m road beside flat ground now falls away over about 100 m instead of 20 m. Small offsets keep the old 20 m blend, so flat circuits are unchanged. Alternative: a fixed wider blend (flat circuits would lose their crisp edge).
- **On the road the preview is unchanged** (exact road height under the surface); beside it, the neighbouring segment's pull moves the ground by under 5 cm on a 45% grade (the T-110 test's tolerance is now 5 cm past the edge, 2 cm on the road).
- **Land reach grows to 102 m** (shoulder + widest blend); the preview's 200 m margin and the export's 100 m margin already cover it. The export's CI fixtures all still validate and export in the same time (about 14 s for the whole script, release).
- **Still open:** the preview and export remain two builds of the same idea (see follow-ups above).
- **Review follow-ups (same PR):** each road segment (preview) and seam segment (export) reaches only as far as its own height above the natural ground needs (22 m for a level road on flat land, up to 102 m for a 40 m one), so flat circuits cost what they did before: the preview conforms a 3 km oval in about 26 ms flat and about 200 ms when the whole road is 30 m up (release build). The widest blend is capped at 1 km (`MAX_BLEND_LIMIT_M`): `LandSpec::check` refuses more and the preview clamps it. The shoulder and blend defaults are shared constants between preview and export.
- **Crossings (known limit, no change; fixed by T-129):** a tall deck passing over a lower road pulls the lower road's nearby ground towards it (never above the deck, never below the road); far from the crossing it has no effect. Bridges need the 3D work the land design already defers; `ground_beside_an_overpass_stays_bounded_by_the_decks_height` pins the behaviour. Fixed by "Terrain: overpass fix" (`terrain/overpass.rs`): the deck now shapes no ground and the ground stays 3 m under it; the test is now `ground_round_an_overpass_follows_the_lower_road`.
