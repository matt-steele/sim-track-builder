# Export: performance preset picker (TP-37, TP-38, TP-50, TP-122)

**Done when:** Export settings has a Low, Medium or High picker saved with the track, and the Blender Toolkit packet's save carries it

**Status:** in progress (PR 1 of the Export performance presets stack; Matt confirmed the design note on 19 Dec)

## What exists now

Export settings has a Performance group (`godot/ui/performance_panel.gd`) with a Low, Medium or High picker.
The names come from `stb-core::performance` (a test keeps them equal to `blender_plus/presets/presets.json`,
which stays the one place holding preset values). The choice is the track detail `performancePreset`
(`TrackDetails::preset_name`, empty means the default, High), so it is saved in the `.stbtrack` that the Blender
Toolkit packet already carries; the Blender stage reads it and passes it as `--preset`. Session functions:
`performance_presets`, `performance_preset`, `set_performance_preset` (one undo step).

## Follow-ups

- Slice 2: custom overrides (max triangles, draw calls, materials, scatter density, LOD scale) and a fixed full-grid car reserve per preset.
- Slice 3: auto-reduce when an export is over the cap. Slice 4: .stbg parity and re-measured budgets.
- Blender stage reading `performancePreset` from the packet's save (blender_plus side).
