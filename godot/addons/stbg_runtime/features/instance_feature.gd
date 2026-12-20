## Draws the manifest's instance sets (trees, rocks, bushes) through Terrain3D's instancer,
## or with one multimesh per level of detail without it (STBG-FR-12, STBG-FR-15, STBG-16). Features layer.
extends RefCounted

const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const BinaryBuffers := preload("res://addons/stbg_runtime/loader/binary_buffers.gd")
const MeshFeature := preload("res://addons/stbg_runtime/features/mesh_feature.gd")
const InstanceCells := preload("res://addons/stbg_runtime/loader/instance_cells.gd")
const InstanceLods := preload("res://addons/stbg_runtime/loader/instance_lods.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")


## Draws every instance set of `manifest`. A set goes through `terrain`'s Terrain3D instancer
## when there is one (`terrain` may be null); otherwise it becomes one multimesh node per level
## of detail in its chunk in `chunks`, each with its own visibility range. Sets whose buffer or
## mesh cannot be read are added to `errors`. Returns the number of instances drawn.
static func add_all(manifest: Dictionary, folder: String, chunks: Dictionary, errors: Array[String], terrain: Node3D = null, materials: Dictionary = {}) -> int:
	var drawn := 0
	# Cell size and far cull distance come from the optional `lighting.post` block.
	var post: Dictionary = manifest.get("lighting", {}).get("post", {})
	var cell_m := float(post.get("instance_cell_m", InstanceCells.DEFAULT_CELL_M))
	var cull_m := far_cull(float(post.get("instance_cull_m", 0.0)))
	var files := _mesh_files(manifest)
	var names := _mesh_material_names(manifest)
	var groups := _group_distances(manifest)
	for entry: Dictionary in manifest["instances"]:
		if _draw(entry, folder, files, groups, chunks[entry["chunk"]], terrain, errors, cell_m, cull_m, names, materials):
			drawn += int(entry["count"])
	return drawn


## Nearest distance at which instances may stop drawing: at a driver's eye height trees closer
## than this were seen popping out (they fade, and haze covers them, beyond it).
const MIN_CULL_M := 600.0


## The far cull distance to use for a package's `instance_cull_m`: 0 (never) stays 0, anything
## else is held at least MIN_CULL_M.
static func far_cull(cull_m: float) -> float:
	return 0.0 if cull_m <= 0.0 else maxf(cull_m, MIN_CULL_M)


## Draws one instance set; false when its buffer or a mesh failed (reason in `errors`).
static func _draw(entry: Dictionary, folder: String, files: Dictionary, groups: Dictionary, chunk: Node3D, terrain: Node3D, errors: Array[String], cell_m: float, cull_m: float, names: Dictionary = {}, materials: Dictionary = {}) -> bool:
	# The buffer file first: a wrong header or size is an error naming the file.
	var path := PackagePath.join(folder, entry["file"], errors)
	if path.is_empty():
		return false
	var decoded := BinaryBuffers.decode_instances(FileAccess.get_file_as_bytes(path), int(entry["count"]))
	if decoded.is_empty():
		errors.append("%s: not a valid instance buffer for %d instances" % [path, entry["count"]])
		return false
	# The levels of detail: switch distances come from the best mesh's LOD group.
	var plan := InstanceLods.plan(entry["mesh_lods"], groups.get(entry["mesh_lods"][0], []))
	var meshes := _load_meshes(plan["mesh_ids"], files, folder, errors)
	if meshes.size() != plan["mesh_ids"].size():
		return false
	# The manifest's materials go on the meshes, or the cards would draw with the glTF's plain white.
	for level in meshes.size():
		apply_materials(meshes[level], names.get(plan["mesh_ids"][level], {}), materials)
	var ends: Array[float] = plan["switch_m"]
	var transforms := InstanceLods.to_transforms(decoded["transforms"], decoded["count"], chunk.position)
	if Adapter.add_instances_to_terrain3d(terrain, entry["id"], meshes, ends, transforms):
		return true
	_add_nodes(entry, plan, meshes, decoded, chunk, cell_m, cull_m)
	return true


