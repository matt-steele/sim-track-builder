## Unit tests for ui/shell/export_target.gd, ac_export_target.gd, blender_export_target.gd and
## export_targets.gd.
extends "res://tests/unit_test.gd"

const ExportTarget := preload("res://ui/shell/export_target.gd")
const AcExportTarget := preload("res://ui/shell/ac_export_target.gd")
const BlenderExportTarget := preload("res://ui/shell/blender_export_target.gd")
const ExportTargets := preload("res://ui/shell/export_targets.gd")


## Stands in for the export panel: counts export starts.
class FakeExporter extends Node:
	var starts := 0
	var packets := 0

	func export_track() -> bool:
		starts += 1
		return true

	func export_blender_packet() -> bool:
		packets += 1
		return true


func test_the_base_target_is_an_empty_interface() -> void:
	var target: RefCounted = ExportTarget.new()
	var exporter := FakeExporter.new()
	check(target.id() == "" and target.label() == "" and target.note() == "", "base texts")
	check(not target.start_export(exporter) and exporter.starts == 0, "base exports nothing")
	exporter.free()


func test_assetto_corsa_names_itself_and_exports_through_the_panel() -> void:
	var target: RefCounted = AcExportTarget.new()
	var exporter := FakeExporter.new()
	check(target.id() == AcExportTarget.ID and target.label() == "Assetto Corsa", "names")
	check(target.note().contains("Formula Libre"), "note")
	check(target.start_export(exporter) and exporter.starts == 1, "export not started")
	exporter.free()


func test_blender_toolkit_names_itself_and_exports_a_packet_through_the_panel() -> void:
	var target: RefCounted = BlenderExportTarget.new()
	var exporter := FakeExporter.new()
	check(target.id() == BlenderExportTarget.ID and target.label() == "Blender Toolkit", "names")
	check(target.note() != "", "note")
	check(target.start_export(exporter) and exporter.packets == 1 and exporter.starts == 0, "packet not started")
	exporter.free()


func test_registry_lists_targets_and_falls_back_to_the_first() -> void:
	check(ExportTargets.all().size() == ExportTargets.TARGETS.size(), "all")
	check(ExportTargets.by_id(AcExportTarget.ID).id() == AcExportTarget.ID, "by id")
	check(ExportTargets.by_id(BlenderExportTarget.ID).label() == "Blender Toolkit", "blender by id")
	check(ExportTargets.by_id("unknown").id() == ExportTargets.all()[0].id(), "fallback")
