# Dev tooling: macOS pin is Apple silicon only

- **2026-12-19: The editor's macOS Godot pin is the 4.8 arm64 zip, so the editor release no longer runs on Intel Macs.** Alternatives: pin both arm64 and Intel zips and pick by architecture; stay on 4.7.2 for macOS. Why: 4.8 has no universal zip and the pin file holds one macOS zip, the runtime pin was already arm64, and Matt's Mac is Apple silicon. Revisit if an Intel tester appears.
