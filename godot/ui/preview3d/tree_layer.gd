## The trees in the 3D preview (T-043): one MultiMeshInstance3D per species, each
## drawing that species' card mesh once per tree from a flat list of transforms the
## core works out. Thousands of trees cost a few draw calls and one buffer each; the
## instances and their meshes are made once and reused, so a redraw only swaps buffers.
extends Node3D

const MeshBuilder := preload("res://ui/preview3d/mesh_builder.gd")

## Numbers per tree in TerrainPreview.tree_transforms: a 3 by 4 matrix.
const TRANSFORM_FLOATS := 12

## Shared track materials (track_materials.gd); set before the first `sync`.
var track_materials: RefCounted
## One instance per species, in TrackSession.tree_species_names() order.
var species_instances: Array[MultiMeshInstance3D] = []


## Redraws every species' trees from `preview` (a TerrainPreview).
func sync(preview: RefCounted) -> void:
	if species_instances.is_empty():
		_make_instances()
	for i in species_instances.size():
		set_buffer(species_instances[i].multimesh, preview.tree_transforms(i))


## Makes one instance per species with its card mesh and the trees' material.
func _make_instances() -> void:
	for i in TrackSession.tree_species_names().size():
		var multimesh := MultiMesh.new()
		multimesh.transform_format = MultiMesh.TRANSFORM_3D
		var card: Dictionary = TerrainPreview.tree_card_mesh(i)
		multimesh.mesh = MeshBuilder.array_mesh(card)
		var instance := MultiMeshInstance3D.new()
		instance.multimesh = multimesh
		if track_materials != null:
			instance.material_override = track_materials.for_part(card["part"])
		add_child(instance)
		species_instances.append(instance)


## Puts `buffer` (TRANSFORM_FLOATS numbers per tree) into `multimesh`, sizing it to match.
static func set_buffer(multimesh: MultiMesh, buffer: PackedFloat32Array) -> void:
	multimesh.instance_count = buffer.size() / TRANSFORM_FLOATS
	if multimesh.instance_count > 0:
		multimesh.buffer = buffer


## How many trees are drawn, over every species.
func tree_count() -> int:
	var count := 0
	for instance in species_instances:
		count += instance.multimesh.instance_count
	return count
