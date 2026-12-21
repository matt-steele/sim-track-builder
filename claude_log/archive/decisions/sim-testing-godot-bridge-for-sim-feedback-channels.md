# Sim testing: Godot bridge for sim feedback channels

- **2026-12-21: Runtime add-on takes the feedback source as a duck-typed object; the extension is only needed where the bridge is. Alternatives: runtime calls StbgFeedback directly. Why: the runtime Godot has no stb extension, and a fake source keeps the add-on testable.
- **2026-12-21: Road layers are read from UV2 in the existing detail shader, strength 0 by default. Alternatives: new road shader; world-space lookup. Why: a track-space texture needs no s,t math in the shader and no picture changes until bound.
