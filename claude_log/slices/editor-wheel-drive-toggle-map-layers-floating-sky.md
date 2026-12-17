# Editor: wheel drive toggle, map layers, floating Sky

**Done when:** A steering-wheel toggle under the 3D icon starts and ends the driver's-eye view (Drive the line and Exit are gone, Esc still leaves), the Sky card is the app's draggable floating card, and the map layers live in a chip inside the 2D map instead of the icon column.

**Status:** merged (PR #402)

## What exists now

- **Drive toggle:** a steering-wheel button (`wheel` icon) sits in the view column right under
  the 3D icon (`ui/shell/view_column.gd`). Pressing it opens the 3D preview and starts the
  driver's-eye view; pressing it again, Esc, or leaving the preview ends it. The button follows
  the preview through `PreviewView.drive_changed`. The "Drive the line" button and the drive
  bar's Exit button are gone. A track with no racing line says so and leaves the button off.
- **Sky card:** `ui/preview3d/sky_panel.gd` now extends the app's floating card
  (`ui/shell/floating_card.gd`): same look as the tool card, drag by the header, double-click to
  put back, position remembered (`sky`), close button switches the Sky button off.
- **Map layers:** the Layers button left the icon column. A "Layers" chip
  (`ui/shell/map_layers_chip.gd`) sits in the bottom-left of the 2D map, shows only with the
  map, counts hidden layers in its label and opens the existing popover upward
  (`LayersPopover.open_above`). The View menu and palette entries are unchanged.

## Wrap-up

- Open the wrap-up docs PR (this note's status, claude_log) from a **fresh branch off `main`**. Never reset a branch and force-push: force-pushes are blocked and the slice cannot finish.
