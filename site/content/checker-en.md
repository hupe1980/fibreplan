+++
title = "Check a network plan"
description = "Check a broadband network plan against the GIS-Nebenbestimmungen 5.1 or 6.0, free, in this browser and without upload: required fields, auxiliary tables, references, geometry. Findings in English."
template = "checker.html"
path = "en/checker"

[extra]
lang = "en"
search_title = "Check a network plan online: GIS-Nebenbestimmungen 5.1 and 6.0, no upload"
alternates = [{ lang = "de", path = "@/checker.md" }, { lang = "en", path = "@/checker-en.md" }]

[extra.ui]
edition = "Edition of the GIS-Nebenbestimmungen"
choose = "please choose"
v51 = "Shapefile or GeoJSON, ETRS89"
drop = "Drop the network plan here"
drop_hint = "or click: one ZIP (Shapefiles or GeoJSON), GeoJSON files, the address list as CSV (5.1 phase 1), or in 6.0 phase 3 the files of the digital construction supervision, also as a folder"
before = "Previous submission (optional)"
before_hint = "The network plan of the previous phase: ids that changed or are gone are named"
private = "The files do not leave this browser: the check runs as WebAssembly on this device, the module cannot send anything, and the page may not connect to any other server."
check = "Check"
report = "Report as JSON"
report_file = "fibreplan-report.json"
findings = "Findings as GeoJSON (for QGIS)"
findings_file = "fibreplan-findings.geojson"
note = "The report does not say that a plan is accepted: that is for the Projektträger to decide. Errors break a rule of the GIS-Nebenbestimmungen; warnings name what reviewers commonly ask about."
noscript = "The check in the browser needs JavaScript and WebAssembly. Without them:"
command_line = "the command line"
features = ["GIS-Nebenbestimmungen 5.1 and 6.0, per phase", "Required fields, values, auxiliary tables and references", "Geometry and coordinate reference system", "Findings as GeoJSON for QGIS", "Digital construction supervision (dBÜ) in phase 3", "Ids across phases", "Findings in English or German", "No upload: the check runs in the browser"]
+++

## What is checked

For the edition and phase chosen: which layers must be there, which fields are required, whether their values match
the tables, whether every reference points to an existing id, whether the geometries are valid and lie in Germany,
and the coordinate reference system. Warnings name what reviewers commonly ask about: lines that end in nothing,
connections without a duct, several HÜP/ApL at one site. Every rule with its basis: [Rules](@/docs/rules.md).

Findings are in English; names stay as the GIS-Nebenbestimmungen write them: layer titles such as *Trassenbau*, field
names such as `lae_kabel`, codes, phase names. The German text is authoritative: [Netzplan prüfen](@/checker.md).

## Findings on the map

*Findings as GeoJSON* saves each finding as a point at its place. Laid over the plan in QGIS and coloured by
`severity`, the file shows where there is work to do.

## Which files

A ZIP of Shapefiles (each with SHP, SHX, DBF and PRJ) or GeoJSON files, or several GeoJSON files at once. Shapefiles
only in a ZIP; other files such as `.cpg` or `__MACOSX` are named in a finding. Edition 6.0 allows GeoJSON only.
Layers are recognised by their fields, else by the section or title in the file name, such as
`4.9 Leerrohre.geojson`.
