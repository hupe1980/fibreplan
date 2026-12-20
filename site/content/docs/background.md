+++
title = "Background"
description = "The GIS-Nebenbestimmungen in brief: who submits a network plan, when, what it holds, and the German terms in plain English."
weight = 5

[extra]
search_title = "GIS-Nebenbestimmungen explained: phases, network plan and glossary"

[[extra.terms]]
term = "Gigabitförderung"
en = "Gigabit funding"
text = "The federal programme that funds gigabit networks where no company builds one on its own. Each funded project documents its network as GIS data."

[[extra.terms]]
term = "GIS-Nebenbestimmungen (GIS-NB)"
en = "GIS provisions"
text = "The rules for that documentation: layers, fields per phase, values, format, coordinate system. Edition 5.1 (April 2023) and edition 6.0 (30 November 2026) are both in use."

[[extra.terms]]
term = "Zuwendungsempfänger"
en = "grant recipient"
text = "Usually a municipality or district. It submits the plans, often prepared by a planning office or the network operator."

[[extra.terms]]
term = "Zuwendungsbescheid"
en = "grant notice"
text = "The funding decision. It names the edition of the GIS-NB that applies to the project."

[[extra.terms]]
term = "Projektträger"
en = "project management agency"
text = "Runs the programme for the federal government and reviews the submissions."

[[extra.terms]]
term = "Netzplan"
en = "network plan"
text = "All layers submitted in one phase (6.0 2.1): a ZIP of Shapefiles or GeoJSON in 5.1, GeoJSON only in 6.0."

[[extra.terms]]
term = "Layer"
en = "layer"
text = "One table of the plan with points or lines: the project area, Bauten und Netztechnik, Endverbraucher, Trassenbau, Leerrohre, Verbindungen and more."

[[extra.terms]]
term = "Hilfstabelle"
en = "auxiliary table"
text = "A table without geometry, new in 6.0, that links objects: which site feeds which, which cable lies in which duct, which duct in which outer duct, what runs in which trench."

[[extra.terms]]
term = "Pflichtfeld"
en = "required field"
text = "A field the table marks for the phase. It must exist; it may be empty (6.0: `null`) only in exceptional cases."

[[extra.terms]]
term = "Sonstige"
en = "other"
text = "Value 99 of a list field. It requires the field that says what it is, such as `art_sonst` or `lr_sonst`."

[[extra.terms]]
term = "Markterkundungsverfahren (MEV)"
en = "market survey"
text = "Phase 1: which addresses lack a gigabit connection and no company will build one. In 6.0 entered on the online platform, not as a file."

[[extra.terms]]
term = "Planung"
en = "planning"
text = "Phase 2: the planned network, after the tender and before construction starts."

[[extra.terms]]
term = "Zwischennachweis"
en = "interim report"
text = "Phase 3: progress during construction. In 5.1 a plan; in 6.0 the digital construction supervision replaces it."

[[extra.terms]]
term = "Verwendungsnachweis"
en = "final report"
text = "Phase 4: the network as built, in the most detail."

[[extra.terms]]
term = "digitale Bauüberwachung (dBÜ)"
en = "digital construction supervision"
text = "6.0: point clouds, trajectory, mesh, photos and vector data of each scan taken during construction, delivered through the TKU interface instead of the plan in phase 3. fibreplan checks what the files state about themselves."

[[extra.terms]]
term = "Bauten und Netztechnik"
en = "sites and network equipment"
text = "The point layer of buildings, cabinets, manholes and network equipment; `art` says which."

[[extra.terms]]
term = "HÜP/ApL"
en = "building entry point"
text = "Hausübergabepunkt / Abschlusspunkt Linientechnik: where the network enters a building (`art` 16)."

[[extra.terms]]
term = "GF-Vt"
en = "fibre distribution cabinet"
text = "Glasfaser-Netzverteiler, also NVt (`art` 14)."

[[extra.terms]]
term = "GF-HVt / PoP"
en = "point of presence"
text = "The main distribution frame where the network starts (`art` 12)."

[[extra.terms]]
term = "Trassenbau"
en = "civil works"
text = "The route dug or used above ground; the lines along which ducts lie."

[[extra.terms]]
term = "Leerrohr"
en = "duct"
text = "An empty pipe for cables. A Rohrverband (bundle) holds several (`lr_art` 11–16, 21) and must say how many."

[[extra.terms]]
term = "Verbindung"
en = "connection"
text = "A cable, in 5.1 also a radio link, with its fibre count and reserve."

[[extra.terms]]
term = "Mitverlegung"
en = "joint laying"
text = "Ducts laid together with other works, such as a road or a power line. Submitted when it applies."

[[extra.terms]]
term = "Endverbraucher"
en = "end user"
text = "An address the network can connect, with the site that serves it."

[[extra.terms]]
term = "uuid"
en = "address UUID"
text = "The id of an address in the project area; HÜP/ApL and end users refer to it."

[[extra.terms]]
term = "Fehler / Hinweis"
en = "error / warning"
text = "In a fibreplan report: a Fehler breaks the text or a table, a Hinweis is what reviewers commonly ask about."
+++

## Who submits what, when

A funded project submits its network plan to the Projektträger at fixed steps. Each step asks for more fields.

| Phase | 5.1 | 6.0 |
|---|---|---|
| 1 Markterkundung | project area as a file | online platform, no file |
| 2 Planung | planned network | planned network |
| 3 Zwischennachweis | network so far | digital construction supervision (dBÜ), no plan |
| 4 Verwendungsnachweis | network as built | network as built, with the auxiliary tables |

## What a plan holds

Points for the addresses of the project area, for sites and network equipment, and for end users. Lines for
trenches, ducts and cables. In 6.0 also auxiliary tables that say what lies in what. Every object keeps its id for
the whole project, so the phases can be compared.

## What fibreplan does

It reads the plan as submitted and checks what the GIS-NB say can be checked from the files: which layers and fields
the phase requires, their values, every reference, the geometry and the coordinate system. The list:
[Rules](@/docs/rules.md). It does not approve a plan; the Projektträger does.

## Glossary
