# fibreplan

[![crates.io](https://img.shields.io/crates/v/fibreplan.svg)](https://crates.io/crates/fibreplan)
[![PyPI](https://img.shields.io/pypi/v/fibreplan.svg)](https://pypi.org/project/fibreplan/)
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

The funding decision names the edition. A plan is a ZIP, GeoJSON files or the folder your GIS exported. `--lang en` writes
the report in English, `--format json` or `geojson` for programs and QGIS, and `--before` compares the ids with the previous
submission. The exit status is 0 without errors, 1 with errors, 2 for a file that cannot be read:
[all options](https://hupe1980.github.io/fibreplan/docs/command-line/).

## Python

```sh
pip install fibreplan
```

```py
import fibreplan

report = fibreplan.check("netzplan.zip", edition="6.0", phase=4, lang="en")
for finding in report.errors:
    print(finding.key, finding.layer, finding.message)
```

It brings the `fibreplan` command too: [Python](https://hupe1980.github.io/fibreplan/docs/python/).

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
| Files | Shapefile or GeoJSON, 200 MByte; the address list of phase 1 also as CSV | GeoJSON, 250 MByte |
| Coordinates | ETRS89 (EPSG:4258) | WGS84 (EPSG:4326) |
| Phases | 1 to 4 | 2 and 4; in 3 the [dBÜ delivery](https://hupe1980.github.io/fibreplan/docs/delivery/) |
| Layers | eight | nine, and five auxiliary tables |

For both: the layers and fields each phase requires, types, allowed values and conditional fields; every reference between
layers and tables; geometry, lengths, reserves and fibre counts; ids kept across phases; and what reviewers ask about,
such as loose line ends, cables without a duct or several HÜP/ApL at one site.

A **Fehler** (error) breaks a rule of the text, a **Hinweis** (warning) is what reviewers ask about:
[every rule with its basis](https://hupe1980.github.io/fibreplan/docs/rules/). A report never says that a plan is accepted;
the Projektträger decides.

It does not convert coordinates, repair geometry, follow a connection from the PoP to each end user, or look up addresses.

## What you can rely on

- **Nothing leaves your computer.** The browser checker is WebAssembly without imports, on a page that may connect to no
  other server.
- **Hostile files stay harmless.** A damaged file is a finding or an error, never a panic; memory is bounded and every
  reader is fuzzed.
- **Small.** Three dependencies, all pure Rust; no C, and no I/O in the library.
- **Fast.** A plan of 250 MByte takes seconds; of a point cloud, mesh or photo only the head is read.

## Status

The API can change before 1.0. The tests use invented plans; please never attach a real plan, or a report of one, to an
issue: both show where the network runs. To cite fibreplan, see [CITATION.cff](CITATION.cff).

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
