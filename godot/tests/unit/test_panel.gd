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
