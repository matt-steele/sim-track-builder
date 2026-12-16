## The 3D preview's sky and light (T-SKY): holds the Sky card and the light rig applier,
## reads the track's sky settings and the light they give from the session, lights the
## preview's sun and environment, and sends the card's edits to the track (one undo
## step per drag). The preview view only adds the card and passes the track in.
extends RefCounted

const SkyRig := preload("res://ui/preview3d/sky_rig.gd")
const SkyPanel := preload("res://ui/preview3d/sky_panel.gd")

## An edit was made to the track's sky settings (the document changed).
signal edited

var panel := SkyPanel.new()
var rig := SkyRig.new()
var _session: TrackSession
var _env: Environment
var _sun: DirectionalLight3D


## Lights `env` and `sun`, and sets the card's ranges from the core.
func attach(env: Environment, sun: DirectionalLight3D) -> void:
	_env = env
	_sun = sun
	panel.setup(JSON.parse_string(TrackSession.sky_options_json()))
	panel.sky_changed.connect(_on_changed)
	panel.preset_requested.connect(_on_preset)


## Shows the sky of `session`'s track: the card and the light.
func show_session(session: TrackSession) -> void:
	_session = session
	refresh()


## Reads the settings and light from the track and shows them.
func refresh() -> void:
	if _session == null or _env == null:
		return
	var state: Dictionary = JSON.parse_string(_session.sky_json())
	panel.show_state(state["settings"], state["golden_hour_h"])
	rig.apply(state["rig"], _env, _sun)


## The card changed: the track takes `settings`, or the card shows why not.
func _on_changed(settings: Dictionary) -> void:
	if _session == null:
		return
	var error: String = _session.set_sky_json(JSON.stringify(settings))
	if error != "":
		panel.show_error(error)
		return
	refresh()
	edited.emit()


## A weather preset was chosen: its cover and haze join the card's other settings.
func _on_preset(id: String) -> void:
	if _session == null:
		return
	var preset: Variant = JSON.parse_string(_session.sky_with_weather_json(id))
	if preset == null:
		return
	var settings := panel.settings()
	for key: String in ["weather", "cloudCover", "haze"]:
		settings[key] = preset[key]
	_on_changed(settings)
