+++
title = "Getting started"
description = "Check a network plan in the browser, on the command line, from Python or from Rust, and read the report."
weight = 10

[extra]
search_title = "Getting started: check a GIS-NB network plan"
+++

## In the browser

Open the [checker](@/checker-en.md) ([Deutsch](@/checker.md)), choose the edition your funding decision names and the
phase, and drop the ZIP, the GeoJSON files or the folder your GIS exported. The report appears below, with a map of the
plan and its findings; *Report as JSON* saves it, *Findings as
GeoJSON* saves the findings as points to lay over the plan in QGIS. The files stay in your browser.

## On the command line

```sh
cargo install fibreplan
fibreplan --edition 6.0 --phase 4 netzplan.zip
```

```text
GIS-NB 6.0, Phase 4 (Verwendungsnachweis): 2 Fehler, 1 Hinweis
Fehler in 4.11 Verbindungen, v_a_sonst: bei verb_art 99 (Sonstige) ist anzugeben, worum es sich handelt – Objekt 2 (id V-2)
Fehler in 4.12 Hilfstabelle Verbindung_Leerrohr, lr_id: lr_id LR-9: kein Leerrohr mit dieser lr_id – Objekt 3
Hinweis in 4.11 Verbindungen, lae_kabel: 100 m, kürzer als die Linie mit 140.4 m – Objekt 1 (id V-1)
```

The first line names the edition, the phase and the counts. Each finding follows: *Fehler* (a rule of the text is
broken) before *Hinweis* (what reviewers ask about), then the layer by section and title, the field, the message and
the objects, counted from 1, with their ids; for a loose line end or another place, also its position. The exit status
is 1 when there is a *Fehler*. `--format geojson` writes the findings for a GIS. Every option:
[Command line](@/docs/command-line.md).

## From Python

```sh
pip install fibreplan
```

One function, typed findings: [Python](@/docs/python.md).

## From Rust

```sh
cargo add fibreplan
```

```rust
use fibreplan::{Edition, Lang, Phase, Plan, Severity, check};

let bytes = std::fs::read("netzplan.zip")?;
let plan = Plan::from_zip(&bytes)?;
let report = check(&plan, Edition::V6_0, Phase::FinalReport);

print!("{report}"); // the text above; report.display(Lang::En) in English
for finding in report.errors() {
    assert_eq!(finding.severity, Severity::Error);
    // A stable key (`ExplanationMissing`), its typed values, and the text in either language.
    println!("{} {:?}: {}", finding.message.key().name(), finding.message.values(), finding.message.text(Lang::En));
}
let json = report.to_json(Lang::En); // or report.serialize_in(lang) with any serde serialiser
let points = report.to_geojson(Lang::De); // the findings as points, each at `FeatureRef::position`
```

[`Plan::add`](https://docs.rs/fibreplan/latest/fibreplan/struct.Plan.html#method.add) takes a file name and its bytes
and reads a ZIP, GeoJSON or the parts of a Shapefile, so a plan can be put together from an upload of several files. The library does no I/O
and builds for `wasm32-unknown-unknown`: it is what the checker runs.

To compare with the previous submission, `compare(&previous, &plan, edition)` returns a warning for every id that
changed or is gone: an id stays with its object for the whole project. An object at the same place under another id
is named with both ids; an object that is gone, with its old id.

## Which edition, which phase

The grant notice (Zuwendungsbescheid) names the edition; both are in use for years.

| | 5.1 (03.04.2023) | 6.0 (30.11.2026) |
|---|---|---|
| Format | Shapefile or GeoJSON | GeoJSON only |
| Coordinates | ETRS89, EPSG:4258 | WGS84, EPSG:4326 |
| Size | 200 MByte | 250 MByte |
| Phases with a plan | 1 (the address list, also as CSV), 2, 3, 4 | 2 and 4 (1: online platform; 3: the [dBÜ delivery](@/docs/delivery.md) is checked) |

The layers and fields of each edition: [Editions](@/docs/editions.md).
