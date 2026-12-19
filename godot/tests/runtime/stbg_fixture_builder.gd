## Builds real .stbg package folders for tests and the runtime CI job (STBG-11): each
## published example manifest, plus a richer variant with instances and a level-of-detail
## group, with every file they name written as a valid glTF, PNG, EXR or binary buffer. No
## binary fixture is committed; the files are made on demand.
extends RefCounted

## Folder under `docs/stbg/<version>/examples/` holding the published example, and its name.
const EXAMPLE_FILE := "examples/minimal.manifest.json"
## Instance transforms in the richer fixture, and the id of the mesh they draw.
const VARIANT_INSTANCES := 3
const VARIANT_SPECIES := "rock"
## Side of the generated textures, in pixels.
const TEXTURE_SIZE := 4
## Half the side of the generated quad, in metres.
const QUAD_HALF := 5.0
## Header bytes shared by both binary files, and their magics.
const HEADER_BYTES := 16
const FLOATS_PER_INSTANCE := 12


## The repository's `docs/stbg` folder, found from the Godot project folder (`godot/`).
static func docs_root() -> String:
	return ProjectSettings.globalize_path("res://").path_join("../docs/stbg").simplify_path()


## Deletes the folder `path` and everything in it (test clean-up).
static func remove_tree(path: String) -> void:
	for file in DirAccess.get_files_at(path):
		DirAccess.remove_absolute(path.path_join(file))
	for sub in DirAccess.get_directories_at(path):
		remove_tree(path.path_join(sub))
	DirAccess.remove_absolute(path)


## Writes every fixture package under `out_dir` (one `<name>.stbg` folder each) from the
## examples found under `docs_root` (the repository's `docs/stbg`). Returns the folders.
static func build_all(docs_root: String, out_dir: String) -> Array[String]:
	var folders: Array[String] = []
	if not DirAccess.dir_exists_absolute(docs_root):
		return folders
	for version in DirAccess.get_directories_at(docs_root):
		var path := docs_root.path_join(version).path_join(EXAMPLE_FILE)
		if not FileAccess.file_exists(path):
			continue
		var manifest: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(path))
		folders.append(write_package(manifest, out_dir.path_join("example_%s.stbg" % version)))
		# From 0.2.0 on, also exercise instances and level of detail.
		if str(manifest["format_version"]) >= "0.2.0":
			folders.append(write_package(with_instances(manifest), out_dir.path_join("instances_%s.stbg" % version)))
	return folders


## `manifest` plus a level-of-detail group, a second mesh LOD and an instance set.
static func with_instances(manifest: Dictionary) -> Dictionary:
	var variant: Dictionary = manifest.duplicate(true)
	# A second LOD of the road mesh, switching in at 50 m.
	variant["lod_groups"] = [{"id": "road_lods", "distances_m": [50.0]}]
	var first: Dictionary = variant["meshes"][0].duplicate(true)
	first["lod_group"] = "road_lods"
	var second: Dictionary = first.duplicate(true)
	second["id"] = "%s_lod1" % first["id"]
	second["file"] = "meshes/%s_lod1.glb" % first["id"]
	second["lod"] = 1
	second["collision"] = false
	second["surface"] = null
	variant["meshes"] = [first, second]
	# One instance set drawing the road mesh (a stand-in for a rock) three times.
	variant["instances"] = [{
		"id": VARIANT_SPECIES, "species": VARIANT_SPECIES, "file": "instances/rock_x0_z0.bin",
		"chunk": first["chunk"], "count": VARIANT_INSTANCES, "mesh_lods": [first["id"]], "impostor": null,
	}]
	return variant


