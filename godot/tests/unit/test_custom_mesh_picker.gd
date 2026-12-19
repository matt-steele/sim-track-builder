## Unit tests for ui/custom_mesh_picker.gd.
extends "res://tests/unit_test.gd"

const CustomMeshPicker := preload("res://ui/custom_mesh_picker.gd")
const Helpers := preload("res://tests/helpers.gd")


## A picker on the stadium.
func _picker() -> VBoxContainer:
	var picker: VBoxContainer = add(CustomMeshPicker.new())
	picker.build(Helpers.stadium())
	return picker


func test_nothing_loaded_asks_for_a_model_and_places_nothing() -> void:
	var picker := _picker()
	check(picker.info_label.text == CustomMeshPicker.NONE_TEXT, "prompt")
	check(not picker.can_place() and not picker.asset_picker.visible, "nothing to place")
	var result: Dictionary = picker.place(Vector2(10, 10))
	check(result["id"] == "" and result["error"] != "", "placed nothing")


func test_the_file_chooser_lists_the_cores_extensions() -> void:
	var picker := _picker()
	check(picker.dialog.filters.size() == TrackSession.custom_mesh_extensions().size(), "filters")
	check(picker.dialog.filters[0].begins_with("*.fbx"), "fbx filter: %s" % picker.dialog.filters[0])


func test_loading_a_model_shows_its_size_and_placing_keeps_it_in_the_track() -> void:
	var picker := _picker()
	check(picker.load_file(Helpers.crate_model()), "not loaded")
	check(picker.info_label.text.contains("crate.fbx") and picker.info_label.text.contains("12 triangles"), "info: %s" % picker.info_label.text)
	check(picker.info_label.text.contains("2.0 × 1.0 × 3.0 m"), "size: %s" % picker.info_label.text)
	check(picker.can_place(), "cannot place")
	var result: Dictionary = picker.place(Vector2(20, 30))
	check(result["error"] == "" and result["id"] != "", "not placed: %s" % result)
	check(picker.asset_ids.size() == 1 and picker.asset_picker.visible, "mesh not listed")
	check(picker.session.structures()[0]["kind"] == "custom", "kind")
	# With nothing loaded, the next click copies the track's mesh.
	var copy: Dictionary = picker.place(Vector2(40, 30))
	check(copy["error"] == "" and picker.session.custom_assets().size() == 1, "copy shares the mesh")
	check(picker.session.structures().size() == 2, "two items")


func test_a_bad_file_reports_why_and_changes_nothing() -> void:
	var picker := _picker()
	var errors: Array[String] = []
	picker.edit_done.connect(func(e: String) -> void: errors.append(e))
	check(not picker.load_file("/no/such/model.fbx"), "bad file accepted")
	check(errors.size() == 1 and errors[0] != "", "no reason")
	check(not picker.session.has_loaded_mesh(), "something loaded")
