## Finds the two things the polished export needs on this computer: the Blender program and
## the `blender_plus/` folder holding the headless build script (TP-143). Every lookup takes its
## environment and file checks as callables, so tests can fake a computer.
extends RefCounted

const BlenderInstaller := preload("res://ui/shell/blender_installer.gd")

## Environment variable that names the Blender program (wins over the usual install places).
const ENV_BLENDER := "STB_BLENDER"
## Environment variable that names the `blender_plus/` folder.
const ENV_PLUS := "STB_BLENDER_PLUS"
## Environment variable that names the Godot program that runs the .stbg tool (TP-145).
const ENV_GODOT := "STB_GODOT"
## The build script, relative to the `blender_plus/` folder (also how that folder is recognised).
const BUILD_SCRIPT := "scripts/blender/build_blend.py"
## Folder name of the Track Polish code, beside the editor program or the repository's `godot/`.
const PLUS_FOLDER := "blender_plus"
## Blender programs at fixed places, tried in order after the environment variable.
const FIXED_BLENDERS: Array[String] = [
	"/Applications/Blender.app/Contents/MacOS/Blender",
	"/usr/local/bin/blender",
	"/usr/bin/blender",
	"/snap/bin/blender",
]
## Folders whose `Blender*` sub-folders each hold a `blender.exe` (the Windows installer layout).
const VERSIONED_ROOTS: Array[String] = [
	"C:/Program Files/Blender Foundation",
	"C:/Program Files (x86)/Blender Foundation",
]
## Name of the Blender program inside a versioned folder.
const VERSIONED_BINARY := "blender.exe"
## Sub-folder prefix of an installed Blender version.
const VERSIONED_PREFIX := "Blender"
## Shown when no Blender was found and none can be downloaded; names the variable that points at one.
const NO_BLENDER_TEXT := "Blender was not found. Install Blender 5.2 or set %s to its program."
## Shown when the `blender_plus` folder was not found.
const NO_PLUS_TEXT := "The Track Polish scripts (blender_plus/) were not found next to the editor. Set %s."

## Reads an environment variable: `func(name: String) -> String`.
var env: Callable = func(name: String) -> String: return OS.get_environment(name)
## Tells whether a file exists: `func(path: String) -> bool`.
var file_exists: Callable = func(path: String) -> bool: return FileAccess.file_exists(path)
## Lists the sub-folder names of a folder: `func(path: String) -> PackedStringArray`.
var list_dirs: Callable = _real_list_dirs
## The running program's path: `func() -> String`.
var executable: Callable = func() -> String: return OS.get_executable_path()
## The project's folder on disk: `func() -> String`.
var project_dir: Callable = func() -> String: return ProjectSettings.globalize_path("res://")
## Downloads and finds the Blender the editor installs itself.
var installer: RefCounted = BlenderInstaller.new()
## Folders that may hold `blender_plus/` (the repository root, the editor program's folder).
var plus_parents: Array[String] = []


## Starts with the usual parents: the repository root (the project folder's parent, for a
## checkout) and the editor program's own folder (for an installed build).
func _init() -> void:
	plus_parents = default_parents(ProjectSettings.globalize_path("res://"), OS.get_executable_path())


## The folders to look in for `blender_plus/`, given the project folder and the editor program.
static func default_parents(project_dir: String, executable: String) -> Array[String]:
	return [project_dir.path_join("..").simplify_path(), executable.get_base_dir()]


## Lists the sub-folders of `path`, or none when it does not exist (the Windows install folders
## are absent on other systems, and the engine prints an error for a missing folder).
static func _real_list_dirs(path: String) -> PackedStringArray:
	if not DirAccess.dir_exists_absolute(path):
		return PackedStringArray()
	return DirAccess.get_directories_at(path)


## Returns the Blender program to run, or "" when none was found.
func find_blender() -> String:
	# Step 1: an explicit choice wins, even when its file cannot be seen (a launcher on the path).
	var chosen: String = env.call(ENV_BLENDER)
	if not chosen.is_empty():
		return chosen
	# Step 2: the Blender the editor downloaded itself is the pinned, known-good one, so it
	# beats any system install (the status strip's "install beside it" relies on this).
	var own: String = installer.installed_binary(find_plus())
	if not own.is_empty():
		return own
	# Step 3: the fixed install places.
	for path in FIXED_BLENDERS:
		if file_exists.call(path):
			return path
	# Step 4: the newest versioned install folder (names sort as text, so 5.10 may lose to 5.9;
	# acceptable because the pinned series is fixed).
	for root in VERSIONED_ROOTS:
		var names: Array = Array(list_dirs.call(root))
		names.sort()
		names.reverse()
		for name: String in names:
			var binary := root.path_join(name).path_join(VERSIONED_BINARY)
			if name.begins_with(VERSIONED_PREFIX) and file_exists.call(binary):
				return binary
	return ""


## Whether Blender is missing but the editor can download it (the scripts and a pin for this
## computer exist), so the export may start and fetch it first.
func needs_install() -> bool:
	var plus := find_plus()
	return find_blender().is_empty() and not plus.is_empty() and installer.unavailable_reason(plus).is_empty()


## Returns the `blender_plus/` folder, or "" when none holds the build script.
func find_plus() -> String:
	# Step 1: the environment variable, then each parent folder's `blender_plus/`.
	var candidates: Array[String] = []
	var chosen: String = env.call(ENV_PLUS)
	if not chosen.is_empty():
		candidates.append(chosen)
	for parent in plus_parents:
		candidates.append(parent.path_join(PLUS_FOLDER))
	# Step 2: the first one that has the build script is the one.
	for folder in candidates:
		if file_exists.call(folder.path_join(BUILD_SCRIPT)):
			return folder
	return ""


## Why the Blender stage cannot run here, or "" when both parts were found.
func unavailable_reason() -> String:
	if find_blender().is_empty():
		return NO_BLENDER_TEXT % ENV_BLENDER
	if find_plus().is_empty():
		return NO_PLUS_TEXT % ENV_PLUS
	return ""


## The Godot program that packs the .stbg: the editor itself (it carries the Rust library the
## tool needs), unless `STB_GODOT` names another.
func find_godot() -> String:
	var chosen: String = env.call(ENV_GODOT)
	return chosen if not chosen.is_empty() else executable.call()


## The project folder the .stbg tool runs in.
func godot_project() -> String:
	return project_dir.call()
