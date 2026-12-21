## Places the manifest's meshes into their chunks: render meshes with their materials and
## level-of-detail ranges, collision meshes as static bodies (STBG-FR-15).
## Features layer: decides what to build; the adapter does the engine calls.
extends RefCounted

const Merger := preload("res://addons/stbg_runtime/features/mesh_merger.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const RoadUv2 := preload("res://addons/stbg_runtime/features/road_uv2.gd")
const PackagePath := preload("res://addons/stbg_runtime/loader/package_path.gd")

## Name of the group node that holds a mesh's collision body.
const COLLISION_SUFFIX := "_collision"


## Adds every manifest mesh to its chunk node in `chunks` (chunk id to `Node3D`). Meshes that
## cannot be read are added to `errors`. `road` is `RoadUv2.prepare`'s result, empty for no UV2.
## Returns `{"meshes": int, "bodies": int}` counts.
static func add_all(manifest: Dictionary, folder: String, chunks: Dictionary, materials: Dictionary, errors: Array[String], road: Dictionary = {}) -> Dictionary:
	var counts := {"meshes": 0, "bodies": 0}
	var groups := _lod_groups(manifest)
	var merger := Merger.new()
	for entry: Dictionary in manifest["meshes"]:
		var path := PackagePath.join(folder, entry["file"], errors)
		var scene := Adapter.load_glb(path, errors) if not path.is_empty() else null
		if scene == null:
			continue
		# Build the visible parts and the collision body, then free the imported scene.
		var chunk: Node3D = chunks[entry["chunk"]]
		# Collision first: placing the visuals moves the mesh instances out of the scene.
		counts["bodies"] += _add_collision(entry, scene, chunk)
		if Merger.is_mergeable(entry):
			# Far static meshes share draw calls: their geometry is merged, not placed.
			merger.add(entry, _offset(entry), _mesh_instances(scene), chunk, materials)
			counts["meshes"] += 1
		elif entry["render"]:
			if RoadUv2.wants(entry, road):
				# The road reads rubber and wear at track-space UV2 (STBG-27).
				RoadUv2.apply(_mesh_instances(scene), road, chunk.position + _offset(entry))
			_place(entry, scene, materials, groups, chunk)
			counts["meshes"] += 1
		scene.free()
	merger.flush()
	return counts


## Loads the first mesh of the `.glb` at `path`, or null with the reason in `errors`.
static func load_first_mesh(path: String, errors: Array[String]) -> Mesh:
	var scene := Adapter.load_glb(path, errors)
	if scene == null:
		return null
	var mesh := first_mesh(scene)
	if mesh == null:
		errors.append("%s: holds no mesh" % path)
	# The mesh resource outlives the imported node tree it came from.
	scene.free()
	return mesh


## The first mesh found under `node`, depth first, or null.
static func first_mesh(node: Node) -> Mesh:
	if node is MeshInstance3D and node.mesh != null:
		return node.mesh
	for child in node.get_children():
		var found := first_mesh(child)
		if found != null:
			return found
	return null


## Moves the imported scene under a holder node in the chunk, offset as the manifest says.
static func _place(entry: Dictionary, scene: Node3D, materials: Dictionary, groups: Dictionary, chunk: Node3D) -> void:
	var holder := Node3D.new()
	holder.name = entry["id"]
	holder.position = _offset(entry)
	# The role stays on the holder, so a live session can find the road to bind feedback to (STBG-29).
	holder.set_meta(Adapter.ROLE_META, entry.get("role", ""))
	chunk.add_child(holder)
	# Visual meshes are re-parented out of the imported scene so it can be freed.
	for instance in _mesh_instances(scene):
		_apply_materials(instance, entry["materials"], materials)
		_apply_lod(instance, entry, groups)
		instance.reparent(holder, false)


## Fills each surface of `instance` from the glTF-material-name map of the manifest mesh.
static func _apply_materials(instance: MeshInstance3D, names: Dictionary, materials: Dictionary) -> void:
	for surface in range(instance.mesh.get_surface_count()):
		var source := instance.mesh.surface_get_material(surface)
		var wanted: String = names.get(source.resource_name if source else "", "")
		if materials.has(wanted):
			instance.set_surface_override_material(surface, materials[wanted])


## Limits `instance` to the distance band of its LOD (docs/stbg FORMAT.md `lod_groups`).
static func _apply_lod(instance: MeshInstance3D, entry: Dictionary, groups: Dictionary) -> void:
	var group = entry.get("lod_group")
	if group == null or not groups.has(group):
		return
	var distances: Array = groups[group]
	var lod: int = entry["lod"]
	# LOD n shows from the previous switch distance to its own; the last LOD has no end.
	instance.visibility_range_begin = 0.0 if lod == 0 else float(distances[lod - 1])
	instance.visibility_range_end = float(distances[lod]) if lod < distances.size() else 0.0


## Adds a static collision body for a collision mesh to its chunk; returns 1 if added.
static func _add_collision(entry: Dictionary, scene: Node3D, chunk: Node3D) -> int:
	if not entry["collision"]:
		return 0
	var mesh := first_mesh(scene)
	if mesh == null:
		return 0
	var body := Adapter.make_collision_body(mesh, str(entry["surface"]))
	body.name = "%s%s" % [entry["id"], COLLISION_SUFFIX]
	body.position = _offset(entry)
	chunk.add_child(body)
	return 1


## The mesh's chunk-local offset (float32, as the manifest stores it).
static func _offset(entry: Dictionary) -> Vector3:
	var offset: Array = entry["offset"]
	return Vector3(offset[0], offset[1], offset[2])


## Every `MeshInstance3D` under `node`, depth first.
static func _mesh_instances(node: Node) -> Array[MeshInstance3D]:
	var found: Array[MeshInstance3D] = []
	if node is MeshInstance3D:
		found.append(node)
	for child in node.get_children():
		found.append_array(_mesh_instances(child))
	return found


## LOD group id to its ascending switch distances.
static func _lod_groups(manifest: Dictionary) -> Dictionary:
	var groups := {}
	for group: Dictionary in manifest["lod_groups"]:
		groups[group["id"]] = group["distances_m"]
	return groups
