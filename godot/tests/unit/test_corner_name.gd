## Unit tests for ui/corner_name.gd.
extends "res://tests/unit_test.gd"

const CornerName := preload("res://ui/corner_name.gd")


## A section with element `selected` selected, whose edits and refusals go to `seen`.
func _section(selected: int, seen: Array) -> VBoxContainer:
	var s := TrackSession.new()
	s.select(selected)
	var section: VBoxContainer = add(CornerName.new())
	section.setup(s)
	section.edited.connect(func() -> void: seen.append("edited"))
	section.failed.connect(func(m: String) -> void: seen.append(m))
	return section


func test_build_limits_the_name_to_what_the_core_keeps() -> void:
	var section := _section(1, [])
	check(section.name_edit.max_length == TrackSession.max_corner_name_chars(), "limit")
	check(section.name_edit.placeholder_text == section.HINT_TEXT, "hint")


func test_a_name_is_offered_only_for_a_corner() -> void:
	check(_section(1, []).visible, "no name box for a corner")
	var straight := _section(0, [])
	check(not straight.visible, "name box offered for a straight")
	straight.session.select(-1)
	straight.refresh()
	check(not straight.visible, "name box offered with nothing selected")


func test_commit_sends_a_changed_name_and_skips_an_unchanged_one() -> void:
	var seen := []
	var section := _section(1, seen)
	check(not section.commit(), "untouched box sent")
	section.name_edit.text = "Corkscrew"
	check(section.commit() and seen == ["edited"], "change not sent: %s" % [seen])
	check(section.session.corner_name(1) == "Corkscrew", "session does not hold the name")
	check(not section.commit(), "same name sent twice")


func test_clearing_the_box_clears_the_name() -> void:
	var section := _section(1, [])
	section.name_edit.text = "Corkscrew"
	section.commit()
	section.name_edit.text = ""
	check(section.commit(), "clear not sent")
	check(section.session.corner_name(1) == "", "name not cleared")


func test_refresh_shows_the_selected_corners_name() -> void:
	var section := _section(1, [])
	section.session.set_corner_name(1, "Andretti Hairpin")
	section.refresh()
	check(section.name_edit.text == "Andretti Hairpin", "name not shown")
	section.session.undo()
	section.refresh()
	check(section.name_edit.text == "", "undone name still shown")


func test_a_refused_name_is_reported() -> void:
	var seen := []
	var section := _section(1, seen)
	section.session.select(-1)
	section.name_edit.text = "x"
	check(not section.commit() and seen.size() == 1, "refusal not reported: %s" % [seen])
