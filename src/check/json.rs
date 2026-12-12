//! The report as JSON and the findings as GeoJSON: English keys, German messages. Written by hand, without
//! `serde_derive`.

use serde::ser::{Serialize, SerializeSeq, SerializeStruct, Serializer};

use super::{FeatureRef, Finding, Report, Severity};
use crate::geo;
use crate::plan::Coord;

impl Report {
    /// The report as JSON: `edition`, `phase`, the counts of `errors` and `warnings`, and the `findings`.
    pub fn to_json(&self) -> String {
        // Serialising these types cannot fail: every key is a string, every value plain.
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The findings as GeoJSON (RFC 7946), to lay over the plan in a GIS: one point per named feature with a position
    /// in Germany, with `severity`, `rule`, `section`, `layer`, `file`, `field`, `message`, `object` (from 1) and `id`.
    pub fn to_geojson(&self) -> String {
        serde_json::to_string(&Points(self)).unwrap_or_default()
    }
}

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

struct Points<'a>(&'a Report);

impl Serialize for Points<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("FeatureCollection", 2)?;
        m.serialize_field("type", "FeatureCollection")?;
        m.serialize_field("features", &PointList(self.0))?;
        m.end()
    }
}

struct PointList<'a>(&'a Report);

impl Serialize for PointList<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(None)?;
        for finding in &self.0.findings {
            for feature in &finding.features {
                if let Some(position) = feature.position.filter(|&c| geo::in_germany(c)) {
                    seq.serialize_element(&Point { finding, feature, position })?;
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
        let mut m = s.serialize_struct("Properties", 9)?;
        m.serialize_field("severity", severity(f.severity))?;
        m.serialize_field("rule", &format!("{:?}", f.rule))?;
        m.serialize_field("section", &f.section)?;
        m.serialize_field("layer", &f.kind.map(|k| k.title()))?;
        m.serialize_field("file", &f.layer)?;
        m.serialize_field("field", &f.field)?;
        m.serialize_field("message", &f.message)?;
        m.serialize_field("object", &(r.index + 1))?;
        m.serialize_field("id", &r.id)?;
        m.end()
    }
}

impl Serialize for Report {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("Report", 5)?;
        m.serialize_field("edition", &self.edition.to_string())?;
        m.serialize_field("phase", &self.phase.number())?;
        m.serialize_field("errors", &self.errors().count())?;
        m.serialize_field("warnings", &self.warnings().count())?;
        m.serialize_field("findings", &self.findings)?;
        m.end()
    }
}

impl Serialize for Finding {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut m = s.serialize_struct("Finding", 6)?;
        m.serialize_field("severity", severity(self.severity))?;
        m.serialize_field("rule", &format!("{:?}", self.rule))?;
        let layer = (self.kind.is_some() || self.layer.is_some()).then_some(LayerOf(self));
        m.serialize_field("layer", &layer)?;
        m.serialize_field("field", &self.field)?;
        m.serialize_field("message", &self.message)?;
        m.serialize_field("features", &self.features)?;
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
