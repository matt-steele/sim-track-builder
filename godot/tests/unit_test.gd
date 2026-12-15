## Base for GDScript unit tests. A test script extends this and defines
## `test_*` methods; tests/run_tests.gd runs each one and reports failures.
extends RefCounted

## The running scene tree, for tests that need nodes in a live tree.
var tree: SceneTree
## Messages from failed checks in the current test.
var failures: Array[String] = []


## Records a failure unless `ok` is true.
func check(ok: bool, what: String) -> void:
	if not ok:
		failures.append(what)


## Records a failure unless two numbers agree within `tolerance`.
func check_near(actual: float, expected: float, what: String, tolerance := 1e-3) -> void:
	check(absf(actual - expected) <= tolerance, "%s: got %s, expected %s" % [what, actual, expected])


## Adds `node` to the live tree; the runner frees it after the test.
func add(node: Node) -> Node:
	tree.root.add_child(node)
	return node
