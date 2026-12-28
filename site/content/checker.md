+++
title = "Netzplan prüfen"
description = "Netzplan nach GIS-Nebenbestimmungen 5.1 oder 6.0 prüfen, kostenlos in diesem Browser und ohne Upload: Pflichtfelder, Hilfstabellen, Referenzen, Geometrie."
template = "checker.html"

[extra]
lang = "de"
search_title = "Netzplan online prüfen: GIS-NB 5.1 und 6.0"
alternates = [{ lang = "de", path = "@/checker.md" }, { lang = "en", path = "@/checker-en.md" }]

[extra.ui]
edition = "Version der GIS-Nebenbestimmungen"
choose = "bitte wählen"
v51 = "Shapefile oder GeoJSON, ETRS89"
drop = "Netzplan hierher ziehen"
drop_hint = "oder klicken: ein ZIP (Shapefiles oder GeoJSON), GeoJSON-Dateien, die Teildateien von Shapefiles, wie das GIS sie exportiert, die Adressliste als CSV (5.1 Phase 1) oder in 6.0 Phase 3 die Dateien der digitalen Bauüberwachung, auch als Ordner"
before = "Vorherige Einreichung (optional)"
before_hint = "Der Netzplan der vorigen Phase: geänderte und weggefallene ids werden genannt"
private = "Die Dateien verlassen diesen Browser nicht: geprüft wird mit WebAssembly auf diesem Gerät, das Modul kann nichts senden, und die Seite darf keine Verbindung zu einem anderen Server aufbauen."
check = "Prüfen"
report = "Bericht als JSON"
report_file = "fibreplan-bericht.json"
findings = "Befunde als GeoJSON (für QGIS)"
findings_file = "fibreplan-befunde.geojson"
note = "Der Bericht sagt nicht, dass ein Netzplan angenommen wird: das entscheidet der Projektträger. Fehler verletzen eine Regel der GIS-Nebenbestimmungen; Hinweise nennen, wonach Prüfer häufig fragen."
noscript = "Die Prüfung im Browser braucht JavaScript und WebAssembly. Ohne beides:"
command_line = "die Kommandozeile"
map = "Karte des Netzplans mit den Befunden; jeder Befund steht auch in der Liste darunter"
zoom_in = "vergrößern"
zoom_out = "verkleinern"
zoom_all = "alles zeigen"
trench = "Trassenbau"
duct = "Leerrohre"
connection = "Verbindungen"
site = "Punkte"
found = "Befund"
map_hint = "Ziehen verschiebt, + und − vergrößern und verkleinern. Ein Klick auf einen Befund zeigt ihn in der Liste."
features = ["GIS-Nebenbestimmungen 5.1 und 6.0, je Phase", "Pflichtfelder, Werte, Hilfstabellen und Referenzen", "Geometrie und Koordinatenreferenzsystem", "Karte des Netzplans mit den Befunden", "Befunde als GeoJSON für QGIS", "Digitale Bauüberwachung (dBÜ) in Phase 3", "ids über die Phasen", "Befunde auf Deutsch oder Englisch", "ohne Upload: Prüfung im Browser"]
+++

## Was geprüft wird

Für die gewählte Version und Phase: welche Layer vorliegen müssen, welche Felder Pflichtfelder sind, ob ihre Werte
den Tabellen entsprechen, ob jede Referenz auf eine vorhandene ID zeigt, ob die Geometrien gültig sind und in
Deutschland liegen, und das Koordinatenreferenzsystem. Hinweise nennen, wonach Prüfer häufig fragen: Linien, die ins
Leere laufen, Verbindungen ohne Leerrohr, mehrere HÜP/ApL am selben Standort. Alle Regeln mit ihrer Grundlage:
[Rules](@/docs/rules.md) (englisch). Die Prüfung gibt es auch [auf Englisch](@/checker-en.md).

## Befunde auf der Karte

Über der Liste zeigt eine Karte den Netzplan und jeden Befund, der einen Ort hat. *Auf der Karte* bei einem Befund
führt zu seiner Stelle. Die Karte wird in diesem Browser gezeichnet, ohne Hintergrundkarte: die käme von einem anderen
Server, der damit erführe, wo das Netz liegt.

*Befunde als GeoJSON* speichert jeden Befund als Punkt an seiner Stelle. In QGIS über den Netzplan gelegt und nach
`severity` eingefärbt, zeigt die Datei, wo etwas zu tun ist.

## Welche Dateien

Ein ZIP mit Shapefiles (je SHP, SHX, DBF und PRJ) oder GeoJSON-Dateien, oder mehrere GeoJSON-Dateien auf einmal.
Auch ein Ordner mit den Teildateien der Shapefiles, wie das GIS sie exportiert, wird geprüft; einzureichen sind sie
in einem ZIP, und ein Hinweis sagt es. Weitere Dateien wie `.cpg`, `.qmd` oder `__MACOSX` nennt ein Befund. Version 6.0
erlaubt nur GeoJSON. Layer werden an ihren Feldern erkannt, sonst am Abschnitt oder Titel im Dateinamen, etwa
`4.9 Leerrohre.geojson`.
