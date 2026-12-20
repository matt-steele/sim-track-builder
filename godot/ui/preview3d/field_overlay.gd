## The terrain field overlay in the 3D preview (vegetation design note, phase 1): the
## topographic wetness or the solar load drawn as coloured ground over the land, so the maps the
## plant placement rules will read can be checked by eye. This node only draws; TrackSession
## (Rust) works the fields out and builds the mesh.
extends MeshInstance3D

## The kind name that means no overlay.
const OFF := ""

## The kind drawn now, or OFF.
var kind := OFF
## What the last attempt to draw said went wrong, or "".
var error := ""


func _init() -> void:
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.vertex_color_use_as_albedo = true
	m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.cull_mode = BaseMaterial3D.CULL_DISABLED
	material_override = m
	visible = false


## Draws overlay `new_kind` of `session`'s ground, or hides the overlay for OFF. Returns the
## error, or "".
func show_kind(session: TrackSession, new_kind: String) -> String:
	kind = new_kind
	error = ""
	mesh = null
	visible = false
	if kind == OFF or session == null:
		return error
	var data: Dictionary = session.terrain_field_overlay(kind)
	error = data.get("error", "")
	if error != "":
		return error
	mesh = array_mesh(data)
	visible = mesh != null
	return error


## An ArrayMesh from the `positions`, `colours` and `indices` the session returns, or null
## when there are no triangles.
static func array_mesh(data: Dictionary) -> ArrayMesh:
	var indices: PackedInt32Array = data.get("indices", PackedInt32Array())
	if indices.is_empty():
		return null
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = data["positions"]
	arrays[Mesh.ARRAY_COLOR] = data["colours"]
	arrays[Mesh.ARRAY_INDEX] = indices
	var built := ArrayMesh.new()
	built.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return built
