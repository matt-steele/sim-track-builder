## Reads Blender's state for the Export dialog (TP-141 phase 2): is it installed, which series,
## can the editor fetch it, is a download running. It looks with the same finder the export uses
## (polish_tools.gd), so what the strip says is what the run will do. The one slow look is
## `blender --version` for a Blender the editor did not install; its answer is remembered per
## program, and a Blender the editor installed is trusted at its pinned version.
extends RefCounted

const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const PolishTools := preload("res://ui/shell/polish_tools.gd")

## Sent when the download moves on, so a shown strip can redraw.
signal changed

## Finds Blender, the scripts and the installer.
var tools: RefCounted = PolishTools.new()
## Asks a Blender program for its version: `func(path: String) -> String` (the program's
## `--version` output). Replaced in tests.
var version_probe: Callable = _real_probe

var _versions := {}
var _line := ""
var _failure := ""
var _fraction := 0.0


## Shares `installer` (the export pipeline's) so one download serves the strip and the run.
func use_installer(installer: RefCounted) -> void:
	tools.installer = installer
	if not installer.progress.is_connected(_on_progress):
		installer.progress.connect(_on_progress)
	if not installer.finished.is_connected(_on_finished):
		installer.finished.connect(_on_finished)


## Runs `path --version` and returns what it printed, or "" when it could not run.
static func _real_probe(path: String) -> String:
	# A program that is not there would make the engine print an error.
	if not FileAccess.file_exists(path):
		return ""
	var output := []
	var code := OS.execute(path, PackedStringArray(["--version"]), output, true)
	return "" if code != OK or output.is_empty() else str(output[0])


## The state now.
func read() -> RefCounted:
	var status: RefCounted = BlenderStatus.new()
	# Step 1: the scripts and the pin say what is needed and whether a download can supply it.
	var plus: String = tools.find_plus()
	var asset: Dictionary = tools.installer.asset(plus)
	status.downloadable = not plus.is_empty() and not asset.has("error")
	status.pinned_version = str(asset.get("version", ""))
	status.series = BlenderStatus.series_of(status.pinned_version)
	# Step 2: a running download shows as such; missing scripts end it.
	if tools.installer.is_running():
		status.state = BlenderStatus.State.DOWNLOADING
		status.message = _line
		status.fraction = _fraction
		return status
	if plus.is_empty():
		status.message = PolishTools.NO_PLUS_TEXT % PolishTools.ENV_PLUS
		return status
	# Step 3: no Blender at all.
	status.path = tools.find_blender()
	if status.path.is_empty():
		_describe_missing(status, asset)
		return status
	# Step 4: one is found; its series decides.
	_describe_found(status, plus)
	return status


## Sets the state of a computer with no Blender: fetchable (with the last failure, if any) or not.
func _describe_missing(status: RefCounted, asset: Dictionary) -> void:
	if status.downloadable:
		status.state = BlenderStatus.State.NOT_INSTALLED
		status.message = _failure
	else:
		status.message = str(asset.get("error", PolishTools.NO_BLENDER_TEXT % PolishTools.ENV_BLENDER))


## Fills in the source and version of the Blender at `status.path`, and the state they imply.
func _describe_found(status: RefCounted, plus: String) -> void:
	var own: String = tools.installer.installed_binary(plus)
	var from_env: bool = not str(tools.env.call(PolishTools.ENV_BLENDER)).is_empty()
	if from_env:
		status.source = BlenderStatus.SOURCE_ENV
	elif status.path == own:
		status.source = BlenderStatus.SOURCE_OWN
	else:
		status.source = BlenderStatus.SOURCE_SYSTEM
	# Our own install is the pinned version; any other is asked.
	status.version = status.pinned_version if status.path == own else _version_of(status.path)
	var wrong: bool = not status.series.is_empty() and not status.version.is_empty() \
		and BlenderStatus.series_of(status.version) != status.series
	status.state = BlenderStatus.State.WRONG_SERIES if wrong else BlenderStatus.State.READY
	# An explicit STB_BLENDER always wins, so installing another cannot change the outcome.
	if from_env:
		status.downloadable = false


## The version of the program at `path`, asked once and remembered ("" when it cannot say).
func _version_of(path: String) -> String:
	if not _versions.has(path):
		_versions[path] = BlenderStatus.parse_version(str(version_probe.call(path)))
	return _versions[path]


## Starts the download. Returns false when it could not start.
func install() -> bool:
	return tools.installer.install(tools.find_plus())


## Stops a running download.
func cancel() -> void:
	tools.installer.cancel()


## The download moved on.
func _on_progress(text: String, fraction: float) -> void:
	_failure = ""
	_line = text
	_fraction = fraction
	changed.emit()


## The download ended; the next `read` finds the new state.
func _on_finished(ok: bool, message: String) -> void:
	_failure = "" if ok else message
	changed.emit()
