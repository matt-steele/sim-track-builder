<!-- Source of truth for requirement ids. Copied on 21 Dec 2026 from the Google requirements doc
     (same ids, same text); private links were removed. Work now lives in GitHub Issues, which cite these ids.
     Edit this file by PR from now on; the Google doc is no longer updated. -->

# **Sim Track Builder: Requirements and Plan**

Dec 14, 2026 · Matt · Living document

## **Overview and goals**

We are building a standalone desktop tool for Windows and Linux for authoring sim racing tracks. A track is laid out top-down from elements with real, physically accurate dimensions. That 2D layout becomes the base of a 3D track with elevation, camber and surface attributes, which is exported in the original Assetto Corsa track format (AC1) so it can be driven on Formula Libre, a custom simulator built on Godot that loads AC1 content, and later shared with the AC modding community. Everything from a blank track to a finished track folder happens inside this tool, with no other tools needed (Matt, Dec 14). Later, procedural tools in the app fill in the environment around the track (landscaping, scenery and sky), with an LLM entirely optional.

The codebase was spun off from Racing Line Simulator ([matt-steele/racing-line-simulator](https://github.com/matt-steele/racing-line-simulator), commit 5cffee8, Dec 14, 2026).

**Who it is for:** For now, the team building Formula Libre. Later, a wide-release toolkit for modders who want to build their own track ecosystems (Matt, Dec 14).

**Goals**

  - Build a track with real dimensions (lengths, widths, radii, degrees of turn) in minutes, on Windows or Linux.
  - Shape the 3D surface: elevation, crests and dips, camber and banking, and surface types such as asphalt, kerb, grass and gravel.
  - Export a track folder that loads and drives in Formula Libre and in Assetto Corsa with no hand editing and no other tools, ksEditor included: road, physics surfaces, start and pit positions, timing lines, AI line, map and UI files.
  - Show the 3D result before export, so what you see is what AC gets.
  - Fill in the environment with procedural tools that run offline in the app (terrain from public elevation data and reference images, a library of pre-generated trackside objects, generated tree cards), with an LLM assistant entirely optional, so a bare track becomes a believable place to drive.

**Non-goals for the first release**

  - Other sims' formats (Assetto Corsa Competizione, AC EVO, rFactor 2, iRacing, BeamNG). The exporter sits behind one interface so more can be added later.
  - Hand modelling of buildings or detailed props. The tool places objects from a library; it is not a general 3D modeller.
  - Car physics, racing line coaching or lap simulation – non necessary as it is handled in Vintage Soul platform
  - Accounts, cloud saves, multiplayer editing, or a hosted processing server: heavy work runs on the user's own machine.

## **Core workflow**

The product is a build, shape, preview, export, drive loop. It always starts in the top-down 2D schematic, which stays the home base: the user can return to it at any time, and every edit in any mode updates the rest of the pipeline live, through to the export result (VIZ-12, NFR-17). Each pass should be short enough that Matt can change a corner, export, and drive it on Formula Libre in a few minutes.

1.  **Lay out in 2D:** build the track from straights, corners and chicanes with real dimensions, optionally tracing over a photo or plan, and close it into a circuit.
2.  **Shape in 3D:** in the elevation view, the second mode, add height, crests, dips, camber and other depth attributes per element (VIZ-13), and set surface types for the road, kerbs, verges and run-off.
3.  **Add track-side features:** kerbs, walls and barriers, start grid, pit boxes, pit lane and timing lines.
4.  **Preview:** switch to a 3D view of the exact meshes that will be exported, with elevation exaggeration available for reading the shape.
5.  **Export:** write the AC track folder, or a zip of it, checked for the problems that stop a track loading.
6.  **Drive:** install it on Formula Libre or Assetto Corsa, drive it, and bring notes back into the editor.
7.  **Fill the environment (later):** generate topography from public elevation data and reference images, then tree cards, trackside objects from the library and lighting, with optional LLM suggestions.

## **Functional requirements**

Every requirement has an ID that tasks, tests and pull requests reference. Existing IDs (TRK, VIZ, PREF, NFR) keep their numbers, as the repository README does. New areas are SURF, MESH, EXP, AI and ENV. "Must" is required for the first release, "Should" is wanted but can slip, and "Could" is a stretch goal. Requirements marked **(carried)** are already built in the current code.

### **Track layout (TRK)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| TRK-1 | (carried) User builds a sequence of 2 or more elements from Straight, Corner and Chicane. | Must | Elements are added at either end or inserted between any two, removed, or changed in type; joins have continuous edges and heading. Each element remembers its last settings for every type it has been. |
| TRK-2 | (carried) Every element has a track width, with one-tap presets. | Must | Width is editable (for example 5 to 20 m) in the chosen units. Presets: FIA Grade 1 (auto, 12 m), Club road (auto, 10 m), CIK Grade 1 (kart, 8 m), Outdoor club (kart, 6.5 m), Indoor circuit (kart, 5 m), behind the gear on the map. |
| TRK-3 | (carried) Each element has a length; corners take theirs from Radius and Degrees. | Must | Straights and chicanes have a Length slider (straights down to 1 m); the drawn element matches the set length within 1%. |
| TRK-4 | (carried) Corners have direction, Radius, Degrees (0 to 270), Radius Change, Width Change and apex type. | Must | Each attribute visibly changes the geometry; a mirrored corner is an exact mirror; the tightest inside radius is 1 m unless the width prevents it. |
| TRK-5 | (carried) A chicane is two short corners in opposite directions with a Restriction slider from Open to Tight. | Must | Restriction is set by the sideways offset between the entry and exit sections (about 0.85, 1.5 and 2.3 track widths for open, medium and tight). |
| TRK-6 | (carried) Preset tracks load in one tap from ☰ \\\> Presets. | Should | At least 6 presets ship as .stbtrack files in presets/tracks; CI fails if any cannot be read. Seven ship today. |
| TRK-8 | (carried) A new element starts at the width where the previous element ends. | Must | Includes any narrowing or widening through a corner. |
| TRK-9 | (carried) Saves and files carry a format version and still load after the format changes. | Must | Upgrade steps fill new fields with neutral defaults; frozen fixtures of each version still open. Elevation, camber and surface data (TRK-10, TRK-11, SURF) arrive through this. |
| TRK-12 | (carried) A track whose ends meet within 1 m and 5° can be closed into a circuit. | Must | Close loop spreads the small gap evenly round the lap. Still to do: adjusting the final element automatically so any layout can be closed. A layout can instead be marked Point-to-point (T-071, Dec 16): it stays open and exports as an A-to-B track (AC\\_AB\\_START and AC\\_AB\\_FINISH gates, no lap gate, open AI line) that passes the validator; pit lanes and self-crossing roads are not yet supported on such tracks, and the AC drive is queued (T-193). |
| TRK-13 | (carried) A photo or plan can sit under the track for tracing. | Must | Move, turn and scale handles under one lock, independent of track rotation. Still to do: setting the scale by marking two points a known distance apart. |
| TRK-18 | (carried) The whole track has one rotation. | Must | A rotate handle turns the track about its centre without moving a background photo; saved and undoable. |
| TRK-19 | (carried) Tracks are exported to and imported from the app's own .stbtrack file. | Must | Plain JSON wrapping the versioned save, with embedded images. |
| TRK-10 | Elements can climb, fall, crest or dip. | Must | Each element has an elevation change (metres or gradient) and an optional crest, dip or compression with its own sharpness. Geometry fills slope and vertical curvature on every sample, and joins stay smooth in height as well as heading. Closing a loop (TRK-12) also matches height. Flat is the default, so existing tracks load unchanged. Design approved (Matt, Dec 15): elevation points on the track edges, edited in 3D, with a long-section strip; the elevation baseline is built first, then the road profile (see the elevation and road profile design, PR 49). Elevation is built (PRs 51, 53, 56 and 59): edge knobs set height or bank in the 3D preview, an arrow slides the point, the Elevation card holds the point controls and a long-section strip, points are saved as elevationPoints, and export follows the heights. A supervised AC drive of a hilly export is still to do. |
| TRK-11 | Each element has a camber profile. | Must | Constant (one slope across the width) or crowned (high in the centre), set in degrees or percent. Positive camber in a corner falls toward the inside; banking up to at least 30° for ovals. The profile can change from entry to exit and blends smoothly between elements. Design approved (Matt, Dec 15): road profile slices with crowned, flat and cambered presets and editable curves, built on top of the elevation baseline (PR 49). Export warnings: grade over 20%, cross-slope twist over 1%/m, crests under a 60 m vertical radius, and pit crossover clearance under 4.5 m. |
| TRK-14 | A track can be a free-form centreline instead of a list of elements. | Should | A smooth centreline with a width at each point, drawn or traced by the user or imported (TRK-15). Everything downstream works from samples (NFR-14), so meshes and export treat it like any other track. Built (T-147, Dec 16): clicking along the road on the background photo and pressing Fit builds a closed layout of straights and corners (corner radius up to 2,000 m) that stays within a few metres of the clicks. |
| TRK-15 | A real track can be imported from GPS data or a track outline. | Could | Imports a centreline from GPX or a data-logger CSV and fits it to a free-form track with editable width, without noise showing up as false corners. |

### **Surfaces and track-side features (SURF)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| SURF-1 | Kerbs can be placed on either edge of any stretch of track. | Must | Kerbs are set by start and end distance, side, width, height and profile (flat, sausage-free ridged, or raised). Default kerbs are placed at corner apexes and exits from the corner geometry, and the user can add, move or remove them. Kerbs are a separate physics surface on export (EXP-3). |
| SURF-2 | Each side of the track has verge and run-off zones with a surface type. | Must | Bands outward from the edge (for example 1 m grass verge, then 15 m gravel trap, then grass) can be set per element or per stretch, with types from a surface list: asphalt, concrete, kerb, grass, gravel, sand, dirt. Each type maps to an AC surface with friction and damping values (EXP-3). |
| SURF-3 | Walls, barriers and fences can line the track. | Must | Placed by stretch and side at a set distance from the edge, with a type (concrete wall, tyre wall, Armco, catch fence) and height. They are solid on export so cars cannot leave the venue. Walls export as 1WALL collision meshes along the track edges (AC track guide). A boundary wall is generated automatically just inside the map edge on all sides, so a driver can never leave the map (Matt, Dec 15; backlog, not started). |
| SURF-4 | The user designs the start grid and pit boxes. | Must | A robust system the user controls (Matt, Dec 14): grid slot count, rows, spacing, stagger, pole side and distance behind the start line; pit box count, spacing, size and side of the pit lane. Single slots and boxes can be added, moved or removed and are renumbered in order. Pit boxes sit along the pit lane (SURF-6) or, without one, beside the grid. The AC\\_START and AC\\_PIT dummies follow, and the pit count sets pitboxes in ui\\_track.json (EXP-5). A new track starts from an editable preset rather than a fixed count. On a short start straight, export fits as many grid slots and pit boxes as the straightest stretch holds, shrinking them together from the default 12 (which needs 172 m, with slots staggered 4 m apart), instead of failing, and says what the full grid needs; it fails only below 40 m, and says so (PR 38, from Matt's testing, Dec 15). The user picks the start/finish straight with a "Start/finish here" switch. The start/finish line is drawn as a small black and white checkered line, draggable along that straight; grid boxes are drawn like a real grid (white front bar, legs running back, yellow position lines); and a badge on the map shows how many grid spots and pit boxes fit (PRs 40 and 45, Matt, Dec 15). Still to come: pit boxes alongside the grid so more fit on short straights. |
| SURF-5 | Start/finish and sector timing lines are placed on the track. | Must | The start/finish line comes from the start line already drawn (VIZ-1); the user can add sector lines. Priority 1 (Matt, Dec 15): the "Add automatic sectors" control is visible as soon as the Timing window opens; sector distances are measured from the start/finish line; and start/finish line editing lives in the Timing tool. P1: an option keeps the starting line (grid and race start) separate from the timing and scoring lap line, as at Circuit of the Americas; sector distances then count from the timing line. Each exports as an AC timing gate pair (EXP-4). |
| SURF-6 | A pit lane can branch off and rejoin the track. | Should | A narrower road with its own width that leaves before the start line and rejoins after it, with pit entry and exit lines and pit boxes along it. The pit lane surface is AC's built-in 1PIT mesh or a custom surface with IS\\_PITLANE=1 (AC track guide). The user authors the pit lane in the editor (Matt, Dec 15; PRs 50, 52, 55 and 57): the pit lane is its own element chain with a free body shape and width; its entry and exit merges can be dragged along either side of the track, each with its own width and an eased blend; blend control points are added and removed like the racing line; and it is saved in .stbtrack. Export writes a PIT road (IS\\_PITLANE=1) on the road's elevation, AC\\_PIT boxes on the lane and ai/pit\\_lane.ai, and the validator passes. Priority 1 from Matt's testing (Dec 15): entry and exit roads default to a static width, with an adjustable taper into the main pit area, and the user has better control of the entry and exit road paths. Priority 1 (Matt, Dec 15): where the entry and exit roads join the main pit area they have a draggable lateral offset from the centre, left or right, so each can align with one side; and the pit lane markings are adjustable for the hot pit lane, the secondary lane and the pit boxes. Built since: a pit entry or exit can cross the track on a bridge (T-086, Dec 16): each merge has a clearance over the track (default 5.5 m, 5 to 20 m), the lane ramps up to a level deck, the AI line follows it, the land passes under, export no longer refuses a crossing lane, and the 3D preview draws the bridge; reversing a track that has a pit lane is supported. Still to come: supervised AC checks that cars use the pits (T-085), the reversed pit lane (T-141) and the bridge exit (T-191). |
| SURF-7 | Surface grip can vary along and across the track. | Could | A grip factor per stretch (for example a dusty line edge or a patched section) fills the per-sample grip field already in the geometry and exports as separate physics surfaces. |
| SURF-8 | Drivable off-track areas can be added beside the track. | Should | Design signed off for now (Matt, Dec 16; visuals still have a long way to go). Each area is a boundary curve that starts and ends on the track, with control points that can be added, removed and moved in plan. A point's default height follows the nearest track edge's elevation baseline angle (not the road profile) and can deviate per point; the values are saved on the point. Areas are layered (top wins), with surfaces such as runoff, gravel, sand and grass defined in surfaces.ini. |

### **3D mesh generation (MESH)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| MESH-1 | The road surface is generated as a 3D mesh from the sampled track. | Must | Built from the geometry samples (centreline, width, slope, cross-slope, vertical curvature), never from the element list (NFR-14). Vertex spacing adapts to curvature and can be set (for example 0.5 to 2 m along, at least 4 strips across). No gaps or cracks at element joins or across a closed loop's start line. |
| MESH-2 | Kerbs, verges, run-off and walls are generated as meshes that meet the road exactly. | Must | Every band shares its edge vertices with its neighbour, so cars never fall through a seam. Kerb height and profile follow SURF-1. |
| MESH-3 | Every mesh has UVs and a material. | Must | Road UVs run along the track so textures do not stretch; each surface type has a default material and texture from a built-in library. Textures are included in the export as DDS files (EXP-2). The library uses openly available, free-to-use textures (for example CC0 sets) and generated textures where none fit (Matt, Dec 14). Built: multilayer road, pit lane, grass and run-off materials with BC-compressed macro, mask, detail and detail-normal textures that follow AC's multilayer shaders (T-165; AC check T-166); and road wear (T-175, Dec 16): rubber laid along the AI line, darker and wider where cars brake and corner hardest, painted into the road texture and shown in the 3D preview. |
| MESH-4 | Ground terrain surrounds the track. | Must | A ground mesh extends a set distance beyond the outermost band and meets it without gaps, following the track's height so the track does not float or sink. Priority 1 (Matt, Dec 15): at extreme elevation changes the terrain must not separate from the track; it blends into the track mesh with a clean tangent to the nearest driveable surface. Shaped further by ENV-1 later. Priority 1 (Matt, Dec 16, automated test, T-194): the ground is built from the outermost drivable surface (kerbs, run-off, drivable areas), not from the track edge, so no gaps appear anywhere. |
| MESH-5 | Mesh generation is fast enough to preview while editing. | Should | Regenerating the meshes for a 5 km circuit takes under 1 s off the main thread; the 3D view updates after an edit without blocking the editor. |
| MESH-6 | Land terrain is built from editable elevation points. | Should | Design signed off for now (Matt, Dec 16; visuals still have a long way to go). Terrain points can be added, removed and moved in plan, each with a height; the ground is the flat plane deformed by the sum of all points. With the drivable areas this gives a complete ground model, built in this order: 1) track and pit plan shape, 2) track and pit Z profile (elevation baseline, then road profile), 3) drivable off-track surfaces, 4) terrain points. Land terrain replaces the fixed grass bands, in sector-aligned kn5 chunks stitched without gaps. Terrain curves (T-180, Matt, Dec 16): the user can also draw a curve along the ground, add and remove points on it, and give each point an elevation; the terrain falls off from the curve, with falloff controls on the element. Where roads run close together, the ground grades evenly between their edges (T-164). |

