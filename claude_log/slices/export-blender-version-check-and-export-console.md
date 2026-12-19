# Export: Blender version check and export console (TP-143, TP-146)

**Done when:** A polished export on the wrong Blender series is refused with a clear message, and every failure and Blender's live log are readable in an Export console that stays open

**Status:** merged (PR #480)

## What exists now

- `blender_plus/src/stb_plus/panel/blender_version.py` (+ `blender/runtime.py`): the build refuses a Blender that is not 5.2.x with a clear message (Matt's 5.0 failed deep in the kerbs step with `NodesModifier ... no attribute 'properties'`).
- `--log FILE` on `build_blend.py` (`panel/log_tee.py`) writes everything the build prints, timed; the editor follows it from `<packet folder>/blender-log.txt`.
- A build whose checks fail now says which (`panel/report_summary.py`: road fit, checks, package) and names the report file, instead of "see the report".
- File > Export console (`polish_console.gd`, `polish_console_log.gd`): live log with Copy, Save and Clear. It opens when a polished export starts and when one fails or cannot run, so a failure outlasts the 6 s status card.

## Follow-ups

- Follow-up: a Preferences option for the console font size and a filter for errors only.
