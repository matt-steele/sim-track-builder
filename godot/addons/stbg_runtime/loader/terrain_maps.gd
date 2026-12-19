## Turns a manifest's terrain maps into the plain arrays the terrain features need: height
## samples checked against the grid, and the control words Terrain3D stores per cell (base
## slot, overlay slot, blend weight and hole flag; docs/stbg/0.2.0 FORMAT.md "Terrain").
## Loader layer: engine-free, works on byte arrays only.
extends RefCounted

## Terrain3D control word bit positions (its `enc_*` helpers) and field widths.
const BASE_SHIFT := 27
const OVERLAY_SHIFT := 22
const BLEND_SHIFT := 14
const HOLE_SHIFT := 2
## Most material slots a Terrain3D control word can address (5 bits).
const MAX_SLOTS := 32
## Bytes per pixel of an RGBA8 image, and of a float32.
const RGBA_BYTES := 4
const FLOAT_BYTES := 4


## The control word for one cell: `base` and `overlay` slot numbers, `blend` 0 to 255 and
## whether the cell is a `hole`. Slots are masked to the 5 bits the word has room for.
static func control_word(base: int, overlay: int, blend: int, hole: bool) -> int:
	var word := (base & (MAX_SLOTS - 1)) << BASE_SHIFT
	word |= (overlay & (MAX_SLOTS - 1)) << OVERLAY_SHIFT
	word |= (blend & 0xFF) << BLEND_SHIFT
	word |= int(hole) << HOLE_SHIFT
	return word


## The control words of every cell as float32 bit patterns (Terrain3D keeps its control map
## in a float image), as raw bytes. `material_rgba` is the material map as RGBA8 bytes (slot
## in R, overlay in G, blend in B); `holes` is the hole map as one byte per cell, or empty
## for no holes. Returns an empty array when the sizes do not match `cells`, or when a slot
## number is not below `slot_count`.
static func control_bytes(material_rgba: PackedByteArray, holes: PackedByteArray, cells: int, slot_count: int) -> PackedByteArray:
	if material_rgba.size() != cells * RGBA_BYTES or (not holes.is_empty() and holes.size() != cells):
		return PackedByteArray()
	var out := PackedByteArray()
	out.resize(cells * FLOAT_BYTES)
	for cell in range(cells):
		var at := cell * RGBA_BYTES
		var base := material_rgba[at]
		var overlay := material_rgba[at + 1]
		if base >= slot_count or overlay >= slot_count:
			return PackedByteArray()
		var hole := not holes.is_empty() and holes[cell] != 0
		out.encode_u32(cell * FLOAT_BYTES, control_word(base, overlay, material_rgba[at + 2], hole))
	return out


## Checks a decoded height array against a `width` x `rows` grid: the right length and every
## sample finite. Returns the problem as text, or an empty string when it is fine.
static func height_problem(heights: PackedFloat32Array, width: int, rows: int) -> String:
	if heights.size() != width * rows:
		return "terrain height has %d samples, the manifest's size needs %d" % [heights.size(), width * rows]
	for value in heights:
		if is_nan(value) or is_inf(value):
			return "terrain height holds a sample that is not a finite number"
	return ""
