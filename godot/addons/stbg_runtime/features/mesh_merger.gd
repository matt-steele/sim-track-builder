## Merges far, static, render-only meshes (the horizon ring) into a few big meshes so the
## renderer issues a handful of draw calls instead of hundreds (STBG-FR-15 draw-call budget).
## Features layer: decides what to merge; the geometry is plain `ArrayMesh` work.
extends RefCounted

## Entry ids starting with this are the far ground ring and may be merged.
const MERGE_ID_PREFIX := "polish_horizon"
## Side of a merge cell, metres: meshes in one cell and one material share a draw call.
## Cells keep some frustum culling over an 8 km ring.
const MERGE_CELL_M := 4000.0
## Name prefix of the merged mesh instances.
const MERGED_NAME := "merged_"

## Bucket key -> {"anchor": Node3D, "origin": Vector3, "surfaces": {material id: arrays}}.
var _buckets := {}


## True when a manifest entry may be merged: horizon id, drawn, no collision, no LOD group.
static func is_mergeable(entry: Dictionary) -> bool:
	return str(entry["id"]).begins_with(MERGE_ID_PREFIX) and entry["render"] and not entry["collision"] and entry.get("lod_group") == null


## Takes the geometry of `instances` (placed by `entry` in `chunk`) into its bucket.
## `offset` is the entry's chunk-local offset; `materials` maps manifest id to material.
func add(entry: Dictionary, offset: Vector3, instances: Array[MeshInstance3D], chunk: Node3D, materials: Dictionary) -> void:
	var local := chunk.position + offset
	var key := "%d_%d" % [floori(local.x / MERGE_CELL_M), floori(local.z / MERGE_CELL_M)]
	if not _buckets.has(key):
		_buckets[key] = {"anchor": chunk, "origin": local, "surfaces": {}}
	var bucket: Dictionary = _buckets[key]
	var shift: Vector3 = local - bucket["origin"]
	for instance in instances:
		for surface in range(instance.mesh.get_surface_count()):
			var arrays := instance.mesh.surface_get_arrays(surface)
			if arrays.is_empty():
				# The dummy (headless) renderer keeps no geometry to merge.
				continue
			var source := instance.mesh.surface_get_material(surface)
			var wanted: String = entry["materials"].get(source.resource_name if source else "", "")
			var target := _target(bucket["surfaces"], wanted, materials)
			# The instance keeps its own transform inside the imported scene, as `_place` does.
			_append(target, arrays, shift, instance.transform)


## Builds one `MeshInstance3D` per bucket under its anchor chunk; returns how many.
func flush() -> int:
	# Step 1: one array mesh per bucket, one surface per material.
	var made := 0
	for key: String in _buckets:
		var bucket: Dictionary = _buckets[key]
		var mesh := ArrayMesh.new()
		for target: Dictionary in bucket["surfaces"].values():
			mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, target["arrays"])
			if target["material"] != null:
				mesh.surface_set_material(mesh.get_surface_count() - 1, target["material"])
		var instance := MeshInstance3D.new()
		instance.name = MERGED_NAME + key
		instance.mesh = mesh
		var anchor: Node3D = bucket["anchor"]
		instance.position = bucket["origin"] - anchor.position
		anchor.add_child(instance)
		made += 1
	_buckets.clear()
	return made


## The accumulating arrays for material id `wanted` in `surfaces`, created on first use.
func _target(surfaces: Dictionary, wanted: String, materials: Dictionary) -> Dictionary:
	if not surfaces.has(wanted):
		var arrays := []
		arrays.resize(Mesh.ARRAY_MAX)
		arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array()
		arrays[Mesh.ARRAY_NORMAL] = PackedVector3Array()
		arrays[Mesh.ARRAY_TEX_UV] = PackedVector2Array()
		arrays[Mesh.ARRAY_INDEX] = PackedInt32Array()
		surfaces[wanted] = {"arrays": arrays, "material": materials.get(wanted)}
	return surfaces[wanted]


## Appends one surface's `source` arrays to `target`: each vertex moved by `xform` (the
## instance's own transform) then by `shift`, each normal turned by the same transform. A
## mirroring transform flips the triangle winding so faces keep facing outwards. A surface
## without an index array is a plain triangle list, so it gets the indices 0 to n - 1.
func _append(target: Dictionary, source: Array, shift: Vector3, xform: Transform3D) -> void:
	var arrays: Array = target["arrays"]
	var base: int = arrays[Mesh.ARRAY_VERTEX].size()
	var vertices: PackedVector3Array = source[Mesh.ARRAY_VERTEX]
	for vertex in vertices:
		arrays[Mesh.ARRAY_VERTEX].append(xform * vertex + shift)
	# Normals use the inverse transpose so a non-uniform scale does not skew them.
	var normals = source[Mesh.ARRAY_NORMAL]
	if normals == null:
		arrays[Mesh.ARRAY_NORMAL].append_array(_up(vertices.size()))
	else:
		var normal_basis := xform.basis.inverse().transposed()
		for normal: Vector3 in normals:
			arrays[Mesh.ARRAY_NORMAL].append((normal_basis * normal).normalized())
	var uvs = source[Mesh.ARRAY_TEX_UV]
	arrays[Mesh.ARRAY_TEX_UV].append_array(uvs if uvs != null else _blank_uvs(vertices.size()))
	var indices: PackedInt32Array = source[Mesh.ARRAY_INDEX] if source[Mesh.ARRAY_INDEX] != null else _sequence(vertices.size())
	var mirrored := xform.basis.determinant() < 0.0
	for corner in range(0, indices.size() - 2, 3):
		# Step 1: copy one triangle, rebased onto the merged vertex list.
		var triangle := [indices[corner] + base, indices[corner + 1] + base, indices[corner + 2] + base]
		# Step 2: a mirroring transform reverses the winding.
		if mirrored:
			triangle.reverse()
		arrays[Mesh.ARRAY_INDEX].append_array(PackedInt32Array(triangle))


## The indices 0 to `count` - 1, for a surface drawn as a plain triangle list.
func _sequence(count: int) -> PackedInt32Array:
	var indices := PackedInt32Array()
	indices.resize(count)
	for i in range(count):
		indices[i] = i
	return indices


## `count` up-pointing normals, for a mesh that has none.
func _up(count: int) -> PackedVector3Array:
	var normals := PackedVector3Array()
	normals.resize(count)
	normals.fill(Vector3.UP)
	return normals


## `count` zero UVs, for a mesh that has none (every vertex array must match in length).
func _blank_uvs(count: int) -> PackedVector2Array:
	var uvs := PackedVector2Array()
	uvs.resize(count)
	return uvs
