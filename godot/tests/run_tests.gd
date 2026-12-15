## Headless GDScript unit test runner (NFR-10). Runs every `test_*` method in
## every res://tests/unit/test_*.gd script, prints one line per failure, and
## exits non-zero if any test failed. Run with:
##   godot --headless --path godot --script res://tests/run_tests.gd
extends SceneTree

const AppState := preload("res://ui/app_state.gd")
const Units := preload("res://ui/units.gd")

## Folder holding the test scripts, and their name prefix.
const TEST_DIR := "res://tests/unit"
const PREFIX := "test_"


func _init() -> void:
	# Never read or write the real user's saved state during a test run.
	AppState.enabled = false
	# Tests run after the first frame so nodes added to the tree are fully ready.
	process_frame.connect(_run, CONNECT_ONE_SHOT)


## The test scripts, sorted so runs are repeatable.
func _scripts() -> Array[String]:
	var found: Array[String] = []
	for file in DirAccess.get_files_at(TEST_DIR):
		if file.begins_with(PREFIX) and file.get_extension() == "gd":
			found.append(TEST_DIR.path_join(file))
	found.sort()
	return found


## Runs one test method on a fresh instance; returns its failures.
func _run_one(script: GDScript, method: String) -> Array[String]:
	var test: RefCounted = script.new()
	test.tree = self
	await test.call(method)
	# Display units are app-wide; a test that changed them must not change the next one.
	Units.current = Units.System.METRIC
	# Free whatever the test added, so tests cannot affect each other.
	for child in root.get_children():
		child.queue_free()
	await process_frame
	return test.failures


func _run() -> void:
	var passed := 0
	var failed := 0
	for path in _scripts():
		var script: GDScript = load(path)
		# A script that does not parse counts as a failure rather than being skipped.
		if script == null or not script.can_instantiate():
			failed += 1
			printerr("FAIL %s: script did not load" % path.get_file())
			continue
		for method in script.get_script_method_list():
			var name: String = method["name"]
			if not name.begins_with(PREFIX):
				continue
			var failures: Array[String] = await _run_one(script, name)
			if failures.is_empty():
				passed += 1
			else:
				failed += 1
				for failure in failures:
					printerr("FAIL %s %s: %s" % [path.get_file(), name, failure])
	# Let the last test's nodes finish freeing so the exit reports no leaks.
	for child in root.get_children():
		child.queue_free()
	await process_frame
	print("GDSCRIPT TESTS: %d passed, %d failed" % [passed, failed])
	quit(1 if failed > 0 or passed == 0 else 0)
