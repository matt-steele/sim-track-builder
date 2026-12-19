# Export: Blender stage applies performance presets (TP-37, TP-38, TP-50, TP-122)

**Done when:** The Blender stage reads performancePreset from the packet's save and applies it, and the editor offers custom overrides with a fixed full-grid car reserve per preset

**Status:** in review (one PR)

## What exists now

The editor saves the preset (`performancePreset`) and up to five custom overrides (Max triangles, Max draw calls, Max
materials, Scatter density %, LOD scale %) as track details (`stb-core::performance`, `PerformanceOverrides`); the
Performance group of Export settings has a text box for each. The intermediate JSON carries both in `meta.details`
(`performancePreset`, `performanceOverrides`), so the Blender stage needs no new input.

The stage resolves its preset with `stb_plus.presets.resolve_preset` (`build.choices.preset_for`): an explicit
`--preset` or panel pick, else the saved name, else the default; the saved overrides apply either way
(`presets/overrides.py`). Each preset in `presets.json` has a `carReserve` (triangles, draw calls, materials) for a full
grid's cars; the budget check uses `Preset.track_budgets` (budget less reserve).

## Follow-ups

- Reserve values are planning values, not measured; re-measure with the budgets (NFR-8). No car scale (Matt's decision).
- Slice 3: auto-reduce when an export is over the cap. Slice 4: .stbg parity (`--stbg` path takes the same preset).
