//! A network plan as it was read: layers of features with attributes and geometry.

use std::collections::BTreeMap;
use std::fmt;

use crate::check::{Finding, Rule};
use crate::spec::LayerKind;
use crate::{Error, read};

/// The largest submission the GIS-Nebenbestimmungen allow without agreement: 200 MByte.
pub const MAX_SIZE: usize = 200 * 1024 * 1024;

/// An attribute value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// No value.
    Null,
    /// A whole number.
    Integer(i64),
    /// A number with a fraction.
    Float(f64),
    /// Text.
    Text(String),
}

impl Value {
    /// The value as a whole number, if it is one.
    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Value::Integer(i) => Some(*i),
            _ => None,
        }
    }

    /// The value as a number, if it is one.
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Value::Integer(i) => Some(*i as f64),
            Value::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// The text, if the value is text.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }

    /// Whether there is no value: null or text of blanks.
    pub fn is_empty(&self) -> bool {
        match self {
            Value::Null => true,
            Value::Text(t) => t.trim().is_empty(),
            _ => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Null => f.write_str("leer"),
            Value::Integer(i) => write!(f, "{i}"),
            Value::Float(x) => write!(f, "{x}"),
            Value::Text(t) => write!(f, "\"{t}\""),
        }
    }
}

/// A position: longitude and latitude in degrees, as the GIS-Nebenbestimmungen require.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coord {
    /// Longitude (east).
    pub x: f64,
    /// Latitude (north).
    pub y: f64,
}

/// The geometry of a feature.
#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    /// One or more points.
    Points(Vec<Coord>),
    /// One or more lines.
    Lines(Vec<Vec<Coord>>),
    /// One or more polygons, given as their rings.
    Polygons(Vec<Vec<Coord>>),
}

impl Geometry {
    /// Every position of the geometry.
    pub fn coords(&self) -> impl Iterator<Item = &Coord> {
        let parts: &[Vec<Coord>] = match self {
            Geometry::Points(points) => core::slice::from_ref(points),
            Geometry::Lines(parts) | Geometry::Polygons(parts) => parts,
        };
        parts.iter().flatten()
    }
}

/// A feature of a layer: one row of its table with its geometry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feature {
    /// The attributes by field name in lower case.
    pub attributes: BTreeMap<String, Value>,
    /// The geometry, if the feature has one.
    pub geometry: Option<Geometry>,
}

impl Feature {
    /// The value of a field; [`Value::Null`] when the field is missing.
    pub fn get(&self, field: &str) -> &Value {
        self.attributes.get(field).unwrap_or(&Value::Null)
    }
}

/// The coordinate system a layer states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Crs {
    /// ETRS89 in degrees, EPSG:4258, as required.
    Etrs89,
    /// Another system, with the name the file gives.
    Other(String),
    /// The file names none.
    Unknown,
}

/// A layer: one Shapefile or one GeoJSON file.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The file name without its extension, such as `3.2.2.3 Verbindungen`.
    pub name: String,
    /// The layer it was recognised as.
    pub kind: Option<LayerKind>,
    /// The coordinate system the file states.
    pub crs: Crs,
    /// The field names in lower case, in the order of the file.
    pub fields: Vec<String>,
    /// The features in the order of the file.
    pub features: Vec<Feature>,
}

impl Layer {
    /// A layer from its parts, recognised by its fields and name.
    pub fn new(name: impl Into<String>, crs: Crs, fields: Vec<String>, features: Vec<Feature>) -> Layer {
        let name = name.into();
        let kind = LayerKind::recognise(&name, &fields);
        Layer { name, kind, crs, fields, features }
    }

    /// Reads a layer from a GeoJSON file.
    ///
    /// The name is the file name, with or without `.geojson`.
    pub fn from_geojson(name: &str, bytes: &[u8]) -> Result<Layer, Error> {
        read::geojson::read(stem(name), bytes)
    }

    /// Reads a layer from the parts of a Shapefile: the shapes, the table and, if there is one, the projection.
    pub fn from_shapefile(name: &str, shp: &[u8], dbf: &[u8], prj: Option<&[u8]>) -> Result<Layer, Error> {
        read::shapefile(stem(name), shp, dbf, prj)
    }
}

