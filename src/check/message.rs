//! What a finding says: a key from one catalogue, the typed values that fill it, and its text in German or English.
//!
//! Every text is declared once below, German and English side by side, so a key without a translation does not
//! compile. German is the wording of the GIS-Nebenbestimmungen and authoritative; English keeps their names: layer
//! titles, field names, codes, *HÜP/ApL*, phase names.

use std::fmt;
use std::str::FromStr;

use super::Rule;
use crate::spec::Phase;

/// The language of a text. German unless asked otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lang {
    /// German, the language of the GIS-Nebenbestimmungen.
    #[default]
    De,
    /// English; names stay German.
    En,
}

impl Lang {
    /// Both languages.
    pub const ALL: [Lang; 2] = [Lang::De, Lang::En];

    /// `de` or `en`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
        }
    }
}

impl FromStr for Lang {
    type Err = String;

    fn from_str(s: &str) -> Result<Lang, String> {
        match s {
            "de" => Ok(Lang::De),
            "en" => Ok(Lang::En),
            other => Err(format!("unknown language {other:?}: de or en")),
        }
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A fixed word or phrase in both languages, with an id that stands for it in JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Term {
    /// Stands for the term in JSON.
    pub id: &'static str,
    /// German.
    pub de: &'static str,
    /// English.
    pub en: &'static str,
}

impl Term {
    /// The term in a language.
    pub fn text(self, lang: Lang) -> &'static str {
        match lang {
            Lang::De => self.de,
            Lang::En => self.en,
        }
    }
}

/// A value of a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// Text as found or as named: an id, a field or file name, a coordinate system, a section. Never translated.
    Text(String),
    /// A whole number: a code, a count, a size in MByte, a line or column.
    Int(i64),
    /// A number as the plan gives it.
    Number(f64),
    /// A length in metres the check computed, written with one decimal.
    Metres(f64),
    /// A size in bytes, written in GiB, MiB or bytes.
    Bytes(u64),
    /// Names, such as files; the text names the first 20 and counts the rest.
    Names(Vec<String>),
    /// A phase: its number in JSON, "Phase 2 (Planung)" in text.
    Phase(Phase),
    /// A fixed word: its id in JSON, its words in text.
    Term(Term),
}

/// How many names an [`Arg::Names`] spells out.
const NAMES_SHOWN: usize = 20;

impl Arg {
    pub(crate) fn write(&self, out: &mut String, lang: Lang) {
        use std::fmt::Write;
        match self {
            Arg::Text(s) => out.push_str(s),
            Arg::Int(i) => _ = write!(out, "{i}"),
            Arg::Number(n) => _ = write!(out, "{n}"),
            Arg::Metres(m) => _ = write!(out, "{m:.1}"),
            Arg::Bytes(b) => {
                const MIB: u64 = 1 << 20;
                _ = if *b >= 1 << 30 && b.is_multiple_of(1 << 30) {
                    write!(out, "{} GiB", b >> 30)
                } else if *b >= MIB {
                    write!(out, "{} MiB", b / MIB)
                } else {
                    write!(out, "{b} {}", if lang == Lang::De { "Byte" } else { "bytes" })
                };
            }
            Arg::Names(names) => {
                out.push_str(&names.iter().take(NAMES_SHOWN).cloned().collect::<Vec<_>>().join(", "));
                let rest = names.len().saturating_sub(NAMES_SHOWN);
                if rest > 0 {
                    _ = match lang {
                        Lang::De => write!(out, " und {rest} weitere"),
                        Lang::En => write!(out, " and {rest} more"),
                    };
                }
            }
            Arg::Phase(p) => {
                let word = if lang == Lang::De { "Phase" } else { "phase" };
                _ = write!(out, "{word} {} ({})", p.number(), p.name());
            }
            Arg::Term(t) => out.push_str(t.text(lang)),
        }
    }
}

