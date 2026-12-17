## The selected land terrain point's card in the inspector (ground model, L 3/4): its
## height and radius, and a button to remove it. The selection itself lives in the
## Land terrain card. Ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the card.
const TITLE_TEXT := "Terrain point %d"
const WHERE_TEXT := "At %.0f m %s, %.0f m %s"
const HINT_TEXT := "Height is the bump's top above the flat land (negative digs a hollow). It fades smoothly to nothing at the radius. Delete removes the point."
## Shown while the radius is under the core's pointed limit (T-215); %s is the limit.
const POINTED_TEXT := "Pointed: a radius under %s makes a sharp cone, not a hill. Widen the radius for a smooth bump."
## Steps of the height and radius boxes, metres.
const HEIGHT_STEP_M := 0.1
const RADIUS_STEP_M := 1.0

var title := Label.new()
var where_label := Label.new()
var height_spin: SpinBox = UnitSpin.new()
var radius_spin: SpinBox = UnitSpin.new()
var remove_button := Button.new()
var hint := Label.new()
## The pointed-cone warning (T-215).
var warning := Label.new()
## The Land terrain card that holds the selection; set before `setup`.
var terrain_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(where_label)
	var limit: float = TrackSession.land_max_height()
	add_child(row("Height", height_spin, -limit, limit, HEIGHT_STEP_M, set_height))
	add_child(row("Radius", radius_spin, TrackSession.land_min_radius(), TrackSession.land_max_radius(), RADIUS_STEP_M, set_radius))
	warning.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	warning.add_theme_color_override("font_color", EditorTheme.COLOUR_WARNING)
	add_child(warning)
	remove_button.text = "Remove point"
	remove_button.pressed.connect(func() -> void: terrain_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## A labelled number box from `low` to `high` in `step`s that calls `apply` on change.
static func row(text: String, spin: SpinBox, low: float, high: float, step: float, apply: Callable) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(apply)
	row.add_child(spin)
	return row


## The selected point's id, or empty.
func point_id() -> String:
	return terrain_panel.selected_point


## Sets the selected point's height, metres.
func set_height(value: float) -> bool:
	return report(session.set_land_height(point_id(), value))


## Sets the selected point's radius, metres.
func set_radius(value: float) -> bool:
	return report(session.set_land_radius(point_id(), value))


func refresh() -> void:
	# Shown only while a point is selected.
	var point: Dictionary = terrain_panel.selected_view(session.land_points())
	visible = not point.is_empty()
	if point.is_empty():
		return
	title.text = TITLE_TEXT % point["number"]
	where_label.text = where_text(point["at"])
	height_spin.show_metric(point["height"])
	radius_spin.show_metric(point["radius"])
	# Worded in the shown units, so it is set on every refresh.
	warning.text = Units.convert_text(POINTED_TEXT % ("%.0f m" % TrackSession.land_pointed_radius()))
	warning.visible = point["pointed"]


## Where map position `at` is, in words: metres east or west, and south or north (map Y is south).
static func where_text(at: Vector2) -> String:
	var east_west := "east" if at.x >= 0.0 else "west"
	var south_north := "south" if at.y >= 0.0 else "north"
	return Units.convert_text(WHERE_TEXT % [absf(at.x), east_west, absf(at.y), south_north])
