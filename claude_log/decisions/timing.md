# Sector timing lines (T-024)

Choices made on 2026-12-15 while building the slice (Timing 1/3 to 3/3), for Matt's review.

| Date | Choice | Alternatives | Why |
|---|---|---|---|
| 2026-12-15 | At most two sector lines. | Any number. | AC reads only `AC_TIME_1` and `AC_TIME_2` besides the start/finish gate (AC track guide, `AC1_FORMAT_NOTES.md`). |
| 2026-12-15 | Start/finish stays the existing start line; only the sector lines are new. | A separate start/finish timing line. | The start line already places the grid, pits and gate 0; a second control for the same place would drift apart. |
| 2026-12-15 | A track that never placed a line is timed automatically at a third and two thirds of the lap (`None`, no save field); once a line is placed the list is the user's, and an empty list means one sector. "Use automatic sectors" goes back. | Always store two lines; treat an empty list as automatic. | Every export before T-024 was timed at the thirds, so old files export byte-identically; and "no sector lines" is a real choice (short tracks, karting) that must survive a save. |
| 2026-12-15 | Lines are anchored by `Station` (element id and fraction), like kerbs and walls. | Plain lap distance. | They follow layout edits and reversal, and drop out with their element (undo brings them back). |
| 2026-12-15 | Export places each gate at the line's share of the exported lap, measured from the export's own start line. | Nearest frame to the line's plan position. | Kerbs use the same start-line lookup; the share matches the plan exactly on a flat road and to within centimetres on hills (the 3D lap is only slightly longer than the plan). |
| 2026-12-15 | Sectors shorter than 20 m (`MIN_GATE_GAP_M`, between lines or to the start line) fail the export with a clear message; the editor allows the lines anywhere. | Refuse the edit in the editor. | The editor does not know where an automatic start line will land until export, and a drag should never be blocked mid-way. |
| 2026-12-15 | Lines are numbered along the layout from its first element on the map and in the card. | Number from the export's start line. | The export start can move (automatic straightest stretch, T-023 is reworking it); AC numbers the gates from the start line itself regardless. |
| 2026-12-15 | Sector lines are edited in a Timing card with map handles and no inspector; no visual golden added. | An inspector card; a `ui_sectors` golden. | A line has no settings beyond its place. The grid and pit designer (T-023) is changing the start-line drawing in parallel, so a new golden would churn; a screenshot is in the project files (`timing/sector-lines-editor.png`). |

## Timing tool rework (T-137 to T-140), 2026-12-15

Slice "done when": the Timing tool opens with "Add automatic sectors" visible, edits the start/finish line and an optional separate timing line, counts sector distances from the timing line, and exports both lines correctly.

| Date | Choice | Alternatives | Why |
|---|---|---|---|
| 2026-12-15 | "Add automatic sectors" (T-137) turns the automatic thirds into two real, numbered lines (replacing any lines) and is always enabled while the tool is open. "Use automatic sectors" stays as the way back to the implicit thirds. | Show the thirds on the map without saving them; make the implicit state editable in place. | Automatic timing has no lines to grab, so the card gave nothing to see or move. Real lines can be dragged, and the implicit state keeps old files byte-identical. |
| 2026-12-15 | Sector lines are numbered and listed by distance from the timing line (the start/finish line unless a separate one exists), not from the layout's first element (T-138). Export counts them from there too. | Keep numbering from the layout start. | It is what AC does, and what a driver reads. Replaces the T-024 choice to number from the layout start. |
| 2026-12-15 | A separate timing and scoring line (T-140) is one optional `timingLine` Station (`editor::timing_line`). `None` (no field) means the start line is the timing line. The grid, pits and hotlap start stay with the start line; `AC_TIME_0` goes on the timing line. Sector gates are measured from it. | A second start-line object with its own grid; an offset in metres from the start line. | AC's `AC_TIME_0` is independent of `AC_START_0`. A Station follows layout edits and reversal like sector lines and kerbs; an offset would drift when the start line moves. |
| 2026-12-15 | Removing the timing line's element, or a bad or off-track `timingLine` in a file, quietly goes back to one start/finish line (a bad field is kept as an extra so it saves back as read). | Refuse the removal. | Matches how sector lines, kerbs and walls behave. |
| 2026-12-15 | Start/finish placement moved into the Timing card (T-139): "Place start/finish" then click a straight puts the start/finish there in one undo step (`Editor::place_start_at`); "Automatic start/finish" goes back. Dragging the checkered line on the map is unchanged. | Remove the drag. | Same state, new home, no loss of the drag. |
| 2026-12-15 | The "Start/finish here" checkbox is removed from the Elements inspector (Matt: start/finish editing lives in Timing); `ui_preset_selected` golden refreshed from CI. | Keep both. | One home for the control. |
| 2026-12-15 | The scene takes the timing line as a share of the lap (`SceneSpec::timing_start`, 0 = on the start line); the editor measures it between plan distances. | Metres. | Matches `sector_fractions`; stays right when a hilly 3D lap is longer than the plan. |
