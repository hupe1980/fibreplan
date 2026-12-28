//! GeoJSON files (RFC 7946, with the older `crs` member).
//!
//! The file is streamed: properties go straight into the layer's shared field list, so a feature costs its values and
//! its geometry, never a copy of the document. Visitors are written by hand; there is no derive.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use crate::Error;
use crate::check::{Arg, Key as Text, Message, json_terms as terms};
use crate::plan::{Coord, Crs, Feature, Format, Geometry, Layer, Value};

pub(crate) fn read(name: &str, bytes: &[u8]) -> Result<Layer, Error> {
    // Windows tools write a byte order mark; RFC 8259 lets a reader ignore it.
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let mut builder = Builder::default();
    let mut de = serde_json::Deserializer::from_slice(bytes);
    let parsed = Collection(&mut builder).deserialize(&mut de).and_then(|()| de.end());
    if let Err(e) = parsed {
        if line_by_line(bytes) {
            return Err(Error::new(Text::GeoJsonLines));
        }
        let at = |m: Message| Error::from(m.int("line", e.line()).int("column", e.column()));
        return Err(at(builder.problem.take().unwrap_or_else(|| problem(&e))));
    }
    match builder.kind.as_deref() {
        Some("FeatureCollection") => {}
        Some("Feature") => return Err(Error::new(Text::GeoJsonFeature)),
        _ => return Err(Error::new(Text::GeoJsonNoCollection)),
    }
    let fields: Arc<[String]> = builder.fields.into();
    let features = builder
        .features
        .into_iter()
        .map(|(mut values, geometry)| {
            values.resize(fields.len(), Value::Null);
            Feature::from_parts(fields.clone(), values, geometry)
        })
        .collect();
    Ok(Layer::new(name, Format::GeoJson, builder.crs.unwrap_or(Crs::Unstated), fields, features))
}

/// What a JSON error says, without its position. serde's type errors name what our visitors expect (their German
/// `expecting` text, mapped back to a term) and what was found; its other messages are passed on as they are.
fn problem(e: &serde_json::Error) -> Message {
    use serde_json::error::Category;
    match e.classify() {
        Category::Eof => Message::new(Text::JsonEnd),
        Category::Syntax | Category::Io => Message::new(Text::JsonSyntax),
        Category::Data => {
            let text = e.to_string();
            let message = text.rsplit_once(" at line ").map_or(text.as_str(), |(m, _)| m);
            let typed = message
                .strip_prefix("invalid type: ")
                .and_then(|m| m.split_once(", expected "))
                .and_then(|(found, expected)| {
                    let expected = terms::EXPECTED.into_iter().find(|t| t.de == expected)?;
                    let (kind, value) = found.split_once(' ').unwrap_or((found, ""));
                    let (_, kind) = terms::FOUND.into_iter().find(|(name, _)| *name == kind)?;
                    let m = if value.is_empty() {
                        Message::new(Text::JsonType)
                    } else {
                        Message::new(Text::JsonTypeValue).text_value("value", value)
                    };
                    Some(m.with("expected", Arg::Term(expected)).with("found", Arg::Term(kind)))
                });
            typed.unwrap_or_else(|| Message::new(Text::Json).text_value("detail", message))
        }
    }
}

/// The coordinate system a `crs` name stands for: `EPSG:4258`, a URN, or the URL of the OGC register.
fn crs(name: &str) -> Crs {
    let upper = name.trim().to_ascii_uppercase();
    let code = upper.rsplit([':', '/', '#']).next().unwrap_or("");
    match code {
        "4258" => Crs::Etrs89,
        "4326" | "CRS84" => Crs::Wgs84,
        _ => Crs::Other(name.to_string()),
    }
}

/// Whether the bytes are GeoJSON with one object per line (GeoJSONSeq or newline-delimited) rather than one
/// FeatureCollection.
fn line_by_line(bytes: &[u8]) -> bool {
    let mut lines = bytes
        .split(|&b| b == b'\n')
        .map(|l| {
            let l = l.trim_ascii();
            l.strip_prefix(b"\x1e").unwrap_or(l).trim_ascii()
        })
        .filter(|l| !l.is_empty());
    let (Some(first), Some(_)) = (lines.next(), lines.next()) else { return false };
    let Ok(serde_json::Value::Object(object)) = serde_json::from_slice::<serde_json::Value>(first) else {
        return false;
    };
    matches!(object.get("type").and_then(|t| t.as_str()), Some("Feature" | "FeatureCollection"))
}

#[derive(Default)]
struct Builder {
    kind: Option<String>,
    crs: Option<Crs>,
    fields: Vec<String>,
    index: HashMap<String, usize>,
    features: Vec<(Vec<Value>, Option<Geometry>)>,
    /// What was wrong with a feature, kept here because serde's error can carry only text.
    problem: Option<Message>,
}

impl Builder {
    fn column(&mut self, key: &str) -> usize {
        if let Some(&i) = self.index.get(key) {
            return i;
        }
        let lower = key.to_lowercase();
        if let Some(&i) = self.index.get(&lower) {
            return i;
        }
        let i = self.fields.len();
        self.fields.push(lower.clone());
        self.index.insert(lower, i);
        i
    }
}

