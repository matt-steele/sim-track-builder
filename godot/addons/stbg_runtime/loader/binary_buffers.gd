## Decodes the two binary files a .stbg holds: instance buffers (`STBI`, docs/stbg/0.3.0
## FORMAT.md "Instance buffers") and the road surface grid (`STBR`, "Road surface").
## Little-endian, read without conversion (STBG-FR-12). Loader layer: engine-free.
extends RefCounted

## Magic of an instance buffer file.
const INSTANCE_MAGIC := "STBI"
## Magic of a road surface grid file.
const ROAD_MAGIC := "STBR"
## Size of the header both files start with, in bytes.
const HEADER_BYTES := 16
## Floats in one instance transform (a 3x4 matrix).
const FLOATS_PER_INSTANCE := 12
## Size of one float32, in bytes.
const FLOAT_BYTES := 4
## Surface id meaning "off the road" in a road grid.
const NO_SURFACE := 255


## Decodes an instance buffer. Returns `{"count": int, "transforms": PackedFloat32Array}`,
## or an empty dictionary when the bytes are not a valid buffer for `expected_count` instances.
static func decode_instances(bytes: PackedByteArray, expected_count: int) -> Dictionary:
	# Header: magic, layout version (u16 x2), count (u32), floats per instance (u32).
	if not _has_magic(bytes, INSTANCE_MAGIC):
		return {}
	var count := bytes.decode_u32(8)
	if count != expected_count or bytes.decode_u32(12) != FLOATS_PER_INSTANCE:
		return {}
	# The file is exactly the header plus one 12-float matrix per instance.
	if bytes.size() != HEADER_BYTES + FLOAT_BYTES * FLOATS_PER_INSTANCE * count:
		return {}
	var floats := bytes.slice(HEADER_BYTES).to_float32_array()
	return {"count": count, "transforms": floats}


## Decodes a road surface grid. Returns `{"columns", "rows", "heights", "surfaces"}`, or an
## empty dictionary when the bytes do not match `columns` x `rows`.
static func decode_road_grid(bytes: PackedByteArray, columns: int, rows: int) -> Dictionary:
	# Header: magic, layout version, columns (u32 at 8), rows (u32 at 12).
	if not _has_magic(bytes, ROAD_MAGIC):
		return {}
	if bytes.decode_u32(8) != columns or bytes.decode_u32(12) != rows:
		return {}
	# Heights (f32) then surface ids (u8), both column-major: each cross-section is contiguous.
	var cells := columns * rows
	if bytes.size() != HEADER_BYTES + (FLOAT_BYTES + 1) * cells:
		return {}
	var heights := bytes.slice(HEADER_BYTES, HEADER_BYTES + FLOAT_BYTES * cells).to_float32_array()
	var surfaces := bytes.slice(HEADER_BYTES + FLOAT_BYTES * cells)
	return {"columns": columns, "rows": rows, "heights": heights, "surfaces": surfaces}


## True when `bytes` is long enough for a header and starts with `magic`.
static func _has_magic(bytes: PackedByteArray, magic: String) -> bool:
	return bytes.size() >= HEADER_BYTES and bytes.slice(0, magic.length()).get_string_from_ascii() == magic
