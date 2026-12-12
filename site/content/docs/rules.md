+++
title = "Rules"
description = "Every rule fibreplan applies, whether it is a Fehler or a Hinweis in each edition, and its basis in the GIS-Nebenbestimmungen."
weight = 30

[extra]
search_title = "GIS-NB network plan rules: errors, warnings and their basis"
+++

A **Fehler** (error) breaks what the GIS-Nebenbestimmungen say: the text, or a table that marks a field for a phase.
A **Hinweis** (warning) is what reviewers ask about beyond the text, from the authority's checklist for 5.1 or implied
by 6.0; a warning never makes the command line fail. *Rule* is the name in the JSON report and in the
[API](https://docs.rs/fibreplan/latest/fibreplan/enum.Rule.html). A dash means the rule does not apply to the edition.

## Submission

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `NoPlanInPhase` | – | Hinweis | 6.0 2.3.1 and 2.3.3: phase 1 is entered on the online platform, phase 3 is the digital construction supervision; a plan is not required |
| `TooLarge` | Fehler | Fehler | 200 MByte (5.1 1.2), 250 MByte (6.0 2.2), unless agreed with the Projektträger |
| `WrongFormat` | – | Fehler | 6.0 2.2: GeoJSON only |
| `ExtraFile` | Fehler | Hinweis | 5.1 1.2: "In diesem Archiv dürfen sich keine weiteren Dateien befinden"; 6.0 has no such rule. One finding names the files: `.cpg`, `.qmd`, `.sbn`, `.shp.xml`, macOS copies (`__MACOSX`, `._*`). A `.cpg` is still used to read the text |
| `PartMissing` | Fehler | – | 5.1 1.2: a Shapefile is SHP, SHX, DBF and PRJ |
| `Unreadable` | Fehler | Fehler | the file cannot be read as the format it claims |
| `WrongCrs` | Fehler | Fehler | ETRS89, EPSG:4258 (5.1 1.2); WGS84, EPSG:4326 (6.0 2.2) |
| `CrsNotStated` | Hinweis | – | no PRJ or `crs`: the system cannot be confirmed. GeoJSON in 6.0 is WGS84 by definition |
| `OutsideGermany` | Fehler / Hinweis | Fehler / Hinweis | a Fehler when positions are no degrees (nearly always metres: not the required system); a Hinweis for degrees outside Germany |
| `OtherEdition` | Hinweis | Hinweis | no layer fits the edition checked but the other edition's do: check the edition in the funding decision |

## Layers and fields

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `UnknownLayer` | Hinweis | Hinweis | a layer that is none of the edition's |
| `DuplicateLayer` | Fehler | Fehler | one file per layer |
| `LayerMissing` | Fehler | Fehler | a layer required in the phase: see [Editions](@/docs/editions.md) |
| `FieldMissing` | Fehler | Fehler | the tables mark the field for the phase |
| `FieldEmpty` | Hinweis | Hinweis | empty only "in Ausnahmefällen" (5.1 1.2, 6.0 2.2) |
| `WrongType` | Fehler | Fehler | the type the table gives: text in a number field, a fraction in a whole-number field, a number in a text field (a `plz` as a number loses its leading zero) |
| `ValueNotAllowed` | Fehler | Fehler | the values the table lists |
| `ExplanationMissing` | Fehler | Fehler | *Sonstige* (99) needs the field that says what it is; the other conditional fields of [Editions](@/docs/editions.md#conditional-fields) |
| `DuplicateId` | Fehler | Fehler | each object has its own id (5.1 3.2, 6.0 2.5.2) |

## References

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `UnknownReference` | Fehler | Fehler | a reference must name an existing id: `id_tech`, `id_netze` (5.1); the auxiliary tables, `b_n_id`, `lr_id`, `endv_id`, `abschn_id` (6.0). A Hinweis for `b_n_id` in 4.4, which the table calls the object's own id |
| `UnexpectedReference` | Hinweis | – | `id_netze` names something other than a GF-HVt, GF-Vt or HÜP/ApL (checklist) |
| `ReferenceCycle` | Hinweis | Fehler | references in a circle: who feeds whom (5.1 `id_tech`, 6.0 4.3), which duct lies in which (6.0 4.10). 6.0 asks for a clear direction (2.5.3, 2.5.4); 5.1 does not say so |
| `NotAssigned` | – | Hinweis | a connection in no duct and no trench, or a duct in no trench and no outer duct: implied by 4.7, 4.8, 4.10 and 4.12 |
| `NotInProjectArea` | – | Hinweis | the `uuid` of an HÜP/ApL or end user is no address of 4.1 |
| `CableInTrenchAndDuct` | – | Hinweis | a connection in both 4.7 Trasse_Verbindung and 4.12 Verbindung_Leerrohr: 4.7 "ist nicht für Kabel zu verwenden, die innerhalb eines Leerrohres geführt werden" (2.5.4); a cable may run partly in a duct |
| `IdGone` | Hinweis | Hinweis | an id of the previous submission is gone: ids stay for the same object (5.1 3.2, 6.0 2.3). Only with `--before` |

## Geometry

| Rule | 5.1 | 6.0 | Basis |
|---|---|---|---|
| `NoGeometry` | Fehler | Fehler | a point or line layer object without geometry |
| `WrongGeometry` | Fehler | Fehler | a line in a point layer or the other way round |
| `InvalidGeometry` | Fehler | Fehler | invalid geometries are not accepted, such as a line of one point (6.0 2.2) |
| `LengthTooShort` | Fehler for `lae_kabel`, Hinweis for `lae_lr` × `anzahl` | Hinweis for `lae_kabel`, `lae_mit` | a length given is at least the line drawn: 5.1 says `lae_kabel` is the cable's length; the rest the text implies (1 % and 1 m allowed for rounding) |
| `ReserveTooLarge` | Fehler | Fehler | a reserve (`lr_reserv`, `f_a_reserv`) cannot exceed what is there |
| `LooseEnd` | Hinweis | Hinweis | a line ends neither at a site of Bauten und Netztechnik nor at another line of its layer (checklist) |
| `HousingMissing` | Hinweis | – | a distributor (art 11–14) without a housing (art 30) at the same place (checklist) |
| `SeveralConnectionPoints` | Hinweis | Hinweis | several HÜP/ApL (art 16) at the same place (checklist) |
| `NotAlongRoute` | Hinweis | – | a connection along no duct or trench, or a duct along no trench: an offset between the layers (checklist) |
| `NoDuct` | Hinweis | – | a new connection (`zustand` 1) along no duct (checklist); not for radio links (`verb_art` 4) or overhead cables, marked in `v_a_sonst` (*oberirdisch*, *Freileitung*) or by a trench with `verfahren` 10. 6.0 allows cables in trenches (2.5.4) |
| `TrenchOverExistingDuct` | Hinweis | – | Trassenbau along an existing duct (`zustand` 1, 3 or 4) with no new duct beside it: the trench is not needed, or the duct is not existing (checklist) |
| `CheckSkipped` | Hinweis | Hinweis | a plan too large for a check that compares lines: the check is named as left out, never silently passed |

"The same place" is within 2 m. A line runs along another within 5 m and leaves it when more than 10 m and 20 % of it
do. Lengths are measured on the GRS 80 ellipsoid. Findings about a place (`LooseEnd`, `HousingMissing`,
`SeveralConnectionPoints`, `NotAlongRoute`, `NoDuct`, `TrenchOverExistingDuct`, `OutsideGermany`) show in the text
where they are: the loose end, the point, where the line leaves its route. The JSON and the
[findings GeoJSON](@/docs/command-line.md#findings-in-a-gis) carry the position of every object with a geometry.

## What is not checked

- That ids start at 1 or count up without gaps: the checklist says they need not.
- The CSV form of phase 1 in 5.1: the online platform produces it.
- The point clouds, meshes and photos of the digital construction supervision (6.0 2.4): they go through the TKU
  interface, not into the plan.
- Whether the network reaches every end user from the PoP, and whether an address exists in an address register.
