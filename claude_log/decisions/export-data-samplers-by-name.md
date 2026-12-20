# Export: Data samplers by name

- **2026-12-20: Data samplers (txMask, txNormal, txNormalDetail, txMaps, txMapsDetail) load as Non-Color via a pure is_colour_sampler helper; everything else stays sRGB.** Alternatives: flag per call site only. Why: testable without Blender and one list to extend.
