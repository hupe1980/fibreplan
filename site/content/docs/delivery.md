+++
title = "Digital construction supervision"
description = "Check the delivery of the digital construction supervision (dBÜ) of GIS-NB 6.0 in phase 3: point clouds, trajectory, mesh, photos and vector data, from their headers, in moments."
weight = 25

[extra]
search_title = "dBÜ delivery check: point cloud, trajectory, mesh and photos per GIS-Nebenbestimmungen 6.0"
+++

In edition 6.0 the network plan is not updated in phase 3, the Zwischennachweis. The digital construction supervision
(*digitale Bauüberwachung*, dBÜ) takes its place: each open trench is scanned before it is closed, and the scan is
delivered through the TKU interface (2.3.3, 2.4). fibreplan checks such a delivery before it goes out.

## What a delivery holds

For each scan, 6.0 2.4.1 asks for five kinds of file:

| File | Format | What fibreplan reads |
|---|---|---|
| Point cloud | LAS or LAZ | the header: point format (GPS time, RGB), extent, coordinate and height system, a confidence dimension |
| Trajectory | CSV | the columns, the recording rate, gaps, and the path of the scan |
| 3D mesh | OBJ with MTL and textures | the materials the mesh names and the textures they name |
| Photos | JPEG | the size, and the EXIF time and position |
| Vector data | GeoJSON | E-Akte, Scan-ID, origin, Zeitstempel, Bauverfahren and Lagegenauigkeit |

Only the first MByte of a point cloud or mesh and the first 256 KByte of a photo are read. A delivery of gigabytes
is checked in well under a second, in the browser as on the command line.

## How to check it

On the command line, name the folder of a scan or its files, with phase 3:

```sh
fibreplan -e 6.0 -p 3 scan-2027-03-14/
```

```text
GIS-NB 6.0, Phase 3 (Zwischennachweis): 1 Fehler, 1 Hinweis
Fehler in trajectory.csv: aufgezeichnet mit 2 Hz, verlangt sind mindestens 5 Hz (2.4.2)
Hinweis: 2 Fotos für 40.0 m Trajektorie: die Bilddokumentation soll flächendeckend erfolgen, ca. alle zwei Meter (2.4.2)
```

In the [checker](@/checker.md), choose 6.0 and phase 3 and drop the folder. Each finding and its basis:
[Rules](@/docs/rules.md#digital-construction-supervision).

## What a file proves, and what it does not

fibreplan checks what the files state about themselves: that the point cloud is in ETRS89 / UTM and DHHN2016 and
carries GPS time and colour, that the trajectory runs at 5 Hz or more, that the scan is 2 to 100 m long, that every
photo has its time and position. Whether the scan is as accurate as the vector data state stays the surveyor's word.

The TKU interface publishes no field names for the vector data. fibreplan finds the properties of 2.4.1 by the words
in their names (`e_akte`, `scan_id`, `zeitstempel`, `lagegenauigkeit`); a delivery that names them otherwise is told
which property it did not find.