## Writes `manifest.json` and every file it names into the new folder `folder`; returns it.
static func write_package(manifest: Dictionary, folder: String) -> String:
	DirAccess.make_dir_recursive_absolute(folder)
	var file := FileAccess.open(folder.path_join("manifest.json"), FileAccess.WRITE)
	file.store_string(JSON.stringify(manifest, "\t"))
	file.close()
	# Textures named by materials, glTF per mesh, then the binary buffers.
	for material: Dictionary in manifest["materials"]:
		for path: String in material.get("maps", {}).values():
			_write_texture(folder.path_join(path))
	for mesh: Dictionary in manifest["meshes"]:
		_write_glb(folder.path_join(mesh["file"]), mesh["materials"].keys())
	for set: Dictionary in manifest["instances"]:
		_write_bytes(folder.path_join(set["file"]), instance_buffer(int(set["count"])))
	if manifest.has("road_surface"):
		var grid: Dictionary = manifest["road_surface"]
		var bytes := road_buffer(int(grid["columns"]), int(grid["rows"]))
		_write_bytes(folder.path_join(grid["file"]), bytes)
	return folder


## The bytes of an instance buffer of `count` identity transforms.
static func instance_buffer(count: int) -> PackedByteArray:
	var bytes := _header("STBI", count, FLOATS_PER_INSTANCE)
	for index in range(count):
		# Identity basis, moved along X so the instances are told apart.
		for value in [1.0, 0.0, 0.0, float(index), 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]:
			bytes.resize(bytes.size() + 4)
			bytes.encode_float(bytes.size() - 4, value)
	return bytes


## The bytes of a flat road grid of `columns` x `rows` cells, all on surface 0.
static func road_buffer(columns: int, rows: int) -> PackedByteArray:
	var bytes := _header("STBR", columns, rows)
	var cells := columns * rows
	# Heights are zero; surface ids follow them.
	bytes.resize(bytes.size() + 4 * cells + cells)
	return bytes


## A 16-byte header: magic, layout 0.1, then two u32 numbers.
static func _header(magic: String, first: int, second: int) -> PackedByteArray:
	var bytes := PackedByteArray()
	bytes.resize(HEADER_BYTES)
	for index in range(magic.length()):
		bytes[index] = magic.unicode_at(index)
	bytes.encode_u16(6, 1)
	bytes.encode_u32(8, first)
	bytes.encode_u32(12, second)
	return bytes


## Writes `bytes` to `path`, making the folder first.
static func _write_bytes(path: String, bytes: PackedByteArray) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var file := FileAccess.open(path, FileAccess.WRITE)
	file.store_buffer(bytes)
	file.close()


## Writes a small texture as PNG or EXR by `path`'s extension.
static func _write_texture(path: String) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var image := Image.create(TEXTURE_SIZE, TEXTURE_SIZE, false, Image.FORMAT_RGBAF if path.ends_with(".exr") else Image.FORMAT_RGB8)
	if path.ends_with(".exr"):
		image.save_exr(path)
	else:
		image.save_png(path)


## Writes a `.glb` holding one quad with a surface per name in `material_names`.
static func _write_glb(path: String, material_names: Array) -> void:
	DirAccess.make_dir_recursive_absolute(path.get_base_dir())
	var mesh := _quad(material_names)
	var instance := MeshInstance3D.new()
	instance.mesh = mesh
	var state := GLTFState.new()
	var document := GLTFDocument.new()
	document.append_from_scene(instance, state)
	document.write_to_filesystem(state, path)
	instance.free()


## A quad mesh with one surface per material name, each surface carrying that material name.
static func _quad(material_names: Array) -> ArrayMesh:
	var mesh := ArrayMesh.new()
	for name: String in material_names:
		var arrays := []
		arrays.resize(Mesh.ARRAY_MAX)
		arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([
			Vector3(-QUAD_HALF, 0, -QUAD_HALF), Vector3(QUAD_HALF, 0, -QUAD_HALF),
			Vector3(QUAD_HALF, 0, QUAD_HALF), Vector3(-QUAD_HALF, 0, QUAD_HALF)])
		arrays[Mesh.ARRAY_INDEX] = PackedInt32Array([0, 1, 2, 0, 2, 3])
		mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
		var material := StandardMaterial3D.new()
		material.resource_name = name
		mesh.surface_set_material(mesh.get_surface_count() - 1, material)
	return mesh
