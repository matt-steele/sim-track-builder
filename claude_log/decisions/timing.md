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
