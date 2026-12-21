## Unit tests for addons/stbg_runtime/stbg_runtime.gd.
extends "res://tests/unit_test.gd"

const Runtime := preload("res://addons/stbg_runtime/stbg_runtime.gd")
const Adapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
const Builder := preload("res://tests/runtime/stbg_fixture_builder.gd")

const SCRATCH := "user://stbg_runtime_test"


func test_load_track_loads_every_fixture() -> void:
	for folder in Builder.build_all(Builder.docs_root(), SCRATCH):
		var loaded := Runtime.load_track(folder)
		check(loaded["ok"] and loaded["root"] != null, "%s: %s" % [folder.get_file(), loaded["errors"]])
		check(loaded["manifest"]["format"] == "stbg", "manifest kept")
		if loaded["root"] != null:
			loaded["root"].free()
	Builder.remove_tree(SCRATCH)


func test_load_track_refuses_a_package_it_cannot_read() -> void:
	var loaded := Runtime.load_track(SCRATCH.path_join("nothing.stbg"))
	check(not loaded["ok"] and loaded["root"] == null and loaded["errors"].size() == 1, "missing package")


func test_load_track_reports_asset_errors_but_still_returns_the_scene() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	DirAccess.remove_absolute(folders[0].path_join("meshes/road_x0_z0.glb"))
	var loaded := Runtime.load_track(folders[0])
	check(not loaded["ok"] and loaded["root"] != null and loaded["errors"].size() == 1, "partial load")
	loaded["root"].free()
	Builder.remove_tree(SCRATCH)


func test_load_track_measures_the_scene_cost_and_checks_it_against_a_budget() -> void:
	var folders := Builder.build_all(Builder.docs_root(), SCRATCH)
	var loaded := Runtime.load_track(folders[0])
	check(loaded["stats"]["cost"]["draw_calls"] > 0, "cost measured: %s" % [loaded["stats"]])
	check(Runtime.budget_problems(loaded).is_empty(), "fixture fits the default tier")
	# A tier with no room for even one triangle reports the overrun.
	loaded["stats"]["cost"]["triangles"] = 999999999
	check(Runtime.budget_problems(loaded, "low").size() == 1, "over budget")
	loaded["root"].free()
	check(Runtime.budget_problems(loaded).is_empty(), "no scene, no problems")
	Builder.remove_tree(SCRATCH)


## A fake feedback source for `bind_feedback`: constant layers, no wind.
class FakeSource:
	extends RefCounted

	func rubber_id() -> int:
		return 0

	func wear_id() -> int:
		return 1

	func layer_texels(_id: int) -> Dictionary:
		return {"columns": 1, "rows": 1, "r8": PackedByteArray([255])}

	func wind(_position: Vector3, _height: float) -> Vector3:
		return Vector3.ZERO


func test_bind_feedback_binds_the_loaded_roads_material() -> void:
	var detail := ShaderMaterial.new()
	detail.shader = load(Adapter.DETAIL_SHADER_PATH)
	var root := Node3D.new()
	var holder := Node3D.new()
	holder.set_meta(Adapter.ROLE_META, Adapter.ROAD_ROLE)
	root.add_child(holder)
	var instance := MeshInstance3D.new()
	var mesh := ArrayMesh.new()
	var arrays := []
	arrays.resize(Mesh.ARRAY_MAX)
	arrays[Mesh.ARRAY_VERTEX] = PackedVector3Array([Vector3.ZERO, Vector3.RIGHT, Vector3.BACK])
	mesh.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arrays)
	mesh.surface_set_material(0, detail)
	instance.mesh = mesh
	holder.add_child(instance)
	var feature := Runtime.bind_feedback({"root": root}, FakeSource.new())
	check(feature != null, "bound")
	check(detail.get_shader_parameter("rubber_map") != null, "road shows the rubber layer")
	check_near(detail.get_shader_parameter("rubber_strength"), 1.0, "layer on")
	root.free()


func test_bind_feedback_is_null_without_a_scene_or_a_road_material() -> void:
	check(Runtime.bind_feedback({"root": null}, FakeSource.new()) == null, "no scene")
	var bare := Node3D.new()
	check(Runtime.bind_feedback({"root": bare}, FakeSource.new()) == null, "no road")
	bare.free()


func test_a_loaded_fixture_marks_its_road_holders_by_role() -> void:
	for folder in Builder.build_all(Builder.docs_root(), SCRATCH):
		var loaded := Runtime.load_track(folder)
		var holders: Array = loaded["root"].find_children("*", "Node3D", true, false).filter(func(node: Node) -> bool: return node.has_meta(Adapter.ROLE_META))
		check(not holders.is_empty(), "%s: placed meshes carry their role" % folder.get_file())
		loaded["root"].free()
	Builder.remove_tree(SCRATCH)
