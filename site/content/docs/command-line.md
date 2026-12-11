+++
title = "Command line"
description = "fibreplan on the command line: options, exit status, JSON output, and a check in CI."
weight = 40

[extra]
search_title = "fibreplan command line: check GIS-NB network plans in scripts and CI"
+++

## Install

```sh
cargo install fibreplan
```

It needs Rust 1.88 or newer and builds without C.

## Usage

```text
fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--json] <plan>...
```

| Option | Meaning |
|---|---|
| `-e`, `--edition` | the edition of the GIS-Nebenbestimmungen: `5.1` or `6.0`. Required: the funding decision names it |
| `-p`, `--phase` | 1 Markterkundung, 2 Planung, 3 Zwischennachweis, 4 Verwendungsnachweis. Required |
| `-b`, `--before` | the previous submission: every id that is gone becomes a warning. Repeat it for a plan of several files |
| `--json` | the report as JSON instead of text |
| `-h`, `--help` | the help |
| `-V`, `--version` | the version and the editions it knows |

A plan is one ZIP (Shapefiles or GeoJSON), or several GeoJSON files that together make one plan:

```sh
fibreplan -e 5.1 -p 3 zwischennachweis-2026.zip
fibreplan -e 6.0 -p 2 netzplan/*.geojson
fibreplan -e 6.0 -p 4 --before planung.zip verwendungsnachweis.zip
```

## Exit status

| Status | Meaning |
|---|---|
| 0 | no *Fehler*; there may be *Hinweise* |
| 1 | at least one *Fehler* |
| 2 | a usage error, or a file that cannot be read |

A usage error names what is wrong and the usage line:

```text
$ fibreplan -p 4 netzplan.zip
fibreplan: --edition is required: 5.1 or 6.0 (the funding decision names it)
Usage: fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--json] <plan>...
Try 'fibreplan --help' for more.
```

## JSON

`--json` writes one object: English keys, German messages. Errors come before warnings. A finding names its layer by
its kind, its section and title in the edition, and its file name without extension; objects by their position
(from 0) and their id.

```json
{
  "edition": "6.0",
  "phase": 4,
  "errors": 2,
  "warnings": 1,
  "findings": [
    {
      "severity": "error",
      "rule": "ExplanationMissing",
      "layer": {
        "kind": "Connections",
        "section": "4.11",
        "title": "Verbindungen",
        "file": "4.11 Verbindungen"
      },
      "field": "v_a_sonst",
      "message": "bei verb_art 99 (Sonstige) ist anzugeben, worum es sich handelt",
      "features": [{ "index": 1, "id": "V-2" }]
    }
  ]
}
```

`rule` is one of the names on [Rules](@/docs/rules.md); `layer` and `field` are `null` when a finding concerns the
whole plan. The same object comes from `Report::to_json` in Rust and from *Bericht als JSON* in the checker.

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
