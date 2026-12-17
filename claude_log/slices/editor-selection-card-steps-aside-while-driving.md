# Editor: selection card steps aside while driving (T-259)

**Done when:** starting the driver's-eye view hides the Selection card, and ending it brings it back

**Status:** in progress

## What exists now

`FloatingInspector.set_suppressed` holds the card back without losing the selection; `main.gd`
connects the 3D preview's `drive_changed` signal to it, so the card no longer covers the road and the
drive hint line while driving.

## Follow-ups

None.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
