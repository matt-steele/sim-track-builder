# Editor: dialogs fit the window and short pit warning (T-260, T-261)

**Done when:** The Export settings dialog shows Done at 1280x720, and a pit lane on a 48 m straight shows a warning

**Status:** in review (one PR)

## What exists now

- T-260: `GlobalDialog.fit_size` (`godot/ui/shell/global_dialog.gd`) shrinks any global dialog to the window less margins and a title bar allowance when it opens, so the Export settings dialog (440 x 720) keeps Done on screen at 1280 x 720; its existing scroll container takes the rest.
- T-261: `PitWarning::ShortStraight` (`crates/stb-core/src/pit/short_straight.rs`) is added by `Editor::pit_shape` when the built lane is over 1.25 times the straight round its element (`SHORT_STRAIGHT_RATIO`). It shows in the Pit lane card's warnings. The lane is not clamped.

## Follow-ups

- Not checked on screen under xvfb (unit tests only). The default 48 m preset reads 69 m lane on 48 m straight.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
