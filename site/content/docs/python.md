+++
title = "Python"
description = "Check a network plan from Python: one function, typed findings, no dependencies, and the fibreplan command from pip."
weight = 45

[extra]
search_title = "Check GIS-NB network plans in Python"
+++

```sh
pip install fibreplan
```

One wheel per platform for every CPython from 3.11, without dependencies. It brings the `fibreplan`
[command](@/docs/command-line.md) too, with the same options and exit statuses.

```py
import fibreplan

report = fibreplan.check("netzplan.zip", edition="6.0", phase=4, lang="en")
print(report.text)
if not report.ok:
    for finding in report.errors:
        print(finding.key, finding.layer, finding.field, finding.message)
```

`plan` is a path to a ZIP, a GeoJSON or CSV file, or a folder: of GeoJSON files, of the parts of Shapefiles as the GIS
exports them, or in 6.0 phase 3 of the [dBÜ delivery](@/docs/delivery.md). A list of these makes one plan. A file that
is already in memory is a pair of its name and content:

```py
from pathlib import Path

import fibreplan

upload = Path("netzplan.zip").read_bytes()
report = fibreplan.check(("netzplan.zip", upload), edition="6.0", phase=4)
```

With `before`, the previous submission, ids that changed or are gone for the same object become warnings:

```py
import fibreplan

report = fibreplan.check("netzplan.zip", edition="6.0", phase=4, before="phase-2.zip")
changed = [f.values["changes"] for f in report.warnings if f.key == "IdChanged"]
```

## The report

| Attribute | What |
|---|---|
| `findings`, `errors`, `warnings` | tuples of `Finding`, errors first |
| `ok` | true without errors. It does not say that the plan is accepted: the Projektträger decides |
| `summary`, `counts` | the first line, and the addresses, end users and HÜP/ApL counted |
| `text`, `json`, `geojson` | the report as the command line writes it; `geojson` opens in QGIS over the plan |

A `Finding` has `severity` (`"error"` or `"warning"`), `rule`, a stable `key` with its `values`
([Message keys](@/docs/keys.md)), the `message` in the language asked for, `layer`, `field`, and the `features` it
names, each with its `index` (the record number, from 0), `id` and `position`. Reports are immutable, compare equal
and can be pickled.

## Errors

`fibreplan.Error`, a `ValueError`, says that a file is not what its name claims or that an argument is out of range.
A file that cannot be opened stays an `OSError`. A layer that cannot be read inside a ZIP is a finding, not an
exception. The check releases the GIL, so several plans can be checked in threads.