### **Assetto Corsa export (EXP)**

These requirements describe what the exported track must contain for AC to load and drive it. The files they refer to are described under Assetto Corsa track format (AC1), checked against the Mugello reference track.

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| EXP-1 | The user exports the track as a zipped AC track folder. | Must | One action writes, as a folder on disk or a .zip, content/tracks/\\\<track id\\\>/ with the model, data, ai and ui folders. The track id is made from the track name and follows AC's rule: lower-case a to z, 0 to 9 and underscore only, at most 32 characters, and layout folder names at most 15 (AC track guide, via PR 32). Placed in the tracks folder of Formula Libre or of AC, the track appears in the track list. |
| EXP-2 | The 3D model is written as .kn5 files with their textures, listed in models.ini. | Must | The road, bands, walls and terrain from MESH are written into kn5 files, with visual and physics meshes kept apart as in the Mugello reference, with materials and embedded textures. Materials use standard AC shaders (such as ksPerPixel) so the track looks right in Assetto Corsa, and their parameters also drive the shared Godot track shaders that this project defines and Formula Libre adopts (Matt, Dec 15). Meshes over the 65,535-vertex limit are split into chunks. The tool writes kn5 itself, with no ksEditor or other outside tool (Matt, Dec 14). A standard 3D export (glTF or FBX) is kept only for debugging. |
| EXP-3 | Physics surfaces are named and configured the way AC expects. | Must | Physics meshes follow AC's naming, a number prefix plus a surface key (as in Mugello's 11TARMAC-MUG-A and 18WALL), and go in their own kn5 as Mugello does, and data/surfaces.ini defines each key with friction, damping, sin height and valid-track flags taken from the surface type (SURF-2). Walls are solid. Driving onto grass or gravel slows the car in AC as expected. |
| EXP-4 | Spawn and timing positions are exported as AC dummy objects. | Must | AC\\_START\\_n for each grid slot, AC\\_PIT\\_n for each pit box, AC\\_HOTLAP\\_START\\_0 before the start line, and AC\\_TIME\\_n\\_L / AC\\_TIME\\_n\\_R pairs for start/finish and sectors, and AC\\_CREW\\_n beside each pit box, each facing the direction of travel. A car can start a practice, hotlap and race session. Point-to-point (A to B) tracks use AC\\_AB\\_START\\_L/R and AC\\_AB\\_FINISH\\_L/R dummies with no grid or lap gate, and the exporter and validator accept that layout. Spawns are checked against the guide's 1 to 2 m above the road, pivot Y up and Z forward; ours sit at 0 m and still drive, so this is investigated before changing. |
| EXP-5 | UI files describe the track in AC and Content Manager. | Must | ui/ui\\_track.json with name, description, country, length, width, pit boxes and run direction; ui/outline.png drawn from the track outline; ui/preview.png from the 3D view. Name and description come from the track save. |
| EXP-6 | The track map is exported. | Must | map.png and data/map.ini with the scale and offsets AC needs, so the in-game map and the car markers line up with the track. |
| EXP-7 | Export checks catch problems before they reach AC. | Must | Before writing, the exporter checks for things that stop a track loading or driving: missing start positions, unnamed physics meshes, meshes over the vertex limit, gaps in the road, a track id clash. Problems are shown in plain words with a way to fix each one. |
| EXP-8 | Export runs on the user's machine with no server. | Must | Works offline like the rest of the app (NFR-7), for a typical circuit in under 10 s on a laptop. |
| EXP-9 | Replay cameras are exported. | Should | data/cameras.ini with a set of trackside cameras placed automatically along the lap, so replays and TV view work. DROPPED (Matt, Dec 15): the simulator handles replay cameras, so the tool does not export them. |
| EXP-10 | One track can export several layouts. | Could | Variants of the same venue (for example full circuit and short loop) export as AC layouts sharing one model, through models.ini and per-layout folders, with layout names at most 15 characters (AC track guide). |
| EXP-11 | Optional Custom Shaders Patch extras. | Could | An ext\\_config.ini for CSP features such as grass FX and rain puddles, left out when not wanted. Not a target for now: Formula Libre is a custom Godot engine that reads AC1 content, so exports stick to the AC1 format itself (Matt, Dec 14). Revisit for wide release. |
| EXP-13 | Corner names are exported. | Should | Named corners and straights in the editor export to data/sections.ini as fractions of the lap, so AC shows them. |
| EXP-14 | Session extras are exported when used. | Could | DRS zones, starting lights, crew side and an ideal line for the driving aid (data/ideal\\_line.ai) are written when the track uses them. |
| EXP-12 | Exported tracks still open in the editor. | Should | The .stbtrack save (TRK-19) is placed in the export so the track can be reopened and changed later; importing an arbitrary AC track is not required. |

