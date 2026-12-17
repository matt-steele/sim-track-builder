# Real race tracks: trackside visual reference

What a real circuit looks like from the cockpit and the TV camera, with the sizes and colours a
build needs, and what each item means for an AC1 package. Aim: photoreal, so every entry says
what makes it read as real (wear, dirt, variation), not only its shape. Sources are listed at
the end; numbers without a source are typical values seen across many circuits and are marked
"typical".

## 1. The track surface

| Item | Reference | Build note |
| --- | --- | --- |
| Width | At least 12 m on new permanent circuits; starting grid at least 15 m to the first corner [FIA-O 7.3] | Comes from the document; never re-derive. |
| Cross-fall | 1.5% to 3% on straights; banking at most 10% except ovals [FIA-O 7.5] | Already in the centreline frames. |
| Edge lines | Continuous white lines at least 10 cm wide in anti-skid paint [FIA-O 7.6] | Paint is never pure white: sRGB about 215 to 230, slightly warm, with tyre marks crossing it at corner exits. |
| Fresh asphalt | Near black, even, fine grain; albedo about 0.05 (typical) | sRGB about 45 to 60. Fresh surfaces look almost wet-dark in photos. |
| Aged asphalt | Grey, aggregate showing, albedo about 0.10 to 0.18 (typical) | sRGB about 85 to 115. Most GP tracks are between fresh and aged. |
| Racing line | A darker, smoother band 1.5 to 2.5 m wide where cars run, darkest in braking zones and corner exits (typical) | Bake into the road atlas diffuse (AC1 has no vertex colour): darken 10% to 20% along the AI line, wider and darker into braking zones. |
| Marbles | Loose rubber crumbs and grit just off the line, mid-corner and on the outside of exits (typical) | Speckled dark band outside the line in the atlas; dirtier near kerbs. |
| Paving seams | Longitudinal joints between paver passes, about every 3 to 5 m across the track (typical; echelon paving reduces them [GINGERMAN]) | Faint straight lines along the track in the atlas, slightly darker or lighter. |
| Patches and crack seal | Rectangular resurfaced patches (darker, crisp edges), black bitumen crack sealant in wandering lines on older surfaces (typical) | Patches as darker rectangles in the atlas; crack seal comes "for free" in the `asphalt_sealed` surface (library). |
| Skid marks | Black tyre streaks into braking zones and at corner exits, crossing kerbs and lines | Atlas decals along the AI line, more at the slowest corners. |
| Start/finish and grid | Painted white grid slots (one per car, at least 6 m apart, 8 m in F1 [FIA-O 7.7]), a chequered or white start line, pole marked | Paint as worn decals; grid slots scuffed by launches. |
| Pit lane | At least 12 m wide, with a pit wall and signalling platform [FIA-O 7.9]; often concrete or a different, lighter asphalt; painted speed-limit line, fast lane and working lane | Lighter surface (`asphalt_pit` or concrete), yellow/white lines, oil stains in front of each garage. |

## 2. Kerbs

| Kind | Look | Size (typical unless sourced) |
| --- | --- | --- |
| Flat (apex, exit) | Painted concrete or asphalt, alternating colour blocks | 0.8 to 2 m wide; the Red Bull Ring's were 2 m and the FIA now prefers about 1 m followed by gravel [FIA-RBR] |
| Rumble / serrated | Low ridges across the kerb (sawtooth), loud, shiny paint worn through on the ridges | Height up to about 50 mm |
| Sausage / yellow "bollard" kerbs | Raised rounded rails behind the kerb to stop corner cutting; usually yellow, sometimes orange | About 50 to 150 mm high, in short segments with gaps |
| Double kerb | A flat inner kerb plus a taller outer one, sometimes with a painted strip between | Total 2 to 3 m |
| Negative kerb | Concrete step down to a painted verge or gravel | Flush on the track side |

Colours: red/white is the default (most of Europe, Asia, Americas). Variants seen on real
tracks: green/white or red/green/white (Italy, Brazil), blue/white, yellow/black at some
national tracks, and the FIA's light blue line behind the white line to show track limits
[FIA-RBR]. Real kerbs are never clean: rubber builds up on the red and white blocks at the
apex, paint chips off the edges, and the white blocks go grey-brown first.

Block length: 1 to 2 m per colour block (typical); the editor's kerb UVs use a 2 m repeat.

## 3. Run-off and verges