/// A finding's or a reader's message: a key and the values its texts use.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    key: Key,
    values: Vec<(&'static str, Arg)>,
}

impl Message {
    /// A message without values.
    pub fn new(key: Key) -> Message {
        Message { key, values: Vec::new() }
    }

    /// Adds a value.
    pub fn with(mut self, name: &'static str, value: Arg) -> Message {
        self.values.push((name, value));
        self
    }

    pub(crate) fn text_value(self, name: &'static str, value: impl Into<String>) -> Message {
        self.with(name, Arg::Text(value.into()))
    }

    pub(crate) fn int(self, name: &'static str, value: impl TryInto<i64>) -> Message {
        self.with(name, Arg::Int(value.try_into().unwrap_or(i64::MAX)))
    }

    /// The key.
    pub fn key(&self) -> Key {
        self.key
    }

    /// The values, by name, in the order the message was made.
    pub fn values(&self) -> &[(&'static str, Arg)] {
        &self.values
    }

    /// A value by name.
    pub fn get(&self, name: &str) -> Option<&Arg> {
        self.values.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    /// The text in a language. A placeholder without a value stays as it is: rendering cannot fail.
    pub fn text(&self, lang: Lang) -> String {
        let template = self.key.template(lang);
        let mut out = String::with_capacity(template.len() + 16);
        let mut rest = template;
        while let Some(start) = rest.find('{') {
            out.push_str(&rest[..start]);
            let after = &rest[start + 1..];
            match after.find('}') {
                Some(end) => {
                    let name = &after[..end];
                    match self.get(name) {
                        Some(value) => value.write(&mut out, lang),
                        None => {
                            out.push('{');
                            out.push_str(name);
                            out.push('}');
                        }
                    }
                    rest = &after[end + 1..];
                }
                None => {
                    out.push_str(&rest[start..]);
                    rest = "";
                }
            }
        }
        out.push_str(rest);
        out
    }
}

/// German.
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(Lang::De))
    }
}

macro_rules! messages {
    ($($variant:ident = $name:literal, $rule:ident, $de:literal, $en:literal;)*) => {
        /// Every text a finding or a reader can say. [`Key::name`] is stable: a renamed key is a breaking change.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum Key {
            $(#[doc = $de] $variant,)*
        }

        impl Key {
            /// Every key, in the order of the catalogue.
            pub const ALL: &'static [Key] = &[$(Key::$variant,)*];

            /// The stable name: the rule's name, with a variant after a dot where the rule has several texts.
            pub fn name(self) -> &'static str {
                match self {
                    $(Key::$variant => $name,)*
                }
            }

            /// The rule the text belongs to; reader errors belong to [`Rule::Unreadable`].
            pub fn rule(self) -> Rule {
                match self {
                    $(Key::$variant => Rule::$rule,)*
                }
            }

            /// The text with `{name}` where a value goes.
            pub fn template(self, lang: Lang) -> &'static str {
                match (self, lang) {
                    $((Key::$variant, Lang::De) => $de, (Key::$variant, Lang::En) => $en,)*
                }
            }
        }
    };
}

