# Pit lane: entry or exit crossing the track (T-086)

**Done when:** A pit lane whose exit joins the far side of the track climbs over it on a bridge at least 5 m clear, its export passes stb-validate with no errors (ground-gaps included), and the 3D preview draws the bridge

**Status:** merged (PRs #271, #272, #273)

## What exists now

- **Crossings in plan:** `stb-core::pit::find_crossings` (`pit/crossing.rs`) finds where a
  blend's centre passes over the road's centre line and the samples whose footprint (plus
  a 2 m shoulder) overlaps the road; the samples beside the road from each end stay at
  grade. `PitShape::crossings`; `PitWarning::NoRoomToCross` when the ramps do not fit.
- **Heights:** each merge has `clearanceM` (default 5.5 m, 5 to 20 m; "Height over the
  track (if it crosses)" in the merge inspector). `pit/export/lane/ramp.rs` raises the
  lane to a level deck that far over the highest road under it, with smoothstep ramps at
  10% steepest; on the bridge the lane sheds the road's shape (`lane::lifted`). The AI
  line follows the raised lane. A ramp never climbs over the merge's stretch beside the
  road or over the pit body, and a lane whose ramps lack room is refused at export
  (`PitExportError::NoRoomToCross`).
- **Land:** `PitScene::decks` flags deck frames (`pit/export/deck.rs`, the T-129 rule);
  `LandSources::add_open_road` (`ground/land/sources/open.rs`) splits the lane into
  stretches on the ground and decks the land passes under. Deck end ties are now cut into
  pieces a quarter of the land spacing long (`END_TIE_SHARE`, 1 m by default).
- **Export** no longer refuses a crossing lane. The 3D preview draws the raised lane, as
  it draws `Editor::pit_scene`.
- Regression: `crates/stb-validate/tests/fixtures/pit-crossing-circuit.stbtrack` (a
  600 m stadium, exit swung out and over the start straight) in `scripts/validate-exports.sh`
  with and without default areas, `golden_pit.rs` and `golden_overpass.rs`.

## Follow-ups

- Tunnels (T-192): a merge passing under the track (needs the main road as a deck over the pit
  lane in the land, and the preview's ground to see the pit lane).
- The 3D preview's ground does not form the ramps' embankments (its conform step sees only
  the main road), so ramps stand over flat ground there; the export has the embankments.
- A pit body that itself crosses a hairpin leg is not detected (only blends are
  searched), and near a hairpin the nearest-stretch test can see a crossing that is
  not there.
- Bridge parapets and abutments (T-189). Walls, kerbs and areas on or under the pit
  deck are not special-cased.
- A supervised AC drive over the pit bridge (T-191, queued for Matt's window).