| Surface | Look | Where |
| --- | --- | --- |
| Compact verge | 1 to 5 m of level ground beside the track, no step [FIA-O 7.6] | Every edge without a kerb. |
| Grass | Mown short near the track, longer and patchier behind; brown wear where cars run wide; dry yellow in summer at Mediterranean tracks | Temperate and Mediterranean tracks. |
| Artificial grass | Green plastic turf (pile 17 to 22 mm), at least 1.8 m flat width, set 5 mm below the track edge [FIA-AG] | Behind kerbs at modern GP tracks; flat, uniform green with slight sheen. |
| Gravel trap | Rounded aggregate in a raked bed, deep enough to stop a car; light grey, tan or white depending on local stone; furrows and tyre ruts where cars went in | Outside fast corners; a 2.5 m strip directly behind the kerb at some exits [FIA-RBR]. |
| Asphalt run-off | Plain asphalt, often painted in bands (green, blue, red) or with abrasive high-friction strips, e.g. the blue and red bands at Paul Ricard [RICARD] | Modern GP tracks; looks flat and clean, with dirt and tyre marks near the track. |
| Run-off depth | Typically 30 to 100 m, mainly on the outside of corners [FIA-O 7.8] | |
| Slope | At most 25% up (not for gravel beds), 3% down [FIA-O 7.6] | |
| Service roads | Old asphalt, chip seal or compacted limestone, with grass growing through the edges (typical) | Behind barriers; links marshal posts and gates. |

## 4. Barriers and fences

| Kind | Look | Size |
| --- | --- | --- |
| Armco (guard rail) | Galvanised steel W-beam, one to three rails on posts; dull grey, darker streaks, scuffs and car paint transfers at impact points | Rail 0.31 m tall (as the editor builds it); posts about 2 m apart (typical). |
| Concrete wall | Precast blocks (2 to 6 m) with visible joints, usually painted white or grey, sometimes with sponsor vinyls (at most 4 m long [FIA-O 10]); black tyre marks along the base | About 1 m high (typical). |
| Tyre wall | Stacks of old tyres bolted together, often fronted by a conveyor belt (black rubber sheet), sometimes painted red/white or wrapped in sponsor banners | Stacks of 3 to 6 tyres. |
| Tecpro / SAFER-style blocks | Interlocking polyethylene blocks, about 1.2 m high and 1 m wide, coloured in alternating bands (commonly red and white, or blue, black and white) [TECPRO] | In runs at the outside of fast corners and braking zones. |
| Debris (catch) fence | Galvanised mesh on posts with cables, at least 3.5 m high, top extension angled 45° toward the track; posts on the side away from the track [FIA-3502] | Reads as a thin grey veil: semi-transparent, posts every few metres, cables catching light. |
| Grass-crete and earth banks | Grass-covered earth banks behind barriers at older tracks (typical) | Shape the terrain behind the barrier line. |

Panels between the track and the first barrier sit at least 3 m from the edge, are at most
1.5 m long each and never metallic [FIA-O 10]. Structures behind the first barrier sit at
least 1 m back [FIA-O 10].

## 5. Trackside furniture and signage

| Item | Look | Size (typical) |
| --- | --- | --- |
| Marshal post | A small hut or platform behind the barrier with a roof, white with an orange or green number board; light panel facing the track on modern tracks [FIA-LIGHTS] | About 2.5 m square, 2.5 to 3 m tall; one at every sight line, often 200 to 400 m apart. |
| Distance (braking) boards | Boards at 300, 200, 100 m (sometimes 50 m, or 150/100/50 at some Grand Prix venues) counting down to the corner at the end of a straight [F1-ANATOMY], only where drivers brake hard; white with black numbers or black with white numbers, often on the outside of the track. Placement here: turn-in of corners of 45 degrees or more on a radius of 160 m or less, at least two boards, 50 m added before hairpins (T-91) | Modern boards: a wide, low panel about 1.8 m wide and 0.8 m tall, heavy black digits filling most of it, at the track's edge in front of the barrier (Matt's reference photo, T-92); older boards about 1 m wide on a post. |
| Corner number signs | Small boards with the turn number | 0.6 to 1 m. |
| Advertising hoardings | Boards behind barriers and on bridges, sponsor bands along walls | Boards 1 to 1.5 m tall; temporary panels at most 1.5 m long [FIA-O 10]. |
| Overhead gantries | Start/finish light gantry, timing line, bridges | Clearance at least 4.5 m; light panels at least 2.5 m above the track [FIA-O 10]. |
| Floodlight / camera poles | Steel poles with camera platforms, cable runs | 10 to 30 m. |
| Cones and plastic bollards | Orange cones at pit entry or chicane escape roads | 0.5 to 0.75 m. |
| Kerb-side fixtures | Timing loops (thin dark lines across the track), drain grates, manhole covers | |

Use only fictional sponsors or generic text: no real brands or logos in any library asset.

## 6. Buildings and spectator areas

- **Pit building:** long, low, flat-roofed block with roller-shutter garages (each about 6 m
  wide), glass race-control and hospitality floors above, often 2 to 4 storeys. Modern ones have
  big glazing and cantilevered roofs (typical; see COTA and Yas Marina).
- **Grandstands:** permanent concrete or steel stands with a roof (main straight), and
  temporary scaffold stands (tubular steel, plastic seats, blue/grey/white) on the outside of
  big corners [NUSSLI, GL]. From the car they read as layered horizontal bands of seats with a
  dark underside.
- **Spectator banks:** grassy slopes with fences, sometimes terraced.
- **Paddock:** large flat concrete or asphalt area with trailers and tents (dressing only).
- **Bridges:** footbridges with sponsor panels; cast a hard shadow band across the track.

