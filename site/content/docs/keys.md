+++
title = "Message keys"
description = "Every finding key of fibreplan with its values, its German and English text, and a plan that provokes it."
weight = 35

[extra]
search_title = "Message keys of the GIS-NB plan checker"
+++

<!-- Written by tests/keys.rs: `BLESS=1 cargo test --test keys`. Do not edit. -->

Each finding and each file that cannot be read carries one of these keys. The test that writes this page
makes fibreplan say every one of them, from a change to the [invented plans](@/docs/getting-started.md) or
from crafted bytes: a key listed here is a key a plan can provoke. The German text is authoritative; values
are in *italics*. What each rule means and its basis: [Rules](@/docs/rules.md).

| Key | Values | Deutsch | English | Provoked by |
|---|---|---|---|---|
| `NoPlanInPhase.marketSurvey` | – | in Phase 1 werden die Daten über die Onlineplattform des Projektträgers erfasst (2.3.1), ein Netzplan ist nicht einzureichen | in phase 1 the data are entered on the online platform of the Projektträger (2.3.1); no network plan is submitted | the 6.0 plan checked for phase 1 |
| `NoPlanInPhase.construction` | – | in Phase 3 ersetzt die digitale Bauüberwachung (dBÜ) die Fortschreibung des Netzplans (2.3.3): geprüft wird die Lieferung der dBÜ, nicht der Netzplan | in phase 3 the digital construction supervision (dBÜ) replaces updating the network plan (2.3.3): the dBÜ delivery is checked, not the network plan | the 6.0 plan checked for phase 3 |
| `TooLarge` | `size`, `limit` | Einreichung mit *size* MByte, erlaubt sind *limit* MByte | submission of *size* MByte, *limit* MByte allowed | a 5.1 submission of 201 MByte |
| `TooLarge.photo` | `size` | Foto mit *size* MByte, erlaubt sind höchstens 10 MByte (2.4.2) | photo of *size* MByte, at most 10 MByte allowed (2.4.2) | a photo of 11 MByte |
| `WrongFormat` | `format` | *format*, erlaubt ist nur GeoJSON (2.2) | *format*, only GeoJSON is allowed (2.2) | a 6.0 layer as a Shapefile |
| `WrongFormat.csvPhase` | – | CSV ist nur für die Erstantragstellung und das Markterkundungsverfahren zulässig (1.2) | CSV is allowed only for the first application and the market survey (1.2) | the address list as CSV in 5.1 phase 2 |
| `WrongFormat.photo` | – | kein JPEG: Fotos sind im Dateiformat JPEG einzureichen (2.4.2) | not a JPEG: photos are submitted as JPEG (2.4.2) | a photo that is no JPEG |
| `ExtraFile` | `files` | im Archiv dürfen sich keine weiteren Dateien befinden (1.2): *files* | the archive must hold no other files (1.2): *files* | a `.cpg` in a 5.1 archive |
| `ExtraFile.unchecked` | `files` | weitere Dateien im Archiv, nicht geprüft: *files* | other files in the archive, not checked: *files* | a `.txt` in a 6.0 archive |
| `ExtraFile.delivery` | `files` | Dateien der digitalen Bauüberwachung, geprüft nur nach Version 6.0 in Phase 3: *files* | files of the digital construction supervision, checked only against version 6.0 in phase 3: *files* | a point cloud with the 5.1 plan |
| `ExtraFile.macos` | – | im Archiv dürfen sich keine weiteren Dateien befinden (1.2): Metadaten von macOS (__MACOSX, ._*, .DS_Store), die beim Packen auf dem Mac entstehen | the archive must hold no other files (1.2): macOS metadata (__MACOSX, ._*, .DS_Store), made when packing on a Mac | a 5.1 archive packed on a Mac |
| `ExtraFile.macosUnchecked` | – | weitere Dateien im Archiv, nicht geprüft: Metadaten von macOS (__MACOSX, ._*, .DS_Store), die beim Packen auf dem Mac entstehen | other files in the archive, not checked: macOS metadata (__MACOSX, ._*, .DS_Store), made when packing on a Mac | a 6.0 archive packed on a Mac |
| `ExtraFile.loose` | `files` | Dateien des GIS neben den Layern, nicht geprüft und nicht mit einzureichen: *files* | files of the GIS beside the layers, not checked and not to be submitted: *files* | a `.qmd` of QGIS beside the layers |
| `NotPacked` | – | Shapefiles als einzelne Teildateien: einzureichen in einem ZIP-Archiv, das nur SHP, SHX, DBF und PRJ enthält (1.2) | Shapefiles as separate files: to be submitted in one ZIP archive that holds only SHP, SHX, DBF and PRJ (1.2) | a 5.1 Shapefile as separate files |
| `PartMissing` | `parts` | es fehlt *parts* | *parts* missing | a Shapefile without its PRJ |
| `WrongCrs` | `crs`, `required` | Koordinatenreferenzsystem *crs*, verlangt ist *required* | coordinate reference system *crs*, *required* is required | a 5.1 layer in EPSG:25832 |
| `WrongCrs.pointCloud` | `crs` | Koordinatenreferenzsystem *crs*, verlangt ist ETRS89 / UTM Zone 32N oder 33N (EPSG:25832, EPSG:25833) (2.4.2) | coordinate reference system *crs*, ETRS89 / UTM zone 32N or 33N (EPSG:25832, EPSG:25833) is required (2.4.2) | a point cloud in EPSG:4647 |
| `WrongCrs.trajectory` | `row` | Positionen ab Zeile *row* sind keine UTM-Koordinaten in Deutschland: verlangt sind Meter in EPSG:25832 oder EPSG:25833 (2.4.2) | positions from row *row* on are no UTM coordinates in Germany: metres in EPSG:25832 or EPSG:25833 are required (2.4.2) | a trajectory in degrees |
| `CrsNotStated` | – | kein Koordinatenreferenzsystem angegeben | no coordinate reference system stated | a Shapefile without its PRJ |
| `CrsNotStated.rfc7946` | – | GeoJSON ohne crs gilt als WGS84 (RFC 7946), verlangt ist ETRS89 (EPSG:4258) (1.2) | GeoJSON without crs is WGS84 (RFC 7946), ETRS89 (EPSG:4258) is required (1.2) | a 5.1 GeoJSON layer without `crs` |
| `CrsNotStated.pointCloud` | – | kein Koordinatenreferenzsystem angegeben, verlangt ist ETRS89 / UTM Zone 32N oder 33N (EPSG:25832, EPSG:25833) (2.4.2) | no coordinate reference system stated, ETRS89 / UTM zone 32N or 33N (EPSG:25832, EPSG:25833) is required (2.4.2) | a point cloud without GeoTIFF keys |
| `OutsideGermany.metres` | `crs`, `section` | keine Längen- und Breitengrade (eher Meter): verlangt sind Grad in *crs* (*section*) | no longitude and latitude (rather metres): degrees in *crs* are required (*section*) | a 5.1 site in metres |
| `OutsideGermany` | – | Koordinaten außerhalb Deutschlands | coordinates outside Germany | a 5.1 site in Paris |
| `OutsideGermany.photo` | – | Aufnahmeort außerhalb Deutschlands | taken outside Germany | a photo taken in Paris |
| `OutsideGermany.origin` | – | Ursprung des 3D-Mesh nicht in Grad in Deutschland: verlangt ist WGS84 (EPSG:4326) (2.4.2) | origin of the 3D mesh not in degrees in Germany: WGS84 (EPSG:4326) is required (2.4.2) | vector data whose origin is in Paris |
| `OtherEdition` | `other`, `edition` | die Layer passen zur Version *other* der GIS-Nebenbestimmungen, geprüft wurde nach Version *edition* | the layers fit version *other* of the GIS-Nebenbestimmungen, checked against version *edition* | the 5.1 plan checked against 6.0 |
| `UnknownLayer` | `edition` | keinem Layer der GIS-Nebenbestimmungen *edition* zuzuordnen | matches no layer of the GIS-Nebenbestimmungen *edition* | a GeoJSON file that is no layer |
| `DuplicateLayer` | – | Layer mehrfach vorhanden | layer present more than once | 5.1 Trassenbau in two folders |
| `LayerMissing` | `phase` | fehlt; für die *phase* einzureichen | missing; to be submitted for *phase* | the 5.1 plan without Trassenbau |
| `FieldMissing` | `phase` | Pflichtfeld für die *phase* | required field for *phase* | 5.1 Verbindungen without `anzahl_f_a` |
| `FieldMissing.trajectory` | – | Pflichtangabe der Trajektorie fehlt (2.4.2) | required content of the trajectory missing (2.4.2) | a trajectory without DOP |
| `FieldMissing.vectorData` | – | Pflichtangabe der Vektordaten fehlt (2.4.1) | required content of the vector data missing (2.4.1) | vector data without E-Akte |
| `FieldEmpty` | – | Pflichtfeld leer: nur in Ausnahmefällen zulässig | required field empty: allowed only in exceptional cases | 5.1 `anzahl_f_a` empty |
| `FieldEmpty.null` | – | Pflichtfeld leer: null nur in Ausnahmefällen zulässig (2.2) | required field empty: null allowed only in exceptional cases (2.2) | 6.0 `lagegenau` null |
| `FieldEmpty.if` | `other`, `value` | bei *other* *value* Pflichtfeld leer: nur in Ausnahmefällen zulässig | with *other* *value*, required field empty: allowed only in exceptional cases | 5.1 `lr_anzahl` empty for a bundle |
| `FieldEmpty.ifNull` | `other`, `value` | bei *other* *value* Pflichtfeld leer: null nur in Ausnahmefällen zulässig (2.2) | with *other* *value*, required field empty: null allowed only in exceptional cases (2.2) | 6.0 `lr_anzahl` null for a bundle |
| `ExplanationMissing` | `other`, `value` | bei *other* *value* (Sonstige) ist anzugeben, worum es sich handelt | with *other* *value* (Sonstige), state what it is | 5.1 `lr_art` 99 without `lr_sonst` |
| `WrongType.integer` | – | keine ganze Zahl | not a whole number | 5.1 `anzahl_f_a` 1.5 |
| `WrongType.number` | – | keine Zahl | not a number | 5.1 `lae_kabel` as text |
| `WrongType.text` | – | Text erwartet, Zahl gefunden (führende Nullen gehen verloren) | text expected, number found (leading zeros are lost) | 5.1 `plz` as a number |
| `WrongType.textBool` | – | Text erwartet, Wahrheitswert gefunden | text expected, true or false found | a 6.0 `bezeichner` that is `true` |
| `NegativeValue` | `value` | *value*: eine Anzahl oder Länge unter null | *value*: a count or length below zero | a 6.0 `anzahl` of -3 |
| `ValueNotAllowed` | `value` | Wert *value* nicht zulässig | value *value* not allowed | 5.1 `verb_art` 77 |
| `DuplicateId` | `field` | *field* mehrfach vergeben | *field* given more than once | two 5.1 trenches with `id` 1 |
| `NoGeometry` | – | Objekt ohne Geometrie | object without geometry | a 5.1 site without geometry |
| `WrongGeometry.point` | – | Punkt-Layer, aber keine Punktgeometrie | point layer, but no point geometry | a line in 5.1 Bauten und Netztechnik |
| `WrongGeometry.line` | – | Linien-Layer, aber keine Liniengeometrie | line layer, but no line geometry | a point in 5.1 Trassenbau |
| `InvalidGeometry.onePoint` | – | Linie, die aus nur einem Punkt besteht | line of a single point | a 5.1 trench of one point |
| `InvalidGeometry.emptyPoint` | – | Punkt ohne Koordinaten | point without coordinates | a 5.1 site without coordinates |
| `WrongGeometry.multiPoint` | – | mehrere Punkte in einem Objekt | several points in one object | a 5.1 site of two points |
| `InvalidGeometry.notFinite` | – | Koordinate ist keine endliche Zahl | coordinate is not a finite number | a 5.1 site at NaN |
| `UnknownReference` | `field`, `id`, `target`, `idField` | *field* *id*: *target* mit dieser *idField* | *field* *id*: *target* with this *idField* | 6.0 Verbindung_Leerrohr naming no connection |
| `UnknownReference.idTech` | `field`, `id`, `target`, `idField` | *field* *id*: *target* mit dieser *idField* (ohne Mitversorgung: -1) | *field* *id*: *target* with this *idField* (not fed by another: -1) | 5.1 `id_tech` 99 |
| `UnexpectedReference` | `art` | id_netze verweist auf art *art*, erwartet ist HÜP/ApL (16), GF-Vt (14) oder GF-HVt (12) | id_netze refers to art *art*, expected is HÜP/ApL (16), GF-Vt (14) or GF-HVt (12) | 5.1 `id_netze` naming a housing |
| `UnexpectedReference.empty` | – | id_netze verweist auf art leer, erwartet ist HÜP/ApL (16), GF-Vt (14) oder GF-HVt (12) | id_netze refers to an empty art, expected is HÜP/ApL (16), GF-Vt (14) or GF-HVt (12) | 5.1 `id_netze` naming a site without `art` |
| `ReferenceCycle` | `field` | *field* führt im Kreis | *field* runs in a circle | 5.1 `id_tech` in a circle |
| `ReferenceCycle.feeding` | `field` | *field* führt im Kreis: wer wen mitversorgt, ist eindeutig abzubilden (2.5.3) | *field* runs in a circle: who feeds whom (Mitversorgung) must be shown unambiguously (2.5.3) | 6.0 Hilfstabelle Bauten_Netztechnik in a circle |
| `ReferenceCycle.nesting` | `field` | *field* führt im Kreis: welches Leerrohr in welches eingezogen ist, muss eindeutig sein (2.5.4) | *field* runs in a circle: which duct is pulled into which must be unambiguous (2.5.4) | 6.0 ducts pulled into each other |
| `NotFed` | – | HÜP/ApL (art 16), den keine Zeile der Hilfstabelle Bauten_Netztechnik als mitversorgt nennt (bn_id_an): jede Mitversorgung ist zu erfassen (2.5.3) | HÜP/ApL (art 16) that no row of Hilfstabelle Bauten_Netztechnik names as fed (bn_id_an): every Mitversorgung is to be recorded (2.5.3) | a 6.0 HÜP/ApL without its row in 4.3 |
| `NotFed.idTech` | – | HÜP/ApL (art 16) mit id_tech -1: zu erwarten ist die id des Netzverteilers, der ihn versorgt | HÜP/ApL (art 16) with id_tech -1: expected is the id of the Netzverteiler that feeds it | a 5.1 HÜP/ApL with `id_tech` -1 |
| `NotAssigned.connection` | – | weder einem Leerrohr (Verbindung_Leerrohr) noch einem Trassenabschnitt (Trasse_Verbindung) zugeordnet | assigned neither to a duct (Verbindung_Leerrohr) nor to a trench section (Trasse_Verbindung) | a 6.0 connection in no duct |
| `NotAssigned.duct` | – | weder einem Trassenabschnitt (Trasse_Leerrohr) noch einem äußeren Leerrohr (Leerrohr_Leerrohr) zugeordnet | assigned neither to a trench section (Trasse_Leerrohr) nor to an outer duct (Leerrohr_Leerrohr) | a 6.0 duct in no trench |
| `NotInProjectArea` | – | keine Adresse im Projektgebiet nach Vergabeverfahren | no address in Projektgebiet nach Vergabeverfahren | a 6.0 end user with an unknown `uuid` |
| `CableInTrenchAndDuct` | – | Verbindung auch in Verbindung_Leerrohr: Trasse_Verbindung ist nicht für Kabel in einem Leerrohr zu verwenden (2.5.4) | connection also in Verbindung_Leerrohr: Trasse_Verbindung is not for cables in a duct (2.5.4) | a 6.0 connection in Trasse_Verbindung and Verbindung_Leerrohr |
| `LengthTooShort` | `given`, `drawn` | *given* m, kürzer als die Linie mit *drawn* m | *given* m, shorter than the line of *drawn* m | 5.1 `lae_kabel` 1 m |
| `LengthTooShort.times` | `given`, `drawn`, `times`, `expected` | *given* m, die Linie mit *drawn* m mal anzahl *times* ergibt *expected* m | *given* m, the line of *drawn* m times anzahl *times* gives *expected* m | 5.1 `lae_lr` of one duct for two (`anzahl` 2) |
| `FibreCount` | `all`, `art`, `fibres` | *all* Fasern passen nicht zu verb_art *art*: *fibres* Fasern je Kabel | *all* fibres do not fit verb_art *art*: *fibres* fibres per cable | 100 fibres on a cable of 144 |
| `ReserveTooLarge.fibres` | `reserve`, `all` | Reserve *reserve* größer als anzahl_f_a *all* | reserve *reserve* larger than anzahl_f_a *all* | 5.1 `f_a_reserv` over `anzahl_f_a` |
| `ReserveTooLarge.ducts` | `reserve`, `all` | Reserve *reserve* größer als lr_anzahl mal anzahl (*all*) | reserve *reserve* larger than lr_anzahl times anzahl (*all*) | 5.1 `lr_reserv` over `lr_anzahl` |
| `LooseEnd` | – | Linienende ohne Punkt aus Bauten und Netztechnik und ohne Anschluss an eine andere Linie | line end without a point of Bauten und Netztechnik and without a link to another line | 5.1 lines that end at no site |
| `HousingMissing` | `art` | Netzverteiler ohne Gehäuse (art *art*) am selben Standort | Netzverteiler without a housing (art *art*) at the same site | a 5.1 PoP without its housing |
| `SeveralConnectionPoints` | `art` | mehrere HÜP/ApL (art *art*) am selben Standort | several HÜP/ApL (art *art*) at the same site | two 5.1 HÜP/ApL at one site |
| `NotAlongRoute` | – | verläuft nicht entlang eines Leerrohrs oder Trassenabschnitts (deutlicher Versatz) | does not run along a duct or trench section (clear offset) | a 5.1 connection 100 m off its trench |
| `NotAlongRoute.duct` | – | verläuft nicht entlang eines Trassenabschnitts (deutlicher Versatz) | does not run along a trench section (clear offset) | a 5.1 duct 100 m off its trench |
| `NoDuct` | – | neue Verbindung (zustand 1) ohne Leerrohr; bei oberirdischer Verlegung in v_a_sonst angeben | new connection (zustand 1) without a duct; if laid overhead, say so in v_a_sonst | a new 5.1 connection along a trench without a duct |
| `TrenchOverExistingDuct` | – | Trassenbau entlang eines vor Ausbau vorhandenen Leerrohrs (zustand 1, 3 oder 4) ohne neues Leerrohr | Trassenbau along a duct present before the build-out (zustand 1, 3 or 4) without a new duct | Trassenbau along an existing 5.1 duct |
| `CheckSkipped.pieces` | `pieces` | Lage zu Trassen und Leerrohren nicht geprüft: mehr als *pieces* Linienstücke | position relative to trenches and ducts not checked: more than *pieces* line pieces | a 5.1 plan of more than 5 000 000 line pieces in trenches and ducts (provoked in `src/check/network.rs`) |
| `CheckSkipped.work` | – | Lage zu Trassen und Leerrohren nicht zu Ende geprüft: Netz zu groß für diese Prüfung | position relative to trenches and ducts not fully checked: network too large for this check | a 5.1 plan whose lines need more than 200 000 000 steps to compare (provoked in `src/check/network.rs`) |
| `CheckSkipped.ends` | – | Linienenden nicht zu Ende geprüft: Netz zu groß für diese Prüfung | line ends not fully checked: network too large for this check | a layer with loose ends and more than 5 000 000 line pieces (provoked in `src/check/network.rs`) |
| `CheckSkipped.crs` | – | Koordinatenreferenzsystem nicht geprüft: es steht hinter dem gelesenen Anfang der Datei | coordinate reference system not checked: it comes after the part of the file read | a point cloud whose coordinate system lies beyond the bytes read |
| `CheckSkipped.previous` | `edition` | vorige Einreichung nicht verglichen: sie hat keinen Layer der Version *edition* | previous submission not compared: it has no layer of version *edition* | a 5.1 plan as the previous submission of a 6.0 plan |
| `IdGone` | – | in der vorigen Einreichung vorhanden, jetzt nicht mehr | in the previous submission, gone now | a 5.1 trench gone since the previous submission |
| `IdChanged` | `changes` | andere ID als in der vorigen Einreichung am selben Ort: *changes*; die ID ist für dasselbe Objekt beizubehalten | another id than in the previous submission at the same place: *changes*; the id is kept for the same object | a 5.1 trench with a new `id` |
| `NoConnectionPoint` | – | keine HÜP/ApL (art 16) in Bauten und Netztechnik mit dieser uuid | no HÜP/ApL (art 16) in Bauten und Netztechnik with this uuid | a 6.0 address no HÜP/ApL names |
| `CoordinatesSwapped` | – | x und y vertauscht: x ist laut Tabelle die geografische Breite, y die Länge (3.1.1); die Punkte wurden so gelesen | x and y swapped: by the table x is the latitude, y the longitude (3.1.1); the points were read that way | the address list with `x` and `y` swapped |
| `Encoding` | – | nicht in UTF-8, als Windows-1252 gelesen: die Onlineplattform erwartet UTF-8 | not UTF-8, read as Windows-1252: the online platform expects UTF-8 | the address list in Windows-1252 |
| `FileMissing.pointCloud` | – | Pflichtdatei fehlt: Punktwolke im Dateiformat .LAS/.LAZ (2.4.2) | required file missing: point cloud as .LAS/.LAZ (2.4.2) | the delivery without its point cloud |
| `FileMissing.trajectory` | – | Pflichtdatei fehlt: Trajektorien-Daten im Dateiformat .CSV (2.4.2) | required file missing: trajectory as .CSV (2.4.2) | the delivery without its trajectory |
| `FileMissing.mesh` | – | Pflichtdatei fehlt: 3D-Mesh im Dateiformat .OBJ (2.4.2) | required file missing: 3D mesh as .OBJ (2.4.2) | the delivery without its mesh |
| `FileMissing.photos` | – | Pflichtdatei fehlt: ergänzende Fotoaufnahmen im Dateiformat .JPEG (2.4.2) | required file missing: supplementary photos as .JPEG (2.4.2) | the delivery without photos |
| `FileMissing.vectorData` | – | Pflichtdatei fehlt: Vektordaten (GeoJSON) mit den Angaben nach 2.4.1 | required file missing: vector data (GeoJSON) with the content of 2.4.1 | the delivery without vector data |
| `FileMissing.material` | `file` | die MTL-Datei *file* fehlt in der Lieferung (2.4.2) | the MTL file *file* is missing from the delivery (2.4.2) | a mesh without its MTL |
| `FileMissing.texture` | `file` | die Texturdatei *file* fehlt in der Lieferung (2.4.2) | the texture file *file* is missing from the delivery (2.4.2) | a material without its texture |
| `FileMissing.noMaterial` | – | nennt keine MTL-Datei (mtllib); zum 3D-Mesh gehört eine MTL-Datei (2.4.2) | names no MTL file (mtllib); the 3D mesh comes with an MTL file (2.4.2) | a mesh that names no MTL |
| `PointCloudField.gpsTime` | `format` | Punktformat *format* ohne Zeitstempel (gps_seconds): jeder Punkt muss einen Zeitstempel aufweisen (2.4.2) | point format *format* without time stamp (gps_seconds): every point must have one (2.4.2) | a point cloud of point format 2 |
| `PointCloudField.rgb` | `format` | Punktformat *format* ohne Farbwerte (RGB) (2.4.2) | point format *format* without colour values (RGB) (2.4.2) | a point cloud of point format 6 |
| `PointCloudField.confidence` | – | keine Dimension für den Konfidenzwert: anzugeben, soweit vom Sensorsystem unterstützt (2.4.2) | no dimension for the confidence value: to be given where the sensor system supports it (2.4.2) | a point cloud without a confidence dimension |
| `HeightSystem` | `system` | Höhenbezugssystem *system*, verlangt ist DHHN2016 (2.4.2) | height reference system *system*, DHHN2016 is required (2.4.2) | a point cloud in DHHN92 |
| `HeightSystem.notStated` | – | kein Höhenbezugssystem angegeben, verlangt ist DHHN2016 (2.4.2) | no height reference system stated, DHHN2016 is required (2.4.2) | a point cloud without a height system |
| `RecordingRate` | `rate` | aufgezeichnet mit *rate* Hz, verlangt sind mindestens 5 Hz (2.4.2) | recorded at *rate* Hz, at least 5 Hz is required (2.4.2) | a trajectory at 2 Hz |
| `RecordingRate.gap` | `gap`, `time`, `row` | Lücke von *gap* s nach *time* s (Zeile *row*): die Trajektorie ist kontinuierlich aufzuzeichnen (2.4.2) | gap of *gap* s after *time* s (row *row*): the trajectory is recorded continuously (2.4.2) | a trajectory with a gap of 1 s |
| `RecordingRate.backwards` | `row` | Zeitstempel läuft in Zeile *row* rückwärts | time stamp runs backwards in row *row* | a trajectory whose time goes back |
| `ScanLength.tooLong` | `distance` | Anfang und Ende der Trajektorie liegen *distance* m auseinander: ein zusammenhängender Scan ist höchstens 100 m lang (2.4.2) | start and end of the trajectory are *distance* m apart: a contiguous scan is at most 100 m long (2.4.2) | a scan of 120 m |
| `ScanLength.tooShort` | `extent` | Punktwolke höchstens *extent* m ausgedehnt: ein Scan ist mindestens 2 m lang (2.4.2) | point cloud at most *extent* m wide: a scan is at least 2 m long (2.4.2) | a point cloud of 1 m |
| `ScanLength.path` | `path`, `distance` | Weg der Trajektorie *path* m, Anfang und Ende *distance* m auseinander: auch ein gekrümmter Scan ist höchstens 100 m lang (2.4.2, 2.4.6) | trajectory path *path* m, start and end *distance* m apart: a curved scan too is at most 100 m long (2.4.2, 2.4.6) | a scan 60 m out and 50 m back |
| `ExifMissing.time` | – | EXIF ohne Aufnahmezeitpunkt (Datum, Uhrzeit) (2.4.2) | EXIF without the time of capture (date, time) (2.4.2) | a photo without its time |
| `ExifMissing.position` | – | EXIF ohne Koordinaten (Breiten- und Längengrad, EPSG:4326) (2.4.2) | EXIF without coordinates (latitude and longitude, EPSG:4326) (2.4.2) | a photo without its position |
| `FewPhotos` | `photos`, `length` | *photos* Fotos für *length* m Trajektorie: die Bilddokumentation soll flächendeckend erfolgen, ca. alle zwei Meter (2.4.2) | *photos* photos for *length* m of trajectory: the photos are to cover the section, about every two metres (2.4.2) | two photos along 40 m |
| `AccuracyTooLow` | `value` | gemessene Lagegenauigkeit *value* m, verlangt sind höchstens 0,10 m (2.4.2) | measured positional accuracy *value* m, at most 0.10 m is required (2.4.2) | vector data stating 20 cm |
| `Unreadable.shapefilePartTwice` | – | Teil eines Shapefiles doppelt angegeben | part of a Shapefile given twice | the same DBF added twice |
| `Unreadable.shpDbfCount` | `shapes`, `records` | SHP mit *shapes* Objekten, DBF mit *records* Datensätzen | SHP with *shapes* objects, DBF with *records* records | an SHP of two points with a DBF of one record |
| `Unreadable.shpTooShort` | – | SHP-Datei zu kurz | SHP file too short | an SHP cut off in a record |
| `Unreadable.shpNegativeCount` | – | SHP-Datei: negative Anzahl | SHP file: negative count | an SHP record of negative length |
| `Unreadable.notShp` | – | keine SHP-Datei | not an SHP file | an SHP without its file code |
| `Unreadable.shpPartOrder` | – | SHP-Datei: Teile in falscher Reihenfolge | SHP file: parts in the wrong order | an SHP line whose parts go backwards |
| `Unreadable.shpShapeType` | `type` | SHP-Datei: Geometrietyp *type* wird nicht unterstützt | SHP file: shape type *type* is not supported | an SHP of shape type 31 (MultiPatch) |
| `Unreadable.dbfTooShort` | – | DBF-Datei zu kurz | DBF file too short | a DBF of ten bytes |
| `Unreadable.dbfRecordLength` | – | DBF-Datei: Satzlänge passt nicht zu den Feldern | DBF file: record length does not fit the fields | a DBF whose record length does not fit its fields |
| `Unreadable.zipTooLarge` | `limit` | Archiv entpackt größer als *limit*, Rest nicht gelesen | archive larger than *limit* unpacked, rest not read | an archive larger than the budget unpacked |
| `Unreadable.zipBroken` | – | ZIP-Archiv beschädigt | ZIP archive damaged | an archive whose directory points nowhere |
| `Unreadable.notZip` | – | keine ZIP-Datei | not a ZIP file | a `.zip` that is none |
| `Unreadable.zip64` | – | ZIP64 wird nicht unterstützt | ZIP64 is not supported | a ZIP64 archive |
| `Unreadable.zipEncrypted` | `entry` | *entry*: verschlüsselt | *entry*: encrypted | an encrypted entry |
| `Unreadable.zipInflate` | – | nicht zu entpacken | cannot be unpacked | an entry that does not inflate |
| `Unreadable.zipMethod` | `method` | Kompression *method* wird nicht unterstützt | compression *method* is not supported | an entry compressed with method 12 (bzip2) |
| `Unreadable.zipLength` | – | Länge stimmt nicht | length does not match | an entry shorter than its stated size |
| `Unreadable.zipChecksum` | – | beschädigt: Prüfsumme (CRC-32) stimmt nicht | damaged: the checksum (CRC-32) does not match | an entry with one bit flipped |
| `Unreadable.geojsonLines` | – | GeoJSON zeilenweise (ein Objekt je Zeile): dabei gehen die Geometrietypen verloren, verlangt ist eine FeatureCollection | GeoJSON line by line (one object per line): the geometry types get lost, a FeatureCollection is required | GeoJSON with one feature per line |
| `Unreadable.geojsonFeature` | – | ein einzelnes Feature, verlangt ist eine FeatureCollection | a single Feature, a FeatureCollection is required | a single Feature |
| `Unreadable.geojsonNoCollection` | – | keine FeatureCollection | not a FeatureCollection | a GeoJSON geometry alone |
| `Unreadable.jsonEnd` | `line`, `column` | kein gültiges GeoJSON: Datei endet mitten im JSON (Zeile *line*, Spalte *column*) | not valid GeoJSON: the file ends inside the JSON (line *line*, column *column*) | GeoJSON cut off |
| `Unreadable.jsonSyntax` | `line`, `column` | kein gültiges GeoJSON: kein JSON an dieser Stelle (Zeile *line*, Spalte *column*) | not valid GeoJSON: no JSON at this point (line *line*, column *column*) | a word where JSON belongs |
| `Unreadable.jsonType` | `expected`, `found`, `line`, `column` | kein gültiges GeoJSON: *expected* erwartet, gefunden: *found* (Zeile *line*, Spalte *column*) | not valid GeoJSON: *expected* expected, found: *found* (line *line*, column *column*) | `properties` as a list |
| `Unreadable.jsonTypeValue` | `expected`, `found`, `value`, `line`, `column` | kein gültiges GeoJSON: *expected* erwartet, gefunden: *found* *value* (Zeile *line*, Spalte *column*) | not valid GeoJSON: *expected* expected, found: *found* *value* (line *line*, column *column*) | `properties` as a number |
| `Unreadable.json` | `detail`, `line`, `column` | kein gültiges GeoJSON: *detail* (Zeile *line*, Spalte *column*) | not valid GeoJSON: *detail* (line *line*, column *column*) | a geometry `type` that is a number |
| `Unreadable.geometryType` | `object`, `type`, `line`, `column` | kein gültiges GeoJSON: Objekt *object*: Geometrietyp "*type*" wird nicht unterstützt (Zeile *line*, Spalte *column*) | not valid GeoJSON: object *object*: geometry type "*type*" is not supported (line *line*, column *column*) | a geometry of type Circle |
| `Unreadable.coordinatesNotList` | `object`, `line`, `column` | kein gültiges GeoJSON: Objekt *object*: coordinates ist keine Liste (Zeile *line*, Spalte *column*) | not valid GeoJSON: object *object*: coordinates is not a list (line *line*, column *column*) | `coordinates` as a number |
| `Unreadable.coordinateNotNumber` | `object`, `line`, `column` | kein gültiges GeoJSON: Objekt *object*: Koordinate ist keine Zahl (Zeile *line*, Spalte *column*) | not valid GeoJSON: object *object*: a coordinate is not a number (line *line*, column *column*) | a position of lists |
| `Unreadable.notLas` | – | keine LAS/LAZ-Datei | not a LAS/LAZ file | a point cloud that is no LAS |
| `Unreadable.csvEmpty` | – | CSV-Datei ohne Kopfzeile | CSV file without a header line | a CSV of blank lines |
| `Unreadable.csvQuote` | `line` | CSV-Datei: Anführungszeichen ab Zeile *line* nicht geschlossen | CSV file: quote from line *line* on not closed | a CSV with a quote not closed |
| `Unreadable.positionTooShort` | `object`, `line`, `column` | kein gültiges GeoJSON: Objekt *object*: Position mit weniger als zwei Koordinaten (Zeile *line*, Spalte *column*) | not valid GeoJSON: object *object*: position with fewer than two coordinates (line *line*, column *column*) | a position of one number |
