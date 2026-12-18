# Road surface: lines and wear as a baked layered material

**Done when:** the road's wear, rubber and painted lines are layers of one Blender material (masks plus a recipe), baked to the stock road shader's slots with the relief baked to its normal map; the rubber follows the scene's racingLine g and speed, else the AI line, else the road's curvature; the lines stay in the road's one draw call; checked on Cholla and Larkspur in CI

**Tickets:** T-119, T-125.

**Stack:** PR 1 (masks, recipe and the load fallbacks), PR 2 (the layered Blender material, after PR 1 merges: one branch), PR 3 (the scene's racing line and the rubber check on the real wear maps).

## What changed

- PR 1 (core, no bpy): the wear is twelve layer fields in three channel-packed RGBA masks (`stb_plus.surface`), and `stb_plus.surface.compose` composes them by a `LayerRecipe` into the same three wear maps as before (colour with the paint alpha, relief normal, specular maps). `road_wear` now fills the masks strip by strip and composes; `WearMaps.layers` keeps the masks for the Blender material. The normal is central differences one texel either side over the whole image (edges held), which the node graph can match.
- Loads (FR-35, FR-40): racingLine, else the AI line, else the road's curvature (`build/wear_curvature.py`: a line down the middle with a grip-limited speed profile). Where the racingLine has positions they place the line across the road.

## Status

## Next
