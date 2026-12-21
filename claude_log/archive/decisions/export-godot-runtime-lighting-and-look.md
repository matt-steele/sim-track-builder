# Export: Godot runtime lighting and look

- **2026-12-19: Sun follows the equinox path, SDFGI only on Forward+, material-class shaders left for a follow-up.** Alternatives: add a date to the manifest; fail on Compatibility renderer; port the T-057 shaders now. Why: the format has no date field and a format change is out of scope here; SDFGI errors in Compatibility and headless CI; the class shaders are a large separate piece that needs its own visual check.
