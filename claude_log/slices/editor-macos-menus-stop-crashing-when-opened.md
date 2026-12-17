# Editor: macOS menus stop crashing when opened

**Done when:** Opening and hovering the menu bar's menus and submenus on macOS no longer frees or replaces menu nodes, so the editor stops aborting in NSMenu populate.

**Status:** in progress (PR 1/1)

## What exists now

`godot/ui/shell/menu_bar.gd` builds each menu's items and submenu nodes once; `fill` (run on
`about_to_popup`) only updates enabled states and refills a submenu's items in place when they
changed. It never frees or replaces a node. Cause: `fill` used to `queue_free` every child and
`clear(true)` the popup on each open, so on macOS the native NSMenu, populating a linked submenu
as the mouse hovered, called into freed Godot menu nodes (null deref at 0x50, SIGABRT).
Regression tests: `test_menu_bar.gd`. Not reproduced on a Mac from the cloud; Matt to confirm.

## Follow-ups

- Matt to confirm on the Mac that hovering File > Export to and Open recent no longer crashes.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
