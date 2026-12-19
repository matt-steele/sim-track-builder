# Dev tooling: macOS builds in their own workflow

- **2026-12-19: macos.yml repeats the macOS test and Godot steps without the changes gate.** Alternatives: reusable workflow shared with rust.yml. Why: macOS runs only on main and by hand, where every area counts as changed, so the gate is dead weight; a shared workflow would couple the two again.
