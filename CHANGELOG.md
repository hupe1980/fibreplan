# Changelog

## 0.1.0 (2026-12-11)

First release.

- Reads a plan from a ZIP of Shapefiles or of GeoJSON files, or from single GeoJSON files.
- Checks it against edition 5.1 of the GIS-Nebenbestimmungen for one of the four phases: files, coordinate system,
  layers, fields, values, ids and links, geometry, lengths, reserves, and whether lines end where they should.
- `compare`: ids of the previous submission that are gone.
- An example command line tool.
