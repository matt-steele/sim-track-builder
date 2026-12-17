## Unit tests for ui/problems_panel.gd.
extends "res://tests/unit_test.gd"

const ProblemsPanel := preload("res://ui/problems_panel.gd")

## The point a `located` signal last carried.
var _located: Variant = null


## A panel on a session with no problems.
func _panel(session: TrackSession) -> VBoxContainer:
	var panel: VBoxContainer = add(ProblemsPanel.new())
	panel.setup(session)
	return panel


## A session whose point-to-point road carries a pit lane, which cannot export.
func _broken_session() -> TrackSession:
	var session := TrackSession.new()
	session.add_pit_lane(0)
	session.set_point_to_point(true)
	return session


func test_heading_text_counts_the_problems() -> void:
	check(ProblemsPanel.heading_text(2) == "Export problems (2)", "heading")


func test_place_of_is_null_without_a_place() -> void:
	check(ProblemsPanel.place_of({"has_place": false}) == null, "placed")
	var place: Variant = ProblemsPanel.place_of({"has_place": true, "x": 3.0, "y": 4.0})
	check(place == Vector2(3, 4), "point")


func test_a_clean_track_hides_the_panel() -> void:
	var panel := _panel(TrackSession.new())
	check(not panel.visible, "shown")
	check(panel.rows.get_child_count() == 0, "rows")


func test_a_problem_shows_a_row_that_locates_it() -> void:
	var panel := _panel(_broken_session())
	check(panel.visible, "hidden")
	check(panel.rows.get_child_count() >= 1, "no rows")
	_located = null
	panel.located.connect(func(point: Vector2) -> void: _located = point)
	var row: Button = panel.rows.get_child(0)
	check(not row.disabled, "disabled")
	row.pressed.emit()
	check(_located != null, "no signal")


func test_refresh_replaces_the_rows_instead_of_stacking_them() -> void:
	var panel := _panel(_broken_session())
	var count: int = panel.rows.get_child_count()
	panel.refresh()
	check(panel.rows.get_child_count() == count, "stacked")


func test_locate_emits_the_point() -> void:
	var panel := _panel(TrackSession.new())
	_located = null
	panel.located.connect(func(point: Vector2) -> void: _located = point)
	panel.locate(Vector2(1, 2))
	check(_located == Vector2(1, 2), "point")
