# Export: pick the biome in the editor

- **2026-12-21: The biome is a saved track detail (empty is Auto, arid, temperate), carried in the intermediate's meta.details only when picked; the Blender stage turns it into the region choice when no explicit region is given.** Alternatives: rewrite the track's tags in the editor; a new top-level save field. Why: the stage already picks packs by rewriting tags, so one override point covers the .stbg, raw AC and Blender exports and Auto stays unchanged. A save naming Forest or Tropical opens, keeps the name, exports as Auto and shows a notice.