### **AI line (AI)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| AI-1 | The export includes an AI racing line. | Must | ai/fast\\_lane.ai is generated from the track so AI cars can drive a race and the in-game driving line shows. AI cars complete laps without leaving the track on every preset. The line auto-generates the same way the tool does today, and the user edits it with the line tools already in the app (Matt, Dec 14). The Godot app reuses the legacy auto-line generation and modification tools from Racing Line Simulator, not a bare centreline (Matt, Dec 15), with an editor UI for editing the line. |
| AI-2 | The pit lane has its own AI line. | Should | ai/pit\\_lane.ai lets AI cars enter, stop at their box and rejoin, when the track has a pit lane (SURF-6). |
| AI-3 | AI speed hints are tuned from the track's corners. | Could | Braking and grip hints written with the line so AI pace is believable without in-game recording. |

### **Environment (ENV)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| ENV-1 | Terrain around the track can be shaped and generated. | Must | Reasonable topography around the track (hills, flats, embankments) generated procedurally inside the tool from publicly available elevation data, reference images and user settings, or sculpted by hand as in Blender, with no LLM or network service needed (Matt, Dec 14), always meeting the track and run-off without gaps (MESH-4). Built (T-042, Dec 16): generated rolling hills (seed, height, hill size, roughness) in the Land terrain card, saved with the track, shown in the 3D preview and exported. In progress: importing real elevation from a GeoTIFF (T-058). |
| ENV-2 | Vegetation and objects are scattered automatically, with generated tree cards. | Must | Trees, bushes and grass placed by rules (distance from the track, density, terrain slope), kept out of run-off and sight lines. Trees are tree cards (textured crossed quads) from a built-in tree-card generator that makes card textures for a chosen species and size, offline. Objects are non-physical unless marked solid. Plan (Dec 16, scenery proposal in the project files): nine slices in order, namely trees along the track, swaying and softly lit trees, tree editing and species, a horizon ring, a trackside objects library, grandstands and buildings, bridges and gantries, automatic trackside dressing and grass tufts. The first slice (T-043) is in progress. |
| ENV-3 | A good-sized library of trackside 3D objects is built in. | Must | Grandstands, pit buildings, marshal posts, signs and tyre stacks placed by the user or by the location generator, which chooses from the library of pre-generated objects (Matt, Dec 14), exported in the .kn5. |
| ENV-4 | Lighting and sky settings are exported. | Could | Sun direction and the track's lighting data set from the track's location and time, so shadows and sky look right in AC. Sky: Formula Libre drops any kn5 CYLINDER skybox mesh, because Godot handles its aliasing badly, and uses a Godot Sky node instead; a track that includes one is harmless, as it is ignored (Formula Libre developer, via Matt, Dec 15). So the sky in this tool's Godot preview uses a Sky node. An AC-style cylinder skybox may be exported for Assetto Corsa, but it is optional and Formula Libre must never rely on it. Formula Libre uses dynamic time of day, not baked lighting (Matt, Dec 18). Built (T-187, Dec 16): the 3D preview shows a real sun for the track's place, date and time (NOAA method) with shadows, sky ambient light, haze and filmic tone mapping; Clear, Scattered cloud and Overcast presets plus a cloud cover slider; and export writes data/lighting.ini and geotags. AC check of the sun heading is queued (T-188). |
| ENV-5 | An optional LLM assistant can suggest an environment from a description. | Could | Entirely optional (Matt, Dec 14): every feature works without it. When the user connects one, they describe the setting (for example "pine forest, rolling hills, small club circuit") and it sets the procedural generators' options and picks library objects for review, each change undoable. |
| ENV-6 | An optional LLM harness lets the user connect an LLM of their choice, cloud or local. | Could | V2, off by default (Matt, Dec 15; scoped, not built). One OpenAI-compatible client covers cloud and local servers (Ollama, LM Studio), with Anthropic and Gemini adapters. Keys live in the OS keychain and never in a .stbtrack file. Editor actions are exposed to the LLM as tool calls, and each one is undoable. Every feature still works with no LLM (NFR-7). |
| ENV-7 | The user gives the tool a folder of reference images for the location. | Could | V2. A reference folder holds satellite, topographic, photo and other images, shown in the editor and available to the generators below. Images stay on the user's machine unless the user connects an LLM or image model that needs them. |
| ENV-8 | A 2D schematic is traced from a satellite image. | Could | V2. The user or the AI agent builds the top-down 2D schematic (VIZ-12) from a satellite image in the reference folder, as an editable element layout, not a frozen result. Qualitatively right is enough; it does not need to be exact. |
| ENV-9 | Elevation comes from a topographic map image. | Could | V2. Elevation and terrain heights are read from a topo map image in the reference folder, setting the elevation points (TRK-10) and land terrain points (MESH-6). Qualitatively right is enough; public elevation data (ENV-1) stays the preferred source when available. |
| ENV-10 | Textures are generated, procedural, or chosen from a library to fill out the map visually. | Could | V2. The AI works from the reference images to build map or procedural textures, or to choose from the built-in library (MESH-3). A separate image-model connector, cloud or local (Stable Diffusion, ComfyUI), makes seamless tiling textures with normal and roughness maps, exported as DDS. |
| ENV-11 | Off-track objects are made from primitives or generated 3D models, textured cleanly, using the reference images. | Could | V2. The reference images guide the choice or creation of primitive 3D models for off-track objects (ENV-3), including text- or image-to-3D models, cleaned up with decimation and UV repair for AC's limits (65,535 vertices per mesh) and textured cleanly. Qualitatively right is enough. |

### **Visualization (VIZ)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| VIZ-1 | (carried) Top-down view of track edges with pan, pinch-zoom and twist. | Must | Fit-to-track button; direction arrows and a start line. Camera pan, zoom and rotate work with the mouse and trackpad without a modifier key, and the track stays visible while panning (Matt, Dec 15). The track direction is shown with arrows drawn on the surface, and a control reverses the direction of the track; the element order, corner hands, racing line edits, start/finish, grid and exported run direction follow it, and undo restores everything (Matt, Dec 15). For now a track with a pit lane cannot be reversed; the pit lane must follow the reversal once SURF-6 exists. A pinch works even when a finger lands on a handle. |
| VIZ-9 | (carried) Screen and track positions convert through one swappable projection. | Must | Every tap, drag and on-map button goes through the Projection interface, so the 3D view (VIZ-7) can replace it without changing editor code. |
| VIZ-12 | The 2D schematic view is where every track starts, and the home base for refining it. | Must | The Godot app's main view is a port of the existing top-down, element-based track editor (straights, corners and chicanes with real dimensions, the + buttons, per-element attributes, background photo tracing, rotation, presets, saves), not a new oval slider or freehand tool (Matt, Dec 15). The user builds the 2D schematic of the layout there and can come back to it at any time. Any oval in the M2 spike is only a test input to the export, not the editing model. From Matt's testing (Dec 15): the track stays static in the view while editing, so editing an element never moves or turns the elements it did not touch, and the longest untouched stretch stays exactly in place (no dependence on the first element); the window can be maximized and the workspace grows with it while the side panels keep a fixed width; the track is drawn antialiased. Every edit in it (adding, removing or changing an element, its width, the loop, the rotation) updates the 3D view, surfaces, meshes and export in real time, without re-running steps or losing work done later in the pipeline (Matt, Dec 14). |
| VIZ-13 | An elevation view is the second mode, with depth attributes for each track element. | Must | A side-on elevation view along the lap where the user sets each element's height change, crests, dips, camber and other depth attributes (TRK-10, TRK-11) by dragging and with sliders. The selected element stays in step with the 2D view, and every change updates the rest of the pipeline live (Matt, Dec 14). The elevation profile strip (VIZ-10) is its compact form inside the 2D view. Priority 1 from Matt's testing (Dec 15): adding an elevation or profile point is a click on any area that has none; points slide along the track by a slider or a drag; points can be deleted; profile curves can be copied and pasted between profile elements; dragging up and down in the elevation view changes its zoom; and a control rescales the view to fit the elevations. |
| VIZ-7 | A 3D view shows the track surface and everything that will be exported. | Must | Switch between 2D and 3D. Orbit, pan, zoom and tilt work by touch, mouse and Mac trackpad, and match the 2D map's gestures: pinch or wheel zooms, two-finger scroll or a left drag pans, Option/Alt+drag, a two-finger-click drag or Shift+scroll turns and tilts, and F frames the track (Matt's Mac testing, Dec 15); elevation can be exaggerated (about 2 to 3 times by default) to read crests and camber. Shows the actual export meshes (MESH) with their materials. |
| VIZ-10 | An elevation profile strip runs under the map. | Should | Shows height along the lap with the selected element highlighted; editing elevation updates it live. |
| VIZ-11 | A drive-through camera previews the track at car height. | Could | An in-editor camera preview shows the track from the driver's point of view. There is no vehicle simulation: a scrub bar moves the camera along the AI driving line from start to finish, a play button moves it along without scrubbing, forward and backward keys move it while held, a speed setting makes it slower or faster to suit the review, and the mouse looks around from the locked driver's position (Matt, Dec 15). The user can check sight lines and blind crests before exporting (Matt, Dec 15; backlog, not started). It is separate from the exported replay cameras (EXP-9, dropped). Planned extension (Matt, Dec 18; STBG-23, STBG-24): the same driver's-eye view with scrub controls ships in an optional, self-contained preview executable that loads an exported .stbg track in a real-time game-preview mode, so the track can be reviewed after the Godot build before the game engine and physics exist; the camera system also previews the pit lane (UX proposal pending). |

