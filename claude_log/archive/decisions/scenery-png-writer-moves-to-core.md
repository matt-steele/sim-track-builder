# Scenery: png writer moves to core

- **2026-12-19: encode_png moved from visual to core and learned 8-bit grey.** Alternatives: import visual from scatter (import cycle through build); a second writer. Why: scatter's handoff needs PNGs and visual imports build, which imports scatter; grass density and height maps are single channel.
