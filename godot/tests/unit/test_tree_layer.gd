## Unit tests for ui/preview3d/tree_layer.gd.
extends "res://tests/unit_test.gd"

const TreeLayer := preload("res://ui/preview3d/tree_layer.gd")
const TrackMaterials := preload("res://ui/preview3d/track_materials.gd")
const Helpers := preload("res://tests/helpers.gd")


## A layer with small textures, and a preview of the stadium with one tree band.
func _layer_and_preview() -> Array:
	var layer: Node3D = add(TreeLayer.new())
	var materials: RefCounted = TrackMaterials.new()
	materials.texture_side = 8
	layer.track_materials = materials
	var session := Helpers.stadium()
	Helpers.add_tree_band(session)
	var preview := TerrainPreview.new()
	check(preview.set_track(session) == "", "no preview")
	return [layer, preview, session]


func test_sync_draws_every_tree_once_with_one_instance_per_species() -> void:
	var parts := _layer_and_preview()
	var layer: Node3D = parts[0]
	var session: TrackSession = parts[2]
	layer.sync(parts[1])
	var species: int = TrackSession.tree_species_names().size()
	check(layer.species_instances.size() == species, "instances: %d" % layer.species_instances.size())
	var points: PackedVector2Array = session.tree_points()["points"]
	check(points.size() > 0 and layer.tree_count() == points.size(), "trees %d of %d" % [layer.tree_count(), points.size()])
	check(layer.species_instances[0].material_override is ShaderMaterial, "tree material")
	# A second sync reuses the instances.
	var first: MultiMeshInstance3D = layer.species_instances[0]
	layer.sync(parts[1])
	check(layer.species_instances[0] == first and layer.get_child_count() == species, "instances remade")


func test_set_buffer_sizes_the_multimesh_and_clears_it() -> void:
	var multimesh := MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	var one := PackedFloat32Array([1, 0, 0, 5, 0, 1, 0, 6, 0, 0, 1, 7])
	TreeLayer.set_buffer(multimesh, one)
	# The headless renderer keeps no transforms, so only the count can be checked here.
	check(multimesh.instance_count == 1, "one tree")
	TreeLayer.set_buffer(multimesh, PackedFloat32Array())
	check(multimesh.instance_count == 0, "cleared")
