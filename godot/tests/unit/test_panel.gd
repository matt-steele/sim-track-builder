## Unit tests for ui/panel.gd.
extends "res://tests/unit_test.gd"

const PanelBase := preload("res://ui/panel.gd")


func test_init_sets_spacing() -> void:
	var panel: VBoxContainer = add(PanelBase.new())
	check(panel.get_theme_constant("separation") == panel.GAP, "spacing")


func test_setup_stores_the_session_and_builds() -> void:
	var panel: VBoxContainer = add(PanelBase.new())
	var s := TrackSession.new()
	panel.setup(s)
	check(panel.session == s, "session not stored")
	# The base build and refresh do nothing, and must not fail.
	panel._build()
	panel.refresh()


func test_report_emits_edited_or_failed() -> void:
	var panel: VBoxContainer = add(PanelBase.new())
	var seen := []
	panel.edited.connect(func() -> void: seen.append("edited"))
	panel.failed.connect(func(m: String) -> void: seen.append(m))
	check(panel.report(""), "success reported as failure")
	check(not panel.report("nope"), "failure reported as success")
	check(seen == ["edited", "nope"], "got %s" % [seen])


func test_heading_uses_the_heading_size() -> void:
	var label: Label = PanelBase.heading("Hi")
	check(label.text == "HI", "text")
	check(label.theme_type_variation == PanelBase.EditorTheme.HEADING_VARIATION, "variation")
	label.free()


func test_remembering_does_nothing_without_preferences() -> void:
	var panel: VBoxContainer = add(PanelBase.new())
	panel.remember("k", "v")
	check(panel.remembered("k", "fb") == "fb" and panel.remembered_folder("k", "fb") == "fb", "fallbacks")


func test_remembered_values_come_back_from_preferences() -> void:
	var Helpers := preload("res://tests/helpers.gd")
	var folder := Helpers.temp_folder("panel-prefs")
	var panel: VBoxContainer = add(PanelBase.new())
	panel.prefs = preload("res://ui/preferences.gd").new(folder.path_join("p.cfg"))
	panel.remember("k", folder)
	check(panel.remembered("k") == folder and panel.remembered_folder("k") == folder, "not remembered")
	Helpers.remove_folder(folder)


func test_reserve_lines_keeps_a_status_label_two_lines_tall() -> void:
	var label: Label = add(Label.new())
	PanelBase.reserve_lines(label)
	label.text = "short"
	var short := label.custom_minimum_size.y
	label.text = "a much longer text that wraps onto a second line when the card is narrow"
	check(short > 0.0 and label.custom_minimum_size.y == short, "height changed with the text")
	check(label.autowrap_mode == TextServer.AUTOWRAP_WORD_SMART, "no wrap")
	# Two lines of text plus the spacing between them, so a second line adds nothing.
	var font := label.get_theme_font("font")
	var line := font.get_height(label.get_theme_font_size("font_size"))
	check(short == 2 * line + label.get_theme_constant("line_spacing"), "spacing not reserved: %s" % short)
