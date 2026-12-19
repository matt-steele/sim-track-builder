## Draws the manifest's instance sets (trees, rocks, signs) with one multimesh per set
## (STBG-FR-12, STBG-FR-15). Features layer.
extends RefCounted

const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const BinaryBuffers := preload("res://addons/stbg_runtime/loader/binary_buffers.gd")
const MeshFeature := preload("res://addons/stbg_runtime/features/mesh_feature.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")


## Adds a `MultiMeshInstance3D` per instance set to its chunk in `chunks`. Sets whose buffer
## or mesh cannot be read are added to `errors`. Returns the number of instances drawn.
static func add_all(manifest: Dictionary, folder: String, chunks: Dictionary, errors: Array[String]) -> int:
	var drawn := 0
	var files := _mesh_files(manifest)
	for entry: Dictionary in manifest["instances"]:
		var node := _build(entry, folder, files, errors)
		if node == null:
			continue
		chunks[entry["chunk"]].add_child(node)
		drawn += int(entry["count"])
	return drawn


## One instance set as a node, or null when its buffer or mesh failed (reason in `errors`).
static func _build(entry: Dictionary, folder: String, files: Dictionary, errors: Array[String]) -> MultiMeshInstance3D:
	# The buffer file first: a wrong header or size is an error naming the file.
	var path := PackagePath.join(folder, entry["file"], errors)
	if path.is_empty():
		return null
	var decoded := BinaryBuffers.decode_instances(FileAccess.get_file_as_bytes(path), int(entry["count"]))
	if decoded.is_empty():
		errors.append("%s: not a valid instance buffer for %d instances" % [path, entry["count"]])
		return null
	# The best level of detail (first in mesh_lods) is the one drawn.
	var mesh_id: String = entry["mesh_lods"][0]
	var mesh_path := PackagePath.join(folder, files.get(mesh_id, ""), errors)
	var mesh := MeshFeature.load_first_mesh(mesh_path, errors) if not mesh_path.is_empty() else null
	if mesh == null:
		return null
	var node := MultiMeshInstance3D.new()
	node.name = entry["id"]
	node.multimesh = Adapter.make_multimesh(mesh, decoded["count"], decoded["transforms"])
	return node


## Mesh id to its file path, for resolving `mesh_lods`.
static func _mesh_files(manifest: Dictionary) -> Dictionary:
	var files := {}
	for mesh: Dictionary in manifest["meshes"]:
		files[mesh["id"]] = mesh["file"]
	return files
