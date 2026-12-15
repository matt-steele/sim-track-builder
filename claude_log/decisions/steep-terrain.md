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
