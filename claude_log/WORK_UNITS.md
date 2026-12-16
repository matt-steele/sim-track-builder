# Work units: how the work is named

One hierarchy, used with the same words in the tracker, this log, thread titles and PR
titles. A person should be able to read any of them without a legend.

| Level | What it is | Named like | Who it is for |
| --- | --- | --- | --- |
| **Milestone** | A stage of the product plan. | `M5` plus its name in the tracker | Planning: what ships together. |
| **Feature** | A part of the product a user can point at. The list is fixed and short. | `Pit lane` | People: "how is the pit lane coming along?" |
| **Slice** | One agent-sized delivery inside a feature: one fresh thread, one "done when", a stack of two or three PRs. | `Pit lane: reverse direction` | Agents and reviewers: small enough to hold in context and to review. |
| **PR** | One reviewable step of a slice. | `Pit lane: reverse direction (2/3): turn the pit lane round` | The reviewer. |

**Tickets** (`T-123` rows in the tracker) are the individual asks: a requirement, a bug,
a note from testing. Every ticket has a milestone and a feature. A slice delivers one or
more tickets of one feature; a ticket not yet picked up has no slice.

## Rules

1. **A slice is named `<Feature>: <outcome>`**, the outcome in plain words a user would
   recognise, at most 60 characters in all. No letters or numbers as names ("Slice I").
   `scripts/slice.sh check "<name>"` validates it.
2. **The feature comes from [`features.txt`](features.txt).** If nothing fits, the work is
   probably `Editor` (the app shell) or `Dev tooling`; add a feature only for a new part of
   the product, and tell the tracker thread so the tracker's list matches.
3. **The same name everywhere**: the tracker's Slice column, the slice note
   (`scripts/slice.sh new` names the file), each PR title, and the thread, whose title says
   the outcome verb first and names the feature ("Reverse tracks with a pit lane").
4. **A slice stays inside one feature.** Work that spans two features is two slices, or
   belongs to the feature the user would name first.
5. **Order is not in the name.** The tracker's queue order says what is next.

## Tickets that are never picked up

Three tracker statuses mean a ticket is closed without work of its own. Never start a
slice for one, never add one to a slice, and never set one back to an open status:

| Status | Means | What to do instead |
| --- | --- | --- |
| `Duplicate` | The same ask as another ticket. | Work on the ticket named in the "Duplicate of / superseded by" column. |
| `Superseded` | A later ticket replaced it. | Work on the ticket named in that column. |
| `Dropped` | Matt decided not to do it. | Nothing. Only Matt reopens it. |

Before starting a slice, read each of its tickets' Status. If one has any of these, stop
and tell the coordinator: follow the pointer for the first two, and leave a dropped
ticket alone. Backlog picking skips them, whatever their queue order says.

## Features

| Feature | Covers |
| --- | --- |
| Track layout | Straights and corners, closing the loop, auto-close, direction, point-to-point. |
| Background photo | Tracing over a photo: placement, rotation, two-point scale. |
| Elevation and road profile | Heights, camber and banking, profile slices, the Elevation view. |
| Kerbs | Kerb stretches, shapes and auto kerbs. |
| Drivable areas and verges | Run-off, gravel, grass and sand areas, verge bands. |
| Walls and barriers | Walls, tyre walls, Armco, fences, boundary walls. |
| Start, grid and pit boxes | Start/finish line, grid slots, pit boxes. |
| Timing | Sector lines, timing and scoring lines, the Timing tool. |
| Pit lane | Pit lane, entry and exit roads, markings, pit AI line, crossovers. |
| Racing line and AI | The racing line editor, AI lines, grip and speed hints. |
| Terrain | Ground around the track, land terrain points, embankments, imported heights. |
| Road mesh and materials | Road, kerb and wall meshes, UVs, textures, track shaders. |
| 3D preview | The 3D view of the export: framing, relief, cameras. |
| Editor | The app shell: cards, inspector, tools, dock, dialogs, map camera, look. |
| Files and preferences | Saves, presets, preferences, restoring the last session. |
| Export | Writing the AC1 track folder, the validator, export settings and warnings. |
| Sim testing | Supervised drives in Assetto Corsa and Formula Libre, loader checks. |
| Scenery | Vegetation, trackside objects, lighting, imported models. |
| AI assistant | The optional LLM features planned for V2. |
| Dev tooling | CI, test harnesses, scripts, repository and process work. |

## Earlier slice names

Slices named before this scheme, and what they are called now. Old PR titles and log
entries keep the old labels; use this table to read them.

| Was | Now |
| --- | --- |
| Slice A | Editor: inspector and card layout |
| Slice B | Editor: safe tool switching and selection |
| Slice C | Track layout: editing basics |
| Slice D | Track layout: close loop and auto-close |
| Slice E | Editor: layers and visibility |
| Slice F | Export: details and warnings |
| Slice G | Elevation and road profile: view and editing |
| Slice H | 3D preview: framing and relief |
| Slice I | Pit lane: reverse direction |
| Slice J | Editor: small polish |
| Slice K | Editor: dialogs and position memory |
| Slice L | Editor: dock and view icons |
| Slice M | Editor: per-tool preferred view |
| Slice N | Dev tooling: test harness repair |
| Slice O | Track layout: remove the chicane element |
| Drivable areas slice | Drivable areas and verges: fixes from testing |
| Pit slice | Pit lane: preview meshes, offsets and markings |
| Timing slice | Timing: window, sectors and timing line |
| Workflow tooling | Dev tooling: scripted chores |

A ticket with a blank Slice in the tracker either was delivered before slices were used
or has not been picked up yet; its Status says which. It still has a feature.
