+++
title = "fibreplan"
description = "Netzplan der Gigabitförderung nach GIS-Nebenbestimmungen 5.1 und 6.0 prüfen: kostenlos, im Browser, ohne Upload. Pflichtfelder, Referenzen, Geometrie, dBÜ."
template = "index.html"
path = "de"

[extra]
lang = "de"
landing = true
search_title = "Netzplan prüfen: GIS-Nebenbestimmungen 5.1 und 6.0 · fibreplan"
alternates = [{ lang = "en", path = "@/_index.md" }, { lang = "de", path = "@/deutsch.md" }]
software = "Prüft Netzpläne der Gigabitförderung nach den GIS-Nebenbestimmungen 5.1 und 6.0: Layer, Pflichtfelder je Phase, Werte, Referenzen und Hilfstabellen, Geometrie, ids über die Phasen und die digitale Bauüberwachung (dBÜ) in Phase 3. Im Browser ohne Upload, auf der Kommandozeile, in Python oder als Rust-Bibliothek."
eyebrow = "Kostenlos · Open Source · ohne Upload"
h1 = "Netzplan prüfen,"
h1_accent = "bevor der Projektträger es tut"
lede = "fibreplan prüft die Shapefiles, GeoJSON- oder CSV-Dateien eines geförderten Breitbandnetzes und die Scans der digitalen Bauüberwachung nach den GIS-Nebenbestimmungen 5.1 und 6.0, für die Phase, in der Sie einreichen. Jeder Befund nennt Layer, Feld und Objekte, in den Worten der GIS-NB."
sample = "**Ein Bericht** nach Version 6.0, Phase 4."
stats_label = "Auf einen Blick"
steps_title = "In drei Schritten"
features_title = "Warum fibreplan"
docs_title = "Dokumentation (englisch)"
faq_title = "Häufige Fragen"
closing = "Befunde finden, bevor die Prüfung sie findet"
cta = [
  { label = "Netzplan jetzt prüfen", page = "@/checker.md" },
  { label = "Kommandozeile", page = "@/docs/command-line.md" },
  { label = "GitHub", url = "https://github.com/hupe1980/fibreplan" },
]

[[extra.stats]]
value = "5.1 + 6.0"
label = "beide geltenden Versionen, jede mit ihren Tabellen"

[[extra.stats]]
value = "54"
label = "Regeln, jede mit ihrer Grundlage im Text"

[[extra.stats]]
value = "0 Bytes"
label = "Ihres Netzplans verlassen den Browser"

[[extra.stats]]
value = "9 + 5"
label = "Layer und Hilfstabellen der Version 6.0, jede Referenz aufgelöst"

[[extra.steps]]
title = "Version und Phase wählen"
text = "Die Version nennt der Zuwendungsbescheid, die Phase ist der Verfahrensschritt."

[[extra.steps]]
title = "Netzplan ablegen"
text = "Ein ZIP mit Shapefiles oder GeoJSON, die GeoJSON-Dateien selbst, der Ordner, den Ihr GIS exportiert hat, oder in 6.0 Phase 3 den Ordner eines Scans. Mit der vorigen Einreichung werden geänderte ids genannt."

[[extra.steps]]
title = "Befunde beheben"
text = "Fehler verletzen die GIS-NB, Hinweise nennen, wonach Prüfer fragen. Die Karte zeigt jeden an seiner Stelle; der Bericht lässt sich als JSON speichern, die Befunde als GeoJSON für QGIS."

[[extra.features]]
title = "Die GIS-NB entscheiden"
text = "Jeder Fehler beruht auf einem Abschnitt oder einer Tabelle der GIS-Nebenbestimmungen. Was Prüfer darüber hinaus fragen, ist ein Hinweis, nie ein Fehler."

[[extra.features]]
title = "Beide Versionen"
text = "5.1 mit Shapefiles, der Adressliste als CSV und vier Phasen. 6.0 mit GeoJSON in WGS84, fünf Hilfstabellen und ihren Referenzen und in Phase 3 der dBÜ-Lieferung: Punktwolke, Trajektorie, 3D-Mesh, Fotos, Vektordaten."

[[extra.features]]
title = "Kein Upload"
text = "Geprüft wird mit WebAssembly in Ihrem Browser. Das Modul kann nichts senden, und die Seite darf keine Verbindung zu einem anderen Server aufbauen."

[[extra.features]]
title = "Befunde zum Weitergeben"
text = "Auf Deutsch, in den Begriffen der GIS-NB (Pflichtfeld, Hilfstabelle, Leerrohr), oder auf Englisch, mit Layer, Feld, Objekt-IDs und der Lage jedes offenen Linienendes. Ein Bericht sagt nie, dass ein Netzplan angenommen ist."

[[extra.features]]
title = "Robust gegen kaputte Dateien"
text = "Archive werden höchstens auf 1 GiB entpackt, GeoJSON wird gestreamt, jeder Leser wird gefuzzt. Eine kaputte Datei ist ein Befund, kein Absturz."

[[extra.features]]
title = "Für Skripte und CI"
text = "Eine Kommandozeile mit Text, JSON oder GeoJSON und Exit-Codes, dazu ein Python-Paket mit typisierten Befunden und eine Rust-Bibliothek ohne eigenes I/O."

[[extra.faq]]
q = "Was sind die GIS-Nebenbestimmungen?"
a = "Die Vorgaben für die Netzpläne von Breitbandprojekten der Gigabitförderung des Bundes. Sie legen die Layer eines Netzplans fest, die Pflichtfelder je Phase, die zulässigen Werte, das Dateiformat und das Koordinatenreferenzsystem. Version 5.1 stammt vom April 2023, Version 6.0 vom 30. November 2026."

