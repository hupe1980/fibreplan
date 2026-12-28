+++
title = "Command line"
description = "Check GIS-NB network plans in scripts and CI: options, exit status, reports in German or English, JSON with stable keys, findings as GeoJSON for QGIS."
weight = 40

[extra]
search_title = "Command line: check GIS-NB network plans"
+++

## Install

```sh
cargo install fibreplan   # needs Rust 1.88 or newer, builds without C
pip install fibreplan     # or from Python, with the same options and exit statuses
```

## Usage

```text
fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--format <F>] [--lang <L>] <plan>...
```

| Option | Meaning |
|---|---|
| `-e`, `--edition` | the edition of the GIS-Nebenbestimmungen: `5.1` or `6.0`. Required: the funding decision names it |
| `-p`, `--phase` | 1 Markterkundung, 2 Planung, 3 Zwischennachweis, 4 Verwendungsnachweis. Required |
| `-b`, `--before` | the previous submission: an id that changed for the same object, or is gone, becomes a warning. Repeat it for a plan of several files |
| `-f`, `--format` | `text` (default), `json` (the report), `geojson` (the findings as points for a GIS) |
| `-l`, `--lang` | `de` (default) or `en`: the language of the report. Names stay German: layers, fields, codes, phases |
| `-h`, `--help` | the help |
| `-V`, `--version` | the version and the editions it knows |

A plan is one ZIP (Shapefiles or GeoJSON), or several GeoJSON files that together make one plan; a folder stands for
the files in it, not for its subfolders. The parts of Shapefiles as a GIS exports them are checked without packing; a
Hinweis says that 5.1 (1.2) asks for one ZIP archive when they are submitted. The
address list of 5.1 phase 1 may be the CSV the online platform takes (`;` or `,`, decimal comma or point, UTF-8 or
Windows-1252). In 6.0 phase 3 the plan is the delivery of the [digital construction supervision](@/docs/delivery.md):
of a point cloud, mesh or photo only the first bytes are read, so a scan of gigabytes is checked in a moment.

```sh
fibreplan -e 5.1 -p 3 zwischennachweis-2026.zip
fibreplan -e 6.0 -p 2 netzplan/*.geojson
fibreplan -e 6.0 -p 4 --before planung.zip verwendungsnachweis.zip
fibreplan -e 6.0 -p 3 scan-2027-03-14/
fibreplan -e 5.1 -p 2 qgis-export/
fibreplan -e 5.1 -p 1 adressen.csv
fibreplan -e 5.1 -p 2 --lang en netzplan.zip
```

```text
$ fibreplan -e 5.1 -p 2 --lang en netzplan.zip
GIS-NB 5.1, phase 2 (Planung): 0 errors, 1 warning
Counts: Projektgebiet nach Markterkundungsverfahren 2 addresses, Endverbraucher 2, HÜP/ApL 2
Warning in 3.2.2.1 Trassenbau: line end without a point of Bauten und Netztechnik and without a link to another line – object 4 (id 4) at 9.504000, 51.001000
```

The text writes ten findings of one kind and counts the rest, so a mistake made in every object does not bury the
others; the JSON has them all.

## Exit status

| Status | Meaning |
|---|---|
| 0 | no *Fehler*; there may be *Hinweise*, such as 6.0 phase 1, which has no plan |
| 1 | at least one *Fehler* |
| 2 | a usage error, or a file that cannot be read |

A usage error names what is wrong and the usage line:

```text
$ fibreplan -p 4 netzplan.zip
fibreplan: --edition is required: 5.1 or 6.0 (the funding decision names it)
Usage: fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--format <F>] [--lang <L>] <plan>...
Try 'fibreplan --help' for more.
```

## JSON

`--format json` writes one object in the language of `--lang`. Errors come before warnings. Each finding has a stable
`key` and the typed `values` that fill its `message`, so a program needs no text of its own: see
[message keys](@/docs/keys.md). A finding names its
layer by its kind, its section and title in the edition, and its file name without extension; each object by its
record number in the file (`index`, from 0, as a GIS counts), its id, and where the finding is (`position`, longitude and latitude as in
the file; `null` for tables).

```json
{
  "edition": "6.0",
  "phase": 4,
  "lang": "en",
  "errors": 2,
  "warnings": 1,
  "summary": "GIS-NB 6.0, phase 4 (Verwendungsnachweis): 2 errors, 1 warning",
  "counts": { "connectionPoints": 2, "endUsers": 2, "surveyArea": null, "tenderArea": 2 },
  "countsLine": "Counts: Projektgebiet nach Vergabeverfahren 2 addresses, Endverbraucher 2, HÜP/ApL 2",
  "findings": [
    {
      "severity": "error",
      "rule": "ExplanationMissing",
      "key": "ExplanationMissing",
      "values": { "other": "verb_art", "value": 99 },
      "message": "with verb_art 99 (Sonstige), state what it is",
      "layer": {
        "kind": "Connections",
        "section": "4.11",
        "title": "Verbindungen",
        "file": "4.11 Verbindungen"
      },
      "field": "v_a_sonst",
      "features": [{ "index": 1, "id": "V-2", "position": [9.502, 51.0] }]
    }
  ]
}
```

`rule` is one of the names on [Rules](@/docs/rules.md); `layer` and `field` are `null` when a finding concerns the
whole plan. `counts` are the addresses of the project area, the end users and the HÜP/ApL (art 16) of the plan, to
set beside the financial plan; `null` where the plan has no such layer. The same object comes from `Report::to_json` in Rust and from *Report as JSON* in the checker.

## Findings in a GIS

`--format geojson` writes the findings as points: one per object, at the place the finding is about (a loose line end,
a site, the start of a line). Open it in QGIS over the plan and style it by `severity`:

```sh
fibreplan -e 5.1 -p 4 -f geojson netzplan.zip > befunde.geojson
```

Each point carries `severity`, `rule`, `key`, `section`, `layer`, `file`, `field`, `message`, `object` (counted from 1,
as in the text) and `id`. Findings without a place, such as a missing layer, are left out. When trench, duct and cable end at
the same loose point, their three findings share one position. The checker offers the same file; `Report::to_geojson` in
Rust.

## In CI

A planning office that keeps its plans in a repository can check each one on every change:

```yaml
# .github/workflows/netzplan.yml
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: cargo install fibreplan --locked
      - run: fibreplan --edition 6.0 --phase 4 netzplan.zip
```

The job fails on a *Fehler* and passes with *Hinweise*, which stay readable in its log.
