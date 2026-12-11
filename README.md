# fibreplan

[![crates.io](https://img.shields.io/crates/v/fibreplan.svg)](https://crates.io/crates/fibreplan)
[![docs.rs](https://img.shields.io/docsrs/fibreplan)](https://docs.rs/fibreplan)
[![CI](https://github.com/hupe1980/fibreplan/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/fibreplan/actions/workflows/ci.yml)

Check network plans for the German federal broadband funding before you submit them.

Every project funded under the Gigabit programme documents its network as GIS data, following the
[GIS-Nebenbestimmungen](https://gigabit-projekttraeger.de/): the addresses of the project area, the buildings and
network equipment, the end users, and the trenches, ducts and connections between them. The data go in four times, from
the market survey to the final report, and each time more fields are required. fibreplan reads such a plan and tells
you what does not fit, in the terms of the GIS-Nebenbestimmungen.

```sh
cargo add fibreplan
```

```rust,no_run
use fibreplan::{Phase, Plan, check};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plan = Plan::from_zip(&std::fs::read("netzplan.zip")?)?;
    let report = check(&plan, Phase::InterimReport);
    print!("{report}");
    // Phase 3 (Zwischennachweis): 1 Fehler, 1 Hinweise
    // Fehler in 3.2.2.3 Verbindungen, lae_kabel: 100 m, kürzer als die Linie mit 140.4 m – Objekt 1 (id 1)
    // Hinweis in 3.2.1.1 Bauten und Netztechnik, bezeichner: Pflichtfeld leer: nur in Ausnahmefällen zulässig – Objekt 5 (id 5)
    Ok(())
}
```

The [example](https://github.com/hupe1980/fibreplan/blob/main/examples/check.rs) is a small command line tool:

```sh
cargo run --example check -- 3 netzplan.zip --before planung.zip
```

## What it checks

| | |
|---|---|
| Files | all four parts of each Shapefile, no other files in the archive, at most 200 MByte |
| Coordinates | ETRS89 in degrees (EPSG:4258), positions inside Germany |
| Layers | the layers the phase requires, each recognised by its fields or its name |
| Fields | the fields the phase requires, their types and allowed values, the explanation that goes with "Sonstige" |
| Ids | unique per layer; `id_netze` and `id_tech` point to existing network equipment, `id_tech` never in a circle |
| Geometry | points in point layers, lines in line layers, no line of a single point |
| Lengths | `lae_kabel` not shorter than the line drawn, `lae_lr` not shorter than the line times `anzahl` |
| Reserves | `lr_reserv` and `f_a_reserv` not larger than what is there |
| Coherence | line ends at a point of Bauten und Netztechnik or another line, a housing at each network distributor |
| Phases | ids of the previous submission that are gone, with `compare` |

Each finding is an **error**, when a rule of the GIS-Nebenbestimmungen is broken, or a **warning**, when the plan is
allowed but reviewers commonly ask about it: a required field left empty, which is allowed only in exceptional cases,
or a line that ends nowhere. The report never says a plan is accepted; that is for the authority to decide.

## What you can rely on

- **No I/O.** The library takes bytes, so it runs on a server, on the command line and in the browser through
  WebAssembly.
- **No C libraries.** Shapefile, dBASE and ZIP are read in Rust; two small dependencies.
- **Damaged files are findings, not crashes.** A missing part or an unreadable layer is reported and the rest is still
  checked.
- **Lengths on the ellipsoid.** Lines are measured on GRS 80, which ETRS89 uses.

## What it leaves to you

Converting coordinates, repairing geometry, following a connection from the PoP to each end user through the drawing,
and writing the files.

## Status

Early: the API can change before 1.0. It checks edition 5.1 of 3 April 2023. Edition 6.0 of November 2026, with
GeoJSON only and further tables, is not yet supported. The tests use invented plans.

## License

[Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