[[extra.faq]]
q = "Welche Version gilt für mein Projekt?"
a = "Die Version, die Ihr Zuwendungsbescheid nennt. Beide Versionen gelten über Jahre nebeneinander. fibreplan hat keine Voreinstellung: Sie wählen, und passt der Netzplan zur anderen Version, sagt der Bericht das als Erstes."

[[extra.faq]]
q = "Wird mein Netzplan hochgeladen?"
a = "Nein. Geprüft wird mit WebAssembly in Ihrem Browser. Das Modul hat keinen Zugang zum Netz, und die Sicherheitsrichtlinie der Seite verbietet Verbindungen zu anderen Servern. Die Seite liegt auf GitHub Pages, das nur den Code ausliefert; wer auch das vermeiden muss (GIS-NB 6.0, 2.6), nutzt die Kommandozeile."

[[extra.faq]]
q = "Was unterscheidet einen Fehler von einem Hinweis?"
a = "Ein Fehler verletzt den Text oder eine Tabelle: ein Pflichtfeld fehlt, ein Wert ist nicht zulässig, eine Referenz zeigt ins Leere. Ein Hinweis nennt, wonach Prüfer häufig fragen, etwa eine Linie, die ins Leere läuft, oder eine Verbindung ohne Leerrohr."

[[extra.faq]]
q = "Prüft fibreplan die Auffälligkeiten aus dem Worksheet des Projektträgers?"
a = "Für Version 5.1 ja, alle fünf, jede als Hinweis mit ihrer Lage: offene Linienenden, mehrere HÜP/ApL an einem Gebäude, Linien neben ihrer Trasse, neue Verbindungen ohne Leerrohr und Trassenbau, wo schon ein Leerrohr liegt. Kennzeichnen Sie oberirdische Kabel in v_a_sonst, wie das Worksheet empfiehlt, dann meldet fibreplan sie nicht."

[[extra.faq]]
q = "Welche Phasen prüft fibreplan?"
a = "Nach 5.1 alle vier: Markterkundung, Planung, Zwischennachweis, Verwendungsnachweis. Nach 6.0 die Phasen 2 und 4 und in Phase 3 die Lieferung der digitalen Bauüberwachung (dBÜ): Punktwolke, Trajektorie, 3D-Mesh, Fotos und Vektordaten jedes Scans. In Phase 1 werden die Daten auf der Onlineplattform erfasst."

[[extra.faq]]
q = "Werden die Hilfstabellen der Version 6.0 geprüft?"
a = "Ja. Jede Referenz in Bauten_Netztechnik, Trasse_Verbindung, Trasse_Leerrohr, Leerrohr_Leerrohr und Verbindung_Leerrohr muss auf eine vorhandene ID zeigen; Zyklen in Bauten_Netztechnik und Leerrohr_Leerrohr sind Fehler (2.5.3, 2.5.4). Verbindungen ohne Leerrohr und Trasse sind Hinweise, ebenso ein Kabel in Trasse_Verbindung und Verbindung_Leerrohr zugleich."

[[extra.faq]]
q = "Wie prüfe ich einen Netzplan aus QGIS?"
a = "Exportieren Sie jeden Layer als Shapefile (5.1, EPSG:4258) oder GeoJSON (6.0, EPSG:4326) in einen Ordner und ziehen Sie den Ordner auf den Prüfer, oder nennen Sie ihn auf der Kommandozeile. Für die Einreichung nach 5.1 gehören nur die Dateien SHP, SHX, DBF und PRJ in ein ZIP."

[[extra.faq]]
q = "Warum ist eine .cpg-Datei nach 5.1 ein Fehler?"
a = "Version 5.1 (1.2) erlaubt im Archiv nur SHP, SHX, DBF und PRJ: „In diesem Archiv dürfen sich keine weiteren Dateien befinden.“ QGIS und ArcGIS legen eine .cpg, oft auch .qmd, .sbn oder .shp.xml neben jeden Layer; macOS fügt beim Packen __MACOSX hinzu. fibreplan liest die .cpg trotzdem für die Umlaute und nennt alle solchen Dateien in einem Fehler, damit Sie wissen, was nicht ins ZIP gehört. Version 6.0 kennt diese Regel nicht: dort ist es ein Hinweis."

[[extra.faq]]
q = "Kann ich die Befunde auf der Karte sehen?"
a = "Ja. Der Prüfer zeichnet den Netzplan und seine Befunde in Ihrem Browser, ohne Hintergrundkarte: so erfährt kein Kartendienst, wo das Netz liegt. Oder speichern Sie im Prüfer „Befunde als GeoJSON“ oder rufen Sie fibreplan mit --format geojson auf, und öffnen Sie die Datei in QGIS über Ihrem Netzplan. Jeder Befund ist ein Punkt an seiner Stelle, etwa ein Linienende ohne Anschluss; enden Trasse, Leerrohr und Kabel an derselben Stelle, teilen sie den Punkt."

[[extra.faq]]
q = "Heißt ein Bericht ohne Fehler, dass der Netzplan angenommen wird?"
a = "Nein. Das entscheidet der Projektträger. fibreplan prüft, was sich aus den Dateien prüfen lässt; ein sauberer Bericht lautet „0 Fehler, 0 Hinweise“ und nicht mehr."

[[extra.faq]]
q = "Ist fibreplan kostenlos?"
a = "Ja, Open Source unter MIT oder Apache-2.0. fibreplan ist kein Angebot des Bundes oder des Projektträgers."
+++
