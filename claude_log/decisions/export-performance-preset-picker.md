# Export: performance preset picker

- **2026-12-19: Store the preset as the track detail performancePreset, not a new save field or a contract change.** Alternatives: new schema 0.1.5 meta field; new top-level save field. Why: the Blender Toolkit packet already carries the save, so no schema bump or Blender pin change; details already save, undo and refuse bad values.
