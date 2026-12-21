# Export: canary resolves its own tag

- **2026-12-19: The canary finds the newest Godot beta/rc itself instead of a pin.** Alternatives: a pin in pins.env bumped by hand. Why: a pin goes stale and needs a PR per beta; the release's own SHA512-SUMS.txt still verifies the download, and a canary with nothing newer than the pinned runtime does nothing.
