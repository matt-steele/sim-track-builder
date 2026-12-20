## Unit tests for addons/stbg_runtime/features/scene_cost.gd.
extends "res://tests/unit_test.gd"

const Cost := preload("res://addons/stbg_runtime/features/scene_cost.gd")
const BOX_TRIANGLES := 12


## A mesh node showing `mesh`, under `parent`.
func _mesh_node(parent: Node, mesh: Mesh) -> MeshInstance3D:
	var node := MeshInstance3D.new()
	node.mesh = mesh
	parent.add_child(node)
	return node


func test_measure_of_an_empty_scene_is_zero() -> void:
	var root := Node3D.new()
	var cost := Cost.measure(root)
	check(cost["triangles"] == 0 and cost["draw_calls"] == 0 and cost["materials"] == 0, "empty")
	root.free()


func test_measure_counts_meshes_surfaces_and_shared_materials_once() -> void:
	var root := Node3D.new()
	var shared := StandardMaterial3D.new()
	var box := BoxMesh.new()
	box.material = shared
	_mesh_node(root, box)
	_mesh_node(root, box)
	_mesh_node(root, null)
	var cost := Cost.measure(root)
	check(cost["triangles"] == 2 * BOX_TRIANGLES, "two boxes: %s" % [cost])
	check(cost["draw_calls"] == 2, "one call each")
	check(cost["materials"] == 1, "one shared material")
	root.free()


func test_measure_skips_hidden_nodes() -> void:
	var root := Node3D.new()
	_mesh_node(root, BoxMesh.new()).visible = false
	check(Cost.measure(root)["draw_calls"] == 0, "hidden draws nothing")
	root.free()


func test_measure_counts_a_multimesh_as_one_call_for_all_instances() -> void:
	var root := Node3D.new()
	var many := MultiMesh.new()
	many.transform_format = MultiMesh.TRANSFORM_3D
	many.mesh = BoxMesh.new()
	many.instance_count = 5
	var node := MultiMeshInstance3D.new()
	node.multimesh = many
	root.add_child(node)
	var cost := Cost.measure(root)
	check(cost["triangles"] == 5 * BOX_TRIANGLES and cost["draw_calls"] == 1, "five boxes in one call: %s" % [cost])
	# A visible count below the instance count draws only that many.
	many.visible_instance_count = 2
	check(Cost.measure(root)["triangles"] == 2 * BOX_TRIANGLES, "visible count")
	root.free()


func test_measure_of_an_empty_multimesh_is_zero() -> void:
	var root := Node3D.new()
	var node := MultiMeshInstance3D.new()
	root.add_child(node)
	check(Cost.measure(root)["draw_calls"] == 0, "no multimesh")
	root.free()
