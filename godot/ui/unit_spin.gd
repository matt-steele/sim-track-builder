## A number box for a metric value shown in the user's units (Units.current): the
## box shows feet in imperial, and reports the value back in metres, so panels keep
## working in metres. Each refresh's `show_metric` re-applies the units, so a change
## in Preferences shows at the next refresh.
extends SpinBox

## The value changed; `value_m` is in the metric unit.
signal metric_changed(value_m: float)

const Units := preload("res://ui/units.gd")

## The metric unit of the value ("m" by default).
var unit := "m"
## The range and step in the metric unit.
var _low := 0.0
var _high := 1.0
var _step := 0.01
## The units the range was last shown in.
var _shown_in: int = -1


func _init() -> void:
	value_changed.connect(func(shown: float) -> void: metric_changed.emit(metric_value()))
	# Long suffixes would otherwise scroll the number out of a narrow box.
	get_line_edit().expand_to_text_length = true


## Sets the range and step in the metric unit.
func set_metric_range(low: float, high: float, step_m: float) -> void:
	_low = low
	_high = high
	_step = step_m
	_apply_units()


## Shows `value_m` (metric) in the current units without reporting a change.
func show_metric(value_m: float) -> void:
	if _shown_in != Units.current:
		_apply_units()
	set_value_no_signal(Units.to_display(value_m, unit, Units.current))


## The value shown, in the metric unit.
func metric_value() -> float:
	return Units.from_display(value, unit, Units.current)


## Shows the range, step and suffix in the current units, keeping the value.
func _apply_units() -> void:
	var kept := metric_value() if _shown_in >= 0 else _low
	_shown_in = Units.current
	# A new range can clamp the value, which would report a change nobody made.
	set_block_signals(true)
	min_value = Units.to_display(_low, unit, Units.current)
	max_value = Units.to_display(_high, unit, Units.current)
	step = Units.nice_step(_step, unit, Units.current)
	suffix = Units.label(unit, Units.current)
	value = Units.to_display(kept, unit, Units.current)
	set_block_signals(false)
