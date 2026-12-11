//! GeoJSON files (RFC 7946, with the older `crs` member).

use serde_json::Value as Json;

use crate::Error;
use crate::plan::{Coord, Crs, Feature, Geometry, Layer, Value};

pub(crate) fn read(name: &str, bytes: &[u8]) -> Result<Layer, Error> {
    let json: Json =
        serde_json::from_slice(bytes).map_err(|e| Error::Format(format!("kein gültiges JSON: {e}")))?;
    if json.get("type").and_then(Json::as_str) != Some("FeatureCollection") {
        return Err(Error::Format("keine FeatureCollection".into()));
    }
    let crs = match json.pointer("/crs/properties/name").and_then(Json::as_str) {
        None => Crs::Unknown,
        Some(name) if name.ends_with(":4258") || name.ends_with("::4258") => Crs::Etrs89,
        Some(name) => Crs::Other(name.to_string()),
    };
    let mut fields: Vec<String> = Vec::new();
    let mut features = Vec::new();
    for (i, f) in json.get("features").and_then(Json::as_array).into_iter().flatten().enumerate() {
        let mut feature = Feature::default();
        if let Some(properties) = f.get("properties").and_then(Json::as_object) {
            for (key, value) in properties {
                let key = key.to_lowercase();
                if !fields.contains(&key) {
                    fields.push(key.clone());
                }
                feature.attributes.insert(key, convert(value));
            }
        }
        feature.geometry = match f.get("geometry") {
            None | Some(Json::Null) => None,
            Some(g) => Some(geometry(g).map_err(|e| Error::Format(format!("Objekt {}: {e}", i + 1)))?),
        };
        features.push(feature);
    }
    Ok(Layer::new(name, crs, fields, features))
}

fn convert(value: &Json) -> Value {
    match value {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Integer(i64::from(*b)),
        Json::Number(n) => match n.as_i64() {
            Some(i) => Value::Integer(i),
            None => Value::Float(n.as_f64().unwrap_or(f64::NAN)),
        },
        Json::String(s) => Value::Text(s.clone()),
        other => Value::Text(other.to_string()),
    }
}

fn position(p: &Json) -> Result<Coord, String> {
    match p.as_array().map(Vec::as_slice) {
        Some([x, y, ..]) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => Ok(Coord { x, y }),
            _ => Err("Koordinate ist keine Zahl".into()),
        },
        _ => Err("Position mit weniger als zwei Koordinaten".into()),
    }
}

fn list(v: &Json) -> Result<&[Json], String> {
    v.as_array().map(Vec::as_slice).ok_or_else(|| "coordinates ist keine Liste".to_string())
}

fn positions(v: &Json) -> Result<Vec<Coord>, String> {
    list(v)?.iter().map(position).collect()
}

fn geometry(g: &Json) -> Result<Geometry, String> {
    let kind = g.get("type").and_then(Json::as_str).unwrap_or("");
    let c = g.get("coordinates").unwrap_or(&Json::Null);
    Ok(match kind {
        "Point" => Geometry::Points(vec![position(c)?]),
        "MultiPoint" => Geometry::Points(positions(c)?),
        "LineString" => Geometry::Lines(vec![positions(c)?]),
        "MultiLineString" => Geometry::Lines(list(c)?.iter().map(positions).collect::<Result<_, _>>()?),
        "Polygon" => Geometry::Polygons(list(c)?.iter().map(positions).collect::<Result<_, _>>()?),
        "MultiPolygon" => {
            let mut rings = Vec::new();
            for polygon in list(c)? {
                for ring in list(polygon)? {
                    rings.push(positions(ring)?);
                }
            }
            Geometry::Polygons(rings)
        }
        other => return Err(format!("Geometrietyp {other:?} wird nicht unterstützt")),
    })
}
