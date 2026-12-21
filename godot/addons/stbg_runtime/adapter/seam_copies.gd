## Appends copies of a surface's vertices (STBG-29): the start-line seam fix gives the low corners
## of a triangle that crosses the line a second vertex, one lap on in UV2, so each copy carries
## the same position, normal, colour and UVs as its source. Adapter layer: depends on no other
## add-on layer.
extends RefCounted

## Floats per vertex in the arrays that do not hold one value per vertex (the tangent's x, y, z
## and sign), by array slot.
const STRIDES := {Mesh.ARRAY_TANGENT: 4}


## `arrays` (a surface's arrays, as `surface_get_arrays` gives them) with vertex `copies[i]`
## repeated at the end for each `i`, and `indices` as the triangle list. Arrays the surface
## does not have stay empty.
static func append(arrays: Array, copies: PackedInt32Array, indices: PackedInt32Array) -> Array:
	var grown := arrays.duplicate()
	for slot in range(Mesh.ARRAY_MAX):
		if slot == Mesh.ARRAY_INDEX or grown[slot] == null or grown[slot].size() == 0:
			continue
		grown[slot] = _grown(grown[slot], copies, STRIDES.get(slot, 1))
	grown[Mesh.ARRAY_INDEX] = indices
	return grown


## `values` with the `stride` entries of each source vertex in `copies` added at the end.
static func _grown(values: Variant, copies: PackedInt32Array, stride: int) -> Variant:
	var extended: Variant = values.duplicate()
	for source in copies:
		for part in range(stride):
			extended.append(values[source * stride + part])
	return extended
