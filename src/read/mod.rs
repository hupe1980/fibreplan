//! Reading the files. Everything takes bytes: no file system, no network.

pub(crate) mod dbf;
pub(crate) mod geojson;
pub(crate) mod shp;
pub(crate) mod zip;

use crate::Error;
use crate::plan::{Crs, Feature, Layer};

pub(crate) fn shapefile(name: &str, shp: &[u8], dbf: &[u8], prj: Option<&[u8]>) -> Result<Layer, Error> {
    let shapes = shp::read(shp)?;
    let table = dbf::read(dbf)?;
    if shapes.len() != table.records.len() {
        return Err(Error::Format(format!(
            "SHP mit {} Objekten, DBF mit {} Datensätzen",
            shapes.len(),
            table.records.len()
        )));
    }
    let features = shapes
        .into_iter()
        .zip(table.records)
        .filter_map(|(geometry, record)| record.map(|attributes| Feature { attributes, geometry }))
        .collect();
    let crs = match prj {
        Some(prj) => prj_crs(&String::from_utf8_lossy(prj)),
        None => Crs::Unknown,
    };
    Ok(Layer::new(name, crs, table.fields, features))
}

/// The coordinate system of a projection file (WKT).
pub(crate) fn prj_crs(wkt: &str) -> Crs {
    let wkt = wkt.trim();
    if wkt.is_empty() {
        return Crs::Unknown;
    }
    let upper = wkt.to_uppercase();
    let geographic =
        upper.starts_with("GEOGCS") || upper.starts_with("GEOGCRS") || upper.starts_with("GEODCRS");
    let etrs = upper.contains("ETRS") || upper.contains("EUROPEAN_TERRESTRIAL_REFERENCE_SYSTEM_1989");
    if geographic && etrs {
        return Crs::Etrs89;
    }
    let name = wkt.split('"').nth(1).unwrap_or(wkt).to_string();
    Crs::Other(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projections() {
        let etrs = r#"GEOGCS["GCS_ETRS_1989",DATUM["D_ETRS_1989",SPHEROID["GRS_1980",6378137.0,298.257222101]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;
        assert_eq!(prj_crs(etrs), Crs::Etrs89);
        let utm = r#"PROJCS["ETRS_1989_UTM_Zone_32N",GEOGCS["GCS_ETRS_1989"]]"#;
        assert_eq!(prj_crs(utm), Crs::Other("ETRS_1989_UTM_Zone_32N".into()));
        let wgs = r#"GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984"]]"#;
        assert_eq!(prj_crs(wgs), Crs::Other("GCS_WGS_1984".into()));
        assert_eq!(prj_crs(" "), Crs::Unknown);
    }
}
