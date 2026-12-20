//! The report as JSON and the findings as GeoJSON: English names, each finding's key and values, and its message in
//! the language asked for. Written by hand, without `serde_derive`.

use serde::ser::{Serialize, SerializeMap, SerializeSeq, SerializeStruct, Serializer};

use super::{Arg, FeatureRef, Finding, Lang, Message, Report, Severity};
use crate::geo;
use crate::plan::Coord;

impl Report {
    /// The report as JSON: `edition`, `phase`, `lang`, the counts of `errors` and `warnings`, the `summary` line and
    /// the `findings`, each with `key`, `values` and `message`.
    pub fn to_json(&self, lang: Lang) -> String {
        // Serialising these types cannot fail: every key is a string, every value plain.
        serde_json::to_string(&self.serialize_in(lang)).unwrap_or_default()
    }

    /// The findings as GeoJSON (RFC 7946), to lay over the plan in a GIS: one point per named feature with a position
    /// in Germany, with `severity`, `rule`, `key`, `section`, `layer`, `file`, `field`, `message`, `object` (from 1)
    /// and `id`.
    pub fn to_geojson(&self, lang: Lang) -> String {
        serde_json::to_string(&Points(self, lang)).unwrap_or_default()
    }

    /// The report for any serde serialiser, with messages in a language; the report itself serialises in German.
    pub fn serialize_in(&self, lang: Lang) -> impl Serialize + '_ {
        In(self, lang)
    }
}

/// A report or finding with its messages in a language.
struct In<'a, T>(&'a T, Lang);

fn severity(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

/// A position as `[x, y]`, or `null` when it is not a finite number.
struct Position(Option<Coord>);

impl Serialize for Position {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Some(c) if c.x.is_finite() && c.y.is_finite() => [c.x, c.y].serialize(s),
            _ => s.serialize_none(),
        }
    }
}

struct Points<'a>(&'a Report, Lang);

impl Serialize for Points<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("FeatureCollection", 2)?;
        m.serialize_field("type", "FeatureCollection")?;
        m.serialize_field("features", &PointList(self.0, self.1))?;
        m.end()
    }
}

struct PointList<'a>(&'a Report, Lang);

impl Serialize for PointList<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(None)?;
        for finding in &self.0.findings {
            for feature in &finding.features {
                if let Some(position) = feature.position.filter(|&c| geo::in_germany(c)) {
                    seq.serialize_element(&Point { finding, feature, position, lang: self.1 })?;
                }
            }
        }
        seq.end()
    }
}

struct Point<'a> {
    finding: &'a Finding,
    feature: &'a FeatureRef,
    position: Coord,
    lang: Lang,
}

impl Serialize for Point<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("Feature", 3)?;
        m.serialize_field("type", "Feature")?;
        m.serialize_field("geometry", &Geometry(self.position))?;
        m.serialize_field("properties", &Properties(self))?;
        m.end()
    }
}

struct Geometry(Coord);

impl Serialize for Geometry {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("Point", 2)?;
        m.serialize_field("type", "Point")?;
        m.serialize_field("coordinates", &[self.0.x, self.0.y])?;
        m.end()
    }
}

struct Properties<'a>(&'a Point<'a>);

impl Serialize for Properties<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (f, r) = (self.0.finding, self.0.feature);
        let mut m = s.serialize_struct("Properties", 10)?;
        m.serialize_field("severity", severity(f.severity))?;
        m.serialize_field("rule", &format!("{:?}", f.rule))?;
        m.serialize_field("key", f.message.key().name())?;
        m.serialize_field("section", &f.section)?;
        m.serialize_field("layer", &f.kind.map(|k| k.title()))?;
        m.serialize_field("file", &f.layer)?;
        m.serialize_field("field", &f.field)?;
        m.serialize_field("message", &f.message.text(self.0.lang))?;
        m.serialize_field("object", &(r.index + 1))?;
        m.serialize_field("id", &r.id)?;
        m.end()
    }
}

/// German.
impl Serialize for Report {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        In(self, Lang::De).serialize(s)
    }
}

impl Serialize for In<'_, Report> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (report, lang) = (self.0, self.1);
        let mut m = s.serialize_struct("Report", 9)?;
        m.serialize_field("edition", &report.edition.to_string())?;
        m.serialize_field("phase", &report.phase.number())?;
        m.serialize_field("lang", lang.code())?;
        m.serialize_field("errors", &report.errors().count())?;
        m.serialize_field("warnings", &report.warnings().count())?;
        m.serialize_field("summary", &report.summary(lang))?;
        let c = report.counts;
        let mut counts = std::collections::BTreeMap::new();
        counts.insert("surveyArea", c.survey_area);
        counts.insert("tenderArea", c.tender_area);
        counts.insert("endUsers", c.end_users);
        counts.insert("connectionPoints", c.connection_points);
        m.serialize_field("counts", &counts)?;
        m.serialize_field("countsLine", &c.line(lang))?;
        m.serialize_field("findings", &Findings(&report.findings, lang))?;
        m.end()
    }
}

struct Findings<'a>(&'a [Finding], Lang);

impl Serialize for Findings<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(self.0.iter().map(|f| In(f, self.1)))
    }
}

/// German.
impl Serialize for Finding {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        In(self, Lang::De).serialize(s)
    }
}

impl Serialize for In<'_, Finding> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (f, lang) = (self.0, self.1);
        let mut m = s.serialize_struct("Finding", 8)?;
        m.serialize_field("severity", severity(f.severity))?;
        m.serialize_field("rule", &format!("{:?}", f.rule))?;
        m.serialize_field("key", f.message.key().name())?;
        m.serialize_field("values", &Values(&f.message))?;
        m.serialize_field("message", &f.message.text(lang))?;
        let layer = (f.kind.is_some() || f.layer.is_some()).then_some(LayerOf(f));
        m.serialize_field("layer", &layer)?;
        m.serialize_field("field", &f.field)?;
        m.serialize_field("features", &f.features)?;
        m.end()
    }
}

/// A message's values as an object: text as a string, numbers as numbers (`null` when not finite), names as an
/// array, a phase as its number, a term as its id.
struct Values<'a>(&'a Message);

impl Serialize for Values<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let values = self.0.values();
        let mut m = s.serialize_map(Some(values.len()))?;
        for (name, value) in values {
            match value {
                Arg::Text(t) => m.serialize_entry(name, t)?,
                Arg::Int(i) => m.serialize_entry(name, i)?,
                Arg::Number(n) | Arg::Metres(n) => m.serialize_entry(name, &n.is_finite().then_some(n))?,
                Arg::Bytes(b) => m.serialize_entry(name, b)?,
                Arg::Names(names) => m.serialize_entry(name, names)?,
                Arg::Phase(p) => m.serialize_entry(name, &p.number())?,
                Arg::Term(t) => m.serialize_entry(name, t.id)?,
            }
        }
        m.end()
    }
}

struct LayerOf<'a>(&'a Finding);

impl Serialize for LayerOf<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let f = self.0;
        let mut m = s.serialize_struct("Layer", 4)?;
        m.serialize_field("kind", &f.kind.map(|k| format!("{k:?}")))?;
        m.serialize_field("section", &f.section)?;
        m.serialize_field("title", &f.kind.map(|k| k.title()))?;
        m.serialize_field("file", &f.layer)?;
        m.end()
    }
}

impl Serialize for FeatureRef {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("Feature", 3)?;
        m.serialize_field("index", &self.index)?;
        m.serialize_field("id", &self.id)?;
        m.serialize_field("position", &Position(self.position))?;
        m.end()
    }
}
