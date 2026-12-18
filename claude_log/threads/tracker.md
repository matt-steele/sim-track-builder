# Tracker thread handoff

**Updated:** 2026-12-16 16:20 UTC
**Standing thread id:** the thread titled "Maintain requirements and tracker" (replaces "Create requirements doc and tracker")

## What this thread does

Keeps two Google files in step with Matt's decisions and with the dev threads' progress:

- **Requirements doc**: "Sim Track Builder: Requirements and Plan" (Google Doc, id kept in the project files).
- **Tracker**: "Sim Track Builder: Project Tracker" (Google Sheet, id kept in the project files).

Dev threads cannot reach either file. The coordinator and the dev threads relay row updates, new tickets and status changes to this thread. The original parent-project doc and sheet are never edited.

Tools: Google Docs `update_doc` (use `replaceAllText` with `matchCase` on unique strings), Google Sheets `get_values`, `update_values` and `update_spreadsheet`, Drive `read_file_content` (Doc reads are huge; save and parse with Python). Read the `google-workspace` skill before the first edit.

## Tracker layout (sheet "Tasks", sheetId 0)

Row number = ticket number + 1 (T-100 is row 101). **Always read the id column (A) before adding or editing a row.** Two earlier mistakes came from skipping this (an overwritten T-088, and a status written one row off).

| Col | Field |
| --- | --- |
| A | ID (T-nnn) |
| B | Milestone (M0 to M7, V2, Later) |
| C | Category (TRK, SURF, MESH, EXP, VIZ, ENV, SIM, Setup/Hosting) |
| D | Feature (dropdown of the 20 features) |
| E | Requirement IDs |
| F | Title |
| G | Description |
| H | Status: Backlog, Ready, In progress, In review, Blocked, Done, Duplicate, Superseded, Dropped |
| I | Owner |
| J | Links (PR numbers) |
| K | Question for Matt |
| L | Answer, and also the source note for a ticket |
| M | Last updated |
| N | Queue order (N-01 to N-19 overnight sprint; P1-nn for the P1 list; "done", "deferred", "dropped", "superseded" markers) |
| O | Priority (P1, P2, P3) |
| P | Slice, named "<Feature>: <outcome>" |
| Q | Duplicate of / superseded by, or the reason for a dropped ticket |

Next fresh id: **T-267** (the STB rows T-001 to T-266 are rows 2 to 267; rows 268 onward are the merged Track Polish and STBG rows, so to add a T ticket insert rows after the last T row, copy its format, and read column A first). STBG line: next is STBG-25.

To add a row: `copyPaste` an existing row (PASTE_NORMAL, columns 0 to 17) onto the new row so the formats and dropdowns carry over, then `update_values` on `A:Q`. Do the copy from the row **above** the new one, not from a row you are about to overwrite.

Other tabs:
- **Summary**: per-milestone counts (Backlog through Done), a Total row, a "Milestone name" column (J), "Open questions for Matt" (rows with a question and no answer), and an "Overnight sprint" note. Duplicate, Superseded and Dropped tickets are not counted in the milestone rows.
- **Slices**: the legend (four levels: Milestone > Feature > Slice > PR) and a table of Slice, Feature, Tickets and "Was" (the old letter or theme label).

## Conventions

- Names: "Formula Libre", never "AJ". The name "Racing Line Simulator" only appears for the repo's origin. Never ship Kunos or Mugello files.
- A slice is one small end-to-end feature, one fresh thread, a one-line "done when", shipped as a stack of 2 to 3 PRs. New ticket gets a Feature straight away and a Slice only when a slice picks it up.
- After every round of Matt's testing notes, update both the doc and the tracker (Matt's standing rule).
- Every function needs unit tests, and the maintainability standards (NFR-10, NFR-12, NFR-13, NFR-18 to NFR-20) apply.
- AC tests happen on Matt's own PC, supervised, at times agreed with him. They are queued as Sim testing tickets with no date.
- Model rule: avoid Fable; routine threads run on Sonnet 5.5, geometry-heavy slices on Opus.
- Email address of the user is private; do not put it in anything external.
- Mark a ticket In progress when the coordinator says a slice has started, In review when its PRs are open, Done when they merge. Put PR numbers in column J.
- Reply to the thread that asked with the ticket id (use `message_thread`) when it asked for one.

## Where things stand (2026-12-16, about 16:15 UTC)

**Overnight sprint queue (N-xx order).** Done: N-01 to N-09, N-10 (T-041), N-11 (T-147), N-12 (T-129), N-13 (T-086), N-14 (T-071), N-15.1 (T-042), N-17.1 (T-175, road wear). In progress: **N-15.2 T-058 (GeoTIFF)**, **N-16.1 T-043 (trees along the track)**, N-17 T-165 (multilayer textures; check its status). Still Backlog: N-16.2 to N-16.9 (T-167 to T-173, the rest of the Scenery slices, T-044 is N-16.5) and N-19 T-111 (test-run leaks). T-180 (terrain curves) is Done.

