//! The header of a LAS or LAZ point cloud (ASPRS LAS 1.0–1.4), without its points.
//!
//! LAZ keeps LAS's header and variable length records uncompressed and marks the point format with bit 7, so both
//! read alike. What 6.0 2.4.2 asks of a point cloud, apart from its density, is there: the point format (GPS time,
//! RGB), the extent, the coordinate systems (GeoTIFF keys or OGC WKT) and extra dimensions such as a confidence value.

use crate::Error;
use crate::check::Key;

/// What a point cloud's header says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Header {
    /// The point data format, 0–10, without LAZ's compression bits.
    pub(crate) format: u8,
    /// The extent east–west and south–north, in the units of the file; `None` when the header holds no sane extent.
    pub(crate) extent: Option<(f64, f64)>,
    pub(crate) horizontal: Horizontal,
    pub(crate) vertical: Vertical,
    /// Whether an extra dimension is named like a confidence value.
    pub(crate) confidence: bool,
}

/// The horizontal coordinate system.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Horizontal {
    /// ETRS89 / UTM zone 32N or 33N (EPSG:25832, 25833).
    Utm,
    /// Another system, by its EPSG code or WKT name.
    Other(String),
    /// None is stated in the records read.
    Unstated,
    /// The records that would state it lie beyond the bytes read.
    NotRead,
}

/// The height system.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Vertical {
    /// DHHN2016 (EPSG:7837).
    Dhhn2016,
    Other(String),
    Unstated,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn f64_at(b: &[u8], at: usize) -> Option<f64> {
    Some(f64::from_le_bytes(b.get(at..at.checked_add(8)?)?.try_into().ok()?))
}

/// The GeoTIFF codes: ETRS89 / UTM 32N and 33N, DHHN2016 height.
const UTM: [u32; 2] = [25832, 25833];
const DHHN2016: u32 = 7837;

/// Reads the header from the first bytes of a point cloud.
pub(crate) fn read(head: &[u8]) -> Result<Header, Error> {
    // The public header block of LAS 1.0 is 227 bytes; 1.3 and 1.4 add to it.
    if !head.starts_with(b"LASF") || head.len() < 227 {
        return Err(Error::new(Key::NotLas));
    }
    let header_size = usize::from(u16_at(head, 94).unwrap_or(0));
    let records = u32_at(head, 100).unwrap_or(0);
    let format = head[104] & 0x3F;
    let extent = match (f64_at(head, 179), f64_at(head, 187), f64_at(head, 195), f64_at(head, 203)) {
        (Some(max_x), Some(min_x), Some(max_y), Some(min_y)) => {
            let (dx, dy) = (max_x - min_x, max_y - min_y);
            (dx.is_finite() && dy.is_finite() && dx >= 0.0 && dy >= 0.0).then_some((dx, dy))
        }
        _ => None,
    };
    let (minor, evlrs) = (head[25], u32_at(head, 243).unwrap_or(0));
    let mut header = Header {
        format,
        extent,
        horizontal: Horizontal::Unstated,
        vertical: Vertical::Unstated,
        confidence: false,
    };
    let mut at = header_size.max(227);
    let mut complete = true;
    // Each record takes at least its 54-byte header: the loop ends with the bytes, whatever the count claims.
    for _ in 0..records {
        let (Some(id), Some(len)) = (u16_at(head, at + 18), u16_at(head, at + 20)) else {
            complete = false;
            break;
        };
        let user = &head[at + 2..at + 18];
        let start = at + 54;
        let Some(data) = head.get(start..start + usize::from(len)) else {
            complete = false;
            break;
        };
        if user.starts_with(b"LASF_Projection") {
            match id {
                34735 => geo_keys(data, &mut header),
                2112 => wkt(&String::from_utf8_lossy(data), &mut header),
                _ => {}
            }
        } else if user.starts_with(b"LASF_Spec") && id == 4 {
            header.confidence |= data.as_chunks::<192>().0.iter().any(|d| {
                let name = String::from_utf8_lossy(&d[4..36]).to_lowercase();
                name.contains("confidence") || name.contains("konfidenz")
            });
        }
        at = start + usize::from(len);
    }
    // LAS 1.4 may put the WKT into an extended record at the end of the file.
    if header.horizontal == Horizontal::Unstated && (!complete || (minor >= 4 && evlrs > 0)) {
        header.horizontal = Horizontal::NotRead;
    }
    Ok(header)
}

/// The GeoKeyDirectory: ProjectedCSTypeGeoKey (3072), GeographicTypeGeoKey (2048), VerticalCSTypeGeoKey (4096).
fn geo_keys(data: &[u8], header: &mut Header) {
    let keys = usize::from(u16_at(data, 6).unwrap_or(0));
    for k in 0..keys {
        let at = 8 + 8 * k;
        let (Some(id), Some(location), Some(value)) =
            (u16_at(data, at), u16_at(data, at + 2), u16_at(data, at + 6))
        else {
            return;
        };
        if location != 0 {
            continue;
        }
        let code = u32::from(value);
        match id {
            3072 => {
                header.horizontal = if UTM.contains(&code) {
                    Horizontal::Utm
                } else {
                    Horizontal::Other(format!("EPSG:{code}"))
                }
            }
            2048 if header.horizontal == Horizontal::Unstated => {
                header.horizontal = Horizontal::Other(format!("EPSG:{code}"))
            }
            4096 => {
                header.vertical = if code == DHHN2016 {
                    Vertical::Dhhn2016
                } else {
                    Vertical::Other(format!("EPSG:{code}"))
                }
            }
            _ => {}
        }
    }
}

