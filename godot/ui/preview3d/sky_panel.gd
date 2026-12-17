## The 3D preview's Sky card (T-SKY): where and when the track is (place, date, time,
## time zone, which way north lies) and the weather (a preset, cloud cover and haze).
## It only reports edits as the core's settings dictionary (`sky_changed`); the preview
## view sends them to the track and lights the scene. Ranges come from the core's
## options (NFR-18), handed to `setup`. It is one of the app's floating cards: styled like
## the tool card, dragged by its header, remembered where it was left, closed by the
## close button.
extends "res://ui/shell/floating_card.gd"

const ViewColumn := preload("res://ui/shell/view_column.gd")

## The user changed something; `settings` is the camelCase save form the core reads.
signal sky_changed(settings: Dictionary)
## A weather preset was chosen; the owner asks the core for the cover and haze it implies.
signal preset_requested(id: String)

const TITLE := "Sky and light"
const PLACE_TEXT := "Use a real place"
const PLACE_TIP := "Put the track at a latitude and longitude so the sun is where it really is, and the export tells AC and Content Manager where the track is."
const LATITUDE_TEXT := "Latitude (° N)"
const LONGITUDE_TEXT := "Longitude (° E)"
const DATE_TEXT := "Date (year, month, day)"
const TIME_TEXT := "Time of day"
const ZONE_TEXT := "Time zone (hours from UTC)"
const NORTH_TEXT := "Map north turned (° clockwise)"
const WEATHER_TEXT := "Weather"
const COVER_TEXT := "Cloud cover"
const HAZE_TEXT := "Haze"
const PHOTO_TEXT := "Photo sky"
const PHOTO_TIP := "Draw a real photographed sky behind the track. The photo sets the sun's height and the cloud cover; the date, time and north decide which way the sun is."
const NO_PHOTO_TEXT := "None (drawn sky)"
const GOLDEN_TEXT := "Golden hour"
const GOLDEN_TIP := "Set the time to the low, warm light before sunset on this date."
const NO_GOLDEN_TIP := "The sun does not set to golden hour on this date at this place."
## Slider and box steps: hours of time (a quarter hour), fractions, degrees, zone hours.
const TIME_STEP_H := 0.25
const FRACTION_STEP := 0.01
const DEGREES_STEP := 0.0001
const NORTH_STEP := 1.0
const ZONE_STEP := 0.5
const PANEL_WIDTH_PX := 360.0
## Id of the remembered position.
const CARD_ID := "sky"
## Room the default place leaves at the right for the view column, pixels.
const KEEP_RIGHT_PX := ViewColumn.COLUMN_WIDTH + CardLayout.MARGIN
## Minutes in an hour, for the time readout.
const MINUTES_PER_HOUR := 60
## Gap between the card's rows, pixels.
const ROW_GAP_PX := 4

var place_box := CheckBox.new()
var latitude_box := SpinBox.new()
var longitude_box := SpinBox.new()
var year_box := SpinBox.new()
var month_box := SpinBox.new()
var day_box := SpinBox.new()
var time_slider := HSlider.new()
var time_label := Label.new()
var zone_box := SpinBox.new()
var north_box := SpinBox.new()
var photo_box := OptionButton.new()
var weather_box := OptionButton.new()
var cover_slider := HSlider.new()
var haze_slider := HSlider.new()
var golden_button := Button.new()
var error_label := Label.new()
## The preset ids in the order the weather box lists them.
var weather_ids: Array[String] = []
## The settings last shown, so unchanged fields (the weather id) are kept.
var _current: Dictionary = {}
## True while the controls are being filled, so filling does not report an edit.
var _loading := false
var _grid := GridContainer.new()


func _init() -> void:
	super()
	card_id = CARD_ID
	custom_minimum_size.x = PANEL_WIDTH_PX
	set_header(TITLE)
	content.add_theme_constant_override("separation", ROW_GAP_PX)
	_grid.columns = 2
	content.add_child(_grid)
	_build_rows()
	error_label.add_theme_color_override("font_color", Color(1.0, 0.45, 0.4))
	error_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	content.add_child(error_label)
	visible = false


