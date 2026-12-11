# Changelog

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
