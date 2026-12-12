+++
title = "Netzplan prüfen"
description = "Netzplan nach GIS-Nebenbestimmungen 5.1 oder 6.0 prüfen, kostenlos in diesem Browser und ohne Upload: Pflichtfelder, Hilfstabellen, Referenzen, Geometrie."
template = "checker.html"

[extra]
lang = "de"
search_title = "Netzplan online prüfen: GIS-Nebenbestimmungen 5.1 und 6.0, ohne Upload"
+++

## Was geprüft wird

Für die gewählte Version und Phase: welche Layer vorliegen müssen, welche Felder Pflichtfelder sind, ob ihre Werte
den Tabellen entsprechen, ob jede Referenz auf eine vorhandene ID zeigt, ob die Geometrien gültig sind und in
Deutschland liegen, und das Koordinatenreferenzsystem. Hinweise nennen, wonach Prüfer häufig fragen: Linien, die ins
Leere laufen, Verbindungen ohne Leerrohr, mehrere HÜP/ApL am selben Standort. Alle Regeln mit ihrer Grundlage:
[Rules](@/docs/rules.md) (englisch).

## Befunde auf der Karte

*Befunde als GeoJSON* speichert jeden Befund als Punkt an seiner Stelle. In QGIS über den Netzplan gelegt und nach
`severity` eingefärbt, zeigt die Datei, wo etwas zu tun ist.

## Welche Dateien

Ein ZIP mit Shapefiles (je SHP, SHX, DBF und PRJ) oder GeoJSON-Dateien, oder mehrere GeoJSON-Dateien auf einmal.
Shapefiles nur im ZIP; weitere Dateien wie `.cpg` oder `__MACOSX` nennt ein Befund. Version 6.0 erlaubt nur GeoJSON. Layer werden an ihren Feldern erkannt, sonst am Abschnitt oder Titel im Dateinamen,
etwa `4.9 Leerrohre.geojson`.
