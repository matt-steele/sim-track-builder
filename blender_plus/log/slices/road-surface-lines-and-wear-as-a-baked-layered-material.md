# Road surface: lines and wear as a baked layered material

**Done when:** the road's wear, rubber and painted lines are layers of one Blender material (masks plus a recipe), baked to the stock road shader's slots with the relief baked to its normal map; the rubber follows the scene's racingLine g and speed, else the AI line, else the road's curvature; the lines stay in the road's one draw call; checked on Cholla and Larkspur in CI

**Tickets:** T-119, T-125.

**Stack:** PR 1 (masks, recipe and the load fallbacks, #147), PR 2 (the layered Blender material, the scene's racing line and the rubber check on the real wear maps; after PR 1 merges, on the same branch, #149; it also fixes Low losing painted lines), PR 3 (review follow-ups).

## What changed

- PR 1 (core, no bpy): the wear is twelve layer fields in three channel-packed RGBA masks (`stb_plus.surface`), and `stb_plus.surface.compose` composes them by a `LayerRecipe` into the same three wear maps as before (colour with the paint alpha, relief normal, specular maps). `road_wear` now fills the masks strip by strip and composes; `WearMaps.layers` keeps the masks for the Blender material. The normal is central differences one texel either side over the whole image (edges held), which the node graph can match.
- Loads (FR-35, FR-40): racingLine, else the AI line, else the road's curvature (`build/wear_curvature.py`: a line down the middle with a grip-limited speed profile). Where the racingLine has positions they place the line across the road.

- PR 2 (Blender): the road material is the layers: a masks group reads the three packed masks and asphalt, paint, maps, height and normal groups (`blender/road_groups.py`, contracts in `stb_plus.surface.groups`) compose them by the recipe; `bake_slots` bakes txDiffuse (with the paint alpha), txMaps and txNormal from that graph. The bake matches the numpy composition within one or two levels, so the scene and document builds ship the same package. Worn wear without masks is refused.
- The scene's racing line curve is the wear's truth (`blender/wear_inputs.py`, `source.racing_record`): moving it in Blender moves the rubber.
- The export's `wear` report says what drove the rubber and reads it back from the masks (`build/wear_check.py`). Cholla: 493 hard-corner rows, all with the rubber outside the line, corner peak 0.72 against cruising 0.55; Larkspur: 418 rows, all outside, 0.72 against 0.54.
- PR 3 (review follow-ups): a racing line curve without its speed and g attributes counts as none (the wear falls back to the AI line, and the report says so); a scaled curve has its spacing measured again.
- The painted lines are in the diffuse's alpha of the road's one material: no mesh or draw call for them (`test_build_export`).

## Status

PR 1 in review; PR 2 built and tested locally, opens when PR 1 merges.

## Next

- On Matt's PC (agreed in advance): look at the rubber and lines in AC1 on Cholla and Larkspur at speed and in the pit lane.
- The curvature fallback correlates 0.66 (Cholla) and 0.57 (Larkspur) with the measured cornering; a later slice could add braking points from the speed profile to the report.