/// A network plan: the layers of one submission.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// The layers in the order they were read.
    pub layers: Vec<Layer>,
    /// What reading found about the files themselves: missing parts, extra files, size.
    pub(crate) notes: Vec<Finding>,
}

impl Plan {
    /// An empty plan, to add layers to.
    pub fn new() -> Plan {
        Plan::default()
    }

    /// Reads a ZIP archive of Shapefiles, or of GeoJSON files.
    ///
    /// A missing part, an extra file, a file too large or a layer that cannot be read does not stop the reading: it
    /// becomes a finding of [`check`](crate::check). Only an archive that cannot be opened at all is an error.
    pub fn from_zip(bytes: &[u8]) -> Result<Plan, Error> {
        let entries = read::zip::entries(bytes)?;
        let mut plan = Plan::new();
        if bytes.len() > MAX_SIZE {
            plan.note(Finding::new(
                Rule::TooLarge,
                format!("Archiv mit {} MByte", bytes.len() / (1024 * 1024)),
            ));
        }
        let mut groups: BTreeMap<String, BTreeMap<String, &read::zip::Entry>> = BTreeMap::new();
        for entry in &entries {
            let file = entry.name.rsplit('/').next().unwrap_or(&entry.name);
            let (stem, ext) = match file.rsplit_once('.') {
                Some((stem, ext)) => (stem.to_string(), ext.to_lowercase()),
                None => (file.to_string(), String::new()),
            };
            match ext.as_str() {
                "shp" | "shx" | "dbf" | "prj" | "geojson" | "json" => {
                    groups.entry(stem).or_default().insert(ext, entry);
                }
                _ => plan
                    .note(Finding::new(Rule::ExtraFile, format!("weitere Datei im Archiv: {}", entry.name))),
            }
        }
        for (stem, parts) in groups {
            if let Some(json) = parts.get("geojson").or_else(|| parts.get("json")) {
                match read::geojson::read(&stem, &json.data) {
                    Ok(layer) => plan.layers.push(layer),
                    Err(e) => plan.note(Finding::new(Rule::Unreadable, format!("{}: {e}", json.name))),
                }
                continue;
            }
            let missing: Vec<&str> =
                ["shp", "shx", "dbf", "prj"].into_iter().filter(|ext| !parts.contains_key(*ext)).collect();
            if !missing.is_empty() {
                let missing = missing.iter().map(|e| e.to_uppercase()).collect::<Vec<_>>().join(", ");
                plan.note(Finding::new(Rule::PartMissing, format!("{stem}: es fehlt {missing}")));
            }
            let (Some(shp), Some(dbf)) = (parts.get("shp"), parts.get("dbf")) else { continue };
            match read::shapefile(&stem, &shp.data, &dbf.data, parts.get("prj").map(|p| p.data.as_slice())) {
                Ok(layer) => plan.layers.push(layer),
                Err(e) => plan.note(Finding::new(Rule::Unreadable, format!("{stem}: {e}"))),
            }
        }
        Ok(plan)
    }

    /// Reads a GeoJSON file and adds it as a layer. A file over 200 MByte becomes a finding.
    pub fn add_geojson(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        if bytes.len() > MAX_SIZE {
            self.note(Finding::new(
                Rule::TooLarge,
                format!("{name} mit {} MByte", bytes.len() / (1024 * 1024)),
            ));
        }
        self.layers.push(Layer::from_geojson(name, bytes)?);
        Ok(())
    }

    /// Adds a layer.
    pub fn push(&mut self, layer: Layer) {
        self.layers.push(layer);
    }

    /// The layer recognised as this kind; the first, if there are several.
    pub fn layer(&self, kind: LayerKind) -> Option<&Layer> {
        self.layers.iter().find(|l| l.kind == Some(kind))
    }

    fn note(&mut self, finding: Finding) {
        self.notes.push(finding);
    }
}

fn stem(name: &str) -> &str {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    for ext in [".geojson", ".json", ".shp", ".dbf", ".GEOJSON", ".JSON", ".SHP", ".DBF"] {
        if let Some(stem) = file.strip_suffix(ext) {
            return stem;
        }
    }
    file
}