messages! {
    NoPlanInPhaseMarketSurvey = "NoPlanInPhase.marketSurvey", NoPlanInPhase,
        "in Phase 1 werden die Daten über die Onlineplattform des Projektträgers erfasst (2.3.1), ein Netzplan ist nicht einzureichen",
        "in phase 1 the data are entered on the online platform of the Projektträger (2.3.1); no network plan is submitted";
    NoPlanInPhaseConstruction = "NoPlanInPhase.construction", NoPlanInPhase,
        "in Phase 3 ersetzt die digitale Bauüberwachung (dBÜ) die Fortschreibung des Netzplans (2.3.3); ihre Daten gehen über die TKU-Schnittstelle",
        "in phase 3 the digital construction supervision (dBÜ) replaces updating the network plan (2.3.3); its data go through the TKU interface";
    TooLarge = "TooLarge", TooLarge,
        "Einreichung mit {size} MByte, erlaubt sind {limit} MByte",
        "submission of {size} MByte, {limit} MByte allowed";
    WrongFormat = "WrongFormat", WrongFormat,
        "Shapefile, erlaubt ist nur GeoJSON (2.2)",
        "Shapefile, only GeoJSON is allowed (2.2)";
    ExtraFile = "ExtraFile", ExtraFile,
        "im Archiv dürfen sich keine weiteren Dateien befinden (1.2): {files}",
        "the archive must hold no other files (1.2): {files}";
    ExtraFileUnchecked = "ExtraFile.unchecked", ExtraFile,
        "weitere Dateien im Archiv, nicht geprüft: {files}",
        "other files in the archive, not checked: {files}";
    ExtraFileMacos = "ExtraFile.macos", ExtraFile,
        "im Archiv dürfen sich keine weiteren Dateien befinden (1.2): Metadaten von macOS (__MACOSX, ._*, .DS_Store), die beim Packen auf dem Mac entstehen",
        "the archive must hold no other files (1.2): macOS metadata (__MACOSX, ._*, .DS_Store), made when packing on a Mac";
    ExtraFileMacosUnchecked = "ExtraFile.macosUnchecked", ExtraFile,
        "weitere Dateien im Archiv, nicht geprüft: Metadaten von macOS (__MACOSX, ._*, .DS_Store), die beim Packen auf dem Mac entstehen",
        "other files in the archive, not checked: macOS metadata (__MACOSX, ._*, .DS_Store), made when packing on a Mac";
    PartMissing = "PartMissing", PartMissing,
        "es fehlt {parts}",
        "{parts} missing";
    WrongCrs = "WrongCrs", WrongCrs,
        "Koordinatenreferenzsystem {crs}, verlangt ist {required}",
        "coordinate reference system {crs}, {required} is required";
    CrsNotStated = "CrsNotStated", CrsNotStated,
        "kein Koordinatenreferenzsystem angegeben",
        "no coordinate reference system stated";
    OutsideGermanyMetres = "OutsideGermany.metres", OutsideGermany,
        "keine Längen- und Breitengrade (eher Meter): verlangt sind Grad in {crs} ({section})",
        "no longitude and latitude (rather metres): degrees in {crs} are required ({section})";
    OutsideGermany = "OutsideGermany", OutsideGermany,
        "Koordinaten außerhalb Deutschlands",
        "coordinates outside Germany";
    OtherEdition = "OtherEdition", OtherEdition,
        "die Layer passen zur Version {other} der GIS-Nebenbestimmungen, geprüft wurde nach Version {edition}",
        "the layers fit version {other} of the GIS-Nebenbestimmungen, checked against version {edition}";
    UnknownLayer = "UnknownLayer", UnknownLayer,
        "keinem Layer der GIS-Nebenbestimmungen {edition} zuzuordnen",
        "matches no layer of the GIS-Nebenbestimmungen {edition}";
    DuplicateLayer = "DuplicateLayer", DuplicateLayer,
        "Layer mehrfach vorhanden",
        "layer present more than once";
    LayerMissing = "LayerMissing", LayerMissing,
        "fehlt; für die {phase} einzureichen",
        "missing; to be submitted for {phase}";
    FieldMissing = "FieldMissing", FieldMissing,
        "Pflichtfeld für die {phase}",
        "required field for {phase}";
    FieldEmpty = "FieldEmpty", FieldEmpty,
        "Pflichtfeld leer: nur in Ausnahmefällen zulässig",
        "required field empty: allowed only in exceptional cases";
    FieldEmptyNull = "FieldEmpty.null", FieldEmpty,
        "Pflichtfeld leer: null nur in Ausnahmefällen zulässig (2.2)",
        "required field empty: null allowed only in exceptional cases (2.2)";
    FieldEmptyIf = "FieldEmpty.if", FieldEmpty,
        "bei {other} {value} Pflichtfeld leer: nur in Ausnahmefällen zulässig",
        "with {other} {value}, required field empty: allowed only in exceptional cases";
    FieldEmptyIfNull = "FieldEmpty.ifNull", FieldEmpty,
        "bei {other} {value} Pflichtfeld leer: null nur in Ausnahmefällen zulässig (2.2)",
        "with {other} {value}, required field empty: null allowed only in exceptional cases (2.2)";
    ExplanationMissing = "ExplanationMissing", ExplanationMissing,
        "bei {other} {value} (Sonstige) ist anzugeben, worum es sich handelt",
        "with {other} {value} (Sonstige), state what it is";
    WrongTypeInteger = "WrongType.integer", WrongType,
        "keine ganze Zahl",
        "not a whole number";
    WrongTypeNumber = "WrongType.number", WrongType,
        "keine Zahl",
        "not a number";
    WrongTypeText = "WrongType.text", WrongType,
        "Text erwartet, Zahl gefunden (führende Nullen gehen verloren)",
        "text expected, number found (leading zeros are lost)";
    ValueNotAllowed = "ValueNotAllowed", ValueNotAllowed,
        "Wert {value} nicht zulässig",
        "value {value} not allowed";
    DuplicateId = "DuplicateId", DuplicateId,
        "{field} {id} mehrfach vergeben",
        "{field} {id} given more than once";
    NoGeometry = "NoGeometry", NoGeometry,
        "Objekt ohne Geometrie",
        "object without geometry";
    WrongGeometryPoint = "WrongGeometry.point", WrongGeometry,
        "Punkt-Layer, aber keine Punktgeometrie",
        "point layer, but no point geometry";
    WrongGeometryLine = "WrongGeometry.line", WrongGeometry,
        "Linien-Layer, aber keine Liniengeometrie",
        "line layer, but no line geometry";
    InvalidGeometryOnePoint = "InvalidGeometry.onePoint", InvalidGeometry,
        "Linie, die aus nur einem Punkt besteht",
        "line of a single point";
    InvalidGeometryEmptyPoint = "InvalidGeometry.emptyPoint", InvalidGeometry,
        "Punkt ohne Koordinaten",
        "point without coordinates";
    WrongGeometryMultiPoint = "WrongGeometry.multiPoint", WrongGeometry,
        "mehrere Punkte in einem Objekt",
        "several points in one object";
    InvalidGeometryNotFinite = "InvalidGeometry.notFinite", InvalidGeometry,
        "Koordinate ist keine endliche Zahl",
        "coordinate is not a finite number";
    UnknownReference = "UnknownReference", UnknownReference,
        "{field} {id}: {target} mit dieser {idField}",
        "{field} {id}: {target} with this {idField}";
    UnknownReferenceIdTech = "UnknownReference.idTech", UnknownReference,
        "{field} {id}: {target} mit dieser {idField} (ohne Mitversorgung: -1)",
        "{field} {id}: {target} with this {idField} (not fed by another: -1)";
    UnexpectedReference = "UnexpectedReference", UnexpectedReference,
        "id_netze verweist auf art {art}, erwartet ist HÜP/ApL (16), GF-Vt (14) oder GF-HVt (12)",
        "id_netze refers to art {art}, expected is HÜP/ApL (16), GF-Vt (14) or GF-HVt (12)";
    UnexpectedReferenceEmpty = "UnexpectedReference.empty", UnexpectedReference,
        "id_netze verweist auf art leer, erwartet ist HÜP/ApL (16), GF-Vt (14) oder GF-HVt (12)",
        "id_netze refers to an empty art, expected is HÜP/ApL (16), GF-Vt (14) or GF-HVt (12)";
    ReferenceCycle = "ReferenceCycle", ReferenceCycle,
        "{field} führt im Kreis",
        "{field} runs in a circle";
    ReferenceCycleFeeding = "ReferenceCycle.feeding", ReferenceCycle,
        "{field} führt im Kreis: wer wen mitversorgt, ist eindeutig abzubilden (2.5.3)",
        "{field} runs in a circle: who feeds whom (Mitversorgung) must be shown unambiguously (2.5.3)";
    ReferenceCycleNesting = "ReferenceCycle.nesting", ReferenceCycle,
        "{field} führt im Kreis: welches Leerrohr in welches eingezogen ist, muss eindeutig sein (2.5.4)",
        "{field} runs in a circle: which duct is pulled into which must be unambiguous (2.5.4)";
    NotAssignedConnection = "NotAssigned.connection", NotAssigned,
        "weder einem Leerrohr (Verbindung_Leerrohr) noch einem Trassenabschnitt (Trasse_Verbindung) zugeordnet",
        "assigned neither to a duct (Verbindung_Leerrohr) nor to a trench section (Trasse_Verbindung)";
    NotAssignedDuct = "NotAssigned.duct", NotAssigned,
        "weder einem Trassenabschnitt (Trasse_Leerrohr) noch einem äußeren Leerrohr (Leerrohr_Leerrohr) zugeordnet",
        "assigned neither to a trench section (Trasse_Leerrohr) nor to an outer duct (Leerrohr_Leerrohr)";
    NotInProjectArea = "NotInProjectArea", NotInProjectArea,
        "keine Adresse im Projektgebiet nach Vergabeverfahren",
        "no address in Projektgebiet nach Vergabeverfahren";
    CableInTrenchAndDuct = "CableInTrenchAndDuct", CableInTrenchAndDuct,
        "Verbindung auch in Verbindung_Leerrohr: Trasse_Verbindung ist nicht für Kabel in einem Leerrohr zu verwenden (2.5.4)",
        "connection also in Verbindung_Leerrohr: Trasse_Verbindung is not for cables in a duct (2.5.4)";
    LengthTooShort = "LengthTooShort", LengthTooShort,
        "{given} m, kürzer als die Linie mit {drawn} m",
        "{given} m, shorter than the line of {drawn} m";
    LengthTooShortTimes = "LengthTooShort.times", LengthTooShort,
        "{given} m, die Linie mit {drawn} m mal anzahl {times} ergibt {expected} m",
        "{given} m, the line of {drawn} m times anzahl {times} gives {expected} m";
    ReserveTooLargeFibres = "ReserveTooLarge.fibres", ReserveTooLarge,
        "Reserve {reserve} größer als anzahl_f_a {all}",
        "reserve {reserve} larger than anzahl_f_a {all}";
    ReserveTooLargeDucts = "ReserveTooLarge.ducts", ReserveTooLarge,
        "Reserve {reserve} größer als lr_anzahl mal anzahl ({all})",
        "reserve {reserve} larger than lr_anzahl times anzahl ({all})";
    LooseEnd = "LooseEnd", LooseEnd,
        "Linienende ohne Punkt aus Bauten und Netztechnik und ohne Anschluss an eine andere Linie",
        "line end without a point of Bauten und Netztechnik and without a link to another line";
    HousingMissing = "HousingMissing", HousingMissing,
        "Netzverteiler ohne Gehäuse (art {art}) am selben Standort",
        "Netzverteiler without a housing (art {art}) at the same site";
    SeveralConnectionPoints = "SeveralConnectionPoints", SeveralConnectionPoints,
        "mehrere HÜP/ApL (art {art}) am selben Standort",
        "several HÜP/ApL (art {art}) at the same site";
    NotAlongRoute = "NotAlongRoute", NotAlongRoute,
        "verläuft nicht entlang eines Leerrohrs oder Trassenabschnitts (deutlicher Versatz)",
        "does not run along a duct or trench section (clear offset)";
    NotAlongRouteDuct = "NotAlongRoute.duct", NotAlongRoute,
        "verläuft nicht entlang eines Trassenabschnitts (deutlicher Versatz)",
        "does not run along a trench section (clear offset)";
    NoDuct = "NoDuct", NoDuct,
        "neue Verbindung (zustand 1) ohne Leerrohr; bei oberirdischer Verlegung in v_a_sonst angeben",
        "new connection (zustand 1) without a duct; if laid overhead, say so in v_a_sonst";
    TrenchOverExistingDuct = "TrenchOverExistingDuct", TrenchOverExistingDuct,
        "Trassenbau entlang eines vor Ausbau vorhandenen Leerrohrs (zustand 1, 3 oder 4) ohne neues Leerrohr",
        "Trassenbau along a duct present before the build-out (zustand 1, 3 or 4) without a new duct";
    CheckSkippedPieces = "CheckSkipped.pieces", CheckSkipped,
        "Lage zu Trassen und Leerrohren nicht geprüft: mehr als {pieces} Linienstücke",
        "position relative to trenches and ducts not checked: more than {pieces} line pieces";
    CheckSkippedWork = "CheckSkipped.work", CheckSkipped,
        "Lage zu Trassen und Leerrohren nicht zu Ende geprüft: Netz zu groß für diese Prüfung",
        "position relative to trenches and ducts not fully checked: network too large for this check";
    IdGone = "IdGone", IdGone,
        "in der vorigen Einreichung vorhanden, jetzt nicht mehr",
        "in the previous submission, gone now";

    // What the readers say: in an `Unreadable` finding, or as the error of a file that cannot be added.
    ShapefilePart = "Unreadable.shapefilePart", Unreadable,
        "Teil eines Shapefiles; alle Teildateien gehören zusammen in ein ZIP-Archiv (5.1 1.2)",
        "part of a Shapefile; all its parts belong together in one ZIP archive (5.1 1.2)";
    ShpDbfCount = "Unreadable.shpDbfCount", Unreadable,
        "SHP mit {shapes} Objekten, DBF mit {records} Datensätzen",
        "SHP with {shapes} objects, DBF with {records} records";
    ShpTooShort = "Unreadable.shpTooShort", Unreadable,
        "SHP-Datei zu kurz",
        "SHP file too short";
    ShpNegativeCount = "Unreadable.shpNegativeCount", Unreadable,
        "SHP-Datei: negative Anzahl",
        "SHP file: negative count";
    NotShp = "Unreadable.notShp", Unreadable,
        "keine SHP-Datei",
        "not an SHP file";
    ShpPartOrder = "Unreadable.shpPartOrder", Unreadable,
        "SHP-Datei: Teile in falscher Reihenfolge",
        "SHP file: parts in the wrong order";
    ShpShapeType = "Unreadable.shpShapeType", Unreadable,
        "SHP-Datei: Geometrietyp {type} wird nicht unterstützt",
        "SHP file: shape type {type} is not supported";
    DbfTooShort = "Unreadable.dbfTooShort", Unreadable,
        "DBF-Datei zu kurz",
        "DBF file too short";
    DbfRecordLength = "Unreadable.dbfRecordLength", Unreadable,
        "DBF-Datei: Satzlänge passt nicht zu den Feldern",
        "DBF file: record length does not fit the fields";
    ZipTooLarge = "Unreadable.zipTooLarge", Unreadable,
        "Archiv entpackt größer als {limit}, Rest nicht gelesen",
        "archive larger than {limit} unpacked, rest not read";
    ZipBroken = "Unreadable.zipBroken", Unreadable,
        "ZIP-Archiv beschädigt",
        "ZIP archive damaged";
    NotZip = "Unreadable.notZip", Unreadable,
        "keine ZIP-Datei",
        "not a ZIP file";
    Zip64 = "Unreadable.zip64", Unreadable,
        "ZIP64 wird nicht unterstützt",
        "ZIP64 is not supported";
    ZipEncrypted = "Unreadable.zipEncrypted", Unreadable,
        "{entry}: verschlüsselt",
        "{entry}: encrypted";
    ZipInflate = "Unreadable.zipInflate", Unreadable,
        "nicht zu entpacken",
        "cannot be unpacked";
    ZipMethod = "Unreadable.zipMethod", Unreadable,
        "Kompression {method} wird nicht unterstützt",
        "compression {method} is not supported";
    ZipLength = "Unreadable.zipLength", Unreadable,
        "Länge stimmt nicht",
        "length does not match";
    GeoJsonLines = "Unreadable.geojsonLines", Unreadable,
        "GeoJSON zeilenweise (ein Objekt je Zeile): dabei gehen die Geometrietypen verloren, verlangt ist eine FeatureCollection",
        "GeoJSON line by line (one object per line): the geometry types get lost, a FeatureCollection is required";
    GeoJsonFeature = "Unreadable.geojsonFeature", Unreadable,
        "ein einzelnes Feature, verlangt ist eine FeatureCollection",
        "a single Feature, a FeatureCollection is required";
    GeoJsonNoCollection = "Unreadable.geojsonNoCollection", Unreadable,
        "keine FeatureCollection",
        "not a FeatureCollection";
    JsonEnd = "Unreadable.jsonEnd", Unreadable,
        "kein gültiges GeoJSON: Datei endet mitten im JSON (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: the file ends inside the JSON (line {line}, column {column})";
    JsonSyntax = "Unreadable.jsonSyntax", Unreadable,
        "kein gültiges GeoJSON: kein JSON an dieser Stelle (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: no JSON at this point (line {line}, column {column})";
    JsonType = "Unreadable.jsonType", Unreadable,
        "kein gültiges GeoJSON: {expected} erwartet, gefunden: {found} (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: {expected} expected, found: {found} (line {line}, column {column})";
    JsonTypeValue = "Unreadable.jsonTypeValue", Unreadable,
        "kein gültiges GeoJSON: {expected} erwartet, gefunden: {found} {value} (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: {expected} expected, found: {found} {value} (line {line}, column {column})";
    Json = "Unreadable.json", Unreadable,
        "kein gültiges GeoJSON: {detail} (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: {detail} (line {line}, column {column})";
    GeometryType = "Unreadable.geometryType", Unreadable,
        "kein gültiges GeoJSON: Objekt {object}: Geometrietyp \"{type}\" wird nicht unterstützt (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: object {object}: geometry type \"{type}\" is not supported (line {line}, column {column})";
    CoordinatesNotList = "Unreadable.coordinatesNotList", Unreadable,
        "kein gültiges GeoJSON: Objekt {object}: coordinates ist keine Liste (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: object {object}: coordinates is not a list (line {line}, column {column})";
    CoordinateNotNumber = "Unreadable.coordinateNotNumber", Unreadable,
        "kein gültiges GeoJSON: Objekt {object}: Koordinate ist keine Zahl (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: object {object}: a coordinate is not a number (line {line}, column {column})";
    PositionTooShort = "Unreadable.positionTooShort", Unreadable,
        "kein gültiges GeoJSON: Objekt {object}: Position mit weniger als zwei Koordinaten (Zeile {line}, Spalte {column})",
        "not valid GeoJSON: object {object}: position with fewer than two coordinates (line {line}, column {column})";
}

