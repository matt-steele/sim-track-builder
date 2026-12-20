# Export: Blender preview textures load as data

- **2026-12-20: Data samplers (txMask, txNormal, txNormalDetail, txMaps, txMapsDetail) load as Non-Color via a pure is_colour_sampler helper; the image cache is keyed by (name, colour).** Alternatives: flag per call site only. Why: testable without Blender, one list to extend, no shared-image clash.