/// The whole file: a map with `type`, `crs` and `features`.
struct Collection<'a>(&'a mut Builder);

impl<'de> DeserializeSeed<'de> for Collection<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Collection<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::GEOJSON_OBJECT.de)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "type" => self.0.kind = Some(map.next_value()?),
                "crs" => {
                    let crs: serde_json::Value = map.next_value()?;
                    self.0.crs = crs.pointer("/properties/name").and_then(|n| n.as_str()).map(self::crs);
                }
                "features" => map.next_value_seed(Features(self.0))?,
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(())
    }
}

struct Features<'a>(&'a mut Builder);

impl<'de> DeserializeSeed<'de> for Features<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for Features<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::FEATURES.de)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while seq.next_element_seed(OneFeature(self.0))?.is_some() {}
        Ok(())
    }
}

struct OneFeature<'a>(&'a mut Builder);

impl<'de> DeserializeSeed<'de> for OneFeature<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for OneFeature<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::FEATURE.de)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        let number = self.0.features.len() + 1;
        let mut values = Vec::new();
        let mut geometry = None;
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "properties" => map.next_value_seed(Properties { builder: self.0, values: &mut values })?,
                "geometry" => {
                    geometry = map
                        .next_value::<Option<RawGeometry>>()?
                        .map(RawGeometry::build)
                        .transpose()
                        .map_err(|m| {
                        self.0.problem = Some(m.int("object", number));
                        de::Error::custom("geometry")
                    })?;
                }
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        self.0.features.push((values, geometry));
        Ok(())
    }
}

struct Properties<'a> {
    builder: &'a mut Builder,
    values: &'a mut Vec<Value>,
}

impl<'de> DeserializeSeed<'de> for Properties<'_> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_option(self)
    }
}

impl<'de> Visitor<'de> for Properties<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::PROPERTIES.de)
    }
    fn visit_none<E: de::Error>(self) -> Result<(), E> {
        Ok(())
    }
    fn visit_unit<E: de::Error>(self) -> Result<(), E> {
        Ok(())
    }
    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_map(self)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(i) = map.next_key_seed(Key(self.builder))? {
            let value = map.next_value::<Property>()?.0;
            if self.values.len() <= i {
                self.values.resize(i + 1, Value::Null);
            }
            self.values[i] = value;
        }
        Ok(())
    }
}

/// A property name, resolved to its column without allocating when it is known.
struct Key<'a>(&'a mut Builder);

impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = usize;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<usize, D::Error> {
        d.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for Key<'_> {
    type Value = usize;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::FIELD_NAME.de)
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<usize, E> {
        Ok(self.0.column(v))
    }
}

/// A property value.
struct Property(Value);

impl<'de> de::Deserialize<'de> for Property {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Property, D::Error> {
        d.deserialize_any(PropertyVisitor)
    }
}

struct PropertyVisitor;

