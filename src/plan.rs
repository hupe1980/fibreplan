//! A network plan as it was read: layers of features with attributes and geometry.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::check::{Arg, Finding, Key, Message};
use crate::delivery::{self, Delivery};
use crate::read::{self, Encoding, csv};
use crate::spec::{Edition, LayerKind};
use crate::{Error, read::zip};

/// The most a ZIP archive may unpack to, all entries together: far beyond any plan, low enough to stop a ZIP bomb.
pub(crate) const UNPACKED_BUDGET: usize = 1 << 30;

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
    Text(Box<str>),
    /// True or false: no field of the tables is one.
    Bool(bool),
}

impl Value {
    /// Text from anything that becomes a string.
    pub fn text(text: impl Into<Box<str>>) -> Value {
        Value::Text(text.into())
    }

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

    /// Whether there is no value: null, text of blanks, or the text `null` (6.0 2.2 fills missing data "mit dem Wert
    /// null", which a table without nulls can only hold as text).
    pub fn is_empty(&self) -> bool {
        match self {
            Value::Null => true,
            Value::Text(t) => t.trim().is_empty() || t.trim().eq_ignore_ascii_case("null"),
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
            Value::Bool(b) => write!(f, "{b}"),
        }
    }
}

/// A position: longitude and latitude in degrees.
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
///
/// The field names are shared by every feature of a layer; a feature holds only its values.
#[derive(Clone, Debug, PartialEq)]
pub struct Feature {
    fields: Arc<[String]>,
    values: Vec<Value>,
    /// The geometry, if the feature has one.
    pub geometry: Option<Geometry>,
}

impl Feature {
    /// A feature with these fields, every value [`Value::Null`], and no geometry.
    pub fn new(fields: Arc<[String]>) -> Feature {
        let values = vec![Value::Null; fields.len()];
        Feature { fields, values, geometry: None }
    }

    pub(crate) fn from_parts(
        fields: Arc<[String]>,
        values: Vec<Value>,
        geometry: Option<Geometry>,
    ) -> Feature {
        debug_assert_eq!(fields.len(), values.len());
        Feature { fields, values, geometry }
    }

    /// The value of a field, by its name in lower case; [`Value::Null`] when the field is missing.
    pub fn get(&self, field: &str) -> &Value {
        self.at(self.fields.iter().position(|f| f == field))
    }

    /// Sets the value of a field. A field the feature does not have is added to this feature alone.
    pub fn set(&mut self, field: &str, value: Value) {
        match self.fields.iter().position(|f| f == field) {
            Some(i) => self.values[i] = value,
            None => {
                let mut fields = self.fields.to_vec();
                fields.push(field.to_string());
                self.fields = fields.into();
                self.values.push(value);
            }
        }
    }

    /// The field names, in the order of the file.
    pub fn fields(&self) -> &[String] {
        &self.fields
    }

    /// The value at a column found with [`Layer::column`]; [`Value::Null`] for `None`.
    pub(crate) fn at(&self, column: Option<usize>) -> &Value {
        column.and_then(|i| self.values.get(i)).unwrap_or(&Value::Null)
    }
}

/// The coordinate system a layer states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Crs {
    /// ETRS89 in degrees, EPSG:4258: what edition 5.1 requires.
    Etrs89,
    /// WGS84 in degrees, EPSG:4326 or OGC CRS84: what edition 6.0 requires.
    Wgs84,
    /// Another system, with the name the file gives.
    Other(String),
    /// The file names none. GeoJSON after RFC 7946 has no `crs` member and means WGS84.
    Unstated,
}

/// The file format a layer came in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// A Shapefile: SHP, SHX, DBF and PRJ.
    Shapefile,
    /// A GeoJSON file.
    GeoJson,
    /// A CSV file: the address list of 5.1 phase 1 (1.2).
    Csv,
}

/// A layer: one Shapefile or one GeoJSON file.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The file name without its extension, such as `3.2.2.3 Verbindungen`.
    pub name: String,
    /// The format of the file.
    pub format: Format,
    /// The coordinate system the file states.
    pub crs: Crs,
    /// The field names in lower case, in the order of the file.
    pub fields: Arc<[String]>,
    /// The features in the order of the file.
    pub features: Vec<Feature>,
    /// For each record the DBF marks as deleted, in order, how many features come before it.
    pub(crate) deleted: Vec<usize>,
}

