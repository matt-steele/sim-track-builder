## Unit tests for ui/terrain_ground_material.gd.
extends "res://tests/unit_test.gd"

const TerrainGroundMaterial := preload("res://ui/terrain_ground_material.gd")
const PanelScript := preload("res://ui/panel.gd")
const Helpers := preload("res://tests/helpers.gd")


## A section on the stadium, with the outcomes of its edits collected in `errors`.
func _section(errors: Array[String]) -> VBoxContainer:
	var section: VBoxContainer = add(TerrainGroundMaterial.new())
	section.build(Helpers.stadium(), Callable(PanelScript, "heading"))
	section.edit_done.connect(func(e: String) -> void: errors.append(e))
	section.refresh()
	return section


func test_the_picker_lists_the_cores_choices_and_starts_on_lawn() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.picker.item_count == TrackSession.ground_material_options().size(), "count")
	check(section.picker.selected == 0 and section.session.ground_material() == "lawn", "starts on lawn")


func test_picking_sets_the_tracks_material_and_reports_success() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.apply(1), "refused: %s" % [errors])
	check(section.session.ground_material() == section.options[1]["id"], "not set")
	check(errors == [""], "errors %s" % [errors])


func test_refresh_shows_the_tracks_material() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.session.set_ground_material(section.options[2]["id"])
	section.refresh()
	check(section.picker.selected == 2, "picker did not follow the track")


func test_an_unknown_choice_is_refused_by_the_core() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(TrackSession.new().set_ground_material("tarmac") != "", "unknown id accepted")
	check(section.session.ground_material() == "lawn", "changed")
