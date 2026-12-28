# fibreplan

Check network plans for the German federal broadband funding (Gigabitförderung) against the GIS-Nebenbestimmungen,
edition 5.1 (2023) and 6.0 (30.11.2026), before you submit them. The package is the Rust crate
[fibreplan](https://crates.io/crates/fibreplan) with typed results and no dependencies. Nothing leaves your computer.

```sh
pip install fibreplan
fibreplan --edition 6.0 --phase 4 netzplan.zip
```

```py
import fibreplan

report = fibreplan.check("netzplan.zip", edition="6.0", phase=4, lang="en")
print(report.text)
for finding in report.errors:
    print(finding.key, finding.layer, finding.field, [f.id for f in finding.features])
```

`check` takes a ZIP, GeoJSON or CSV files, the parts of Shapefiles, a folder of these, or `(name, bytes)` pairs. A
finding has a stable `key` with typed `values`, and its message in German or English; `report.geojson` holds the
findings as points to open in QGIS.

[Documentation](https://hupe1980.github.io/fibreplan/docs/python/) ·
[Rules](https://hupe1980.github.io/fibreplan/docs/rules/) ·
[Check a plan in the browser](https://hupe1980.github.io/fibreplan/en/checker/)

A report never says that a plan is accepted: the Projektträger decides.
