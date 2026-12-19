# Export: Blender version check and export console

- **2026-12-19: One PR for the version check, failure display and console: the failure display is the console opening on failure, so the parts share code.** Alternatives: two stacked PRs (Matt asked console separately). Why: faster to the reviewer while Matt is blocked; the version check is under 40 lines.
- **2026-12-19: Blender's output reaches the editor through a log file the build writes (--log, a tee of stdout and stderr with times).** Alternatives: process pipes. Why: same as the progress file, pipes block the editor.