## The default place: top-right of the preview, left of the view column.
func default_position(canvas: Vector2) -> Vector2:
	return CardLayout.docked_right(size, canvas, KEEP_RIGHT_PX)


## Shows or hides the card; showing it sizes it to its content and puts it in place.
func show_card(on: bool) -> void:
	visible = on
	if on:
		fit_height()


## Sets the controls' ranges from the core's options (the dictionary `sky_options_json` gives).
func setup(options: Dictionary) -> void:
	photo_box.clear()
	photo_box.add_item(NO_PHOTO_TEXT)
	photo_box.set_item_metadata(0, null)
	for photo: Dictionary in options["hdris"]:
		photo_box.add_item(photo["label"])
		photo_box.set_item_metadata(photo_box.item_count - 1, photo["id"])
	weather_box.clear()
	weather_ids.clear()
	for weather: Dictionary in options["weathers"]:
		weather_box.add_item(weather["label"])
		weather_ids.append(weather["id"])
	_range(latitude_box, -options["max_latitude_deg"], options["max_latitude_deg"], DEGREES_STEP)
	_range(longitude_box, -options["max_longitude_deg"], options["max_longitude_deg"], DEGREES_STEP)
	_range(year_box, options["min_year"], options["max_year"], 1.0)
	_range(month_box, 1, 12, 1.0)
	_range(day_box, 1, 31, 1.0)
	_range(zone_box, options["min_utc_offset_h"], options["max_utc_offset_h"], ZONE_STEP)
	_range(north_box, -options["max_north_deg"], options["max_north_deg"], NORTH_STEP)
	_slider(time_slider, 0.0, options["hours"], TIME_STEP_H)


## Fills the controls from the settings `state` (a camelCase dictionary) and the golden hour (-1 for none).
func show_state(state: Dictionary, golden_hour_h: float) -> void:
	_loading = true
	_current = state.duplicate(true)
	var place: Variant = state.get("location")
	place_box.button_pressed = place != null
	latitude_box.editable = place != null
	longitude_box.editable = place != null
	latitude_box.value = place["latitudeDeg"] if place != null else 0.0
	longitude_box.value = place["longitudeDeg"] if place != null else 0.0
	var date: Dictionary = state["date"]
	year_box.value = date["year"]
	month_box.value = date["month"]
	day_box.value = date["day"]
	time_slider.value = state["timeH"]
	time_label.text = clock_text(state["timeH"])
	zone_box.value = state["utcOffsetH"]
	north_box.value = state["northDeg"]
	weather_box.select(maxi(weather_ids.find(state["weather"]), 0))
	_show_photo(state.get("hdri"))
	cover_slider.value = state["cloudCover"]
	haze_slider.value = state["haze"]
	golden_button.disabled = golden_hour_h < 0.0
	golden_button.tooltip_text = NO_GOLDEN_TIP if golden_hour_h < 0.0 else GOLDEN_TIP
	golden_button.set_meta("hour", golden_hour_h)
	error_label.text = ""
	_loading = false


## Selects the photo sky `id` (null for the drawn sky); a photo sets the cloud itself, so
## the weather and cover controls are off while one is chosen.
func _show_photo(id: Variant) -> void:
	photo_box.select(0)
	for index in photo_box.item_count:
		if photo_box.get_item_metadata(index) == id:
			photo_box.select(index)
	var drawn := id == null
	weather_box.disabled = not drawn
	cover_slider.editable = drawn


## Shows why the last edit was refused ("" clears it).
func show_error(message: String) -> void:
	error_label.text = message


## "14:30" for 14.5 hours.
static func clock_text(hours: float) -> String:
	var minutes := roundi(hours * MINUTES_PER_HOUR)
	return "%02d:%02d" % [minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR]