### **Preferences and platform (PREF)**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Requirement | Priority | Acceptance criteria |
| PREF-1 | (carried) Units switch between metric and imperial. | Must | Behind the gear on the map; geometry and export are unchanged. |
| PREF-2 | (carried) Named track saves persist on the device. | Must | Save, load, rename and delete from a compact library; the working track is saved automatically and returns on reload. A prefs file remembers the last export, save and load folders, the map view and the window size, and the app reopens in the state it was closed with: the last session is restored on launch (Matt, Dec 15). |
| PREF-3 | (carried) Works offline once loaded. | Should | Offline by design as a desktop app. |
| PREF-5 | (carried) A header menu turns track editor mode on and off. | Must | Editor mode survives a reload. Will gain the 3D view switch and export entry points. |
| PREF-6 | (carried) Elements are added, selected and deleted on the map. | Must | \\+ buttons at both ends and at every seam, red X to delete, all at least 44 px. |
| PREF-7 | (carried) The selected element's attributes appear in a fixed order. | Must | Will extend to elevation, camber and surface attributes in a fixed order once they exist. |
| PREF-8 | (carried) Saving and loading go through one storage interface. | Must | Every save passes the storage contract suite. |

## **Non-functional requirements**

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| ID | Area | Requirement | How we check it |
| NFR-1 | Responsiveness | Editing an element updates the 2D map within one frame (16 ms) on a mid-range laptop. | Benchmark in CI; manual check each milestone. |
| NFR-2 | Touch and mouse | Every editing action works with one finger or a mouse; touch targets are at least 44 px. | Godot UI tests with mouse and touch input on Windows and Linux. |
| NFR-4 | Delight | Clean visual design with no blocking dialogs. A first-time user can build and export a drivable track in under 15 minutes. The UI has generous spacing around attributes and a clear split layout (the Calm Cards style), checked with mock-ups before building (Matt, Dec 15). | Design review each milestone; first-use test with a Formula Libre driver. |
| NFR-5 | No frustration | Every edit is undoable; invalid states are prevented rather than reported. | E2E tests push sliders past their limits and confirm they clamp. |
| NFR-6 | Determinism | The same track always gives the same geometry, meshes and export files, byte for byte. | Golden-file tests on geometry samples and exported files. |
| NFR-7 | Offline and hosting | Runs fully offline on the user's machine as a standalone desktop app for Windows and Linux, with no browser build, no backend, no hosted processing, and no LLM needed for any feature (Matt, Dec 14). | CI builds and smoke-tests the desktop app on Windows and Linux. |
| NFR-9 | Bundle size | The installed app stays reasonably small and starts quickly, with heavy work in the Rust core. There is no browser build, so there is no web bundle limit. | Installer size and startup time checked in CI. |
| NFR-10 | Maintainability | Every function has unit tests, in the Rust core and in the GDScript UI (Matt, Dec 15). Geometry, mesh and export cores are pure code with no UI imports, with at least 90% line coverage. | The Rust core builds with no Godot dependency; coverage gate in CI; review checks that every new or changed function has a unit test. |
| NFR-11 | Modularity | Small, single-purpose modules grouped by category (geometry, mesh, export, render, UI, state, storage); files under 250 lines, functions under 50. | Lint limits; module map in the README. |
| NFR-12 | Swappable components | Each category talks through one typed contract, so the AC exporter, the 3D renderer or the mesh builder can be replaced without touching callers. Interfaces are used throughout (Rust traits; GDScript base classes and signals) (Matt, Dec 15). | Contract test suite per interface; lint blocks imports that bypass it. |
| NFR-13 | Documentation | Every function has a doc comment (purpose, inputs, outputs, units) and step-by-step comments, so a human can maintain it (Matt, Dec 15). | Lint rule; generated API docs. |
| NFR-14 | Track independence | Mesh generation and export work from the sampled geometry, never from the element list, so free-form and imported tracks export the same way. | Lint rule; contract tests export a track given as raw samples. |
| NFR-15 | AC compatibility | Every exported preset loads in Formula Libre and in Assetto Corsa with no errors in its log and can be driven for a full lap, with AI cars completing a race. | Manual check on Formula Libre and Assetto Corsa each export milestone; on every pull request, automated structure checks plus a load in Formula Libre's headless AC1 loader. |
| NFR-16 | Export fidelity | Exported dimensions match the editor: track length within 0.5%, width and heights within 2 cm. | Tests read the exported files back and compare them with the geometry. |
| NFR-17 | Live pipeline | All edits are live: a change in any mode updates the 3D view, meshes, surfaces and the export result on the fly. Edits are non-destructive, so changing the 2D layout keeps elevation, surfaces and objects attached to the elements they belong to (Matt, Dec 14). | A test changes the 2D layout after elevation and kerbs are set and checks they follow; a benchmark checks a 2D edit reaches the 3D view within 1 s on a 5 km circuit. |
| NFR-18 | No hard-coded values | Tunable numbers, paths, limits and defaults live in named constants, typed settings or config files, never as literals inside functions (Matt, Dec 15). | Lint rules (clippy and a GDScript linter) flag magic numbers; review checks new literals. |
| NFR-19 | Memory management | No memory leaks or unbounded growth. Rust ownership is used as intended, with unsafe code kept to the godot-rust boundary and justified in a comment; Godot nodes and resources are freed or reference-counted correctly, and generated meshes and textures are released when replaced (Matt, Dec 15). | Leak checks in CI (Godot's orphan node and object counts after repeated edit and export cycles, plus a sanitizer run on the Rust core); a soak test checks memory stays flat over 1,000 live edits. |
| NFR-20 | Professional code quality | Polished, professional code that stands up to code review: well-commented, built on interfaces, with sensibly built and named functions and clear references between modules, following current engineering standards for Rust and GDScript (Matt, Dec 15). | rustfmt, clippy with warnings as errors, and the GDScript linter in CI; every pull request reviewed against this list and the definition of done. |

## **Architecture and stack**

Decided (Matt, Dec 14): a standalone Godot app with a Rust core, joined through godot-rust, as set out in the architecture decision doc. Godot 4.7 is pinned and ships inside one download for Windows and Linux, with no browser build, no backend and no hosted processing, so a wide release adds no hosting cost. The UI is GDScript on Godot's Control toolkit. A pure Rust core does the heavy work (geometry, racing line, terrain, meshes, and the kn5, fast_lane.ai, ini and DDS writers). It has no engine dependency, so it also builds as a command-line exporter for tests and CI. The tool will be Formula Libre's official track authoring tool, so this project defines the environment and track shader set and how AC shader parameters map onto it, and Formula Libre adopts them (Matt, Dec 15). The 3D viewport uses those same shaders, so what the user sees matches what they drive. All generation runs offline with no LLM or cloud service needed; an LLM connection is entirely optional. The app is MIT-licensed. The current React web app stays as the reference until the Godot layout mode reaches parity (M3) and is then retired; its geometry core (src/core, about 3,500 lines) is ported to Rust and checked against golden files from the TypeScript tests.

**Layers**

  - **Geometry core (ported from TypeScript to Rust):** track spec or raw samples in; sampled centreline with width, slope, cross-slope, vertical curvature and grip out. All SI units.
  - **Mesh core (new):** samples and track-side features in; road, band, wall and terrain meshes with UVs and materials out. Rust, in the core, testable on its own with no engine dependency.
  - **Exporter (new):** meshes, features and track metadata in; the AC track folder out (kn5, ini, ai, png, json, DDS), as a folder or zip, in the Rust core, also runnable as a command-line exporter. Behind one exporter interface so other formats can be added later.
  - **App state and storage:** one serializable track spec held in the Rust core as the single source of truth, with undo through Godot's UndoRedo, saved in the versioned .stbtrack format. Hand-placed objects are stored relative to the track, so they follow layout edits.
  - **Rendering:** Godot, with a top-down camera for the 2D schematic, the elevation view, and a 3D viewport of the export meshes using the shared track shaders and AC-parameter mapping that Formula Libre adopts. Meshes regenerate incrementally off the UI thread, so edits stay live (NFR-17).
  - **UI shell (rebuilt in Godot):** the web app's editor panels, sliders, saves and presets, rebuilt in GDScript on Godot's Control toolkit, plus 3D, surface and export panels. The React UI is retired once layout mode reaches parity (M3).

|  |  |  |
| :-: | :-: | :-: |
| Concern | Choice | Why |
| Language | GDScript for the UI; Rust for the core, through godot-rust (Matt, Dec 14) | Rust gives native speed for meshes, terrain and textures and runs headless for tests; GDScript keeps UI work quick inside Godot. |
| Build | Godot 4.7 export templates plus cargo | One pinned engine version and one download per platform. This is the authoring tool's own platform. Formula Libre, the simulator, is designed by this team, so what it reads (shaders, UV sets, vertex colours, LODs, extension files) is up to us; that design effort uses Godot 4.8 as its platform (Matt, Dec 18). Native add-on code stays in Rust until C++ is unavoidable (Matt, Dec 18). |
| UI framework | Godot Control nodes | Built into the engine, with no web stack to ship. |
| 2D map | Top-down camera in the Godot scene | The same scene as the 3D view, so 2D edits show in 3D at once. |
| 3D view | Godot renderer with the shared track shaders and AC-parameter mapping, defined here and adopted by Formula Libre; Gizmo3D (MIT) for handles; Terrain3D for terrain (to be spiked) | Shows the exact export meshes with materials, as Formula Libre will draw them. |
| Zip | A zip crate in the Rust core | Builds the export zip. |
| kn5 writing | Own kn5 writer in the Rust core; no ksEditor (Matt, Dec 14) | See the AC track format section. |
| State | Track spec in the Rust core as the single source of truth; Godot UndoRedo for history | Simple and serializable. |
| Hosting | Standalone Godot app for Windows and Linux, one download per platform (Matt, Dec 14); no browser build and no hosted server; downloads published with each release | Heavy processing on a server would run up hosting costs on a wide release; running on the user's machine avoids that (Matt, Dec 14). |

## **Assetto Corsa track format (AC1)**

"AC1" here means the original Assetto Corsa track format (2014, Kunos), the one most modded tracks use. The table below is checked against the Mugello reference track Matt shared (mugello.zip, Dec 14). Mugello has no Custom Shaders Patch extension folder, so everything listed works in vanilla AC, and Formula Libre reads the same files, rendering them with its own Godot shaders driven by a few of the AC shader parameters.

|  |  |  |
| :-: | :-: | :-: |
| Item | Where (Mugello example) | What it holds |
| Models | mugello.kn5 (369 MB), 1.kn5, 2.kn5, 100.kn5 | Binary Kunos models (header sc6969, version 6) with meshes, materials and embedded textures. Mugello splits its content across four kn5 files: 1.kn5 holds the collision meshes (555 meshes, cut into sectors 01 to 19), mugello.kn5 the visual track (3.7 million vertices, 112 DDS textures, 62 materials) and the AC\\_ dummies, 2.kn5 crowds and flags, and 100.kn5 the start lights. Each mesh can hold at most 65,535 vertices, because indices are 16-bit. |
| Layout list | models.ini | Lists every kn5 that makes up the track with its position and rotation (\\\[MODEL\\_0\\\] FILE=1.kn5, and so on). |
| Physics mesh names | inside the kn5 | A number prefix plus a surface key, for example 01ROAD1, 19KERB1415, 04GRASS53 and 11TARMAC-MUG-A. AC matches the key to the surface's physics. ROAD, GRASS, SAND and KERB appear to be AC's built-in surfaces, needing no surfaces.ini entry (to confirm in a test export). |
| Dummy objects | inside mugello.kn5 | AC\\_START\\_0 to 23 (grid), AC\\_PIT\\_0 to 23 (pit boxes), AC\\_HOTLAP\\_START\\_0, AC\\_TIME\\_0 to 2 with \\_L and \\_R (start/finish and sector gates), plus AC\\_CREW\\_n (pit crew spots), AC\\_POBJECT\\_n (movable objects such as cones) and AC\\_AUDIO\\_n (sound positions). |
| Surfaces | data/surfaces.ini | One \\\[SURFACE\\_n\\\] per key: FRICTION, DAMPING, WAV, FF\\_EFFECT, DIRT\\_ADDITIVE, BLACK\\_FLAG\\_TIME, IS\\_VALID\\_TRACK, SIN\\_HEIGHT, SIN\\_LENGTH, IS\\_PITLANE, VIBRATION\\_GAIN, VIBRATION\\_LENGTH. Mugello defines CONCRETE, CARPET, PITS-MUG (pit lane), CURB, OUT, TARMAC-MUG-A, KERB and more. |
| Map | map.png, data/map.ini | Top-down map image and WIDTH, HEIGHT, MARGIN, SCALE\\_FACTOR, MAX\\_SIZE, X\\_OFFSET, Z\\_OFFSET and DRAWING\\_SIZE so cars line up on it. |
| Cameras | data/cameras.ini, cameras\\_1 to 4.ini, cameras\\_start.ini, plus .csv camera paths | Replay and TV camera sets: position, forward and up vectors, field of view, and the in and out points along the lap where each camera is live. |
| AI | ai/fast\\_lane.ai, ai/pit\\_lane.ai, data/ideal\\_line.ai | Binary splines AI cars follow (version 7: points with position and distance, then per-point speed, gas, brake, radius, distance to each track edge, camber and direction). AC normally records them by driving the track, but we can write them from our sampled centreline, which already has distances and edge widths. The ideal line is an older layout used for the driving-line aid, not decoded yet. |
| Track sections | data/sections.ini | Corner and straight names with IN and OUT as fractions of the lap (for example San Donato 0.107 to 0.157), shown in AC's UI. |
| Session extras | data/drs\\_zones.ini, startinglights.ini, crew.ini, groove.ini, overlays.ini | DRS detection and activation points, start light colours, pit crew side, rubber groove layers, and checkpoint overlays. |
| Lighting and audio | data/lighting.ini, data/audio\\_sources.ini | Sun pitch and heading angles; reverb zones tied to dummy objects such as AC\\_PIT\\_0. |
| Crowds | data/camera\\_facing.ini | Billboard spectators placed on named mesh layers in the grandstands. |
| Skins | skins/default/\\\*.dds | Swappable textures such as advertising boards and flags. |
| UI | ui/ui\\_track.json, outline.png, preview.png | Name, description, tags, geotags, country, city, length (5245), width (14), pitboxes (24) and run direction (clockwise); outline and preview images for the track picker. |

The .kn5 format has no official public specification. The community documents it and open-source tools read it, and the Mugello files give us real examples to test a writer against. Matt chose to write kn5 directly (Dec 14), so the tool needs no ksEditor or other outside tool. Two pieces need extra work: AC textures are DDS files, so the exporter needs a DDS encoder or a pre-made DDS texture set, and large road surfaces must be split into meshes under 65,535 vertices. All text files use Windows line endings and coordinates are metres with Y up. Mugello is Kunos content, so we use it only as a format reference and never ship any of its files.

## **Testing and verification**

Geometry and meshes are checked against known answers and invariants, the export against AC's expected structure and by driving it, and the UI against real gestures. Each test names the requirement IDs it covers. Every function has unit tests (Matt, Dec 15): cargo test for the Rust core and GUT for GDScript.

|  |  |  |  |
| :-: | :-: | :-: | :-: |
| Layer | Tool | What it checks | Examples |
| Unit: geometry (ported) | cargo test | Track elements and joins | A 90° corner turns heading by exactly 90°; elements join with no gap; a closed loop meets itself exactly. |
| Unit: elevation and camber | cargo test | Height and cross-slope known answers | A 5% gradient over 100 m climbs 5 m; a 10° bank gives the right edge height; joins are smooth in height. |
| Property tests | proptest | Invariants that always hold | Meshes have no gaps or flipped faces; every road vertex lies within the track width; left and right mirror tracks give mirrored meshes. |
| Export structure | cargo test | The folder AC expects | Every required file present; physics mesh names valid; at least one start position; ini files parse; vertex limits respected; every export loads in Formula Libre's headless AC1 loader. |
| Round trip | cargo test | Files read back as written | A kn5 reader in the test suite reads the exported kn5 and gets the same meshes and names; fast\\_lane.ai reads back as the same spline. |
| Golden files | cargo test, golden files | Output does not drift | The TypeScript tests' outputs seed the Rust port's golden files; preset tracks' samples and exported files are stored; any change needs a deliberate update. |
| Performance | cargo bench | Editing and export stay quick | 2D update under 16 ms; mesh rebuild under 1 s; export under 10 s for a 5 km circuit. |
| End to end | Godot UI tests and the command-line exporter | Real user flows on Windows and Linux | Build a track, add elevation, open the 3D view, export, and check the zip's contents. |
| In-game | Formula Libre | It drives | From the first export milestone (M3): load every preset in Formula Libre and in AC, drive a lap, run a short AI race, note anything wrong. AC runs on Matt's own PC, supervised, at times agreed with him because he also uses it for work (Matt, Dec 14). |

**Definition of done for any task**

  - ☐ Linked to at least one requirement ID.
  - ☐ Unit tests for every new or changed function, tests for that requirement, and all CI checks green.
  - ☐ Works on Windows and Linux.
  - ☐ Ready for code review: commented, behind interfaces, no hard-coded values, no leaks, and up to current engineering standards (NFR-11 to NFR-13, NFR-18 to NFR-20).
  - ☐ Test build posted on the pull request.
  - ☐ For export changes: the exported track loads in AC (checked on Formula Libre at each milestone).

## **Milestones**

Eight milestones. M0 and M1 are done by the spin-off's web app, which stays as the reference until the Godot app reaches layout parity in M3. M2 proves the Godot and Rust stack end to end with a flat oval, and M3 exports every flat preset, so valid output is proven on Formula Libre early and every later milestone builds on a working pipeline (Matt, Dec 14).

|  |  |  |  |  |
| :-: | :-: | :-: | :-: | :-: |
| \\\# | Milestone | What you can do at the end | Requirements covered | Exit check |
| M0 | Foundation | Open the app, with the plan and tracker in place. | NFR-9 to NFR-13 | Repo, CI and docs from the spin-off; leftover code removed. |
| M1 | 2D layout (web reference) | Build, close, rotate and trace a track with real dimensions; save, export and import .stbtrack files. | TRK-1 to TRK-6, TRK-8, TRK-9, TRK-12, TRK-13, TRK-18, TRK-19, VIZ-1, VIZ-9, VIZ-12 (2D part), PREF-1 to PREF-3, PREF-5 to PREF-8 | Met by the spin-off's web app, the reference for the Godot port; auto-close and two-point photo scale are built in the Godot layout mode. |
| M2 | Godot and Rust spike | Run a Godot 4.7 app with its Rust core on Windows and Linux, export a flat oval to a track folder, and try the Gizmo3D and Terrain3D add-ons. | NFR-7, NFR-9 | The Godot app and Rust module build in CI for Windows and Linux; CI loads the exported oval in Formula Libre's headless AC1 loader; Gizmo3D and Terrain3D are kept or replaced. |
| M3 | Core port, layout mode and first export | Port the geometry core to Rust and rebuild the 2D layout mode in Godot to parity with the web app, then export a flat track (road, grass, walls, start, pit and timing positions, the auto AI line, map and UI files) and drive it on Formula Libre. | EXP-1 to EXP-8 (minimal), AI-1, VIZ-12, NFR-6, NFR-15 | The Rust core matches the TypeScript golden files; every preset loads and drives in Formula Libre and in AC with no log errors; the web app is retired. |
| M4 | Elevation, camber and 3D view | Give each element height, crests, dips and camber, see it in 3D and in an elevation profile, and drive it. | TRK-10, TRK-11, MESH-1, MESH-5, VIZ-7, VIZ-10, VIZ-13, NFR-17 | Height and camber known-answer tests pass; a hilly preset drives correctly in Formula Libre. |
| M5 | Surfaces, grid and pits | Add kerbs, verges, run-off, walls and timing lines, and design the grid and pit boxes. | SURF-1 to SURF-5, MESH-2 to MESH-4, NFR-16 | Surfaces behave as expected in Formula Libre (grass slows the car, kerbs rumble), and grid and pit layouts export correctly. |
| M6 | Full export: textures, pit lane and cameras | Export textured tracks with a pit lane, replay cameras and corner names, and race AI cars. | MESH-3, SURF-6, AI-2, EXP-9, EXP-12, EXP-13 | AI cars finish a race on every preset. |
| M7 | Environment | Generate topography from elevation data and images, scatter tree cards and library objects, and export them. | ENV-1 to ENV-3, VIZ-11 | A generated environment exports and runs smoothly in Formula Libre and in AC. |
| V2 | V2: AI-assisted authoring (optional) | With an optional LLM and image models connected, point the tool at a folder of reference images and have it trace a schematic from a satellite image, take elevation from a topo map image, and fill out the map with textures and props. | ENV-6 to ENV-11, ENV-5 | A test location with a reference folder gives a drivable track with a qualitatively right schematic, elevation, textures and props; with no LLM connected, nothing else in the tool changes. |

Could items (TRK-15, SURF-7, AI-3, EXP-10, EXP-11, EXP-14, ENV-4, ENV-5) are scheduled once the first export (M3) has been driven, based on what matters most after testing.

## **Track Polish: Blender stage and Godot-native output (merged from the Track Polish requirements, 18 Dec 2026)**

This section was merged from the separate document "Track Polish: requirements" (Version 1, 17 December 2026), which stays in place as the original. Its tasks now live in the Tasks tab of the Sim Track Builder: Project Tracker as TP-n (was T-n there) and STBG-n. To avoid clashing with the editor's own FR, NFR and T numbers, every Track Polish requirement ID below carries a TP- prefix (TP-FR-n, TP-NFR-n) and its milestones are TP-M1 to TP-M6. The Godot-native (STBG) requirement IDs live in the Track Polish Godot-native strategy doc and are cited by tracker rows STBG-1 to STBG-21; they are not copied here. The change log and the per-slice effort ratings stay in the original document.

### **Purpose**

Track Polish is a toolchain that takes a track exported by Sim Track Builder (STB) and upgrades its look with a Blender stage, producing a package that loads in Formula Libre and in Assetto Corsa 1 (AC1), with an optional Custom Shaders Patch (CSP) overlay. Since 18 December 2026 it lives in the Sim Track Builder repository, in the blender_plus/ folder (merged from the former repository stb-blender_plus, with its history kept; that repository is deprecated). It runs headless, as a process the editor starts from File \> Export (see Export pipeline after the merge below), and stays joined to the editor's Rust and Godot code only by files on disk: the intermediate JSON schema (docs/schema/ in the repository), the editor's .kn5 files and the fixtures. The editor's "Export to Blender Toolkit" option (T-244) writes the packet it reads.

Architecture update, 17 December 2026 (Matt): the Blender scene becomes the source of truth. The editor's kn5 and Blender Toolkit packet are the ground truth entering the tool; once imported, the Blender scene is, and the upgraded kn5 and an editable .blend are both exported from it, headless. Version 1 is offline (only the data in the packet), covers A-to-B tracks, closed circuits and editor-exported bridges, and ships Desert, Temperate, Forest and Mountain look packages (City after version 2). The target is a mid-grade PC using Kunos's AC1 recommendations, with LODs wherever AC1 supports them. No process may be specific to one track: where data is missing the tool takes the next-best source and reports the lower fidelity. The software is what ships, not the tracks it builds, so packet images are transient build inputs and are never committed. Requirements this direction replaces are marked Superseded or Deferred; the migration is milestone TP-M6 (TP-FR-30 to TP-FR-40, tracker TP-114 to TP-122).

Export pipeline after the merge (Matt, 18 Dec 2026)

  

The Blender stage is the headless back end of File \> Export. When the open tasks are done, the user opens File \> Export, picks .kn5, .stbg or both, and sets an output location for each. Whatever is picked, the same first stage runs: (1) the editor writes the Blender Toolkit packet (intermediate JSON, editor kn5 and the other packet files) to a work folder, and (2) the pinned headless Blender builds the scene from it and writes the ground-truth files, the editable .blend and its build report, to the chosen location. Then, per format: .kn5 runs the headless kn5 package (the writer in blender_plus, exporting the AC package from the scene's Game collection) and writes the AC track folder or zip to the chosen location; .stbg runs the headless Godot plus tool (to be built, STBG tasks) which reads the Blender ground truth and writes the .stbg package to the chosen location. Choosing both runs the Blender stage once and then both packagers. The editor's own direct AC export stays as the quick export (no Blender needed, no polish) and as the fallback when Blender is not installed.

  

TP-FR-41 | Merge | Proposed | Merge the stb-blender_plus repository into this one under blender_plus/, history kept, with its CI gates, rules and docs reconciled with the editor's (one rulebook, one tracker, one decision log). Done when the old repository can be deprecated and every gate runs from this repository.

  

TP-FR-42 | Merge | Proposed | File \> Export offers .kn5, .stbg or both, with a location for each, and runs the pipeline above. A format that cannot run yet (for example .stbg before its tool exists) is shown disabled with the reason.

  

TP-FR-43 | Merge | Proposed | The common stage, in this order (Matt, Dec 18): the editor's export run writes the Blender package to a work folder; the pinned headless Blender build picks it up and runs with the user's export options; Blender writes the ground-truth files (.blend and report) to the chosen location and, when .stbg is chosen, the Godot-bound data. One run serves both formats; the kn5 package and the Godot tool then pick up from its output.

  

TP-FR-44 | Merge | Proposed | The .kn5 path: the headless kn5 package runs from the Blender result and writes the AC package to the chosen location, checked after writing (TP-FR-22).

  

TP-FR-45 | Merge | Proposed | The .stbg path: the headless Godot plus tool (the STBG tasks) picks up the Godot-bound data Blender wrote and writes the .stbg package to the chosen location. The tool has to exist before this is enabled. Principle (Matt, 21 Dec 2026): Blender only polishes geometry the editor wrote. The editor builds all track geometry (road, walls and barriers, structures, terrain); Blender adds materials, detail, LODs and bakes; it does not invent shapes. The flow is Editor, then the Blender polish scene, then AC (kn5) and Godot (.stbg).

  

TP-FR-46 | Merge | Proposed | The editor runs each stage as a child process off the UI thread, with progress per stage, cancel, plain-words errors that name the failed stage and its log, and no leftover work files after success, failure or cancel.

  

TP-FR-47 | Merge | Proposed | Tool provisioning: the editor finds the pinned Blender (preference path, or download with checksum into the app's data folder) and the Godot binary for the plus tool, and says what is missing before an export starts.

  

Every requirement below has a stable ID. Code, tests, PRs and tracker tasks cite these IDs. An ID is never reused: a requirement that is dropped keeps its ID and is marked Dropped, and new requirements take the next free number. Status is Proposed, In progress, Met, Deferred, Superseded or Dropped. Deferred means kept but outside version 1; Superseded names the requirement that replaced it. Met means merged to main with tests that cite the ID.

### **Track Polish milestones**

TP-M1: Cholla fixture to headless .blend. Done when the Cholla fixture goes from the published intermediate JSON to a .blend in headless Blender on Linux, with the physics meshes untouched, and a written list of what is still missing for a .kn5 export. Requirements: TP-FR-1 to TP-FR-6, TP-FR-9, TP-FR-10, TP-FR-23, TP-FR-24.

TP-M2: First spike and Tier 1. Done when the Cholla build is written to a .kn5 by this project's writer, passes the fixtures' checks, loads in vanilla AC1 and Formula Libre, and has layered asphalt and ground, AO, sky and a CSP overlay. Requirements: TP-FR-11 to TP-FR-15, TP-FR-22.

TP-M3: Tier 2. Procedural kerbs and barriers, rule-based scatter and land-cover terrain, inside budget. Requirements: TP-FR-7, TP-FR-8, TP-FR-16 to TP-FR-21.

TP-M4: Tier 3. Hero assets and regional style packs (TP-FR-25).

TP-M5: Tier 4. AI-assisted textures, LODs and preset tuning (TP-FR-26).

TP-Suite: Launcher, then a live link between editor and Blender (TP-FR-27, TP-FR-28, TP-FR-29).

TP-M6: Blender-first migration (V1). Done when the scene holds the truth and the kn5 and .blend are exported from it. Nine slices (tracker TP-114 to TP-122), each shipping a working package for the fixtures: scene export, import, terrain (with erosion), bake pipeline, vegetation, road surface, edges and props, hand edits, content-changing presets with measured budgets. Offline, packet-only, any track. Requirements: TP-FR-30 to TP-FR-40.

STBG (Godot-native output, .stbg): backlog filed 18 Dec as tracker rows STBG-1 to STBG-21. Do not start until Matt says so.

### **Track Polish functional requirements (TP-FR)**

TP-FR-1 | M1 | Met | Read an stb-intermediate JSON document and validate it against the pinned schema, plus the rules a schema cannot express: matching major version, samples starting at 0 and never going backwards, unit-length vectors and unique ids. (Source: First spike, step 1)

TP-FR-2 | M1 | Met | Read an STB AC export package, as a folder or a zip: .kn5 v6 (keeping each node's raw bytes), AI line files and .ini files, and apply AC naming rules. (Source: Contract; Fixed decisions)

TP-FR-3 | M1 | Met | Hold the pinned schema version, the example document and the photo-free fixtures in contract/, with a test that fails if the schema in use differs from the pinned one. (Source: Scope rules)

TP-FR-4 | M1 | Met | Import a validated document into headless Blender on Linux and save a .blend. (Source: First slice done-when)

TP-FR-5 | M1 | Met | Rebuild the visual road from the document's centreline frames (never re-deriving geometry), conforming to the physics mesh within a tolerance set in config (default 1 cm). A deviation above the tolerance fails the build. (Source: Fixed decisions: Physics)

TP-FR-6 | M1 | Met | Pass physics meshes through byte-for-byte, never modified, renamed or regenerated, and check this by comparing byte hashes in CI. The one exception is the visible and renderable flags, which are cleared so physics meshes are not drawn (Matt's decision, 17 Dec 2026). (Source: Fixed decisions; Scope rule 3)

TP-FR-7 | M3 | Proposed | Generate kerbs and barriers procedurally from the document's kerb and wall elements. Implemented through node groups from 17 Dec 2026 (TP-FR-36). (Source: Tier 2)

TP-FR-8 | M3 | In progress | Build terrain from the document's heightmap and land cover, and place scatter by rules, merged to keep draw calls inside budget. Built in Blender from 17 Dec 2026 (TP-FR-32, TP-FR-34); the heightmap is optional (TP-FR-40). (Source: Tier 2; Risks)

TP-FR-9 | M1 | In progress | Apply Tier 1 layered materials (asphalt and ground) using CC0 textures. (Source: First spike, step 2)

TP-FR-10 | M1 | Met | Bake ambient occlusion and contact shadows. Lighting is baked; no real-time global illumination. (Source: First spike, step 2; Non-goals)

TP-FR-11 | M2 | Proposed | Provide a sky that fixes the blown-out look of the current export within AC1's limits. (Source: Goals; Tier 1)

TP-FR-12 | M2 | Proposed | Write the visual .kn5 with this project's own writer, tested against the fixtures' .kn5 files (round trip, mesh names, surface keys). From 17 Dec 2026 the writer reads the scene's Game collection (TP-FR-30). (Source: KN5 writer decision)

TP-FR-13 | M2 | Proposed | Produce a base package that loads in vanilla AC1 using stock shaders and standard files only. The physics .kn5 and data/ files are copied from the editor's export. (Source: Fixed decisions: Compatibility)

TP-FR-14 | M2 | Proposed | Keep one small compatibility-profile data file per loader (AC1, Formula Libre) and check every package against it with a validator. (Source: Fixed decisions: Compatibility; Open question 6)

TP-FR-15 | M2 | Proposed | Put CSP features in extension/ config only, so other loaders ignore them and the base package still works. (Source: Goals)

TP-FR-16 | M3 | Proposed | Produce Low, Medium and High presets from one build. (Source: Goals)

TP-FR-17 | M3 | Proposed | Enforce performance budgets (vertices, draw calls, texture memory) as build failures, with the numbers in config. (Source: Goals)

TP-FR-18 | M3 | Deferred | Ingest open elevation and land-cover data (Copernicus DEM, USGS 3DEP, OSM, Sentinel-2) for real-world tracks. Deferred (17 Dec 2026): version 1 is offline and uses only the data in the packet; the ingest code stays. (Source: Goals; Pipeline)

TP-FR-19 | M3 | Superseded by TP-FR-37 | Offer an optional review point: a .blend where hand edits live in a protected collection keyed by element id and survive a rebuild. Superseded by TP-FR-37 (17 Dec 2026). (Source: Pipeline; Risks)

TP-FR-20 | M3 | Proposed | Run the pipeline as stages that each read and write defined artefacts and are cached by an input hash. (Source: Pipeline)

TP-FR-21 | M3 | In progress | Chunk the track by distance along the centreline so a change rebuilds only the chunks it touches. (Source: Pipeline)

TP-FR-22 | M2 | Proposed | Validate the output package as the last stage: names, surface keys, AC limits and the compatibility profile. (Source: Pipeline)

TP-FR-23 | M1 | Met | Write a gap list of what is still missing for a .kn5 export of the Blender result. (Source: First slice done-when)

TP-FR-24 | M1 | Met | Provide a command line: stb-plus validate (a document) and stb-plus inspect (a package), growing to run the pipeline. (Source: Foundation PR)

TP-FR-25 | M4 | In progress | Support hero assets and regional style packs, each a separate pack with its own licence file. (Source: Tier 3; Fixed decisions: Assets)

TP-FR-26 | M5 | Proposed | Support AI-assisted textures and LODs, and tune the presets. Any AI use stays optional. (Source: Tier 4)

TP-FR-27 | Suite | Proposed | Superseded by TP-FR-41 to TP-FR-47 (18 Dec 2026): the editor runs Track Polish itself from File \> Export, so no separate launcher is needed. Original text: provide a launcher that runs STB and Track Polish together. (Source: How the projects relate, point 5)

TP-FR-28 | Suite | Proposed | Provide a live link between the editor and Blender over a local socket, carrying deltas of the same intermediate documents. (Source: How the projects relate, point 5)

TP-FR-29 | Suite | Met | Build a track from a Blender panel (Track Polish tab): pick the editor export, choose region, preset and stages, Build, then Export to AC; the panel and the command line give the same package. (Source: UI slice, PR \#93)

TP-FR-30 | M6 | Proposed | Make the Blender scene the source of truth: the kn5 is exported from the scene's Game collection (baked, merged, LOD meshes and their materials) plus the untouched physics records, and the package is identical to the previous build's before any stage moves. (Source: Blender-first plan; Matt, 17 Dec 2026, TP-114)

TP-FR-31 | M6 | Proposed | Import the packet (schema 0.1.4, SHA256SUMS verified) into the scene as curves, empties, attributes and images carrying element ids: centreline, elements, racingLine with speed and g, heightmap, land cover; physics meshes from physics.meshes, locked and hash-checked. Fields not yet used are listed in the report. (Source: Blender-first plan, TP-115)

TP-FR-32 | M6 | Proposed | Build terrain in Blender: displacement on an adaptive grid, deterministic erosion (Python and numpy run inside Blender with strength, seed and masks exposed), flow, slope and curvature masks, decimation to the ring budget and a baked normal map. Heights come from the heightmap, else the physics ground extended by relief, points and curves, else border extrapolation. (Source: Blender-first plan; erosion decision, Matt, TP-116)

TP-FR-33 | M6 | Proposed | Bake node-graph materials and lighting to the texture slots of the stock AC1 shaders (road ksPerPixelMultiMap_NMDetail, terrain ksMultilayer family), with sun and AO from the track's sky fields or place, or a look-package default. (Source: Blender-first plan, TP-117)

TP-FR-34 | M6 | Proposed | Place vegetation and scatter with Geometry Nodes driven by terrain masks, land cover and scenery bands, once on the final terrain, realised and merged per chunk and material, with near, mid and far LODs (far trees as cross planes). (Source: Blender-first plan, TP-118)

TP-FR-35 | M6 | Proposed | Build the road surface, painted lines and wear as a baked layered material whose wear follows the racingLine attributes (g and speed), falling back to the AI line and then to curvature; painted lines stay in one draw call. (Source: Blender-first plan, TP-119)

TP-FR-36 | M6 | Proposed | Build kerbs, barriers, run-off, service roads and props as node groups and library instances, snapped to the ground, and remove the Python mesh generators they replace only when the replacement passes the same checks (physics conform within 1 cm on the baked road). (Source: Blender-first plan, TP-120)

TP-FR-37 | M6 | Proposed | Keep hand edits in a protected collection keyed by element id that survives a rebuild, and provide Bake and export (phases 4 and 5 only) from an edited .blend, from the panel or headless. Replaces TP-FR-19. (Source: Blender-first plan, TP-121)

TP-FR-38 | M6 | Proposed | Make Low, Medium and High presets change content (LOD distances, scatter density, texture and atlas sizes) from one scene, with budgets measured on a mid-grade PC against Kunos's published AC1 figures (triangles, objects, texture sizes, LOD distances), each preset passing its budget as a build failure. (Source: Blender-first plan, TP-122)

TP-FR-39 | M6 | Proposed | Provide look packages for Desert, Temperate, Forest and Mountain (City after version 2) as data: region and style parameter files, library assets and texture packs choose the look; code does not. (Source: Matt, 17 Dec 2026)

TP-FR-40 | M6 | Proposed | Make every stage process-universal: each declares an ordered list of sources for what it needs and takes the best one present (for example heightmap, then physics ground and relief, then border extrapolation); a missing source lowers fidelity, is reported, and never fails the build; no stage branches on a track's id, name, size or region. (Source: Matt, 17 Dec 2026, hard rule)

### **Track Polish non-functional requirements (TP-NFR)**

TP-NFR-1 | M1 | Met | Process-boundary coupling (reworded 18 Dec 2026, was contract-only coupling between two repositories): blender_plus Python code imports no Rust or Godot code and no editor module. It talks to the editor only through files on disk: the schema, the .kn5 files and the fixtures, and through the command line the editor runs. (Source: Scope rule 1)

TP-NFR-2 | M1 | Met | One schema, owned by the repository (reworded 18 Dec 2026, was never edit the schema here): the published schema is docs/schema/ in this repository; blender_plus keeps no second copy. A schema change is one PR that bumps the version, updates the editor's exporter, the blender_plus reader and the fixtures together, and keeps the old versions beside it. (Source: Scope rule 2)

TP-NFR-3 | M1 | Met | Run on Windows and Linux, with no ksEditor or other Windows-only tools. (Source: Goals)

TP-NFR-4 | M1 | Met | Keep manifest reading, validation, packing and checks in a core library with no bpy import. The Blender layer is a thin plugin over it. From 17 Dec 2026 stages run inside Blender, so the Blender layer is no longer thin: bpy stays banned outside stb_plus.blender and that package grows (TP-NFR-23). (Source: Fixed decisions: Core vs Blender)

TP-NFR-5 | M2 | Proposed | Use only CC0 or similarly permissive assets (Poly Haven, ambientCG, own work), each pack with a licence file, enforced by a CI licence check. No Kunos, Megascans or game-extracted content. (Source: Fixed decisions: Assets; Scope rule 4)

TP-NFR-6 | M1 | Met | Never commit restricted aerial imagery, in particular the Google aerial in the Cholla Ridge approval file, or anything derived from it. A packet's aerial photo is a transient build input: it is used fully when building and testing a track (including as a ground colour source), read from the project files or a local path, and never saved to the repository. Reworded 17 Dec 2026 from "never include". (Source: Scope rule 5)

TP-NFR-7 | M2 | Proposed | Respect AC1 limits: 16-bit indices (at most 65,535 vertices per mesh), Y up, metres, AC mesh naming rules. (Source: Context: formats)

TP-NFR-8 | M3 | Proposed | Set budget numbers by measuring on a reference mid-range GPU at a target frame rate (both still to be chosen). Targets are a mid-grade PC and Kunos's published AC1 recommendations (17 Dec 2026); the figures are collected in TP-122. (Source: Goals; Open question 8)

TP-NFR-9 | M1 | Met | Hold every PR to the gates from the first PR: unit tests for every function, 90% line coverage with every function run, lint and format, strict type checking, size limits, doc comments and step comments, and no hard-coded values. (Source: Dev standards)

TP-NFR-10 | M1 | In progress | Run CI on Linux and Windows for every PR, with required checks before merge. (Source: Dev standards; Process)

TP-NFR-11 | M1 | In progress | Manage memory and resources with no leaks: files and archives are closed after use, Blender data blocks are freed. (Source: Context: standards)

TP-NFR-12 | M1 | Met | Treat every input file as untrusted: zip path and size limits, bounds checks in binary readers, clear errors on malformed input. (Source: Dev standards: parsing untrusted input)

TP-NFR-13 | M1 | Met | Pin the toolchain: Blender 5.2 LTS with its bundled Python, downloaded with a checksum, documented in the repository. (Source: Open question 5; DECISIONS.md)

TP-NFR-14 | M1 | In progress | Keep secrets, tokens, private links, thread URLs, machine names and paths out of the repository. (Source: Scope rule 6)

TP-NFR-15 | M1 | In progress | Call the simulator "Formula Libre" everywhere, never "AJ". (Source: Fixed decisions: Terminology)

TP-NFR-16 | M1 | In progress | Trace work: every tracker task, PR and test cites the requirement IDs it covers. (Source: Dev standards)

TP-NFR-17 | M1 | Proposed | Keep the design open to the suite phase: stable element ids, a message API in the core and ID-keyed hand edits. (Source: How the projects relate, point 5)

TP-NFR-18 | M2 | Proposed | Test in AC and Formula Libre only on Matt's PC, supervised and agreed in advance. (Source: Context: collaboration)

TP-NFR-19 | M1 | In progress | Keep the source of truth one-way: Blender never writes back to the editor's export. (Source: Fixed decisions: Source of truth)

TP-NFR-20 | M1 | Met | Keep the project proprietary, all rights reserved, as set out in LICENSE. Third-party components keep their own licences, listed in THIRD_PARTY_NOTICES.md. (Source: Decision by Matt, 16 Dec 2026)

TP-NFR-21 | M3 | In progress | Check what the pipeline draws with deterministic pictures (flat colours, no anti-aliasing, fixed size, software GL) compared in CI with goldens made on CI's own runner, by a per-channel tolerance and a bad-pixel share, with a deliberately wrong picture that must fail. (Source: Dev standards: Testing, visual regression)

TP-NFR-22 | M6 | Proposed | Give every Geometry Nodes and shader node group a declared input and output contract (name, type, range, default) checked in CI and at least one build test. Node graphs are exempt from the file-length, function-length, complexity and per-function test rules; Python keeps all of them. (Source: Dev bible amendment, Matt, 17 Dec 2026)

TP-NFR-23 | M6 | Proposed | Run the main test suite inside the pinned headless Blender in CI (the bpy ban outside stb_plus.blender stays and that package carries the coverage rule). Test stages by what they produce. Compare baked images within a tolerance and meshes exactly; fix seeds, pin Blender and use CPU Cycles so output is deterministic. (Source: Dev bible amendment, Matt, 17 Dec 2026)

TP-NFR-24 | M6 | Proposed | Keep node groups and materials in versioned .blend library files, and keep every binary (libraries, packs, textures) in one dedicated area of the repository, so it can move to Git LFS or Perforce without touching anything else. (Source: Dev bible amendment, Matt, 17 Dec 2026)

TP-NFR-25 | M6 | Proposed | Universality (hard rule): no system design or process is specific to Cholla Ridge, Larkspur Downs or any fixture; library assets, texture packs, look packages and presets may be. Reviewers reject fixture-specific logic; stages are tested on the full range of inputs, with synthetic cases where no fixture exists. (Source: Matt, 17 Dec 2026)

### **Track Polish non-goals and open questions**

Non-goals: replacing the editor or its physics meshes; Kunos, Megascans or other non-redistributable assets; real-time global illumination; remote elevation and land-cover fetches in version 1 (the ingest code stays, out of V1); a City look package before version 2.

Open question 1: Formula Libre compatibility profile (TP-FR-14): which shaders, UV sets, vertex colours, LODs and extension files it reads. Until answered, build to the AC1 spec only (Matt, 17 Dec 2026).

Open question 2: Budgets (TP-NFR-8): reference GPU, target frame rate, draft-update latency and longest supported track. Partly answered 17 Dec 2026: a mid-grade PC with Kunos's AC1 recommendations; the figures are still to be collected (TP-122).

Open question 3: Suite (TP-FR-27, TP-FR-28): companion Blender window or embedded, and whether to bundle Blender or download a pinned release.

Open question 4: Public fixtures: whether using the Aurelia and Cholla fictional test tracks in a public repository is fine.

## **Project tracking and repo setup**

Work is tracked in the Sim Track Builder project tracker, a Google Sheet with one row per task: milestone, requirement area, requirement IDs, status, owner and links, plus a column for questions for Matt and one for his answers. The repository is matt-steele/sim-track-builder.

**Setup (M0)**

  - ☑ Spin the repository off from Racing Line Simulator at commit 5cffee8. Done: matt-steele/sim-track-builder.
  - ☑ CI (lint, type check, unit, property, E2E, size check) and a pull request template carried over.
  - ☑ Requirements doc and project tracker created (this document and the tracker).
  - ☐ Link this document and the tracker from the README.
  - ☐ Set up the desktop app build (Godot export plus the Rust module through godot-rust) for Windows and Linux in CI, with downloads on each release.
  - ☑ Remove leftover references from the original codebase (PR 1, merged).

**Working rhythm**

  - This document is the source of truth for requirements. Changes are made here first, then reflected in the tracker.
  - One project thread per milestone, with pull requests linked from the task's row in the tracker.
  - From M3 on, each milestone ends with an export driven on Formula Libre. Whenever Matt gives testing notes, this document and the tracker are updated to match (Matt, Dec 15). Known issue, deferred and not to be worked yet: a collision bump in Formula Libre on the oval, suspected to come from the AC_ marker cube meshes (Matt, Dec 15).

## **Open questions and decisions**

  - ☑ Language and stack: decided (Matt, Dec 14) as a standalone Godot 4.7 app with a GDScript UI and a Rust core through godot-rust, with no browser build. Matt's earlier steer: TypeScript was fine if it did not hamper heavy work, the tool must run on Windows and Linux, and Godot's editor itself is not an authoring tool, so the app is built on Godot as an engine rather than inside its editor. See the architecture decision doc.
  - ☑ **What AC1 means:** the original Assetto Corsa track format, not ACC or AC EVO, confirmed by the Mugello reference track Matt shared (Dec 14). The AC format section lists what it contains.
  - ☑ **Formula Libre setup:** Formula Libre is a custom simulator built on Godot, with its own shading, that runs AC1 content. Exports target the AC1 format itself, not Custom Shaders Patch extras (Matt, Dec 14). From the Formula Libre developer (Dec 14): its AC1 loader can run without Godot and headless, so it can check exports automatically; it renders with Godot shaders, not AC shaders, reading a few AC shader parameters to drive them; it runs on Godot 4.7 today and should work on 4.8; and a track exported for AC1 also drives in Assetto Corsa itself. Formula Libre remaps AC shader settings internally, with custom shaders only for cars (Matt, Dec 14). Because this tool will be Formula Libre's official track authoring tool, we provide the environment and track shaders and their AC mapping, and Formula Libre adopts them (Matt, Dec 15).
  - ☑ **How to produce the .kn5:** written directly by the tool, with no ksEditor. Building a track from scratch to a finished folder needs no other tools (Matt, Dec 14).
  - ☑ **AI line source:** auto-generated the same way the tool does today, and editable with the line tools already in the app (Matt, Dec 14).
  - ☑ **Generative environment:** fully generative, from source reference images, publicly available elevation data and prompts: reasonable topography, a good-sized library of trackside objects and a tree-card generator (Matt, Dec 14). Update (Dec 14): generation is procedural and offline in the app, as in Blender, with no LLM needed; the location generator picks from a library of pre-generated objects, and an LLM connection is entirely optional (ENV-5).
  - ☑ **Textures and assets:** openly available, free-to-use sources first; otherwise we generate our own library with generative AI (Matt, Dec 14). Converting to DDS happens in the app.
  - ☑ **Audience:** development for the Formula Libre team for now; later a wide-release toolkit for modders building their own ecosystems (Matt, Dec 14).
  - ☑ **Hosting:** no hosted processing. Matt prefers local processing, ideally a fully self-contained application, over Cloudflare Pages, to avoid hosting costs for large assets (Matt, Dec 14). Standalone Godot app with a Rust core and no browser build (Matt, Dec 14).
  - ☑ **Requirement IDs:** carried IDs (TRK, VIZ, PREF, NFR) keep their existing numbers, as the README does; new areas are SURF, MESH, EXP, AI and ENV.
  - ☑ **Product direction (Matt, Dec 14):** top-down layout with physically accurate dimensions forms the 2D base for a 3D track, exported in the AC format; the 2D tools will grow, with extensive 3D surface controls for elevation, camber and surface attributes, and generative tools fill in landscaping and sky. Answers (Dec 14): a bare end-to-end export comes first and the plan builds from there (see Milestones), and the grid and pit boxes get a robust system the user controls (SURF-4).