/// An OGC WKT coordinate system: horizontal by an EPSG id of 25832/25833 or the UTM zone in ETRS89, vertical by
/// DHHN2016 or a named vertical system.
fn wkt(text: &str, header: &mut Header) {
    let text = text.trim_end_matches('\0');
    let upper = text.to_uppercase();
    let utm = UTM
        .iter()
        .any(|c| upper.contains(&format!("\"EPSG\",{c}]")) || upper.contains(&format!("\"EPSG\",\"{c}\"]")))
        || (upper.contains("ETRS") && (upper.contains("UTM ZONE 32N") || upper.contains("UTM ZONE 33N")));
    header.horizontal = if utm {
        Horizontal::Utm
    } else {
        Horizontal::Other(text.split('"').nth(1).unwrap_or("WKT").to_string())
    };
    if upper.contains("DHHN2016") {
        header.vertical = Vertical::Dhhn2016;
    } else if let Some(i) = upper.find("VERT_CS[").or_else(|| upper.find("VERTCRS[")) {
        header.vertical = Vertical::Other(text[i..].split('"').nth(1).unwrap_or("VERT_CS").to_string());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A LAS 1.4 header with point format `format` (bit 7 for LAZ), an extent, GeoTIFF keys and an extra dimension.
    pub(crate) fn header(
        format: u8,
        extent: (f64, f64),
        keys: &[(u16, u16)],
        extra: Option<&str>,
    ) -> Vec<u8> {
        let mut vlrs = Vec::new();
        let mut record = |user: &str, id: u16, data: &[u8]| {
            let mut h = vec![0u8; 54];
            h[2..2 + user.len()].copy_from_slice(user.as_bytes());
            h[18..20].copy_from_slice(&id.to_le_bytes());
            h[20..22].copy_from_slice(&(data.len() as u16).to_le_bytes());
            vlrs.extend_from_slice(&h);
            vlrs.extend_from_slice(data);
        };
        let mut count = 0u32;
        if !keys.is_empty() {
            let mut d: Vec<u16> = vec![1, 1, 0, keys.len() as u16];
            for &(k, v) in keys {
                d.extend_from_slice(&[k, 0, 1, v]);
            }
            record("LASF_Projection", 34735, &d.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
            count += 1;
        }
        if let Some(name) = extra {
            let mut d = vec![0u8; 192];
            d[4..4 + name.len()].copy_from_slice(name.as_bytes());
            record("LASF_Spec", 4, &d);
            count += 1;
        }
        let mut h = vec![0u8; 375];
        h[..4].copy_from_slice(b"LASF");
        h[24] = 1;
        h[25] = 4;
        h[94..96].copy_from_slice(&375u16.to_le_bytes());
        h[96..100].copy_from_slice(&(375 + vlrs.len() as u32).to_le_bytes());
        h[100..104].copy_from_slice(&count.to_le_bytes());
        h[104] = format;
        for (at, v) in [(179, extent.0), (187, 0.0), (195, extent.1), (203, 0.0)] {
            h[at..at + 8].copy_from_slice(&(500_000.0 + v).to_le_bytes());
        }
        h[187..195].copy_from_slice(&500_000f64.to_le_bytes());
        h[203..211].copy_from_slice(&500_000f64.to_le_bytes());
        h.extend_from_slice(&vlrs);
        h
    }

    #[test]
    fn a_laz_header_with_keys_and_confidence() {
        let h =
            read(&header(0x80 | 7, (40.0, 3.0), &[(3072, 25832), (4096, 7837)], Some("Confidence"))).unwrap();
        assert_eq!(h.format, 7);
        assert_eq!(h.extent, Some((40.0, 3.0)));
        assert_eq!((h.horizontal, h.vertical, h.confidence), (Horizontal::Utm, Vertical::Dhhn2016, true));
    }

    #[test]
    fn other_systems_and_none() {
        let h = read(&header(1, (1.0, 1.0), &[(3072, 4647), (4096, 5783)], None)).unwrap();
        assert_eq!(h.horizontal, Horizontal::Other("EPSG:4647".into()));
        assert_eq!(h.vertical, Vertical::Other("EPSG:5783".into()));
        let h = read(&header(0, (1.0, 1.0), &[], None)).unwrap();
        assert_eq!((h.horizontal, h.vertical), (Horizontal::Unstated, Vertical::Unstated));
    }

    #[test]
    fn wkt_names_the_system() {
        let mut h = Header {
            format: 7,
            extent: None,
            horizontal: Horizontal::Unstated,
            vertical: Vertical::Unstated,
            confidence: false,
        };
        wkt(
            r#"COMPD_CS["x",PROJCS["ETRS89 / UTM zone 32N",AUTHORITY["EPSG","25832"]],VERT_CS["DHHN2016 height"]]"#,
            &mut h,
        );
        assert_eq!((h.horizontal.clone(), h.vertical.clone()), (Horizontal::Utm, Vertical::Dhhn2016));
        wkt(r#"PROJCS["DHDN / 3-degree Gauss-Kruger zone 3"],VERT_CS["DHHN92 height"]"#, &mut h);
        assert_eq!(h.horizontal, Horizontal::Other("DHDN / 3-degree Gauss-Kruger zone 3".into()));
        assert_eq!(h.vertical, Vertical::Other("DHHN92 height".into()));
    }

    #[test]
    fn damaged_headers() {
        assert_eq!(read(b"LASF").unwrap_err().message.key(), Key::NotLas);
        assert!(read(&[0; 400]).is_err());
        // A record count far beyond the bytes: the records read so far, then the system is "not read".
        let mut h = header(7, (5.0, 5.0), &[], None);
        h[100..104].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(read(&h).unwrap().horizontal, Horizontal::NotRead);
        // Garbage everywhere after the signature never panics.
        for len in 227..420 {
            let mut b = vec![0xFFu8; len];
            b[..4].copy_from_slice(b"LASF");
            let _ = read(&b);
        }
    }
}