/// The target of a reference that is not there.
pub(crate) mod targets {
    use super::Term;

    pub(crate) const FACILITY: Term = Term {
        id: "facility",
        de: "kein Objekt in Bauten und Netztechnik",
        en: "no object in Bauten und Netztechnik",
    };
    pub(crate) const DUCT: Term = Term { id: "duct", de: "kein Leerrohr", en: "no duct" };
    pub(crate) const TRENCH: Term =
        Term { id: "trench", de: "kein Trassenabschnitt", en: "no trench section" };
    pub(crate) const CONNECTION: Term =
        Term { id: "connection", de: "keine Verbindung", en: "no connection" };
    pub(crate) const END_USER: Term = Term { id: "endUser", de: "kein Endverbraucher", en: "no end user" };
    pub(crate) const OBJECT: Term = Term { id: "object", de: "kein Objekt", en: "no object" };
}

/// What the GeoJSON reader expects and what it found, in serde's terms.
pub(crate) mod json {
    use super::Term;

    pub(crate) const GEOJSON_OBJECT: Term =
        Term { id: "geojson", de: "ein GeoJSON-Objekt", en: "a GeoJSON object" };
    pub(crate) const FEATURES: Term =
        Term { id: "features", de: "eine Liste von Features", en: "a list of features" };
    pub(crate) const FEATURE: Term = Term { id: "feature", de: "ein Feature", en: "a feature" };
    pub(crate) const PROPERTIES: Term =
        Term { id: "properties", de: "properties als Objekt", en: "properties as an object" };
    pub(crate) const FIELD_NAME: Term = Term { id: "fieldName", de: "ein Feldname", en: "a field name" };
    pub(crate) const VALUE: Term = Term { id: "value", de: "ein Wert", en: "a value" };
    pub(crate) const GEOMETRY: Term = Term { id: "geometry", de: "eine Geometrie", en: "a geometry" };
    pub(crate) const COORDINATES: Term = Term { id: "coordinates", de: "Koordinaten", en: "coordinates" };
    pub(crate) const EXPECTED: [Term; 8] =
        [GEOJSON_OBJECT, FEATURES, FEATURE, PROPERTIES, FIELD_NAME, VALUE, GEOMETRY, COORDINATES];