impl Layer {
    /// A layer from its parts.
    pub fn new(
        name: impl Into<String>,
        format: Format,
        crs: Crs,
        fields: impl Into<Arc<[String]>>,
        features: Vec<Feature>,
    ) -> Layer {
        Layer { name: name.into(), format, crs, fields: fields.into(), features, deleted: Vec::new() }
    }

    /// The record number of a feature in the file, from 0, as a GIS counts: a record the DBF marks as deleted counts
    /// though it is no feature.
    pub fn record(&self, feature: usize) -> usize {
        feature + self.deleted.partition_point(|&before| before <= feature)
    }

    /// Reads a layer from a GeoJSON file. The name is the file name, with or without `.geojson`.
    pub fn from_geojson(name: &str, bytes: &[u8]) -> Result<Layer, Error> {
        read::geojson::read(stem(name), bytes)
    }

    /// Reads a layer from the parts of a Shapefile: the shapes, the table and, if there are, the projection and the
    /// code page (`.cpg`) of the table.
    pub fn from_shapefile(
        name: &str,
        shp: &[u8],
        dbf: &[u8],
        prj: Option<&[u8]>,
        cpg: Option<&[u8]>,
    ) -> Result<Layer, Error> {
        let encoding = cpg.map_or(Encoding::Guess, |c| Encoding::from_cpg(c).unwrap_or(Encoding::Guess));
        read::shapefile(stem(name), shp, dbf, prj, encoding)
    }

    /// The layer this is in an edition, recognised by its fields and then its name.
    pub fn kind(&self, edition: Edition) -> Option<LayerKind> {
        LayerKind::recognise(edition, self)
    }

    /// The position of a field in [`Layer::fields`].
    pub fn column(&self, field: &str) -> Option<usize> {
        self.fields.iter().position(|f| f == field)
    }

    /// Whether the layer has a field.
    pub fn has(&self, field: &str) -> bool {
        self.column(field).is_some()
    }
}

/// A network plan: the layers of one submission.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// The layers in the order they were read.
    pub layers: Vec<Layer>,
    /// The size of the files as submitted, in bytes: the archive, or the GeoJSON files together.
    pub size: usize,
    /// What reading found about the files themselves: missing parts, unreadable layers.
    pub(crate) notes: Vec<Finding>,
    /// Archive entries that belong to no layer, by their path in the archive; a used `.cpg` among them.
    pub(crate) extra_files: Vec<String>,
    /// How many entries macOS added when packing (`__MACOSX/`, `._*`, `.DS_Store`): never read.
    pub(crate) macos_files: usize,
    /// Shapefiles whose parts were added one by one, by their path without extension.
    pub(crate) loose: BTreeMap<String, Loose>,
    /// Files GIS programs write beside a layer, added one by one, by name.
    pub(crate) sidecars: Vec<String>,
    /// The files of a dBÜ delivery (6.0 2.4), as summaries.
    pub(crate) delivery: Delivery,
}

/// A Shapefile whose parts are added one by one. SHP and DBF are kept until both are there, then only their names.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Loose {
    parts: BTreeMap<String, Vec<u8>>,
    /// Where the layer is in [`Plan::layers`], once built.
    layer: Option<usize>,
}

impl Loose {
    /// The parts of 5.1 1.2 that are not there, in upper case.
    pub(crate) fn missing(&self) -> Vec<String> {
        missing_parts(|part| self.parts.contains_key(part))
    }
}

fn missing_parts(has: impl Fn(&str) -> bool) -> Vec<String> {
    ["shp", "shx", "dbf", "prj"].into_iter().filter(|p| !has(p)).map(str::to_uppercase).collect()
}

impl Plan {
    /// An empty plan, to add layers to.
    pub fn new() -> Plan {
        Plan::default()
    }

