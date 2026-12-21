# The tools

Each tool in the dock opens a card. The dock groups them as Layout, Shape, Surfaces and
Race; the key in brackets opens the tool, and `Ctrl+K` finds any of them by name. Most cards
have an **Edit** switch (for example *Edit kerbs*): while it is on, clicks on the map or road
add and move that card's objects. Every change can be undone with `Ctrl+Z`.

| Group | Tools |
| --- | --- |
| Layout | [Track](#track) (1), [Background photo](#background-photo) (B) |
| Shape | [Elevation](#elevation) (H), [Road profile](#road-profile) (C), [Road edges](#road-edges) (N) |
| Surfaces | [Kerbs](#kerbs) (K), [Drivable areas](#drivable-areas) (A), [Land terrain](#land-terrain) (T), [Walls](#walls) (W), [Trees](#trees) (V), [Decor](#decor) (D) |
| Race | [Racing line](#racing-line) (L), [Pit lane](#pit-lane) (P), [Grid and pits](#grid-and-pits) (G), [Timing](#timing) (S) |

Also covered below: [Trace the road](#trace-the-road), [Export settings](#export-settings),
[Problems](#problems) and the [3D preview](#3d-preview).

## Track

Whole-track settings above the **Elements** list.

- **Auto-close**: joins the open ends with a corner, a straight and a corner, then closes
  the circuit. Pressing it again re-solves the pieces it made; Undo removes them.
- **Reverse direction**: drives the same road the other way (arrows on the map show it).
- **Point-to-point**: an A-to-B track such as a hill climb or sprint. It exports with a start
  gate near the first end and a finish gate before the last, and no lap. Turning it on opens
  a closed circuit.
- **Track width** (**All widths**): one width applied to every element.
- **White edge line**: paints the 5 inch white line along both road edges. Turn it off for a
  club track without one.
- **Bridge** and **Tunnel**: where one stretch of road passes over another, the upper road
  gets a deck, parapets, abutments and optional piers; give the tunnel a wall thickness and
  the lower road is roofed. A size of 0 leaves that part out.
- **Move pit lane to the start**: slides the pit lane along the track so its middle sits at
  the start line.
- **Elements**: the list of road pieces. **Add at end**, **Insert before**, **Duplicate**,
  **Split** (**Split here** on the map), **Delete**, and **Up** and **Down** to reorder.

Selecting an element shows its settings:

- **Type**: *Straight* or *Corner*.
- **Straight**: **Length** and **Width**, with **Automatic length** to let Auto-close solve it.
- **Corner**: **Direction** (Left or Right), **Degrees** of turn, **Radius** (from Hairpin to
  Fast; the corner's length follows from it), **Apex** (Single or Double), **Radius change** (Decreasing to Increasing)
  and **Width change** (Narrows to Widens).
- **Start/finish here** (on a straight): puts the start line there. Drag the checkered line to
  slide it.
- **Corner name**: a label for the corner, shown on the map.
- **Road profile on this element**: **Camber this corner** banks the corner into its turn,
  with a **Ramp each side**; **Apply to element** writes it.
- The whole layout also has **All widths** and **Rotation**.

## Background photo

Traces a real place. **Add photo...** (or **Replace photo...**) loads an aerial photo or
plan; **Show photo**, **Opacity**, **Lock in place** and **Edit on map** (move, scale and turn
it) control how it sits under the road. **Set scale from two points**: click two points on the
photo, type their real distance and press **Apply scale**. **Remove** drops it. The photo's
rights are asked about when you add it. See also [Trace the road](#trace-the-road).

## Elevation

Hills along the lap, set with points on the left and right road edges. **Edit points** then
click the road (in the 3D preview or the Elevation view) to **Add point**; drag a point's knob
for **Height** and its arrow for grade, and set its **Position along the lap** (**Distance**)
in the fields. **Link edges** moves both edges together; unlink them to bank the road with the
**Left edge** and **Right edge** heights. **Fit view** frames the whole lap. The card shows the
grade in and out of the selected point. With no points the road is flat.

## Road profile

The road's cross-section along its length. The **Default profile** applies everywhere; **Add
slice** (click the road) adds a slice at a distance with its own curve. In a slice, drag a
point to shape the surface across the road (double-click to add one) or use **Remove point**;
**Copy curve** and **Paste curve** move a shape between slices, **Duplicate ahead** repeats a
slice further on, **Remove slice** deletes it. Use this for crowns, camber and banking.

## Road edges

Moves the road's edges away from the straight-line layout. **Edit road edges** then click
beside the road to **Add edge point**; drag points to wander the edge. With no points the
edges follow the layout.

## Kerbs

**Place default kerbs** puts kerbs on the corners; **Add kerb** (click the map beside an edge)
adds one by hand. Each kerb has **Side** (Left or Right edge), **Profile**, **Width**,
**Height**, **Ribbed** (**Rib height**, **Rib width**, **Rib spacing**) and **Colours**: a list
of colours with **Colour band length**, defaulting to red and white (**Add colour**, **Remove
colour**). **My presets** saves a kerb look for reuse. **Remove kerb** deletes it.

## Drivable areas

Grass, gravel, sand and other surfaces beside the road that cars can drive on. **Place
default areas** adds runoff for you. **Add area** then click beside the track, along the
boundary, and finish to **Make** it; **Add band** makes a strip of a set **Band width**.
**Change surface** swaps the surface; each area shows its **layer** and **Final height**.
**Simplify** drops needless points; **Undo point**, **Cancel**, **Remove area**, **Remove
point** and **Reset to default** fix mistakes. The card warns when an area **does not build**
and says why.

## Land terrain

The ground around the track. **Add point** places a terrain point with a **Radius** and a
height; **Falloff** and **Falloff width** soften its edge. **Generated hills** adds **Rolling
hills** with **Hill size**, **Height**, **Roughness** and a **Seed** (**New seed**).
**Real ground** imports a GeoTIFF with **Import GeoTIFF...**; **Shift east** and **Shift
north** line it up with the track, **Base height** sets the datum, **Replace** and **Remove**
change or drop it. The card reports the **Steepest bank** and **Widest graded gap**. With no
points the land is flat.

## Walls

**Walls and barriers**: **Add wall** then click beside the road where it starts and where it
ends (hold Shift to place it further out; a wall stands 3 m out by default), or **Draw wall on
the map** to click each point and **Finish wall**. **Add curve point** bends a wall. Each wall
has **Left of the road** (side), **Gap from road**, **Height**, its **energy diffusion
layers** (tyre or barrier layers) and **Advertising on the outer layer**.

## Trees

A band of trees beside the road, placed with two clicks (hold Shift to start further out).
Each band has **Left of the road**, **Species mix**, **New trees** and a **Seed**. Trees keep
clear of the road, drivable areas and walls; a band that cannot fit says **does not fit**.

## Decor

Signs and objects around the track. **Add item** (click the map), or **Auto-place** one kind
or **Auto-place all**; **Another layout** reshuffles, and **Apply** accepts it (it keeps your
locked items and says how many it keeps, replaces and adds). Each item has a position and
**Turn (°)**, **Stands on the road or bridge deck**, **Cars collide with it**, **Locked**
(Auto-place leaves it alone) and, for signs, **Sign text**, **Lettering**, **Background** or
**Use a picture...**. **Remove item** deletes it.

## Racing line

The line AI cars follow, set by points. **Edit points** then **Add point** by clicking the
road; drag a point along and across the road (points stay between their neighbours).
**Reset line** recomputes it. AI cars need it; solo driving does not.

## Pit lane

**Add pit lane** adds one beside the selected element. Its parts are the **Pit lane start**,
**Body** elements (**Add body element**) and **Blend point** curves that join it to the track
(**Add blend point**, **Reset curve**). The card reports how many boxes fit and warns when the
pit lane **does not build**. **Remove pit lane** deletes it.

## Grid and pits

Single starting slots and pit boxes. **Add slot** or **Add box** then click the map; select
one to move or **Remove** it, and **Put back** restores an automatic one. **Open the Pit lane
card** jumps to the pit lane. Spawns stand 0.6 m above the ground under them.

## Timing

Laps and sectors. **Place start/finish** or **Use the start/finish line**; **Add separate
timing line** times laps a distance past the start line; **Automatic start/finish** picks the
longest straight. **Use automatic sectors** puts sector lines at a third and two thirds of the
lap; **Add sector line** (click the road) adds your own and **Remove sector line** deletes it.
**Move timing line** slides it along a straight.

## Trace the road

Draw over a background photo and let the app fit a layout: click along the road, tick
**Closed circuit** if it loops, **Remove last point** or **Clear** to redo, then **Fit
layout** to turn the clicks into straights and corners.

## Export settings

The export-related groups, found with the export controls: **Track details** (name, country,
city, description, tags, author, version), **Biome** and **Wall round the edge of the map**
(also in File > Track Info...), **Performance** (Low, Medium or High, with overrides) and the
**Last export** status with **Track id** and **Export into folder**. See [Exporting](export.md).

## Problems

**Export problems** lists everything that cannot be built (kerbs, areas, walls, sectors, an
open road). Click an entry to centre the map on it. Fix them before exporting.

## 3D preview

View 3 shows the track as exported. Drag to orbit; a **Drive** bar runs a camera along the
line (**Play**, **Pause**, **Speed**, jump to the previous or next pit **Box**; there is no
car simulation). **Relief** shades the ground and draws contours (stretch heights to see small
hills; track data is unchanged). **Sky and light** sets **Time of day**, **Weather**, **Cloud
cover**, **Haze**, a **Photo sky**, or **Use a real place** (latitude, longitude, time zone and
date) with a **Golden hour** shortcut.
