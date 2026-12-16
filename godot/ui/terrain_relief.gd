## The generated relief part of the Land terrain card (T-042): turn rolling hills on or
## off, pick a landscape by its seed (or roll a new one), and set how tall the hills are,
## how wide, and how rough. The relief adds to the terrain points and curves, and the
## land still meets the road and the runoff through the falloff settings below it.
## Ranges and the settings relief starts with come from the core (NFR-18). The Land
## terrain card shows this section and passes its edits on.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the section.
const HEADING_TEXT := "Generated hills"
const TOGGLE_TEXT := "Rolling hills"
const NEW_SEED_TEXT := "New seed"
const HINT_TEXT := "Rolling hills made from a seed: each seed is a different landscape. Height is about how far the land rises and falls, hill size how wide the largest hills are, and roughness how much smaller bumps cover them. The hills add to the terrain points and curves."
## Steps of the boxes: metres, metres and percent.
const HEIGHT_STEP_M := 1.0
const FEATURE_STEP_M := 10.0
const ROUGHNESS_STEP_PERCENT := 5.0
## Roughness is a share in the core and a percentage in the card.
const PERCENT := 100.0

var toggle := CheckButton.new()
var seed_spin := SpinBox.new()
var new_seed_button := Button.new()
var height_spin: SpinBox = UnitSpin.new()
var feature_spin: SpinBox = UnitSpin.new()
var roughness_spin: SpinBox = UnitSpin.new()
var hint := Label.new()
## The track being edited.
var session: TrackSession
## The core's limits for the boxes.
var limits: Dictionary = {}


## Builds the controls for `track_session`; `heading` makes the section's title.
func build(track_session: TrackSession, heading: Callable) -> void:
	session = track_session
	limits = TrackSession.relief_limits()
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(heading.call(HEADING_TEXT))
	toggle.text = TOGGLE_TEXT
	toggle.toggled.connect(func(_on: bool) -> void: apply())
	add_child(toggle)
	_build_seed()
	roughness_spin.unit = "%"
	_add_row("Height", height_spin, limits["min_height"], limits["max_height"], HEIGHT_STEP_M)
	_add_row("Hill size", feature_spin, limits["min_feature"], limits["max_feature"], FEATURE_STEP_M)
	_add_row("Roughness", roughness_spin, limits["min_roughness"] * PERCENT, limits["max_roughness"] * PERCENT, ROUGHNESS_STEP_PERCENT)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## The seed row: a whole-number box and a button that rolls a new seed.
func _build_seed() -> void:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = "Seed"
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	seed_spin.min_value = 0
	seed_spin.max_value = limits["max_seed"]
	seed_spin.step = 1
	seed_spin.value_changed.connect(func(_value: float) -> void: apply())
	row.add_child(seed_spin)
	new_seed_button.text = NEW_SEED_TEXT
	new_seed_button.pressed.connect(roll_seed)
	row.add_child(new_seed_button)
	add_child(row)


## Adds a labelled number box from `low` to `high` in `step`s that applies on change.
func _add_row(text: String, spin: SpinBox, low: float, high: float, step: float) -> void:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(func(_value: float) -> void: apply())
	row.add_child(spin)
	add_child(row)


## Sets the track's relief from the controls; returns true when it was accepted. A
## refused setting (too steep, say) puts the boxes back to the track's relief.
func apply() -> bool:
	# Feet shown in imperial can round a whisker past the core's limits, so clamp first.
	var height := clampf(height_spin.metric_value(), limits["min_height"], limits["max_height"])
	var feature := clampf(feature_spin.metric_value(), limits["min_feature"], limits["max_feature"])
	var error: String = session.set_relief(toggle.button_pressed, int(seed_spin.value), height, feature, roughness_spin.metric_value() / PERCENT)
	if error != "":
		refresh()
	edit_done.emit(error)
	return error == ""


## Picks a different seed at random and applies it.
func roll_seed() -> bool:
	var top: int = limits["max_seed"]
	var old := int(seed_spin.value)
	var next := randi_range(0, top - 1)
	# Skipping the old seed keeps every other seed equally likely.
	if next >= old:
		next += 1
	seed_spin.set_value_no_signal(next)
	return apply()


## Shows the track's relief; the settings are greyed out while it is off.
func refresh() -> void:
	var relief: Dictionary = session.relief()
	toggle.set_pressed_no_signal(relief["on"])
	seed_spin.set_value_no_signal(relief["seed"])
	height_spin.show_metric(relief["height"])
	feature_spin.show_metric(relief["feature"])
	roughness_spin.show_metric(relief["roughness"] * PERCENT)
	var on: bool = relief["on"]
	for spin: SpinBox in [seed_spin, height_spin, feature_spin, roughness_spin]:
		spin.editable = on
	new_seed_button.disabled = not on
