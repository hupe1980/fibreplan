# Changelog

## 0.5.1 (2026-12-14)

- **Fix:** `SeveralConnectionPoints` names every HÜP/ApL of a site. In 0.5.0 a site with more HÜP/ApL than a grid
  cell lists at once lost the rest, and the check slowed to seconds on such a site; it is linear again.

## 0.5.0 (2026-12-14)

A hard cut: findings are keys with typed values, in German or English.

- **Message keys.** `Finding::message` is a `Message`: a stable `Key` (`LengthTooShort.times`,
  `SeveralConnectionPoints`, `Unreadable.zipEncrypted`) and named, typed values. `message.text(Lang::En)` renders
  English, `Display` German as before. JSON adds `lang`, `summary` and per finding `key`, `values`, `message`; GeoJSON
  points add `key`. `to_json` and `to_geojson` take a `Lang`. All 89 keys: [Rules](site/content/docs/rules.md).
- **English everywhere.** `fibreplan --lang en`; the module's `check(edition, phase, lang)`; an English checker page at
  `/en/checker/`. Names stay German.
- **Reader errors are keyed** too: `Error` is `{ file, message }` instead of `Error::Format(String)`. In an
  `Unreadable` or `PartMissing` finding the file moves from the text into `layer` ("Fehler in 3.2.2.1 Trassenbau: es
  fehlt PRJ").
- **One cause, one finding.** `SeveralConnectionPoints` per site and `ReferenceCycle` per cycle, no longer one per
  layer; macOS metadata is its own `ExtraFile.macos` finding.
- `Message` and `Severity` render in a language; `Report::summary`, `Report::display`, `Finding::display`.

## 0.4.0 (2026-12-12)

All five anomalies of the authority's 5.1 checklist are now checked.

- **New warnings (5.1):** `NoDuct`, a new connection (`zustand` 1) along no duct; `TrenchOverExistingDuct`, Trassenbau
  along an existing duct (`zustand` 1, 3, 4) with no new duct beside it. Radio links and overhead cables marked as the
  checklist advises (`v_a_sonst` *oberirdisch*, or a trench with `verfahren` 10) are exempt. Not in 6.0, which
  provides for cables in trenches (2.5.4).
- **Route findings are placed** where the line leaves its route, not at its start.
- **Messages:** `LayerMissing` reads "fehlt; für die Phase … einzureichen"; `NotAlongRoute` no longer claims a missing
  duct, which `NoDuct` now reports; a skipped route check says "Lage zu Trassen und Leerrohren nicht geprüft".

## 0.3.0 (2026-12-12)

A hard cut: `FeatureRef` gains `position`, `--json` becomes `--format json`, and several severities follow the text.

- **Positions.** Every object a finding names carries where the finding is: the loose line end, the point, the start
  of the line. Text shows it for findings about a place; JSON has `position`. A line with two loose ends is named
  twice; trench, duct and cable ending at one place share one position.
- **Findings as GeoJSON** for QGIS: `Report::to_geojson`, `fibreplan --format geojson`, *Befunde als GeoJSON* in the
  checker.
- **Extra files** are one finding naming them all, an error citing 5.1 1.2 and a warning in 6.0, which has no such
  rule. macOS copies (`__MACOSX`, `._*`, `.DS_Store`) are never read as layers. Shapefile parts are grouped by folder.
- **Loose Shapefile parts** are refused with the hint to pack them in one ZIP.
- **Severities by the text:** `NoPlanInPhase` is a warning (exit 0); `OutsideGermany` is an error only for positions
  that are no degrees; `ReferenceCycle` is a warning in 5.1; an unresolved 6.0 4.4 `b_n_id` is a warning.
- **New warning** `CableInTrenchAndDuct` (6.0 2.5.4).
- **Fixes.** A 6.0 layer with an extra `id` is recognised. GeoJSON and PRJ with a byte order mark are read. In
  GeoJSON, a conditional field no feature carries is empty, not missing. A *Sonstige* explanation is required only in
  its phases. The text `null` is empty. Loose ends in dense areas are no longer missed. DBF `I`, `+`, `O`, `Y` numbers
  and ZIP names in code page 437 are read.

## 0.2.0 (2026-12-11)

A hard cut: the API changes throughout.

- **Edition 6.0** of 30 November 2026 next to 5.1. `check` takes the `Edition`; there is no default. 6.0 means GeoJSON
  only, WGS84, 250 MByte, plans in phases 2 and 4 (phases 1 and 3 are named as having none), nine layers and five
  auxiliary tables whose references and cycles are checked, conditional fields, and warnings for cables and ducts in
  no duct or trench and for addresses outside the project area. A plan of the other edition is named as such.
- **Command line** `fibreplan` (`cargo install fibreplan`), replacing the example: `--edition`, `--phase`,
  `--before`, `--json`; exit status 0, 1 or 2.
- **Checker in the browser**: the documentation site checks a plan with WebAssembly, without uploading it.
- **Report**: errors first, with edition and phase in its header; `Severity` on each finding; JSON with
  `Report::to_json` or any serde serialiser. A hint that the plan belongs to the other edition opens the report.
- **5.1 reviewer checks** as warnings: a connection or duct not along a duct or trench, several HÜP/ApL at one site.
- **Reading**: DBF text as full Windows-1252, or as the `.cpg` says; extensions in any case; GeoJSON line by line
  named as such; numbers in text fields (a `plz` loses its leading zero); parse errors in German with line and column.
- **Hostile input**: archives unpack to at most 1 GiB in total, counts and offsets are checked before allocating,
  GeoJSON is streamed, reference chains are walked in linear time, the line checks have a budget. Fuzz targets for
  every reader.
- `CableTooShort` and `DuctTooShort` are now `LengthTooShort`; `MAX_SIZE` is `Edition::max_size`.

## 0.1.0 (2026-12-11)

First release.

- Reads a plan from a ZIP of Shapefiles or of GeoJSON files, or from single GeoJSON files.
- Checks it against edition 5.1 of the GIS-Nebenbestimmungen for one of the four phases: files, coordinate system,
  layers, fields, values, ids and links, geometry, lengths, reserves, and whether lines end where they should.
- `compare`: ids of the previous submission that are gone.
- An example command line tool.
