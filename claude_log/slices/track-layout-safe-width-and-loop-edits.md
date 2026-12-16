# Track layout: safe width and loop edits (T-146 T-148)

**Done when:** Changing all widths keeps every corner radius in metres and the layout in place, and a broken loop points to Auto-close.

**Status:** in review (one PR)

## What exists now

All widths (`Document::set_all_widths`) goes through `patch::set_width_keeping_radius`: a
corner's tightness is re-derived so its radius in metres is unchanged, and a straight with
no set length is pinned to the length its old width gave it. So the layout does not move
and a closed loop stays closed. A loop that no longer closes says Auto-close joins the
ends (`LayoutPanel.gap_text`). Close loop itself already fell back to Auto-close (T-101).

## Follow-ups

- A radius the new width cannot reach goes to the nearest reachable one; single-element width edits still scale that corner's radius.
