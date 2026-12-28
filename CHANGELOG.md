# Changelog

## 0.7.0 (2026-12-28)

**Added**

- Python package: `pip install fibreplan`, `fibreplan.check(...)` with typed findings, and the `fibreplan` command.
- Shapefiles as separate files or a folder, as a GIS exports them; `NotPacked` (Hinweis) says that 5.1 asks for a ZIP.
- A map of the plan and its findings on the checker page, drawn in the browser without a background map.
- Hinweise `NotFed` (an HÜP/ApL that nothing feeds, phase 4), `FibreCount` (`anzahl_f_a` does not fit `verb_art`) and
  `NegativeValue`.
- `Unreadable.zipChecksum`: a ZIP entry that does not match its checksum.
- `CITATION.cff`.

**Fixed**

- `LooseEnd` for a line that ends on another between two vertices, and for the parts of one line that meet.
- `IdChanged` missed objects whose ids were swapped.
- True and false passed in number and text fields; they are a `WrongType`.
- `WrongCrs` for a GeoJSON `crs` written as a URL, `FieldEmpty` for the `uuid` of an address, which may be missing, and
  `LayerMissing` beside `Unreadable` for the same layer.
- A conditional field missing in a CSV was not named.

**Changed**

- The text report and the page show ten findings of a kind and count the rest; the JSON has all.
- **Breaking:** `Value::Bool` is new. `Layer` has a private field: build it with `Layer::new`. `FeatureRef::index` is the
  record number in the file, deleted DBF records included. `IdChanged` is one finding per layer with the value `changes`
  instead of `old` and `new`; `DuplicateId` has no value `id`. `Unreadable.shapefilePart` is gone;
  `Unreadable.shapefilePartTwice` is new.

## 0.6.0 (2026-12-20)

A hard cut: 6.0 phase 3 checks the delivery of the digital construction supervision, ids are followed across phases,
and every message key is provoked by a test.

- **Digital construction supervision (6.0 2.4).** In phase 3 fibreplan checks the dBÜ delivery instead of naming the
  phase as having no plan: the required files (`FileMissing`: point cloud, trajectory, mesh with MTL and textures,
  photos, vector data), the LAS/LAZ header (`PointCloudField`: GPS time, RGB, confidence; `WrongCrs.pointCloud`:
  EPSG:25832/25833; `HeightSystem`: DHHN2016), the trajectory (`RecordingRate`: 5 Hz, gaps, time going back;
  `ScanLength`: 2 to 100 m), the photos (`TooLarge.photo`: 10 MByte; `ExifMissing`: time and position; `FewPhotos`)
  and the vector data (`FieldMissing.vectorData`, `AccuracyTooLow`: 10 cm). Only what a file states is checked.
- **Heads, not gigabytes.** `Plan::head_len(name)` says how much of a file to read (1 MiB of a point cloud or mesh,
  256 KiB of a photo) and `Plan::add_head(name, head, size)` takes it with the true size. The command line and the
  page read only that much: a 3 GB scan is checked in 0.16 s with 3.4 MB of memory.
- **Ids across phases.** `compare` pairs an object whose id is gone with the one new object at its place (a point
  within 2 m, a line with as many positions and the same ends): `IdChanged` names both ids. A previous submission of
  the other edition is not compared (`CheckSkipped.previous`). The checker page takes a previous submission too.
- **CSV for 5.1 phase 1.** The address list as the online platform takes it: `;` or `,`, quotes, decimal comma,
  UTF-8 or Windows-1252 (`Encoding`), `x` latitude and `y` longitude (`CoordinatesSwapped`). In other phases and in
  6.0 a CSV is `WrongFormat`.
- **Counts.** `Report::counts`: addresses of the project area, end users and HÜP/ApL, in the text, JSON and on the
  page. `NoConnectionPoint` (6.0, phases 2 and 4): an address of 4.1 that no HÜP/ApL names.
- **Plans as programs write them.** A 5.1 GeoJSON without `crs` is WGS84 by RFC 7946 and named so once
  (`CrsNotStated.rfc7946`); a plan exported by QGIS/OGR (`.cpg`, Real 24.15, PointZ) is read as written.
- **Every key provoked.** `tests/keys.rs` brings out each of the 133 keys from a change to an invented plan, delivery
  or file and writes [Message keys](site/content/docs/keys.md); `just keys` writes it again. The rules page keeps the
  rules; the hand-kept key tables are gone.
- **Breaking:** `WrongFormat` names the format (`{format}`); `Plan` gains `delivery` (crate-private) and `Format::Csv`;
  `Report` gains `counts`; the module's `add` is `add(slot, name, name_len, data, data_len, size)` with slot 1 for the
  previous submission, and a new export `head_len`; the 6.0 phase 3 report is the delivery's, not a Hinweis alone.
- The command line takes folders; the web crate denies `unsafe` code with an audited `allow` per export; a fuzz
  target for the new readers.

## 0.5.1 (2026-12-14)

- **Fix:** `SeveralConnectionPoints` names every HÜP/ApL of a site. In 0.5.0 a site with more HÜP/ApL than a grid
  cell lists at once lost the rest, and the check slowed to seconds on such a site; it is linear again.

## 0.5.0 (2026-12-14)

A hard cut: findings are keys with typed values, in German or English.

- **Message keys.** `Finding::message` is a `Message`: a stable `Key` (`LengthTooShort.times`,
  `SeveralConnectionPoints`, `Unreadable.zipEncrypted`) and named, typed values. `message.text(Lang::En)` renders
  English, `Display` German as before. JSON adds `lang`, `summary` and per finding `key`, `values`, `message`; GeoJSON
  points add `key`. `to_json` and `to_geojson` take a `Lang`. All 89 keys: [Message keys](site/content/docs/keys.md).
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
