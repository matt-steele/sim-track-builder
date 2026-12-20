# Export: per-material foliage overrides

- **2026-12-20: lighting.foliage.materials maps a manifest material id to leaf-card settings (albedo_tint, translucency, leaf_gain, leaf_greening) that win over the block's own values for that material.** Alternatives: one global gain; per-material params written by the Blender stage from the pack. Why: grass blades and trees need different gains, and a preset can then match the driver-view shots with data only.
