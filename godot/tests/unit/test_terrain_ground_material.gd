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


func test_the_colour_button_shows_the_materials_own_colour_until_one_is_picked() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.colour_button.color == Color.html(section.session.ground_colour()), "own colour shown")
	check(section.colour_reset.disabled, "reset waits for a pick")
	check(section.apply_colour(Color.html("336699")), "refused: %s" % [errors])
	check(section.session.ground_look() == "lawn#336699", "look %s" % section.session.ground_look())
	section.refresh()
	check(section.colour_button.color == Color.html("336699"), "pick shown")
	check(not section.colour_reset.disabled, "reset available")
	check(section.reset_colour(), "reset refused")
	check(not section.session.ground_colour_is_picked(), "still picked")
	check(section.colour_reset.disabled, "reset waits again")


func test_the_colour_button_stays_on_for_a_tarmac_ground() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.session.set_ground_material("tarmac")
	section.refresh()
	check(not section.colour_button.disabled, "tarmac can be coloured")
	check(section.session.ground_look() == "tarmac", "look")


func test_closing_the_picker_unchanged_picks_nothing() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(not section.apply_closed_colour(), "an unchanged close was applied")
	check(not section.session.ground_colour_is_picked(), "pinned the own colour")
	check(errors.is_empty(), "edit reported %s" % [errors])
	section.colour_button.color = Color.html("336699")
	check(section.apply_closed_colour(), "a changed colour was not applied")
	check(section.session.ground_look() == "lawn#336699", "look")


func test_a_bad_colour_is_refused_by_the_core() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(section.session.set_ground_colour("blue") != "", "bad colour accepted")


func test_refresh_shows_the_tracks_material() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	section.session.set_ground_material(section.options[2]["id"])
	section.refresh()
	check(section.picker.selected == 2, "picker did not follow the track")


func test_an_unknown_choice_is_refused_by_the_core() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	check(TrackSession.new().set_ground_material("marble") != "", "unknown id accepted")
	check(section.session.ground_material() == "lawn", "changed")


func test_the_site_photo_choice_waits_for_a_photo() -> void:
	var errors: Array[String] = []
	var section := _section(errors)
	var index := -1
	for i in section.options.size():
		if section.options[i]["needs_photo"]:
			index = i
	check(index >= 0, "the core lists no photo choice")
	check(section.picker.is_item_disabled(index), "enabled without a photo")
	check(section.picker.get_item_tooltip(index) == section.NEEDS_PHOTO_TEXT, "tooltip")
	check(not section.apply(index) and errors.size() == 1 and errors[0] != "", "refused with the core's reason")
	# With a photo it opens up and can be picked.
	var image := Image.create_empty(8, 8, false, Image.FORMAT_RGB8)
	check(section.session.load_photo(image.save_jpg_to_buffer(0.9), "image/jpeg", 8, 8) == "", "photo")
	section.refresh()
	check(not section.picker.is_item_disabled(index) and section.picker.get_item_tooltip(index) == "", "still off")
	check(section.apply(index), "refused with a photo")
	section.refresh()
	check(section.picker.selected == index, "not picked")
