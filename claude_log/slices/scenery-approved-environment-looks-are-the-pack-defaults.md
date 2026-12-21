# Scenery: approved environment looks are the pack defaults (TP-FR-41)

**Done when:** A plain export of an Arid, Temperate, Forest or Tropical track with default settings carries every look Matt approved in his environment saves (desert_v019, temperate_v021, forest_v015, tropical_v016), with no per-track look keys.

**Status:** merged (PR: this one; fill the number in at merge)

## What exists now

- Every approved look is a scatter pack default (`scatter.biomeLook` in `pack.json`, parts `grass`, `lawn`, `ground`, `post`, `fog`, `water`, `foliage`). The track's own `look.*` and `groundLook` keys win key by key.
- `tier2_scatter_temperate`: the full temperate_v021 sky, grade and exposure, the lawn colour map and the grass wind look. Saturation stays 1.15 and the ground tint stays the pack's (Matt, 21 Dec).
- `tier2_scatter_forest` and `tier2_scatter_tropical`: look-only packs (`extends` the temperate pack: its assets, rules and licence), with the forest_v015 and tropical_v016 looks. The forest and woodland tags moved from Temperate to Forest. The biome picker lists both (`BIOME_NAMES`).
- Tropical's `water` part styles a track's own water and never adds any (it has no level); `foliage` reaches `lighting.foliage`.
- Code: `stb_plus/scatter/biome_look.py`, `scatter/pack.py` (`_extended`), `core/packs.py` (`_look_only_problems`), `stbg/ground_look.py` (`parse_look` defaults), `stbg/handoff.py` (`_apply_biome_look`). Approved-values list: `looks/approved-looks-to-fold.md` in the project files.
- Arid kept the pack's beige rocks over the save's red-brown (Matt, 21 Dec).

## Follow-ups

- `look.foliage` in a track save is still not exported by `lap.lighting`; only the pack's foliage reaches the manifest.
- A supervised look at plain Forest and Tropical exports in the viewer.
