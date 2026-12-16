## Unit tests for ui/preview3d/area_layer.gd.
extends "res://tests/unit_test.gd"

const AreaLayer := preload("res://ui/preview3d/area_layer.gd")
const Helpers := preload("res://tests/helpers.gd")

## A camera 100 m above the origin.
const CAMERA := Vector3(0, 100, 0)


## One knob at `at`.
func _knob(id: String, at := Vector3.ZERO) -> Dictionary:
	return {"id": id, "at": at, "height_offset_m": 0.0}


func test_show_ground_makes_and_trims_mesh_instances() -> void:
	var layer: Node3D = add(AreaLayer.new())
	var session := Helpers.stadium()
	Helpers.add_area(session)
	session.add_runoff_area_at("sand", Helpers.beside_left(session, 450.0, 10.0))
	layer.show_ground(session)
	check(layer._meshes.size() == 2, "one mesh per surface: %d" % layer._meshes.size())
	check(layer._meshes[0].material_override != layer._meshes[1].material_override, "same colour")
	session.remove_runoff_area("a2")
	layer.show_ground(session)
	check(layer._meshes.size() == 1, "not trimmed")


func test_show_ground_keeps_the_meshes_while_the_ground_is_the_same() -> void:
	# Solving and uploading the ground is the costly part of a redraw on a big track.
	var layer: Node3D = add(AreaLayer.new())
	var session := Helpers.stadium()
	Helpers.add_area(session)
	layer.show_ground(session)
	var drawn: Mesh = layer._meshes[0].mesh
	layer.show_ground(session)
	session.place_default_kerbs()
	layer.show_ground(session)
	check(layer._meshes[0].mesh == drawn, "the same ground was drawn again")
	# A change to an area, or another track, is drawn.
	session.set_runoff_area_field("a1", "surface", "sand")
	layer.show_ground(session)
	check(layer._meshes[0].mesh != drawn, "a changed area was not redrawn")
	var other := Helpers.stadium()
	layer.show_ground(other)
	check(layer._meshes.is_empty(), "another track's ground was not drawn")


func test_materials_are_made_once_per_surface() -> void:
	var layer: Node3D = add(AreaLayer.new())
	layer.track_materials.texture_side = 8
	var gravel: Material = layer.material_for("gravel")
	check(layer.material_for("gravel") == gravel and layer.material_for("sand") != gravel, "cache")
	check(gravel is ShaderMaterial and gravel.shader.resource_path == "res://shaders/track_lit.gdshader", "track shader")


func test_knobs_are_drawn_scaled_and_replaced() -> void:
	var layer: Node3D = add(AreaLayer.new())
	layer.selected = "a1/1"
	layer.show_knobs([_knob("a1/0"), _knob("a1/1", Vector3(10, 0, 0))], CAMERA)
	check(layer._knob_nodes.size() == 2 and layer._knob_nodes[1].position == Vector3(10, 0, 0), "knobs")
	check_near(layer._knob_nodes[0].scale.x, 100.0 * AreaLayer.SCREEN_FRACTION, "scale")
	layer.rescale(CAMERA * 2.0)
	check_near(layer._knob_nodes[0].scale.x, 200.0 * AreaLayer.SCREEN_FRACTION, "rescaled")
	layer.show_knobs([_knob("a1/0")], CAMERA)
	check(layer._knob_nodes.size() == 1, "old knobs kept")


func test_knob_at_finds_the_ball_on_its_stalk() -> void:
	var layer: Node3D = add(AreaLayer.new())
	layer.show_knobs([_knob("a1/0"), _knob("a1/1", Vector3(30, 0, 0))], CAMERA)
	# Looking from the side at the top of the first knob's stalk.
	var size := AreaLayer.size_for(Vector3.ZERO, Vector3(0, 5, 50))
	var top := Vector3.UP * AreaLayer.STALK_LENGTH * size
	var eye := top + Vector3(0, 0, 50)
	check(layer.knob_at(eye, top - eye) == "a1/0", "knob not found")
	check(layer.knob_at(eye, Vector3.UP) == "", "found in the sky")