    /// Reads a ZIP archive of Shapefiles or of GeoJSON files.
    ///
    /// A missing part, an extra file or a layer that cannot be read does not stop the reading: it becomes a finding of
    /// [`check`](crate::check). Only bytes that are no ZIP archive at all are an error.
    pub fn from_zip(bytes: &[u8]) -> Result<Plan, Error> {
        Plan::from_zip_with_budget(bytes, UNPACKED_BUDGET)
    }

    /// [`Plan::from_zip`] with another limit for the unpacked size, for tests.
    #[doc(hidden)]
    pub fn from_zip_with_budget(bytes: &[u8], budget: usize) -> Result<Plan, Error> {
        let mut plan = Plan::new();
        plan.add_zip(bytes, budget)?;
        Ok(plan)
    }

    /// Adds a file: a ZIP archive, GeoJSON, a part of a Shapefile, a CSV (the address list of 5.1 phase 1, or a
    /// trajectory), or a file of a dBÜ delivery (point cloud, mesh, material, photo).
    ///
    /// Only bytes that are none of these are an error, and it names the file; everything else that goes wrong becomes
    /// a finding. The parts of a Shapefile come in any order and belong together by path and name, so give the path
    /// when two folders hold files of one name; [`check`](crate::check) then asks for them in one ZIP (5.1 1.2).
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.add_head(name, bytes, bytes.len() as u64)
    }

    /// How many bytes of a file [`Plan::add_head`] reads: the first MiB of a point cloud or mesh, 256 KiB of an image;
    /// `None` for every other file, which is read whole. A caller that reads files from disk or from a browser reads
    /// only this much of a point cloud of gigabytes.
    pub fn head_len(name: &str) -> Option<usize> {
        delivery::Kind::of(name).and_then(delivery::Kind::head_len)
    }

    /// Adds a file from its first bytes and its true size: as [`Plan::add`], for a file of which
    /// [`Plan::head_len`] bytes were read. For any other file `head` must be the whole file.
    pub fn add_head(&mut self, name: &str, head: &[u8], size: u64) -> Result<(), Error> {
        let lower = name.to_ascii_lowercase();
        if macos_metadata(name) {
            return Ok(());
        }
        if let Some((path, ext)) = lower.rsplit_once('.').map(|(p, ext)| (&name[..p.len()], ext)) {
            if SHAPEFILE_PARTS.contains(&ext) {
                return self.add_part(path, ext, head);
            }
            if SIDECARS.contains(&ext) {
                self.sidecars.push(file_name(name).to_string());
                return Ok(());
            }
        }
        if let Some(kind) = delivery::Kind::of(name) {
            self.delivery.add(kind, file_name(name), head, size);
            Ok(())
        } else if lower.ends_with(".csv") {
            self.add_csv(name, head)
        } else if head.starts_with(b"PK") || lower.ends_with(".zip") {
            self.add_zip(head, UNPACKED_BUDGET).map_err(|e| e.in_file(file_name(name)))
        } else {
            self.add_geojson(name, head)
        }
    }

    /// A part of a Shapefile. The layer is read once SHP and DBF are there; a PRJ that comes later still sets its
    /// coordinate system. A `.cpg` that comes later is not needed: UTF-8 and Windows-1252 tell themselves apart.
    fn add_part(&mut self, path: &str, ext: &str, bytes: &[u8]) -> Result<(), Error> {
        let loose = self.loose.entry(path.to_string()).or_default();
        if loose.parts.contains_key(ext) {
            return Err(Error::new(Key::ShapefilePartTwice).in_file(&format!("{}.{ext}", file_name(path))));
        }
        self.size = self.size.saturating_add(bytes.len());
        let crs = || read::prj_crs(&String::from_utf8_lossy(bytes));
        if let Some(layer) = loose.layer.and_then(|i| self.layers.get_mut(i)) {
            if ext == "prj" {
                layer.crs = crs();
            }
            loose.parts.insert(ext.to_string(), Vec::new());
            return Ok(());
        }
        let kept = if ext == "shx" { Vec::new() } else { bytes.to_vec() };
        loose.parts.insert(ext.to_string(), kept);
        if !["shp", "dbf"].contains(&ext) || !["shp", "dbf"].iter().all(|p| loose.parts.contains_key(*p)) {
            return Ok(());
        }
        let mut take = |part: &str| loose.parts.get_mut(part).map(std::mem::take);
        let (shp, dbf) = (take("shp").unwrap_or_default(), take("dbf").unwrap_or_default());
        let encoding = take("cpg").and_then(|c| Encoding::from_cpg(&c)).unwrap_or(Encoding::Guess);
        match read::shapefile(file_name(path), &shp, &dbf, take("prj").as_deref(), encoding) {
            Ok(layer) => {
                loose.layer = Some(self.layers.len());
                self.layers.push(layer);
            }
            Err(e) => self.unreadable(path, e),
        }
        Ok(())
    }

    /// A CSV: the address list of 3.1.1 when it names an address, else a trajectory of a dBÜ delivery.
    fn add_csv(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        let table = csv::table(bytes).map_err(|e| e.in_file(file_name(name)))?;
        if !csv::is_address_list(&table) {
            self.delivery.add_trajectory(file_name(name), &table);
            return Ok(());
        }
        let list = csv::address_list(stem(name), table);
        for (flag, key) in [(list.swapped, Key::CoordinatesSwapped), (!list.utf8, Key::Encoding)] {
            if flag {
                let mut finding = Finding::new(Message::new(key));
                finding.layer = Some(list.layer.name.clone());
                self.note(finding);
            }
        }
        self.size = self.size.saturating_add(bytes.len());
        self.layers.push(list.layer);
        Ok(())
    }

    /// Reads a GeoJSON file and adds it as a layer.
    pub fn add_geojson(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        let layer = Layer::from_geojson(name, bytes).map_err(|e| e.in_file(file_name(name)))?;
        self.size = self.size.saturating_add(bytes.len());
        self.layers.push(layer);
        Ok(())
    }

    /// Adds a layer.
    pub fn push(&mut self, layer: Layer) {
        self.layers.push(layer);
    }

    /// The layer recognised as this kind in an edition; the first, if there are several.
    pub fn layer(&self, edition: Edition, kind: LayerKind) -> Option<&Layer> {
        self.layers.iter().find(|l| l.kind(edition) == Some(kind))
    }

    fn add_zip(&mut self, bytes: &[u8], budget: usize) -> Result<(), Error> {
        let entries = zip::entries(bytes)?;
        self.size = self.size.saturating_add(bytes.len());
        let mut budget = zip::Budget::new(budget);
        // Shapefile parts by folder and stem, the extension in lower case so `.SHP` is found as well as `.shp`; GeoJSON
        // files each on their own.
        let mut groups: BTreeMap<(&str, &str), BTreeMap<String, &zip::Entry>> = BTreeMap::new();
        let mut geojson = Vec::new();
        let mut others = Vec::new();
        for entry in &entries {
            if macos_metadata(&entry.name) {
                self.macos_files += 1;
                continue;
            }
            let file = file_name(&entry.name);
            let folder = &entry.name[..entry.name.len() - file.len()];
            let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
            let ext = ext.to_ascii_lowercase();
            match ext.as_str() {
                "geojson" | "json" => geojson.push((stem, entry)),
                "shp" | "shx" | "dbf" | "prj" | "cpg" => {
                    // A code page is used to read the table, but it is a fifth part, which 5.1 1.2 does not allow.
                    if ext == "cpg" {
                        self.extra_files.push(entry.name.clone());
                    }
                    groups.entry((folder, stem)).or_default().insert(ext, entry);
                }
                _ if delivery::Kind::of(file).is_some() || ext == "csv" => others.push(entry),
                _ => self.extra_files.push(entry.name.clone()),
            }
        }
        for entry in others {
            let Some(data) = self.unpack(bytes, entry, &mut budget) else { continue };
            let file = file_name(&entry.name);
            let size = data.len() as u64;
            if let Err(e) = self.add_head(file, &data, size) {
                self.unreadable(&entry.name, e);
            }
        }
        for (stem, json) in geojson {
            if budget.exhausted() {
                break;
            }
            let Some(data) = self.unpack(bytes, json, &mut budget) else { continue };
            match read::geojson::read(stem, &data) {
                Ok(layer) => self.layers.push(layer),
                Err(e) => self.unreadable(&json.name.clone(), e),
            }
        }
        for ((folder, stem), parts) in groups {
            if budget.exhausted() {
                break;
            }
            let encoding = parts
                .get("cpg")
                .and_then(|cpg| self.unpack(bytes, cpg, &mut budget))
                .and_then(|data| Encoding::from_cpg(&data))
                .unwrap_or(Encoding::Guess);
            let missing = missing_parts(|part| parts.contains_key(part));
            if !missing.is_empty() {
                let mut finding =
                    Finding::new(Message::new(Key::PartMissing).with("parts", Arg::Names(missing)));
                finding.layer = Some(format!("{folder}{stem}"));
                self.note(finding);
            }
            let (Some(shp), Some(dbf)) = (parts.get("shp"), parts.get("dbf")) else { continue };
            let Some(shp) = self.unpack(bytes, shp, &mut budget) else { continue };
            let Some(dbf) = self.unpack(bytes, dbf, &mut budget) else { continue };
            let prj = parts.get("prj").and_then(|p| self.unpack(bytes, p, &mut budget));
            match read::shapefile(stem, &shp, &dbf, prj.as_deref(), encoding) {
                Ok(layer) => self.layers.push(layer),
                Err(e) => self.unreadable(&format!("{folder}{stem}"), e),
            }
        }
        Ok(())
    }

    /// Unpacks an entry within the budget; what cannot be unpacked becomes a finding.
    fn unpack(&mut self, archive: &[u8], entry: &zip::Entry, budget: &mut zip::Budget) -> Option<Vec<u8>> {
        match entry.unpack(archive, budget) {
            Ok(data) => Some(data),
            Err(e) => {
                self.unreadable(&entry.name, e);
                None
            }
        }
    }

    fn note(&mut self, finding: Finding) {
        self.notes.push(finding);
    }

    /// A file of an archive that cannot be read: a finding about that file.
    fn unreadable(&mut self, file: &str, error: Error) {
        let mut finding = Finding::new(error.message);
        finding.layer = Some(error.file.unwrap_or_else(|| file.to_string()));
        self.note(finding);
    }
}

