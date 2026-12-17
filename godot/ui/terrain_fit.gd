## The Fit to terrain part of the Land terrain card (T-229, under T-226): lay the road on
## the ground. One button reads the land's height under the centreline and replaces the
## automatic elevation points so the road follows it within a tolerance band and a
## maximum grade; the land is then held at the road edge's height for the Hold distance
## and slopes to the natural ground over the Falloff. The Hold and Falloff are the
## track's defaults, which an elevation point can override. Refitting is only ever this
## button. Ranges and defaults come from the core (NFR-18).
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const UnitSpin := preload("res://ui/unit_spin.gd")
const Units := preload("res://ui/units.gd")

## Words shown in the section.
const HEADING_TEXT := "Fit to terrain"
const FIT_TEXT := "Fit road to terrain"
const REPLACE_TEXT := "Replace my own points too"
const PLAIN_TEXT := "Back to the plain falloff"
const OFF_TEXT := "Not fitted: the land meets the road with the falloff below."
const ON_TEXT := "Fitted: the land is held at the road edge's height, then slopes to the ground."
const DONE_TEXT := "Fitted with %d points (%d of yours kept)."
const REPLACED_TEXT := "Fitted with %d points (yours replaced)."
const STEEP_TEXT := " %d stretches are steeper than %.0f%%, the first at %.0f m (up to %.0f%%): add a cut or a longer approach."
const HINT_TEXT := "Lays the road on the ground: its centre follows the land within the band, climbing no steeper than the grade, with an elevation point where it needs one. Camber and profile stay as drawn. The land beside the road then keeps the road edge's height for the Hold distance and slopes to the ground over the Falloff (0 and 0 make a cliff). Select an elevation point to give it its own Hold and Falloff. Points you placed or edited are never moved unless you ask."
## Steps of the boxes: metres, percent, metres and metres.
const BAND_STEP_M := 0.1
const GRADE_STEP_PERCENT := 1.0
const SHAPE_STEP_M := 0.5
## The grade is rise over run in the core and a percentage in the card.
const PERCENT := 100.0

var status := Label.new()
var band_spin: SpinBox = UnitSpin.new()
var grade_spin: SpinBox = UnitSpin.new()
var hold_spin: SpinBox = UnitSpin.new()
var falloff_spin: SpinBox = UnitSpin.new()
var replace_check := CheckBox.new()
var fit_button := Button.new()
var plain_button := Button.new()
var hint := Label.new()
## The track being edited.
var session: TrackSession
## The core's limits and defaults for the boxes.
var limits: Dictionary = {}


## Builds the controls for `track_session`; `heading` makes the section's title.
func build(track_session: TrackSession, heading: Callable) -> void:
	session = track_session
	limits = TrackSession.fit_limits()
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(heading.call(HEADING_TEXT))
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(status)
	grade_spin.unit = "%"
	_add_row("Tolerance band", band_spin, 0.0, limits["max_band"], BAND_STEP_M)
	_add_row("Maximum grade", grade_spin, 1.0, limits["max_grade"] * PERCENT, GRADE_STEP_PERCENT)
	_add_row("Hold", hold_spin, 0.0, limits["max_shape"], SHAPE_STEP_M)
	_add_row("Falloff", falloff_spin, 0.0, limits["max_shape"], SHAPE_STEP_M)
	add_child(replace_check)
	replace_check.text = REPLACE_TEXT
	fit_button.text = FIT_TEXT
	fit_button.pressed.connect(fit)
	add_child(fit_button)
	plain_button.text = PLAIN_TEXT
	plain_button.pressed.connect(go_plain)
	add_child(plain_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)
	_show_defaults()


## Adds a labelled number box from `low` to `high` in `step`s.
func _add_row(text: String, spin: SpinBox, low: float, high: float, step: float) -> void:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(func(_value: float) -> void: _on_shape_changed(spin))
	row.add_child(spin)
	add_child(row)


## The boxes' starting values: the core's defaults.
func _show_defaults() -> void:
	var defaults: Dictionary = limits["defaults"]
	band_spin.show_metric(defaults["band"])
	grade_spin.show_metric(defaults["grade"] * PERCENT)
	hold_spin.show_metric(defaults["hold"])
	falloff_spin.show_metric(defaults["falloff"])


## Hold or Falloff changed: once fitted they set the track's land at once.
func _on_shape_changed(spin: SpinBox) -> void:
	if (spin == hold_spin or spin == falloff_spin) and session.land_shape()["on"]:
		var error: String = session.set_land_shape(_clamped(hold_spin), _clamped(falloff_spin))
		if error != "":
			refresh()
		edit_done.emit(error)


## `spin`'s metric value kept inside the core's limit (feet can round a whisker past it).
func _clamped(spin: SpinBox) -> float:
	return clampf(spin.metric_value(), 0.0, limits["max_shape"])


## Fits the road to the terrain with the boxes' settings; returns true when it was accepted.
func fit() -> bool:
	var result: Dictionary = session.fit_to_terrain(
		clampf(band_spin.metric_value(), 0.0, limits["max_band"]),
		grade_spin.metric_value() / PERCENT,
		_clamped(hold_spin), _clamped(falloff_spin), replace_check.button_pressed)
	var error: String = result["error"]
	if error == "":
		status.text = (REPLACED_TEXT % result["created"]) if replace_check.button_pressed \
			else DONE_TEXT % [result["created"], result["manual"]]
		if result["steep"] > 0:
			status.text += Units.convert_text(STEEP_TEXT % [result["steep"], limits["report_grade"] * PERCENT, result["steep_start"], result["steep_grade"] * PERCENT])
	edit_done.emit(error)
	return error == ""


## Goes back to the plain falloff settings (the markers stay as they are).
func go_plain() -> bool:
	var error: String = session.clear_land_shape()
	edit_done.emit(error)
	return error == ""


## Whether the road has been fitted, so the land follows the Hold and Falloff.
func fitted() -> bool:
	return session.land_shape()["on"]


## Shows the track's state: the Hold and Falloff of a fitted track, and what the button does.
func refresh() -> void:
	var shape: Dictionary = session.land_shape()
	if shape["on"]:
		hold_spin.show_metric(shape["hold"])
		falloff_spin.show_metric(shape["falloff"])
		status.text = ON_TEXT
	elif status.text == "" or status.text == ON_TEXT:
		status.text = OFF_TEXT
	plain_button.visible = shape["on"]