**Not in the sprint:** Later items T-046 to T-049 and T-080; T-005 and T-068 (deferred); V2 (T-092 to T-099); T-059 (glTF import, unassigned).

**Open tickets logged but not slotted into the queue** (all Backlog, no slice, for Matt to triage):
- Follow-ups from earlier slices: T-177 (3D preview ground meets wide kerbs), T-181 (retire old 3D-preview ground handle), T-182 (preview grades like the export), T-185 (show which road a dragged wall end follows), T-189 (bridge abutments and parapets), T-190 (texture slice 2 remainder), T-192 (pit lane tunnel).
- Aurelia showcase review: T-194 (P1, default drivable areas fail ground-gaps), T-195 (pit exit crossing warning), T-196 (3D preview title "Untitled"), T-197 (rendered preview.png), T-198 (Elevation labels cut off), T-199 (trace and fit start/grid vs pit lane).

**AC and Formula Libre PC test queue** (Matt's supervised window, no dates): T-037 (first export driven on Formula Libre), T-085 (cars use the pits), T-087 (hilly export), T-141 (reversed pit lane), T-166 (texture foundation plus road wear checklist), T-174 (trees and horizon ring), T-179 (reopened Laguna export), T-184 (boundary wall stops a car), T-186 (grid spanning a kink), T-188 (exported sun direction, north-up, lighting.ini and geotags), T-191 (pit bridge exit), T-193 (point-to-point track).

**Dropped or superseded:** T-040 and T-053 are Dropped. T-028 and T-142 are Superseded.

**Open questions for Matt:** none. (T-008 licence resolved: the project is proprietary, PR #196.)

## Things the next thread should know

- The requirements doc was brought up to date on 2026-12-16 (ENV-4 sky, SURF-6 pit crossing, TRK-12 point-to-point, TRK-14 trace, MESH-3 textures and road wear, ENV-2 scenery plan, ENV-1 procedural terrain). Next review: when T-043, T-058 and the rest of the scenery slices merge.
- Skills for slice picking and backlog picking live in the dev repo, not here. PR #203 teaches them to skip Duplicate, Superseded and Dropped. I could not verify the merge.
- `gh api` was refused in this thread. Use `mcp__hearthbot__list_prs` to check PR state.
- Two bad-row mistakes this thread, both fixed: a queue marker written one row off (T-128 versus T-129), and a copy that briefly overwrote T-174. Read column A before every write and read a sample back afterwards.
- The Slices tab keeps old labels in "Was" so old PR titles still read.

## Texture and sky queue (Matt, 2026-12-16)

- T-194 (ground from the outermost drivable surface, P1) is next. Then Q-01: T-200 CC0 texture library plus T-201 size budget (one slice), then Q-02: T-202 HDRI skies.
- T-203 (in-app satellite download) is Dropped: licensing.
- Q-03 (after T-175): T-204 to T-208, "Road mesh and materials: road wear from g-load" (spec in project files `road-wear-gload/ticket-spec.md`). Approved by Matt 2026-12-16.
- 2026-12-16 17:29 UTC: Matt approved all of DECISIONS.md, scenery/PROPOSAL.md and texture-quality/PROPOSAL.md (satellite download stays Dropped, T-203). Scenery stays in queue order N-16.x. Remaining texture slices: T-209 (Q-04), T-210 (Q-05), T-211 (Q-06).

## Queue added 2026-12-16 (evening)

- Ahead of Q-03: Q-00 T-212 and T-213 (pit-area ground gaps, P1, after T-194), Q-00b T-216 (arid ground textures), Q-00c T-217 (map edge standard), Q-00d T-218 (site-photo ground, with T-210; Google aerial is tracing only), Q-00e T-219 (track-edge blend), Q-00f T-220 (bridge or tunnel options).
- Filed from the Cholla Ridge approval build: T-212 to T-215; T-195 and T-196 got extra evidence. T-196's old column L note was lost and rewritten by inference.
- Matt approved all Cholla Ridge AC checks: T-037, T-085, T-087, T-141, T-166, T-174, T-184, T-188, T-191 are Done.

## Later on 2026-12-16

- **Reviewer thread id (current):** cmsg_012UuTZcWJZ8Ekj6SpU5ZueVL4mVYkrAAZtPyeGCt1SRcn. Send "CODE REVIEW AND MERGE" there.
- Queue markers in column N, in order: Q-00 (T-212, T-213), Q-00a (T-221), Q-00a2 (T-224), Q-00b (T-216), Q-00b2 (T-235), Q-00c (T-217), Q-00c2 (T-232 to T-234 kerbs), Q-00d (T-218, with T-210), Q-00e (T-219), Q-00f (T-220), Q-01 (T-200, T-201), Q-02 (T-202), Q-03 (T-204 to T-208), Q-03a (T-225), Q-03b (T-231), Q-04 to Q-06 (T-209, T-210, T-211), N-20 (T-226 umbrella; T-227 to T-230 are N-20.1 to N-20.4).
- T-222 (toolbar label) and T-223 (open-curve areas) were filed for dev threads and are In progress; set them Done when their PRs merge.
- Known unverified: T-196's old column L note was lost and rewritten by inference. T-228 records an assumption (level bench versus cross-slope) to settle with Matt at review.
- 2026-12-16 23:25 UTC: the sheet was synced to merged PRs (Done with PR numbers in column J). Sync again at the end of each batch. Open stacks at that point: kerbs T-232 to T-234, terrain fit T-227 to T-230, T-235, T-239; still Backlog: T-240, T-241, T-242, T-243.
- Remaining queue markers at 23:27 UTC: Q-00-next T-242 (smooth outlines), Q-00a1 T-240 and T-243 (pit taper ground gaps), Q-00b3 T-241 (photo colour detail), then the Q-01 and later items already listed above that are not Done. T-209 to T-211 (Q-04 to Q-06) and T-219, T-220 are still Backlog. T-236 is Dropped.
- Cycle: this thread reached about 45 tickets in one day. Ready to cycle once #357 merges; the next thread reads this note first.
- 2026-12-17: Dropped by Matt, with reasons in column Q: T-167 (tree sway, left to the Blender stage), T-168 (tree editing), T-092 to T-099 (the optional AI assistant, maybe covered by the Blender stage). T-244 (Export to Blender Toolkit) was filed and is in review. Next free id is T-245.
- 2026-12-17 cleanup: also Dropped T-005, T-027, T-044, T-046, T-059, T-169 to T-173, T-190, T-209 to T-211 (Blender stage or already covered). Terrain fit (T-226 to T-230), kerbs (T-232 to T-234), T-235, T-239, T-181, T-182 set Done with PR numbers. Still open and not stale-checked: T-055, T-056, T-061, T-065 (old In progress and In review rows; confirm with Matt or the reviewer).
- **Top priority for Dec 17 (Matt): installers for macOS, Windows and Linux so he can hand the tool to testers.** Filed T-245 (release workflow, version, tester README), T-246 (Windows), T-247 (macOS), T-248 (Linux), all P1, queue I-01 to I-04, slice "Dev tooling: tester installers". Start them before anything else in the queue. Signing needs Matt's accounts: ask first. A stress-test thread files findings on Dec 16 night; next free id is T-249 plus whatever it adds.

## Track Polish merge (2026-12-18, Matt)

The separate Track Polish requirements doc and tracker (Blender stage) were merged into the two files above. The originals are kept untouched.

- **Tracker**: 158 rows added to Tasks (rows 265 to 422). Track Polish tickets T-1 to T-137 became **TP-1 to TP-137**; the Godot-native backlog keeps **STBG-1 to STBG-21**. Milestone values are `TP-M1` to `TP-M6` and `STBG`; Category is `TP` or `STBG`; Feature and Slice carry the Track Polish slice name. Requirement IDs were prefixed `TP-FR-n` and `TP-NFR-n` (STBG-FR and STBG-NFR ids are unchanged). Status Queued became Backlog and Waiting became Blocked with a question. The old Effort, Next and Waiting-on values were folded into column L. The new block of rows is not covered by the Summary tab's milestone rows (A6 to I17); a second block at Summary rows 24 to 32 counts them.
- **Doc**: new section "Track Polish: Blender stage and Godot-native output" before "Project tracking and repo setup", with the purpose, milestones, TP-FR-1 to 40, TP-NFR-1 to 25, non-goals and open questions. Effort ratings per slice and the change log stay only in the original doc. STBG requirement ids are not copied (they live in the Godot-native strategy doc).
- From now on Track Polish dev threads cite `TP-` ids. New Track Polish tickets take the next free `T-nnn` of this tracker and cite `TP-FR`/`TP-NFR` ids.
- Not done: the Feature, Milestone and Category dropdowns on the new rows do not list the TP and STBG values, so the sheet may mark them as invalid; add them to the dropdown lists or relax the validation.
- 2026-12-18: Matt's decisions on TP-9, TP-11, TP-13, TP-22, TP-73 and STBG-3 are applied (see DECISIONS.md and the tracker). Track Polish (TP-n) and Godot-native (STBG-n) rows now live in the same Tasks sheet; STBG-3 item 2 stays open. Next fresh T id: T-264 (check column A, the sheet has grown past T-244).
