## The selected terrain curve's card in the inspector: the selected point's height (when
## a point is selected), the curve's flat top and falloff widths, and buttons to remove
## the point or the whole curve. The selection itself lives in the Land terrain card's
## curves section. Ranges come from the core (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")
const TerrainInspector := preload("res://ui/terrain_inspector.gd")

## Words shown in the card.
const TITLE_TEXT := "Terrain curve %d"
const POINT_TEXT := "Point %d of %d · %s"
const NO_POINT_TEXT := "%d points: pick one on the map to set its height"
const HINT_TEXT := "Each point's height raises the land along the line (negative sinks it), easing smoothly between points. The land holds that height across the flat top, then falls off to its own level over the falloff width. Delete removes the selected point."
## Steps of the height and width boxes, metres.
const HEIGHT_STEP_M := 0.1
const WIDTH_STEP_M := 1.0

var title := Label.new()
var point_label := Label.new()
var height_row: HBoxContainer
var height_spin: SpinBox = UnitSpin.new()
var top_spin: SpinBox = UnitSpin.new()
var falloff_spin: SpinBox = UnitSpin.new()
var remove_point_button := Button.new()
var remove_curve_button := Button.new()
var hint := Label.new()
## The Land terrain card that holds the selection; set before `setup`.
var terrain_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	point_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(point_label)
	var limit: float = TrackSession.land_max_height()
	height_row = TerrainInspector.row("Height", height_spin, -limit, limit, HEIGHT_STEP_M, set_height)
	add_child(height_row)
	var limits: Dictionary = TrackSession.land_curve_limits()
	add_child(TerrainInspector.row("Flat top", top_spin, 0.0, limits["max_top"], WIDTH_STEP_M, func(_v: float) -> void: set_shape()))
	add_child(TerrainInspector.row("Falloff", falloff_spin, limits["min_falloff"], limits["max_falloff"], WIDTH_STEP_M, func(_v: float) -> void: set_shape()))
	remove_point_button.text = "Remove point"
	remove_point_button.pressed.connect(func() -> void: terrain_panel.remove_selected())
	add_child(remove_point_button)
	remove_curve_button.text = "Remove curve"
	remove_curve_button.pressed.connect(remove_curve)
	add_child(remove_curve_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The curves section holding the selection.
func _curves() -> VBoxContainer:
	return terrain_panel.curves


## Sets the selected point's height, metres.
func set_height(value: float) -> bool:
	var curves := _curves()
	return report(session.set_land_curve_height(curves.selected_curve, curves.selected_index, value))


## Sets the selected curve's flat top and falloff from the two boxes.
func set_shape() -> bool:
	var id: String = _curves().selected_curve
	return report(session.set_land_curve_shape(id, top_spin.metric_value(), falloff_spin.metric_value()))


## Removes the selected curve, whatever point is selected.
func remove_curve() -> bool:
	var curves := _curves()
	var id: String = curves.selected_curve
	curves.clear_selection()
	return report(session.remove_land_curve(id))


func refresh() -> void:
	# Shown only while a curve is selected; the point's rows only with a point.
	var curves := _curves()
	var curve: Dictionary = curves.selected_view(session.land_curves())
	visible = not curve.is_empty()
	if curve.is_empty():
		return
	var index: int = curves.selected_index
	var count: int = curve["points"].size()
	var has_point := index >= 0 and index < count
	title.text = TITLE_TEXT % curve["number"]
	height_row.visible = has_point
	remove_point_button.visible = has_point and count > 1
	if has_point:
		point_label.text = POINT_TEXT % [index + 1, count, TerrainInspector.where_text(curve["points"][index])]
		height_spin.show_metric(curve["heights"][index])
	else:
		point_label.text = NO_POINT_TEXT % count
	top_spin.show_metric(curve["top_width"])
	falloff_spin.show_metric(curve["falloff"])
