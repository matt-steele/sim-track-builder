# Scenery: arid trees follow the band's species mix (T-284)

**Done when:** an arid track follows the band's species mix

**Status:** in review (PR #578; changes the arid tree picture on purpose)

## What exists now

<A few lines a later thread needs: what the feature does, where the code lives
(modules, scripts, tests), and how it is saved or exported.>

## Follow-ups

- <Anything left open, or "None".>

## What changed

- `tier2_scatter_desert/pack.json`: the tree rule names a species per model (quiver trees: pine, searsia trees: broadleaf), so arid tree bands follow each band's density and species mix as the temperate pack does (T-89). A shrub-only band draws no trees. Requirements TP-FR-45 (editor builds geometry, Blender polishes), tree band requirements as T-284.
- `tests/test_scatter_pack.py`: the desert tree rule's species list.

## Follow-ups

- Queue for Matt's AC window: arid tree look at the default mix (density is clamped to the rule's 60/ha).
