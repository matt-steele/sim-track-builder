## Turns the mesh dictionaries TerrainPreview returns (`positions`, `normals`,
## `uvs`, `indices`) into Godot meshes. The Rust core already gives Godot's
## winding, so nothing is reordered here.
extends RefCounted


## An ArrayMesh with one triangle surface, or null when the dictionary has no triangles.
static func array_mesh(data: Dictionary) -> ArrayMesh:
	var indices: PackedInt32Array = data.get("indices", PackedInt32Array())
	if indices.is_empty():
		return null
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = data["positions"]
	arrays[Mesh.ARRAY_NORMAL] = data["normals"]
	arrays[Mesh.ARRAY_TEX_UV] = data["uvs"]
	arrays[Mesh.ARRAY_INDEX] = indices
	var mesh := ArrayMesh.new()
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	return mesh


## A plain material of the given colour; `unshaded` for overlays such as handles.
static func material(colour: Color, unshaded := false) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = colour
	if unshaded:
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
		m.no_depth_test = true
	return m
