//! The report as JSON: English keys, German messages. Written by hand, without `serde_derive`.

use serde::ser::{Serialize, SerializeStruct, Serializer};

use super::{FeatureRef, Finding, Report, Severity};

impl Report {
    /// The report as JSON: `edition`, `phase`, the counts of `errors` and `warnings`, and the `findings`.
    pub fn to_json(&self) -> String {
        // Serialising these types cannot fail: every key is a string, every value plain.
        serde_json::to_string(self).unwrap_or_default()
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
        m.serialize_field(
            "severity",
            match self.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            },
        )?;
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
        let mut m = s.serialize_struct("Feature", 2)?;
        m.serialize_field("index", &self.index)?;
        m.serialize_field("id", &self.id)?;
        m.end()
    }
}
