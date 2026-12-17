## The selected elevation point's own land shape (T-229, under T-226): by default a point
## uses the track's Hold and Falloff for the land beside the road; here it can have its
## own, which blend smoothly into its neighbours'. Shown only once the road has been fitted
## to the terrain. Ranges come from the core (NFR-18).
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the section.
const OWN_TEXT := "Own land hold and falloff"
## Step of the boxes, metres.
const STEP_M := 0.5

var own_check := CheckBox.new()
var hold_spin: SpinBox = UnitSpin.new()
var falloff_spin: SpinBox = UnitSpin.new()
## The track being edited.
var session: TrackSession
## The selected point's id, or empty.
var point_id := ""
## The largest distance the core allows, metres.
var max_m := 1.0


## Builds the controls for `track_session`.
func build(track_session: TrackSession) -> void:
	session = track_session
	max_m = TrackSession.fit_limits()["max_shape"]
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	own_check.text = OWN_TEXT
	own_check.toggled.connect(func(_on: bool) -> void: apply())
	add_child(own_check)
	_add_row("Hold", hold_spin)
	_add_row("Falloff", falloff_spin)
	visible = false


## Adds a labelled number box.
func _add_row(text: String, spin: SpinBox) -> void:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(0.0, max_m, STEP_M)
	spin.metric_changed.connect(func(_value: float) -> void: apply())
	row.add_child(spin)
	add_child(row)


## Sets the selected point's shape from the controls; returns true when it was accepted.
func apply() -> bool:
	if point_id == "":
		return false
	var hold := clampf(hold_spin.metric_value(), 0.0, max_m)
	var falloff := clampf(falloff_spin.metric_value(), 0.0, max_m)
	var error: String = session.set_elevation_shape(point_id, own_check.button_pressed, hold, falloff)
	if error != "":
		show_point(point_id, session.land_shape())
	edit_done.emit(error)
	return error == ""


## Shows point `view` (an elevation_points() entry, or empty for none selected) for the
## track's land shape `shape` (land_shape()); hidden until the road has been fitted.
func show_point(view_or_id: Variant, shape: Dictionary) -> void:
	var view := _view_of(view_or_id)
	point_id = view.get("id", "")
	visible = point_id != "" and shape["on"]
	if not visible:
		return
	var own: bool = view["own_shape"]
	own_check.set_pressed_no_signal(own)
	# A point with no override of its own shows the track's default.
	hold_spin.show_metric(view["hold"] if own and view["hold"] >= 0.0 else shape["hold"])
	falloff_spin.show_metric(view["falloff"] if own and view["falloff"] >= 0.0 else shape["falloff"])
	hold_spin.editable = own
	falloff_spin.editable = own


## The view for `view_or_id`: the dictionary itself, or the point with that id.
func _view_of(view_or_id: Variant) -> Dictionary:
	if view_or_id is Dictionary:
		return view_or_id
	for point: Dictionary in session.elevation_points():
		if point["id"] == view_or_id:
			return point
	return {}