## The settings the controls show, in the form the core reads.
func settings() -> Dictionary:
	var out := _current.duplicate(true)
	if place_box.button_pressed:
		out["location"] = {"latitudeDeg": latitude_box.value, "longitudeDeg": longitude_box.value}
	else:
		out["location"] = null
	out["date"] = {"year": int(year_box.value), "month": int(month_box.value), "day": int(day_box.value)}
	out["timeH"] = time_slider.value
	out["utcOffsetH"] = zone_box.value
	out["northDeg"] = north_box.value
	out["cloudCover"] = cover_slider.value
	out["haze"] = haze_slider.value
	out["hdri"] = photo_box.get_item_metadata(maxi(photo_box.selected, 0))
	var chosen := weather_box.selected
	if chosen >= 0 and chosen < weather_ids.size():
		out["weather"] = weather_ids[chosen]
	return out


## Builds the labelled rows.
func _build_rows() -> void:
	place_box.text = PLACE_TEXT
	place_box.tooltip_text = PLACE_TIP
	place_box.toggled.connect(func(_on: bool) -> void: _edited())
	_grid.add_child(place_box)
	_grid.add_child(Control.new())
	_row(LATITUDE_TEXT, latitude_box)
	_row(LONGITUDE_TEXT, longitude_box)
	var date_row := HBoxContainer.new()
	for box in [year_box, month_box, day_box]:
		date_row.add_child(box)
	_row(DATE_TEXT, date_row)
	var time_row := HBoxContainer.new()
	time_slider.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	time_row.add_child(time_slider)
	time_row.add_child(time_label)
	_row(TIME_TEXT, time_row)
	_row(ZONE_TEXT, zone_box)
	_row(NORTH_TEXT, north_box)
	photo_box.tooltip_text = PHOTO_TIP
	photo_box.item_selected.connect(func(_index: int) -> void: _edited())
	_row(PHOTO_TEXT, photo_box)
	weather_box.item_selected.connect(_on_weather_chosen)
	_row(WEATHER_TEXT, weather_box)
	_row(COVER_TEXT, cover_slider)
	_row(HAZE_TEXT, haze_slider)
	_slider(cover_slider, 0.0, 1.0, FRACTION_STEP)
	_slider(haze_slider, 0.0, 1.0, FRACTION_STEP)
	golden_button.text = GOLDEN_TEXT
	golden_button.pressed.connect(_on_golden)
	_grid.add_child(golden_button)
	for box: SpinBox in [latitude_box, longitude_box, year_box, month_box, day_box, zone_box, north_box]:
		box.value_changed.connect(func(_v: float) -> void: _edited())


## Adds a label and its control.
func _row(text: String, control: Control) -> void:
	var label := Label.new()
	label.text = text
	_grid.add_child(label)
	control.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_grid.add_child(control)


## Sets a spin box's range and step.
func _range(box: SpinBox, low: float, high: float, step: float) -> void:
	box.min_value = low
	box.max_value = high
	box.step = step


## Sets a slider's range and step, and reports its drags.
func _slider(slider: HSlider, low: float, high: float, step: float) -> void:
	slider.min_value = low
	slider.max_value = high
	slider.step = step
	slider.focus_mode = Control.FOCUS_NONE
	if not slider.value_changed.is_connected(_on_slider):
		slider.value_changed.connect(_on_slider)


## A slider moved: the time readout follows, and the edit is reported.
func _on_slider(_value: float) -> void:
	time_label.text = clock_text(time_slider.value)
	_edited()


## A preset was chosen: the cover and haze take its values (the core knows them).
func _on_weather_chosen(_index: int) -> void:
	preset_requested.emit(weather_ids[weather_box.selected])


## The Golden hour button: moves the time there.
func _on_golden() -> void:
	var hour: float = golden_button.get_meta("hour", -1.0)
	if hour >= 0.0:
		time_slider.value = hour


## Reports the controls' settings unless they are being filled.
func _edited() -> void:
	if not _loading:
		sky_changed.emit(settings())