    pub(crate) const FOUND: [(&str, Term); 7] = [
        ("string", Term { id: "string", de: "Text", en: "text" }),
        ("integer", Term { id: "number", de: "Zahl", en: "number" }),
        ("floating", Term { id: "number", de: "Zahl", en: "number" }),
        ("boolean", Term { id: "boolean", de: "Wahrheitswert", en: "boolean" }),
        ("null", Term { id: "null", de: "null", en: "null" }),
        ("sequence", Term { id: "list", de: "Liste", en: "list" }),
        ("map", Term { id: "object", de: "Objekt", en: "object" }),
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_named_after_their_rule() {
        let mut names: Vec<&str> = Key::ALL.iter().map(|k| k.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Key::ALL.len());
        for key in Key::ALL {
            let rule = format!("{:?}", key.rule());
            assert!(key.name() == rule || key.name().starts_with(&format!("{rule}.")), "{key:?}");
        }
    }

    #[test]
    fn placeholders_are_the_same_in_both_languages() {
        let names = |t: &str| {
            let mut v: Vec<String> =
                t.split('{').skip(1).filter_map(|s| s.split_once('}')).map(|(n, _)| n.into()).collect();
            v.sort();
            v
        };
        for key in Key::ALL {
            assert_eq!(names(key.template(Lang::De)), names(key.template(Lang::En)), "{}", key.name());
        }
    }

    #[test]
    fn values_fill_the_text() {
        let m = Message::new(Key::LengthTooShortTimes)
            .with("given", Arg::Number(40.0))
            .with("drawn", Arg::Metres(30.46))
            .int("times", 2)
            .with("expected", Arg::Metres(60.92));
        assert_eq!(m.text(Lang::De), "40 m, die Linie mit 30.5 m mal anzahl 2 ergibt 60.9 m");
        assert_eq!(m.text(Lang::En), "40 m, the line of 30.5 m times anzahl 2 gives 60.9 m");
        let names =
            Message::new(Key::ExtraFile).with("files", Arg::Names((0..23).map(|i| i.to_string()).collect()));
        assert!(names.text(Lang::En).ends_with("19 and 3 more"));
        assert_eq!(Message::new(Key::DuplicateId).text(Lang::En), "{field} {id} given more than once");
    }
}
