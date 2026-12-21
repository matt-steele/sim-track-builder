# Scenery: service road spur ends sink under the road edge (TP-87)

**Done when:** A spur's last row sinks under the service road's edge so the overlap strip cannot z-fight; the export check ignores that tucked row

**Status:** merged (this PR)

## What exists now

`service/spurs.py::tucked` sinks each spur's last row (road vertices) `spur_tuck_m` (5 cm) below the ground, under the service road's surface. `ServiceBuild.problems` skips that row for spur pieces. Tests in `blender_plus/tests/test_service_spurs.py`.

## Follow-ups

- Painted bands stopping at walls: the Blender painted bands were removed (`run-off-remove-painted-bands`); no band code was found to fix. Asked the coordinator which bands are meant.