## 7. Vegetation by region

| Region | Real tracks | Ground | Trees and shrubs | Season cues |
| --- | --- | --- | --- | --- |
| Temperate, wet (NW Europe) | Spa, Nürburgring, Silverstone, Zandvoort (dunes) | Lush green grass, mown near the track, longer behind; wet dark soil | Dense deciduous and conifer forest (spruce, beech, oak, birch); hedgerows; dune grass at coastal tracks | Saturated greens; spring/summer in races. |
| Alpine | Red Bull Ring | Steep green meadows | Spruce and larch forest on the slopes | Rock outcrops above the tree line. |
| Mediterranean | Barcelona, Mugello, Imola, Portimão, Paul Ricard, Monza (parkland) | Dry yellow-green grass in summer, red or ochre soil, limestone | Umbrella and Aleppo pine, cypress, olive, holm oak, maquis scrub | Dusty, hazy, bleached colours. |
| Arid / desert | Bahrain, Yas Marina, Losail, Las Vegas outskirts | Sand and gravel, almost no grass outside irrigated areas | Date palms in irrigated areas only, sparse low shrubs | Strong sun, very light ground, haze. |
| Subtropical / humid | Suzuka, Interlagos, Sepang, Miami | Rich green grass, red clay soil (Brazil, Malaysia) | Broadleaf evergreen, palms, bamboo | Wet sheen, deep shadows. |
| North American | COTA, Laguna Seca, Road America, Watkins Glen | Dry golden grass (California, Texas) or green (Wisconsin, New York) | Oak savannah and live oak (CA, TX), mixed deciduous forest (Midwest, NE) | Golden summer grass in the west. |
| Australian | Bathurst, Phillip Island | Dry grass, eucalypt leaf litter, red-brown soil | Eucalyptus with pale bark | Blue-green leaves, harsh light. |

Trees are the single biggest photoreal cue on most tracks: a believable forest edge (varied
heights, mixed species, darker underside, no repeating silhouette) matters more than a single
detailed tree. Keep a mown band of grass between the track and the tree line.

## 8. What makes it read as photoreal (priority order)

1. **Lighting and AO**: baked AO under barriers, kerbs, trees and buildings; no flat, unshaded
   ground. Already started (road AO); extend to terrain and props.
2. **Macro variation**: no visible tiling. Break every tiled detail with a low-frequency colour
   variation in the macro diffuse (patchy grass, darker damp areas, lighter dry ones).
3. **Wear where cars go**: rubbered line, marbles, skid marks, worn kerbs, tyre tracks in gravel
   and on the grass at corner exits.
4. **Correct brightness**: albedo in real ranges (section 1); AC overexposes bright textures,
   so keep paint and concrete below sRGB 230.
5. **Dense, varied edges**: tree lines, fences, posts, hoardings and marshal posts give scale
   and parallax.
6. **Small details**: drains, timing loops, cable runs, cones, signage.

## Sources

- [FIA-O] FIA International Sporting Code, Appendix O, 2025 edition, articles 7 and 10:
  <https://www.fia.com/sites/default/files/appendix_o_2025_published_15.01.2025.pdf>
- [FIA-3502] FIA Standard 3502-2018, Debris fences:
  <https://www.fia.com/sites/default/files/fia_standard_3502-2018_debris_fences.pdf>
- [FIA-AG] FIA guidelines for artificial grass (draft, 2011):
  <https://www.fia.com/sites/default/files/regulation/file/Guidelines_Artif%20Grass_DRAFT_2011.pdf>
- [FIA-RBR] FIA, "Ringing the changes: how the FIA is finding the limit at the Red Bull Ring":
  <https://www.fia.com/news/f1-ringing-changes-how-fia-finding-limit-red-bull-ring-thanks-key-circuit-updates>
- [FIA-LIGHTS] FIA light signalisation systems:
  <https://www.fia.com/sites/default/files/12.07.30_light_signalisation_systems_issue_01.pdf>
- [TECPRO] Tecpro barrier: <https://en.wikipedia.org/wiki/Tecpro_barrier>
- [F1-ANATOMY] The anatomy of a Formula One circuit (marker boards 300, 200, 100, 50 m from the corner): <https://blackswanmoments.wordpress.com/2016/01/08/the-anatomy-of-a-formula-one-circuit/>
- [RICARD] Circuit Paul Ricard: <https://en.wikipedia.org/wiki/Circuit_Paul_Ricard>
- [GINGERMAN] Echelon paving at GingerMan Raceway:
  <https://www.forconstructionpros.com/asphalt/article/12107285/with-echelon-paving-gingerman-raceway-gets-the-green-flag>
- [NUSSLI] Temporary grandstands at the Spanish Grand Prix:
  <https://www.nussli.com/en/projects/f1-grand-prize-of-spain-barcelona>
- [GL] Temporary motorsport structures: <https://glevents.co.uk/solutions/sporting-events/motorsport>
