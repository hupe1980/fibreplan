//! Reading the files. Everything takes bytes: no file system, no network.

pub(crate) mod cp1252;
mod cp437;
pub(crate) mod csv;
pub(crate) mod dbf;
pub(crate) mod exif;
pub(crate) mod geojson;
pub(crate) mod las;
pub(crate) mod obj;
pub(crate) mod shp;
pub(crate) mod zip;

use std::sync::Arc;

use crate::Error;
use crate::check::{Key, Message};
use crate::plan::{Crs, Feature, Format, Layer};

/// How the text of a DBF table is decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// No code page given: UTF-8 where the bytes are valid UTF-8, else Windows-1252.
    Guess,
    Utf8,
    Windows1252,
    Latin1,
}

impl Encoding {
    /// The code page a `.cpg` file names, if it is one of those GIS programs write.
    pub(crate) fn from_cpg(cpg: &[u8]) -> Option<Encoding> {
        let name: String = String::from_utf8_lossy(cpg)
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_uppercase();
        match name.as_str() {
            "UTF8" | "65001" => Some(Encoding::Utf8),
            "1252" | "CP1252" | "WINDOWS1252" | "ANSI1252" | "OEM1252" | "ANSI" => {
                Some(Encoding::Windows1252)
            }
            "88591" | "ISO88591" | "LATIN1" | "28591" => Some(Encoding::Latin1),
            _ => None,
        }
    }

    pub(crate) fn decode(self, raw: &[u8]) -> String {
        match self {
            Encoding::Guess => match core::str::from_utf8(raw) {
                Ok(s) => s.to_string(),
                Err(_) => cp1252::decode(raw),
            },
            Encoding::Utf8 => String::from_utf8_lossy(raw).into_owned(),
            Encoding::Windows1252 => cp1252::decode(raw),
            Encoding::Latin1 => raw.iter().map(|&c| char::from(c)).collect(),
        }
    }
}

pub(crate) fn shapefile(
    name: &str,
    shp: &[u8],
    dbf: &[u8],
    prj: Option<&[u8]>,
    encoding: Encoding,
) -> Result<Layer, Error> {
    let shapes = shp::read(shp)?;
    let table = dbf::read(dbf, encoding)?;
    if shapes.len() != table.records.len() {
        return Err(Error::from(
            Message::new(Key::ShpDbfCount).int("shapes", shapes.len()).int("records", table.records.len()),
        ));
    }
    let fields: Arc<[String]> = table.fields.into();
    let deleted = table
        .records
        .iter()
        .enumerate()
        .filter(|(_, r)| r.is_none())
        .enumerate()
        .map(|(before, (record, _))| record - before)
        .collect();
    let features = shapes
        .into_iter()
        .zip(table.records)
        .filter_map(|(geometry, record)| {
            record.map(|values| Feature::from_parts(fields.clone(), values, geometry))
        })
        .collect();
    let crs = match prj {
        Some(prj) => prj_crs(&String::from_utf8_lossy(prj)),
        None => Crs::Unstated,
    };
    Ok(Layer { deleted, ..Layer::new(name, Format::Shapefile, crs, fields, features) })
}

/// The coordinate system of a projection file (WKT).
pub(crate) fn prj_crs(wkt: &str) -> Crs {
    let wkt = wkt.trim_start_matches('\u{feff}').trim();
    if wkt.is_empty() {
        return Crs::Unstated;
    }
    let upper = wkt.to_uppercase();
    let geographic =
        upper.starts_with("GEOGCS") || upper.starts_with("GEOGCRS") || upper.starts_with("GEODCRS");
    if geographic && (upper.contains("ETRS") || upper.contains("EUROPEAN_TERRESTRIAL_REFERENCE_SYSTEM_1989"))
    {
        return Crs::Etrs89;
    }
    if geographic && (upper.contains("WGS_1984") || upper.contains("WGS 84") || upper.contains("WGS84")) {
        return Crs::Wgs84;
    }
    let name = wkt.split('"').nth(1).unwrap_or(wkt).to_string();
    Crs::Other(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_order_mark_is_ignored() {
        assert_eq!(prj_crs("\u{feff}GEOGCS[\"GCS_ETRS_1989\"]"), Crs::Etrs89);
        let json = b"\xEF\xBB\xBF{\"type\":\"FeatureCollection\",\"features\":[]}";
        assert!(geojson::read("a", json).is_ok());
    }

    #[test]
    fn projections() {
        let etrs = r#"GEOGCS["GCS_ETRS_1989",DATUM["D_ETRS_1989",SPHEROID["GRS_1980",6378137.0,298.257222101]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;
        assert_eq!(prj_crs(etrs), Crs::Etrs89);
        let utm = r#"PROJCS["ETRS_1989_UTM_Zone_32N",GEOGCS["GCS_ETRS_1989"]]"#;
        assert_eq!(prj_crs(utm), Crs::Other("ETRS_1989_UTM_Zone_32N".into()));
        let wgs = r#"GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984"]]"#;
        assert_eq!(prj_crs(wgs), Crs::Wgs84);
        assert_eq!(prj_crs(" "), Crs::Unstated);
    }

    #[test]
    fn code_pages() {
        assert_eq!(Encoding::from_cpg(b"UTF-8\r\n"), Some(Encoding::Utf8));
        assert_eq!(Encoding::from_cpg(b"1252"), Some(Encoding::Windows1252));
        assert_eq!(Encoding::from_cpg(b"OEM 1252"), Some(Encoding::Windows1252), "as OpenJUMP writes it");
        assert_eq!(Encoding::from_cpg(b"ISO-8859-1"), Some(Encoding::Latin1));
        assert_eq!(Encoding::from_cpg(b"Big5"), None);
        assert_eq!(Encoding::Latin1.decode(b"\x80"), "\u{80}");
        assert_eq!(Encoding::Guess.decode(b"\x80"), "€");
        assert_eq!(Encoding::Guess.decode("€".as_bytes()), "€");
    }
}
