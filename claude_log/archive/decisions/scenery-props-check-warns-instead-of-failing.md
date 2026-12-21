# Scenery: props check warns instead of failing

- **2026-12-19: A prop low over a drivable or kerb surface is a build warning, not an export error.** Alternatives: keep failing the export. Why: the editor decides where each item stands, so a person's own placement must not block the export; the vertex limit stays an error. Reverse: return props_warnings() from PropsBuild.problems().