/// The parts of a Shapefile, as the extensions of their files.
const SHAPEFILE_PARTS: [&str; 5] = ["shp", "shx", "dbf", "prj", "cpg"];

/// Files GIS programs write beside a layer: metadata and styles (QGIS), indexes and metadata (ArcGIS, MapServer).
const SIDECARS: [&str; 14] =
    ["qmd", "qml", "qix", "sld", "sbn", "sbx", "fbn", "fbx", "ain", "aih", "atx", "ixs", "mxs", "xml"];

/// Whether an archive entry is what macOS adds when it packs: `__MACOSX/`, AppleDouble `._*` files, `.DS_Store`.
fn macos_metadata(path: &str) -> bool {
    let file = file_name(path);
    path.split(['/', '\\']).any(|part| part == "__MACOSX") || file.starts_with("._") || file == ".DS_Store"
}

pub(crate) fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn stem(name: &str) -> &str {
    let file = file_name(name);
    match file.rsplit_once('.') {
        Some((stem, ext))
            if ["geojson", "json", "csv"]
                .iter()
                .chain(&SHAPEFILE_PARTS)
                .any(|e| ext.eq_ignore_ascii_case(e)) =>
        {
            stem
        }
        _ => file,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stems() {
        assert_eq!(stem("a/b/4.9 Leerrohre.GeoJSON"), "4.9 Leerrohre");
        assert_eq!(stem("C:\\x\\Trassenbau.SHP"), "Trassenbau");
        assert_eq!(stem("Notizen.txt"), "Notizen.txt");
    }

    #[test]
    fn features_share_their_fields() {
        let fields: Arc<[String]> = vec!["a".to_string(), "b".to_string()].into();
        let mut f = Feature::new(fields.clone());
        f.set("b", Value::Integer(2));
        assert_eq!(f.get("b"), &Value::Integer(2));
        assert_eq!(f.get("c"), &Value::Null);
        f.set("c", Value::text("x"));
        assert_eq!(f.get("c"), &Value::text("x"));
        assert_eq!(fields.len(), 2);
    }
}
