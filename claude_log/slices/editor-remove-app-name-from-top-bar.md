# Editor: remove app name from top bar (T-222)

**Done when:** The top bar no longer shows the app name; the window title still does.

**Status:** merged (PR #312); goldens refreshed in the wrap-up PR

## What exists now

The top bar (`godot/ui/shell/menu_bar.gd`) no longer has an app name label; it holds the menus, the file status and the Search button. The app name appears only in the window title (`application/config/name`). `godot/tests/unit/test_menu_bar.gd` checks the bar has no label with the app name. Nothing is saved or exported.

## Follow-ups

- None.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
