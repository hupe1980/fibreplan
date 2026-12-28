+++
title = "Editions"
description = "The layers of the GIS-Nebenbestimmungen 5.1 and 6.0, their fields, the phases each is required in, format, coordinate system and size limit."
weight = 20

[extra]
search_title = "GIS-NB 5.1 and 6.0: layers, fields, phases"
+++

A network plan is a set of layers: the addresses of the project area, the sites of buildings and network equipment,
the end users, and the trenches, ducts and connections between them. A layer is required in a phase when its table
marks at least one of its fields for that phase; a field marked for the phase is a *Pflichtfeld*. fibreplan
recognises a layer by its fields first, then by the section or title in its file name (`4.9 Leerrohre.geojson`,
`Leerrohre.shp`).

## Edition 5.1

GIS-Nebenbestimmungen 5.1 of 3 April 2023 (corrected 12 April 2023). Shapefile (SHP, SHX, DBF and PRJ, nothing else in
the archive) or GeoJSON, ETRS89 (EPSG:4258), at most 200 MByte (1.2).

| Section | Layer | Geometry | Required in phase | Fields |
|---|---|---|---|---|
| 3.1.1 | Projektgebiet nach Markterkundungsverfahren | point | 1 | address, supply, `mev*`, `ist_tech`, `ist_hfc`, `ist_ftth_b` … |
| 3.1.2 | Projektgebiet nach Vergabeverfahren | point | 2, 3, 4 | as 3.1.1 without `ist_hfc`, `ist_ftth_b`; with `ausb_firma` |
| 3.2.1.1 | Bauten und Netztechnik | point | 2, 3, 4 | `id`, `art`, `art_sonst`, `kollokatio`, `zustand`, `bezeichner`, `id_tech` |
| 3.2.1.2 | Endverbraucher | point | 3, 4 | `endkunde`, `id_netze` |
| 3.2.2.1 | Trassenbau | line | 2, 3, 4 | `id`, `trassenb`, `mitverleg` |
| 3.2.2.2 | Leerrohre | line | 2, 3, 4 | `id`, `lr_art`, `lr_sonst`, `lr_anzahl`, `anzahl`, `lr_reserv`, `lae_lr`, `zustand` |
| 3.2.2.3 | Verbindungen | line | 2, 3, 4 | `id`, `verb_art`, `v_a_sonst`, `lae_kabel`, `anzahl_f_a`, `f_a_reserv`, `zustand` |
| 3.2.2.4 | Mitverlegung | line | when it applies | `id`, `lr_art_mit`, `lr_sonst_m`, `lr_anz_mit`, `e_fname` |

Which network element feeds which: `id_tech` of a site names the `id` of the site that feeds it (-1 when none does),
`id_netze` of an end user names its HÜP/ApL, GF-Vt or GF-HVt. `x` and `y` of the area layers belong to the CSV form of
phase 1: `x` is the latitude, `y` the longitude (3.1.1). They are required in the CSV, not in a Shapefile or GeoJSON.
fibreplan reads the CSV as the online platform takes it, and names `x` and `y` that look swapped.

## Edition 6.0

GIS-Nebenbestimmungen 6.0 of 30 November 2026, with digital construction supervision. GeoJSON only, WGS84
(EPSG:4326), at most 250 MByte (2.2). GeoJSON as RFC 7946 defines it has no `crs` member and is WGS84 by definition.
Required fields with no data yet may be `null` in exceptional cases (2.2).

Phase 1 is entered on the online platform of the Projektträger (2.3.1); in phase 3 the digital construction
supervision replaces the plan and is delivered through the TKU interface (2.3.3). A plan is checked in phases 2 and 4,
the [dBÜ delivery](@/docs/delivery.md) in phase 3.

| Section | Layer | Geometry | Required in phase | Fields |
|---|---|---|---|---|
| 4.1 | Projektgebiet nach Vergabeverfahren | point | 2 | `uuid`, address, `untervers`, `ausb_firma` |
| 4.2 | Bauten und Netztechnik | point | 2, 4 | `b_n_id`, `art`, `art_sonst`, `kollokatio`, `zustand`, `lagegenau`, `zug_punkt`, `resi_rel`, `bezeichner`, `uuid` |
| 4.3 | Hilfstabelle Bauten_Netztechnik | none | 4 | `bn_id_auf`, `bn_id_an` |
| 4.4 | Resiliente Bauten und Netztechnik | point | when it applies | `b_n_id`, `zugangspunkt`, `resi_art`, `resi_sonst`, `ers_strom`, `temp_uebg`, `wh_punkt`, `phy_schutz` |
| 4.5 | Endverbraucher | point | 4 | `endv_id`, `b_n_id`, `status`, `endkunde`, `uuid`, `lr_id` |
| 4.6 | Trassenbau | line | 2, 4 | `abschn_id`, `trassenb`, `verfahren`, `verf_sonst`, `mitverleg`, `mitver_art` |
| 4.7 | Hilfstabelle Trasse_Verbindung | none | 4 | `abschn_id`, `verb_id` |
| 4.8 | Hilfstabelle Trasse_Leerrohr | none | 4 | `abschn_id`, `lr_id` |
| 4.9 | Leerrohre | line | 2, 4 | `lr_id`, `lr_art`, `lr_sonst`, `lr_anzahl`, `anzahl`, `lr_reserv`, `zustand`, `b_n_id` |
| 4.10 | Hilfstabelle Leerrohr_Leerrohr | none | 4 | `lr_id_aus`, `lr_id_inn` |
| 4.11 | Verbindungen | line | 4 | `verb_id`, `verb_art`, `v_a_sonst`, `lae_kabel`, `anzahl_f_a`, `f_a_reserv`, `zustand` |
| 4.12 | Hilfstabelle Verbindung_Leerrohr | none | 4 | `verb_id`, `lr_id` |
| 4.13 | Mitverlegung | line | when it applies | `mitv_id`, `abschn_id`, `lr_art_mit`, `lr_sonst_m`, `lr_anz_mit`, `lae_mit`, `e_fname` |
| 4.14 | Resilienz | line | when it applies | `b_n_id`, `endv_id`, `redund_ver`, `redund_typ`, `anzahl_f_a` |

Ids are text and stay with their object for the whole project (2.3, 2.5.2). The auxiliary tables (*Hilfstabellen*)
carry no geometry; they say which site feeds which, which cable lies in which duct, which duct in which outer duct, and
what runs in which trench. fibreplan resolves every reference in them, and those of `b_n_id`, `lr_id`, `endv_id` and
`abschn_id` in the layers, and finds the cycles in 4.3 and 4.10.

An auxiliary table with no rows is still submitted, as a FeatureCollection with no features; fibreplan then does not
ask for its fields, since an empty GeoJSON file has none.

## Conditional fields

Some fields are required only when another field says so. fibreplan checks them in both editions:

| Field | Required when |
|---|---|
| `art_sonst`, `lr_sonst`, `v_a_sonst`, `lr_sonst_m`, `verf_sonst`, `resi_sonst` | the field it explains is 99 (*Sonstige*) |
| `soes_com` (5.1) | `soes_sonst` is 100 |
| `lr_anzahl`, `lr_reserv`, `lr_anz_mit` | the duct is a bundle (`lr_art` 11–16, 21) |
| `lae_kabel` (5.1) | the connection is not radio (`verb_art` 4) |
| `mitver_art` (6.0) | `mitverleg` is 1 |
| `uuid` of 4.2 (6.0) | the site is an HÜP/ApL (`art` 16) |

In 6.0, `abschn_id` of 4.13 Mitverlegung may be `null`.
