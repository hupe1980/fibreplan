+++
title = "Rules"
description = "Every rule fibreplan applies, whether it is a Fehler or a Hinweis in each edition, and its basis in the GIS-Nebenbestimmungen."
weight = 30

[extra]
search_title = "GIS-NB network plan rules and their basis"
+++

A **Fehler** (error) breaks what the GIS-Nebenbestimmungen say: the text, or a table that marks a field for a phase.
A **Hinweis** (warning) is what reviewers ask about beyond the text, from the authority's checklist for 5.1 or implied
by 6.0; a warning never makes the command line fail. *Rule* is the name in the JSON report and in the
[API](https://docs.rs/fibreplan/latest/fibreplan/enum.Rule.html); each text a rule has is a [message key](#message-keys). A dash means the rule does not apply to the edition.

## Submission

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `NoPlanInPhase` | – | Hinweis | 6.0 2.3.1 and 2.3.3: phase 1 is entered on the online platform; in phase 3 the [dBÜ delivery](#digital-construction-supervision) is checked instead of a plan |
| `TooLarge` | Fehler | Fehler | 200 MByte (5.1 1.2), 250 MByte (6.0 2.2), unless agreed with the Projektträger; a photo of the dBÜ at most 10 MByte (6.0 2.4.2) |
| `WrongFormat` | Fehler | Fehler | 6.0 2.2: GeoJSON only, so a Shapefile or a CSV is an error; 5.1 3.1.1: the CSV is the form of phase 1 only; a dBÜ photo is a JPEG (6.0 2.4.2) |
| `ExtraFile` | Fehler | Hinweis | 5.1 1.2: "In diesem Archiv dürfen sich keine weiteren Dateien befinden"; 6.0 has no such rule. One finding names the files (`.cpg`, `.qmd`, `.sbn`, `.shp.xml`), another the macOS copies (`__MACOSX`, `._*`). A `.cpg` is still used to read the text. A Hinweis for the files a GIS keeps beside Shapefiles that are not packed yet |
| `NotPacked` | Hinweis | – | 5.1 1.2: Shapefiles are submitted in one ZIP archive. Parts given as separate files, such as the export folder, are checked all the same |
| `PartMissing` | Fehler | – | 5.1 1.2: a Shapefile is SHP, SHX, DBF and PRJ |
| `Unreadable` | Fehler | Fehler | the file cannot be read as the format it claims, or its bytes do not match the checksum of the ZIP archive |
| `WrongCrs` | Fehler | Fehler | ETRS89, EPSG:4258 (5.1 1.2); WGS84, EPSG:4326 (6.0 2.2) |
| `CrsNotStated` | Hinweis | Hinweis | no PRJ or `crs`: the system cannot be confirmed. GeoJSON in 6.0 is WGS84 by definition; a 5.1 GeoJSON without `crs` is WGS84 by RFC 7946 and named so. In 6.0 only a point cloud that states no system |
| `OutsideGermany` | Fehler / Hinweis | Fehler / Hinweis | a Fehler when positions are no degrees (nearly always metres: not the required system); a Hinweis for degrees outside Germany |
| `OtherEdition` | Hinweis | Hinweis | no layer fits the edition checked but the other edition's do: check the edition in the funding decision |
| `CoordinatesSwapped` | Hinweis | – | a CSV whose `x` looks like a longitude and `y` like a latitude: the table of 3.1.1 gives `x` as latitude |
| `Encoding` | Hinweis | – | a CSV that is not UTF-8, read as Windows-1252 |

## Layers and fields

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `UnknownLayer` | Hinweis | Hinweis | a layer that is none of the edition's |
| `DuplicateLayer` | Fehler | Fehler | one file per layer |
| `LayerMissing` | Fehler | Fehler | a layer required in the phase: see [Editions](@/docs/editions.md) |
| `FieldMissing` | Fehler | Fehler | the tables mark the field for the phase |
| `FieldEmpty` | Hinweis | Hinweis | empty only "in Ausnahmefällen" (5.1 1.2, 6.0 2.2). Not for the `uuid` of an address, which may be left out: the platform gives one |
| `WrongType` | Fehler | Fehler | the type the table gives: text in a number field, a fraction in a whole-number field, a number in a text field (a `plz` as a number loses its leading zero), true or false in either |
| `NegativeValue` | Hinweis | Hinweis | a count or a length below zero |
| `ValueNotAllowed` | Fehler | Fehler | the values the table lists |
| `ExplanationMissing` | Fehler | Fehler | *Sonstige* (99) needs the field that says what it is; the other conditional fields of [Editions](@/docs/editions.md#conditional-fields) |
| `DuplicateId` | Fehler | Fehler | each object has its own id (5.1 3.2, 6.0 2.5.2). One finding per layer names the objects |

## References

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `UnknownReference` | Fehler | Fehler | a reference must name an existing id: `id_tech`, `id_netze` (5.1); the auxiliary tables, `b_n_id`, `lr_id`, `endv_id`, `abschn_id` (6.0). A Hinweis for `b_n_id` in 4.4, which the table calls the object's own id |
| `UnexpectedReference` | Hinweis | – | `id_netze` names something other than a GF-HVt, GF-Vt or HÜP/ApL (checklist) |
| `ReferenceCycle` | Hinweis | Fehler | references in a circle: who feeds whom (5.1 `id_tech`, 6.0 4.3), which duct lies in which (6.0 4.10). 6.0 asks for a clear direction (2.5.3, 2.5.4); 5.1 does not say so. One finding per cycle |
| `NotAssigned` | – | Hinweis | a connection in no duct and no trench, or a duct in no trench and no outer duct: implied by 4.7, 4.8, 4.10 and 4.12 |
| `NotInProjectArea` | – | Hinweis | the `uuid` of an HÜP/ApL or end user is no address of 4.1 |
| `CableInTrenchAndDuct` | – | Hinweis | a connection in both 4.7 Trasse_Verbindung and 4.12 Verbindung_Leerrohr: 4.7 "ist nicht für Kabel zu verwenden, die innerhalb eines Leerrohres geführt werden" (2.5.4); a cable may run partly in a duct |
| `IdGone` | Hinweis | Hinweis | an id of the previous submission is gone: ids stay for the same object (5.1 3.2, 6.0 2.3). Only with a previous submission |
| `IdChanged` | Hinweis | Hinweis | an object of the previous submission at the same place under another id: one finding per layer with the old and the new ids. Paired only when one object each stands there; an object that keeps its id may move |
| `NoConnectionPoint` | – | Hinweis | an address of 4.1 that no HÜP/ApL (4.2, art 16) names by `uuid`, in phases 2 and 4 |
| `NotFed` | Hinweis | Hinweis | an HÜP/ApL (art 16) that nothing feeds, in phase 4: `id_tech` is -1 where the distributor is expected (5.1 checklist); no row of 4.3 names it (6.0 2.5.3) |

## Geometry

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `NoGeometry` | Fehler | Fehler | a point or line layer object without geometry |
| `WrongGeometry` | Fehler | Fehler | a line in a point layer or the other way round |
| `InvalidGeometry` | Fehler | Fehler | invalid geometries are not accepted, such as a line of one point (6.0 2.2) |
| `LengthTooShort` | Fehler for `lae_kabel`, Hinweis for `lae_lr` × `anzahl` | Hinweis for `lae_kabel`, `lae_mit` | a length given is at least the line drawn: 5.1 says `lae_kabel` is the cable's length; the rest the text implies (1 % and 1 m allowed for rounding) |
| `ReserveTooLarge` | Fehler | Fehler | a reserve (`lr_reserv`, `f_a_reserv`) cannot exceed what is there |
| `FibreCount` | Hinweis | Hinweis | `anzahl_f_a` is no multiple of the fibres `verb_art` names, such as 100 fibres for a cable of 144. A multiple fits: a line may stand for several cables |
| `LooseEnd` | Hinweis | Hinweis | a line ends neither at a site of Bauten und Netztechnik nor on another line of its layer, at a vertex or between two (checklist). The parts of one line may meet each other |
| `HousingMissing` | Hinweis | – | a distributor (art 11–14) without a housing (art 30) at the same place (checklist) |
| `SeveralConnectionPoints` | Hinweis | Hinweis | several HÜP/ApL (art 16) at the same place (checklist). One finding per site |
| `NotAlongRoute` | Hinweis | – | a connection along no duct or trench, or a duct along no trench: an offset between the layers (checklist) |
| `NoDuct` | Hinweis | – | a new connection (`zustand` 1) along no duct (checklist); not for radio links (`verb_art` 4) or overhead cables, marked in `v_a_sonst` (*oberirdisch*, *Freileitung*) or by a trench with `verfahren` 10. 6.0 allows cables in trenches (2.5.4) |
| `TrenchOverExistingDuct` | Hinweis | – | Trassenbau along an existing duct (`zustand` 1, 3 or 4) with no new duct beside it: the trench is not needed, or the duct is not existing (checklist) |
| `CheckSkipped` | Hinweis | Hinweis | a check that cannot run is named as left out, never silently passed: a plan too large for comparing lines, a trajectory not in UTM, a previous submission of the other edition |

"The same place" is within 2 m. A line runs along another within 5 m and leaves it when more than 10 m and 20 % of it
do. Lengths are measured on the GRS 80 ellipsoid. Findings about a place (`LooseEnd`, `HousingMissing`,
`SeveralConnectionPoints`, `NotAlongRoute`, `NoDuct`, `TrenchOverExistingDuct`, `OutsideGermany`) show in the text
where they are: the loose end, the point, where the line leaves its route. The JSON and the
[findings GeoJSON](@/docs/command-line.md#findings-in-a-gis) carry the position of every object with a geometry.

## Digital construction supervision

In 6.0 phase 3 the plan is not updated; the delivery of the digital construction supervision (dBÜ, 2.4) is checked
instead. fibreplan reads what a file proves about itself: the header of a point cloud, the columns and times of the
trajectory, the materials of a mesh, the EXIF of a photo, the properties of the vector data. Whether the scan is as
accurate as stated stays the surveyor's word. Only the first MByte of a point cloud or mesh is read, so a delivery of
gigabytes is checked in moments.

| Rule | 6.0 | Basis |
|---|---|---|
| `FileMissing` | Fehler | 2.4.1: a point cloud (LAS/LAZ), a trajectory (CSV), a mesh (OBJ) with its MTL and textures, photos (JPEG) and the vector data (GeoJSON) |
| `PointCloudField` | Fehler / Hinweis | 2.4.2: GPS time and RGB, by the point format of the LAS header; confidence where the sensor gives it (a Hinweis) |
| `WrongCrs` | Fehler | 2.4.2: point cloud and trajectory in ETRS89 / UTM, EPSG:25832 or 25833 |
| `HeightSystem` | Fehler / Hinweis | 2.4.2: heights in DHHN2016; a Hinweis when the point cloud states no height system |
| `FieldMissing` | Fehler | 2.4.2: the trajectory's columns (position, time, attitude, positioning mode, solution, satellites, DOP); the vector data's E-Akte, Scan-ID, origin, Zeitstempel, Bauverfahren, Lagegenauigkeit |
| `RecordingRate` | Fehler / Hinweis | 2.4.2: at least 5 Hz; a gap (over 0.4 s and twice the usual step) or a time going back is a Hinweis |
| `ScanLength` | Fehler / Hinweis | 2.4.2: 2 to 100 m per scan. Start to end over 100 m or an extent under 2 m is a Fehler; a path over 100 m that ends within 100 m a Hinweis |
| `ExifMissing` | Fehler | 2.4.2: each photo carries its time and position in EXIF |
| `FewPhotos` | Hinweis | 2.4.2 asks for photos about every two metres; named when there are fewer than one per 4 m of path |
| `AccuracyTooLow` | Fehler | 2.4.2: positional accuracy of 10 cm or better, as the vector data state it |
| `OutsideGermany` | Fehler / Hinweis | the origin of a scan or a photo's position outside Germany |
| `ExtraFile` | Hinweis | dBÜ files outside 6.0 phase 3 are not checked |

## Message keys

Each finding carries a `key`, the `values` that fill its text, and the `message` in German or English. The key is
the rule's name, with a variant after a dot where the rule has several texts; it is stable, so a program can switch
on it. German is the wording of the GIS-Nebenbestimmungen; English keeps their names (layer titles, field names,
codes, *HÜP/ApL*, phase names). [Every key](@/docs/keys.md) is listed with its values, both texts and the plan that
provokes it: the list is written by a test that provokes each key, so it cannot fall behind.

Values: text for ids, fields, files, coordinate systems and sections; whole numbers for codes, counts, MByte, lines
and columns; numbers in metres (`given`, `drawn`, `expected`, `distance`, `extent`, `length`; `null` when not
finite) and in Hz (`rate`) or seconds (`gap`, `time`); arrays for `files` and `parts`; the phase as its number;
`target`, `expected` and `found` (reader) as an id such as `duct` or `string`.

## What is not checked

- That ids start at 1 or count up without gaps: the checklist says they need not.
- The accuracy of a scan beyond what its files state, and the points, faces and pixels themselves: only headers,
  columns and metadata are read.
- Whether the network reaches every end user from the PoP, and whether an address exists in an address register.
