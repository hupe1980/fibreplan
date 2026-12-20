# fibreplan

[![crates.io](https://img.shields.io/crates/v/fibreplan.svg)](https://crates.io/crates/fibreplan)
[![docs.rs](https://img.shields.io/docsrs/fibreplan)](https://docs.rs/fibreplan)
[![CI](https://github.com/hupe1980/fibreplan/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/fibreplan/actions/workflows/ci.yml)

Check network plans for the German federal broadband funding before you submit them.

Every project funded under the Gigabit programme documents its network as GIS data, following the
GIS-Nebenbestimmungen: the addresses of the project area, the buildings and network equipment, the end users, and the
trenches, ducts and connections between them. fibreplan reads such a plan and tells you what does not fit, in the terms
of the GIS-Nebenbestimmungen, for **edition 5.1** (2023) and **edition 6.0** (30.11.2026).

**[Check a plan in the browser](https://hupe1980.github.io/fibreplan/en/checker/)** ([Deutsch](https://hupe1980.github.io/fibreplan/checker/)):
nothing is uploaded · **[Documentation](https://hupe1980.github.io/fibreplan/docs/)**

## Command line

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

The edition is required: the funding decision names it. `--lang en` writes the report in English, `--format json` as
JSON with a stable key and typed values per finding, `--format geojson` the findings as points to open in QGIS over the
plan; `--before` compares with the previous submission and names an id that changed for the same object with both ids.
A folder stands for its files: `fibreplan -e 6.0 -p 3 scan/` checks the delivery of the digital construction
supervision. The exit status is 0 without errors, 1 with errors, 2 for a usage error or an unreadable file, so a plan
can be checked in CI.

## Library

```sh
cargo add fibreplan
```

```rust,no_run
use fibreplan::{Edition, Lang, Phase, Plan, check};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plan = Plan::from_zip(&std::fs::read("netzplan.zip")?)?;
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    print!("{report}"); // German, errors first
    for finding in &report.findings {
        // A stable key and typed values; the text in German or English.
        println!("{} {}", finding.message.key().name(), finding.message.text(Lang::En));
    }
    let json = report.to_json(Lang::En); // or report.to_geojson(Lang::De): each finding at its place
    Ok(())
}
```

## What it checks

| | 5.1 | 6.0 |
|---|---|---|
| Files | Shapefile (all four parts) or GeoJSON, no further files (`.cpg` and macOS copies are named), 200 MByte; the address list of phase 1 also as CSV | GeoJSON only, 250 MByte |
| Coordinates | ETRS89 (EPSG:4258) | WGS84 (EPSG:4326) |
| Phases | 1 to 4 | 2 and 4; 1 is named as having no plan; in 3 the [dBÜ delivery](https://hupe1980.github.io/fibreplan/docs/delivery/): LAS/LAZ header, trajectory at 5 Hz, scan length 2–100 m, mesh with materials and textures, photos with EXIF time and position, vector data and their accuracy |
| Layers | the eight layers the phase requires | nine layers and five auxiliary tables |
| Fields | required per phase, types, allowed values, the explanation of *Sonstige*, conditional fields | the same |
| References | `id_tech`, `id_netze`; feeding never in a circle | every auxiliary table, `b_n_id`, `lr_id`, `endv_id`, `abschn_id`; no cycles in 4.3 and 4.10 |
| Geometry | points, lines, no line of one point, inside Germany | the same |
| Lengths and reserves | `lae_kabel`, `lae_lr` × `anzahl`, `lr_reserv`, `f_a_reserv` | `lae_kabel`, `lae_mit`, reserves |
| What reviewers ask | the five anomalies of the authority's checklist: loose ends, several HÜP/ApL at one site, lines off their route, new cables without a duct, trenches where a duct already lies; and a housing per distributor | loose ends, several HÜP/ApL at one site, cables and ducts in no duct or trench, a cable in a trench and a duct, addresses outside the project area or without an HÜP/ApL |
| Across phases | ids kept for the same object: a changed id named with both ids, a gone one with its old id | the same |
| Counts | addresses of the project area, end users, HÜP/ApL, beside the financial plan | the same |

A **Fehler** (error) breaks a rule of the GIS-Nebenbestimmungen; a **Hinweis** (warning) is what reviewers commonly ask
about. Every rule and its basis: [Rules](https://hupe1980.github.io/fibreplan/docs/rules/); every message key, provoked by a
test: [Message keys](https://hupe1980.github.io/fibreplan/docs/keys/). German
is the wording of the text; English keeps its names (layers, fields, codes, phases). The report never says a plan is accepted;
the Projektträger decides.

## What you can rely on

- **Nothing leaves your computer.** The browser checker runs as WebAssembly that imports nothing; the page may connect
  to no other server. The library does no I/O.
- **No C.** ZIP, Shapefile, dBASE, GeoJSON, CSV, LAS/LAZ headers, EXIF and OBJ/MTL are read in Rust; three
  dependencies, all pure Rust.
- **Hostile files stay harmless.** An archive unpacks to at most 1 GiB, GeoJSON is streamed, every reader is fuzzed. A
  damaged file is a finding or an error, never a panic.
- **Lengths on the ellipsoid.** Lines are measured on GRS 80.
- **Fast on big files.** Of a point cloud, mesh or photo only the head is read: a 3 GB scan is checked in a fraction of
  a second with a few MByte of memory.

## What it leaves to you

Converting coordinates, repairing geometry, following a connection from the PoP to each end user, whether an address
exists in an address register, and the accuracy of a scan beyond what its files state.

## Status

The API can change before 1.0. The tests use invented plans; please never attach a real plan, or a report of one, to an
issue: both show where the network runs.

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
