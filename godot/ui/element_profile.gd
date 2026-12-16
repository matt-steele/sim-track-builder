## The element card's road profile section (T-128, U-12): hold a cross-section over
## the whole selected element with a ramp in and out, or bank a corner into its turn.
## The ramp is the distance each side over which the road eases from the default
## profile to the chosen one. Each press is one undo step.
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the section.
const TITLE_TEXT := "Road profile on this element"
const RAMP_TEXT := "Ramp each side"
const APPLY_TEXT := "Apply to element"
const CAMBER_TEXT := "Camber this corner"
const CAMBER_TIP := "Banks the corner into its turn, with the ramp either side"
## Ramp field: default, step and the longest the core accepts (metres).
const DEFAULT_RAMP_M := 30.0
const RAMP_STEP_M := 1.0

var preset_option := OptionButton.new()
var ramp_spin: SpinBox = UnitSpin.new()
var apply_button := Button.new()
var camber_button := Button.new()


func _build() -> void:
	add_child(heading(TITLE_TEXT))
	for label in TrackSession.profile_preset_labels():
		preset_option.add_item(label)
	add_child(preset_option)
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = RAMP_TEXT
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	ramp_spin.set_metric_range(0.0, TrackSession.max_profile_ramp(), RAMP_STEP_M)
	ramp_spin.show_metric(DEFAULT_RAMP_M)
	row.add_child(ramp_spin)
	add_child(row)
	apply_button.text = APPLY_TEXT
	apply_button.pressed.connect(apply_preset)
	add_child(apply_button)
	camber_button.text = CAMBER_TEXT
	camber_button.tooltip_text = CAMBER_TIP
	camber_button.pressed.connect(camber_corner)
	add_child(camber_button)


## Holds the chosen preset over the selected element.
func apply_preset() -> bool:
	var preset: String = TrackSession.profile_preset_ids()[preset_option.selected]
	return report(session.apply_profile_to_element(session.selected(), preset, ramp_spin.metric_value()))


## Banks the selected corner into its turn.
func camber_corner() -> bool:
	return report(session.camber_corner(session.selected(), ramp_spin.metric_value()))


func refresh() -> void:
	# Only a corner can be cambered.
	var at: int = session.selected()
	camber_button.visible = at >= 0 and session.kind_name(at) == "corner"
	ramp_spin.show_metric(ramp_spin.metric_value())
