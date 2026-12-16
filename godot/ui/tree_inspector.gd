## The selected tree band's card in the inspector (T-043): its side, its rules (gap
## from the road, depth, density, spacing, unprotected gap, height scale), its species
## mix and seed, its length, why it does not fit (if it does not), and a button to
## remove it. The selection itself lives in the Trees card. Ranges come from the core
## (NFR-18).
extends "res://ui/panel.gd"

const UnitSpin := preload("res://ui/unit_spin.gd")

## Words shown in the card.
const TITLE_TEXT := "Tree band %d"
const LENGTH_TEXT := "%s long"
const MIX_TEXT := "Species mix"
const RESEED_TEXT := "New trees"
const HINT_TEXT := "Trees with no wall in front keep the unprotected gap from the road; behind a wall they may stand closer. The mix weights are shares of the trees. New trees picks another seed. Delete removes the band."
## The sides, as the core names them, and their words.
const SIDES := ["left", "right"]
const SIDE_LABELS := ["Left of the road", "Right of the road"]
## Each rule's label, whether it is a length (shown in the user's units) and its step,
## by the core's rule name (TrackSession.tree_rule_names()).
const RULES := {
	"fromRoadM": {"label": "Gap from road", "length": true, "step": 0.5},
	"depthM": {"label": "Depth", "length": true, "step": 1.0},
	"densityPerHa": {"label": "Trees per hectare", "length": false, "step": 1.0},
	"minSpacingM": {"label": "Spacing", "length": true, "step": 0.5},
	"clearM": {"label": "Unprotected gap", "length": true, "step": 0.5},
	"heightScale": {"label": "Height scale", "length": false, "step": 0.05},
}
## The most a species' weight in the mix may be set to here, and its step.
const MAX_WEIGHT := 10.0
const WEIGHT_STEP := 0.05

var title := Label.new()
var length_label := Label.new()
var error_label := Label.new()
var side_picker := OptionButton.new()
## Rule name to its number box, and species save name to its weight box.
var rule_spins := {}
var weight_spins := {}
var seed_spin := SpinBox.new()
var reseed_button := Button.new()
var remove_button := Button.new()
var hint := Label.new()
## The Trees card that holds the selection; set before `setup`.
var tree_panel: VBoxContainer


func _build() -> void:
	title.theme_type_variation = EditorTheme.HEADING_VARIATION
	add_child(title)
	add_child(length_label)
	error_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	error_label.add_theme_color_override("font_color", EditorTheme.COLOUR_ERROR)
	add_child(error_label)
	for label: String in SIDE_LABELS:
		side_picker.add_item(label)
	side_picker.item_selected.connect(set_side)
	add_child(side_picker)
	for rule: String in TrackSession.tree_rule_names():
		add_child(_rule_row(rule))
	add_child(heading(MIX_TEXT))
	var labels := TrackSession.tree_species_labels()
	var names := TrackSession.tree_species_names()
	for i in names.size():
		add_child(_weight_row(names[i], labels[i]))
	add_child(_row("Seed", seed_spin))
	seed_spin.max_value = TrackSession.tree_max_seed()
	seed_spin.value_changed.connect(func(v: float) -> void: set_seed(int(v)))
	reseed_button.text = RESEED_TEXT
	reseed_button.pressed.connect(reseed)
	add_child(reseed_button)
	remove_button.text = "Remove tree band"
	remove_button.pressed.connect(func() -> void: tree_panel.remove_selected())
	add_child(remove_button)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)


## A row with `text` and `control`.
static func _row(text: String, control: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	row.add_child(control)
	return row


## The number box row for rule `rule`, with the core's range.
func _rule_row(rule: String) -> HBoxContainer:
	var info: Dictionary = RULES.get(rule, {"label": rule, "length": false, "step": 1.0})
	var range_of: Vector2 = TrackSession.tree_rule_range(rule)
	var spin: SpinBox
	if info["length"]:
		spin = UnitSpin.new()
		spin.set_metric_range(range_of.x, range_of.y, info["step"])
		spin.metric_changed.connect(func(v: float) -> void: set_rule(rule, v))
	else:
		spin = SpinBox.new()
		spin.min_value = range_of.x
		spin.max_value = range_of.y
		spin.step = info["step"]
		spin.value_changed.connect(func(v: float) -> void: set_rule(rule, v))
	rule_spins[rule] = spin
	return _row(info["label"], spin)


## The weight box row for species `species`, labelled `label`.
func _weight_row(species: String, label: String) -> HBoxContainer:
	var spin := SpinBox.new()
	spin.max_value = MAX_WEIGHT
	spin.step = WEIGHT_STEP
	spin.value_changed.connect(func(v: float) -> void: set_weight(species, v))
	weight_spins[species] = spin
	return _row(label, spin)


## The selected band's id, or empty.
func band_id() -> String:
	return tree_panel.selected_band


## Moves the selected band to the `index`-th side.
func set_side(index: int) -> bool:
	return report(session.set_tree_side(band_id(), SIDES[index]))


## Sets rule `rule` of the selected band.
func set_rule(rule: String, value: float) -> bool:
	return report(session.set_tree_rule(band_id(), rule, value))


## Sets the weight of `species` in the selected band's mix.
func set_weight(species: String, value: float) -> bool:
	return report(session.set_tree_weight(band_id(), species, value))


## Sets the selected band's seed.
func set_seed(value: int) -> bool:
	return report(session.set_tree_seed(band_id(), value))


## Gives the selected band a new set of trees: the next seed, wrapping to 0 after the largest.
func reseed() -> bool:
	return set_seed(next_seed(int(seed_spin.value)))


## The seed after `current`, wrapping to 0 after the largest the core takes.
static func next_seed(current: int) -> int:
	return 0 if current >= TrackSession.tree_max_seed() else current + 1


func refresh() -> void:
	# Shown only while a band is selected.
	var band: Dictionary = tree_panel.selected_view(session.tree_bands())
	visible = not band.is_empty()
	if band.is_empty():
		return
	title.text = TITLE_TEXT % band["number"]
	length_label.text = LENGTH_TEXT % Units.length(band["length"], 0)
	error_label.text = band["error"]
	error_label.visible = band["error"] != ""
	side_picker.select(SIDES.find(band["side"]))
	var rules: Dictionary = band["rules"]
	for rule: String in rule_spins:
		var spin: SpinBox = rule_spins[rule]
		if spin is UnitSpin:
			spin.show_metric(rules[rule])
		else:
			spin.set_value_no_signal(rules[rule])
	var weights: Dictionary = band["weights"]
	for species: String in weight_spins:
		weight_spins[species].set_value_no_signal(weights[species])
	seed_spin.set_value_no_signal(band["seed"])
