# Sim testing: Godot bridge for sim feedback channels (STBG-26)

**Done when:** The Godot runtime reads the feedback channels through a type-converting bridge, and a test feeds values in and sees the renderer's textures and sway change (STBG-26)

**Status:** merged (PR for STBG-26; number added by the reviewer on merge)

## What exists now

- Engine-free: `crates/stb-stbg/src/feedback/session.rs` (`FeedbackSession`: rubber, wear and wind channels from plain numbers, `contact` by manifest class name, `texels`, `coverage`, `wind`); `ChannelSet::texels` and `FeedbackChannel::texels` give a layer as R8.
- Bridge: `crates/stb-godot/src/feedback_api.rs` (`StbgFeedback`, no instances of its own: `StbgFeedback.create(grid, closed, length_m, wind)` returns the object or null). Methods: `advance`, `contact`, `layer_texels`, `coverage`, `wind`, `rubber_id`, `wear_id`.
- Runtime add-on (extension-free, takes any source with those methods): `adapter/feedback_adapter.gd` (images, textures, shader parameters, wind sway), `features/feedback_feature.gd` (`bind_road`, `bind_wind`, `refresh`). `adapter/detail.gdshader` gained `rubber_map`, `wear_map` and their strengths (0 until bound, so no picture changes).
- Tests: `test_feedback_adapter.gd`, `test_feedback_feature.gd` (real bridge in, texture pixels and sway out). A headless run cannot read a texture back after an update, so the tests read the image the feature sent (`image_for`).

## Follow-ups

- The road mesh must carry track-space UV2 (u along the lap, v across the road) for the shader to read the layers; the loader does not write it yet.
- No frame is rendered under xvfb with rubber on the road yet; add one to the visual job once UV2 exists.
- Dust (class traits already computed) is not bridged.