impl<'de> Visitor<'de> for PropertyVisitor {
    type Value = Property;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::VALUE.de)
    }
    fn visit_unit<E: de::Error>(self) -> Result<Property, E> {
        Ok(Property(Value::Null))
    }
    fn visit_none<E: de::Error>(self) -> Result<Property, E> {
        Ok(Property(Value::Null))
    }
    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Property, D::Error> {
        d.deserialize_any(self)
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Property, E> {
        Ok(Property(Value::Bool(v)))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Property, E> {
        Ok(Property(Value::Integer(v)))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Property, E> {
        Ok(Property(i64::try_from(v).map_or(Value::Float(v as f64), Value::Integer)))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Property, E> {
        Ok(Property(Value::Float(v)))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Property, E> {
        Ok(Property(Value::text(v)))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Property, E> {
        Ok(Property(Value::text(v)))
    }
    // An object or a list where a value belongs: kept as its JSON text, so a message can show it.
    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Property, A::Error> {
        let json: serde_json::Value =
            de::Deserialize::deserialize(de::value::SeqAccessDeserializer::new(seq))?;
        Ok(Property(Value::text(json.to_string())))
    }
    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Property, A::Error> {
        let json: serde_json::Value =
            de::Deserialize::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(Property(Value::text(json.to_string())))
    }
}

/// A geometry before its type is known: `type` may come after `coordinates`.
struct RawGeometry {
    kind: Option<String>,
    coordinates: Option<Nested>,
}

impl<'de> de::Deserialize<'de> for RawGeometry {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<RawGeometry, D::Error> {
        d.deserialize_map(RawGeometryVisitor)
    }
}

struct RawGeometryVisitor;

impl<'de> Visitor<'de> for RawGeometryVisitor {
    type Value = RawGeometry;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::GEOMETRY.de)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<RawGeometry, A::Error> {
        let mut geometry = RawGeometry { kind: None, coordinates: None };
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "type" => geometry.kind = Some(map.next_value()?),
                "coordinates" => geometry.coordinates = Some(map.next_value()?),
                _ => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(geometry)
    }
}

/// Coordinates: numbers in lists of any depth.
enum Nested {
    Number(f64),
    List(Vec<Nested>),
}

impl<'de> de::Deserialize<'de> for Nested {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Nested, D::Error> {
        d.deserialize_any(NestedVisitor)
    }
}

struct NestedVisitor;

impl<'de> Visitor<'de> for NestedVisitor {
    type Value = Nested;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(terms::COORDINATES.de)
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Nested, E> {
        Ok(Nested::Number(v as f64))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Nested, E> {
        Ok(Nested::Number(v as f64))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Nested, E> {
        Ok(Nested::Number(v))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Nested, A::Error> {
        let mut list = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(64));
        while let Some(item) = seq.next_element()? {
            list.push(item);
        }
        Ok(Nested::List(list))
    }
}

impl RawGeometry {
    fn build(self) -> Result<Geometry, Message> {
        let c = self.coordinates.unwrap_or(Nested::List(Vec::new()));
        Ok(match self.kind.as_deref().unwrap_or("") {
            "Point" => Geometry::Points(vec![position(&c)?]),
            "MultiPoint" => Geometry::Points(positions(&c)?),
            "LineString" => Geometry::Lines(vec![positions(&c)?]),
            "MultiLineString" => Geometry::Lines(list(&c)?.iter().map(positions).collect::<Result<_, _>>()?),
            "Polygon" => Geometry::Polygons(list(&c)?.iter().map(positions).collect::<Result<_, _>>()?),
            "MultiPolygon" => {
                let mut rings = Vec::new();
                for polygon in list(&c)? {
                    for ring in list(polygon)? {
                        rings.push(positions(ring)?);
                    }
                }
                Geometry::Polygons(rings)
            }
            other => return Err(Message::new(Text::GeometryType).text_value("type", other)),
        })
    }
}

fn list(n: &Nested) -> Result<&[Nested], Message> {
    match n {
        Nested::List(items) => Ok(items),
        Nested::Number(_) => Err(Message::new(Text::CoordinatesNotList)),
    }
}

fn position(n: &Nested) -> Result<Coord, Message> {
    match list(n)? {
        [Nested::Number(x), Nested::Number(y), ..] => Ok(Coord { x: *x, y: *y }),
        [_, _, ..] => Err(Message::new(Text::CoordinateNotNumber)),
        _ => Err(Message::new(Text::PositionTooShort)),
    }
}

fn positions(n: &Nested) -> Result<Vec<Coord>, Message> {
    list(n)?.iter().map(position).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_properties_into_one_schema() {
        let json = br#"{"features":[
            {"type":"Feature","geometry":{"coordinates":[9.5,51.0],"type":"Point"},"properties":{"B_N_ID":"BN-1","art":16}},
            {"type":"Feature","geometry":null,"properties":{"art":12,"plz":"01234","x":{"a":1}}}
        ],"type":"FeatureCollection"}"#;
        let layer = read("t", json).unwrap();
        assert_eq!(&*layer.fields, ["b_n_id", "art", "plz", "x"]);
        assert_eq!(layer.crs, Crs::Unstated);
        assert_eq!(layer.features[0].get("b_n_id"), &Value::text("BN-1"));
        assert_eq!(layer.features[0].get("plz"), &Value::Null);
        assert_eq!(layer.features[1].get("x"), &Value::text(r#"{"a":1}"#));
        assert_eq!(layer.features[0].geometry, Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }])));
    }

    #[test]
    fn coordinate_systems() {
        assert_eq!(crs("urn:ogc:def:crs:EPSG::4258"), Crs::Etrs89);
        assert_eq!(crs("EPSG:4326"), Crs::Wgs84);
        assert_eq!(crs("urn:ogc:def:crs:OGC:1.3:CRS84"), Crs::Wgs84);
        assert_eq!(crs("http://www.opengis.net/def/crs/EPSG/0/4258"), Crs::Etrs89);
        assert_eq!(crs("http://www.opengis.net/def/crs/OGC/1.3/CRS84"), Crs::Wgs84);
        assert_eq!(crs("http://www.opengis.net/gml/srs/epsg.xml#4326"), Crs::Wgs84);
        assert_ne!(crs("http://www.opengis.net/def/crs/EPSG/0/25832"), Crs::Wgs84);
        assert_eq!(crs("EPSG:25832"), Crs::Other("EPSG:25832".into()));
    }

    #[test]
    fn line_by_line_is_named() {
        let seq = b"{\"type\":\"Feature\",\"properties\":{},\"geometry\":null}\n{\"type\":\"Feature\"}\n";
        assert!(read("t", seq).unwrap_err().to_string().contains("zeilenweise"));
        assert!(read("t", b"\x1e{\"type\":\"Feature\"}\n\x1e{\"type\":\"Feature\"}\n").is_err());
        assert!(!read("t", b"{\"type\":\"Feature\"}").unwrap_err().to_string().contains("zeilenweise"));
    }
}
