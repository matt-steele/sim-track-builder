## The Road edges card: turn edge editing on (each trim point shows as a diamond on its
## road edge), press Add edge point and click beside the road to put a point on that
## edge, then drag it in or out (a few metres at most) and along the road to fine-tune
## the road's width there; right-click a point to remove it. The centreline and the
## racing line never move, only the road's edge.
extends "res://ui/panel.gd"

## Words shown in the card.
const ADD_TEXT := "Add edge point"
const ADDING_TEXT := "Click beside the road edge"
const NONE_TEXT := "No edge points"
const COUNT_TEXT := "%d edge points"
const HINT_TEXT := "Add a point on a road edge, then drag it in or out and along the road to trim the road's width there by up to %s. Right-click a point to remove it. Trims are subtle: the centreline and the racing line stay where they are."

var state_label := Label.new()
var edit_toggle := CheckButton.new()
var add_button := Button.new()
var hint := Label.new()


func _build() -> void:
	add_child(heading("Road edges"))
	reserve_lines(state_label)
	add_child(state_label)
	edit_toggle.text = "Edit road edges"
	edit_toggle.toggled.connect(func(on: bool) -> void: set_editing(on))
	add_child(edit_toggle)
	add_button.toggle_mode = true
	add_button.text = ADD_TEXT
	add_button.toggled.connect(func(_on: bool) -> void: selection_changed.emit())
	add_child(add_button)
	hint.text = HINT_TEXT % Units.convert_text("%.0f m" % TrackSession.edge_trim_limit())
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## Whether trim points are shown and draggable on the map.
func editing() -> bool:
	return edit_toggle.button_pressed


## Whether the next map click adds a trim point.
func adding() -> bool:
	return editing() and add_button.button_pressed


## Turns edge editing on or off; turning it off ends any pending add.
func set_editing(on: bool) -> void:
	edit_toggle.set_pressed_no_signal(on)
	if not on:
		add_button.set_pressed_no_signal(false)
	selection_changed.emit()


## A map click while adding: puts a trim point on the edge beside `at` and ends adding.
func tapped(at: Vector2) -> bool:
	add_button.set_pressed_no_signal(false)
	selection_changed.emit()
	return report(session.add_edge_trim_at(at))


## Drags trim point `index` to map position `at`.
func move_point(index: int, at: Vector2) -> bool:
	return report(session.move_edge_trim(index, at))


## Removes trim point `index`.
func remove_point(index: int) -> bool:
	return report(session.remove_edge_trim(index))


func refresh() -> void:
	var count: int = session.edge_trims().size()
	state_label.text = NONE_TEXT if count == 0 else COUNT_TEXT % count
	add_button.disabled = not editing()
	add_button.text = ADDING_TEXT if adding() else ADD_TEXT