## Smallest plant, in metres tall, whose instances cast shadows; shorter ones (grass, shrubs, rocks)
## add shadow cost for shade nobody sees.
const SHADOW_MIN_HEIGHT_M := 2.0


## True when instances of `mesh` are tall enough to cast shadows.
static func casts_shadow(mesh: Mesh) -> bool:
	return mesh.get_aabb().size.y >= SHADOW_MIN_HEIGHT_M


## One multimesh node per ground cell and level of detail, the best named after the set. A set
## inside one cell keeps the plain names. The last level stops drawing at `cull_m` (0 for never).
static func _add_nodes(entry: Dictionary, plan: Dictionary, meshes: Array[Mesh], decoded: Dictionary, chunk: Node3D, cell_m: float, cull_m: float) -> void:
	var cells := InstanceCells.split(decoded["transforms"], decoded["count"], cell_m)
	for cell: Dictionary in cells:
		var suffix := "" if cells.size() == 1 else "_c%d_%d" % [cell["cell"].x, cell["cell"].y]
		for level in meshes.size():
			var span := InstanceLods.range_for(plan, level)
			# The farthest level ends at the cull distance instead of never.
			if span[1] == 0.0 and cull_m > span[0]:
				span[1] = cull_m
			var base_name: String = entry["id"] + suffix
			var node_name: String = base_name if level == 0 else "%s_lod%d" % [base_name, level]
			chunk.add_child(Adapter.make_multimesh_node(node_name, meshes[level], cell["count"], cell["transforms"], span[0], span[1], level < plan["shadow_lods"] and casts_shadow(meshes[level])))


## The meshes named by `mesh_ids`, in order; stops at the first one that cannot be read.
static func _load_meshes(mesh_ids: Array, files: Dictionary, folder: String, errors: Array[String]) -> Array[Mesh]:
	var meshes: Array[Mesh] = []
	for mesh_id: String in mesh_ids:
		var mesh_path := PackagePath.join(folder, files.get(mesh_id, ""), errors)
		var mesh := MeshFeature.load_first_mesh(mesh_path, errors) if not mesh_path.is_empty() else null
		if mesh == null:
			break
		meshes.append(mesh)
	return meshes


## Mesh id to the switch distances of its LOD group (empty for a mesh in none).
static func _group_distances(manifest: Dictionary) -> Dictionary:
	var by_group := {}
	for group: Dictionary in manifest["lod_groups"]:
		by_group[group["id"]] = group["distances_m"]
	var result := {}
	for mesh: Dictionary in manifest["meshes"]:
		result[mesh["id"]] = by_group.get(mesh.get("lod_group"), [])
	return result


## Mesh id to its file path, for resolving `mesh_lods`.
static func _mesh_files(manifest: Dictionary) -> Dictionary:
	var files := {}
	for mesh: Dictionary in manifest["meshes"]:
		files[mesh["id"]] = mesh["file"]
	return files


## Mesh id to its glTF-material-name map (glTF name to manifest material id).
static func _mesh_material_names(manifest: Dictionary) -> Dictionary:
	var names := {}
	for mesh: Dictionary in manifest["meshes"]:
		names[mesh["id"]] = mesh.get("materials", {})
	return names


## Puts the built material named by `names` on each surface of `mesh`, keyed by the surface's
## glTF material name; a surface with no match keeps what it has.
static func apply_materials(mesh: Mesh, names: Dictionary, materials: Dictionary) -> void:
	for surface in range(mesh.get_surface_count()):
		var source := mesh.surface_get_material(surface)
		var wanted: String = names.get(source.resource_name if source else "", "")
		if materials.has(wanted):
			mesh.surface_set_material(surface, materials[wanted])
