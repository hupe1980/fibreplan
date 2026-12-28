//! Builders for files the tests craft byte by byte: stored ZIP archives, DBF tables and point Shapefiles.

#![allow(dead_code)]

/// CRC-32, a bit at a time: written apart from the library's, so one checks the other.
pub fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |crc, &b| {
        (0..8).fold(crc ^ u32::from(b), |c, _| if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 })
    })
}

/// A ZIP archive of stored entries.
pub fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    zip_with(
        entries
            .iter()
            .map(|&(name, data)| (name, data, 0u16, data.len() as u32))
            .collect::<Vec<_>>()
            .as_slice(),
    )
}

/// A ZIP archive with the method and the unpacked size given for each entry. The checksum is that of the content.
pub fn zip_with(entries: &[(&str, &[u8], u16, u32)]) -> Vec<u8> {
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for &(name, data, method, size) in entries {
        let local = out.len() as u32;
        let unpacked = (method == 8).then(|| miniz_oxide::inflate::decompress_to_vec(data).ok()).flatten();
        let crc = crc32(unpacked.as_deref().unwrap_or(data)).to_le_bytes();
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&[20, 0, 0, 0]);
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&crc);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        directory.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        directory.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
        directory.extend_from_slice(&method.to_le_bytes());
        directory.extend_from_slice(&[0; 4]);
        directory.extend_from_slice(&crc);
        directory.extend_from_slice(&(data.len() as u32).to_le_bytes());
        directory.extend_from_slice(&size.to_le_bytes());
        directory.extend_from_slice(&(name.len() as u16).to_le_bytes());
        directory.extend_from_slice(&[0; 12]);
        directory.extend_from_slice(&local.to_le_bytes());
        directory.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend_from_slice(&directory);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(directory.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    out
}

/// A dBASE III table of character fields; `count` may claim more records than there are.
pub fn dbf(fields: &[(&str, u8)], rows: &[&[&[u8]]], count: u32) -> Vec<u8> {
    let header_len = 32 + 32 * fields.len() + 1;
    let record_len = 1 + fields.iter().map(|f| usize::from(f.1)).sum::<usize>();
    let mut out = vec![3, 126, 12, 11];
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(header_len as u16).to_le_bytes());
    out.extend_from_slice(&(record_len as u16).to_le_bytes());
    out.extend_from_slice(&[0; 20]);
    for &(name, len) in fields {
        let mut d = [0u8; 32];
        d[..name.len()].copy_from_slice(name.as_bytes());
        d[11] = b'C';
        d[16] = len;
        out.extend_from_slice(&d);
    }
    out.push(0x0d);
    for row in rows {
        out.push(b' ');
        for (&(_, len), value) in fields.iter().zip(row.iter()) {
            let mut cell = value.to_vec();
            cell.resize(usize::from(len), b' ');
            out.extend_from_slice(&cell);
        }
    }
    out.push(0x1a);
    out
}

/// A Shapefile of points.
pub fn shp(points: &[(f64, f64)]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&9994i32.to_be_bytes());
    out.extend_from_slice(&[0; 20]);
    out.extend_from_slice(&0i32.to_be_bytes());
    out.extend_from_slice(&1000i32.to_le_bytes());
    out.extend_from_slice(&1i32.to_le_bytes());
    out.extend_from_slice(&[0; 64]);
    for (n, &(x, y)) in points.iter().enumerate() {
        out.extend_from_slice(&(n as i32 + 1).to_be_bytes());
        out.extend_from_slice(&10i32.to_be_bytes());
        out.extend_from_slice(&1i32.to_le_bytes());
        out.extend_from_slice(&x.to_le_bytes());
        out.extend_from_slice(&y.to_le_bytes());
    }
    out
}

/// A Shapefile with one polyline record that claims `points` points but holds two.
pub fn shp_line_claiming(points: i32) -> Vec<u8> {
    let mut out = shp(&[]);
    let mut record = Vec::new();
    record.extend_from_slice(&3i32.to_le_bytes());
    record.extend_from_slice(&[0; 32]);
    record.extend_from_slice(&1i32.to_le_bytes());
    record.extend_from_slice(&points.to_le_bytes());
    record.extend_from_slice(&0i32.to_le_bytes());
    for c in [9.5f64, 51.0, 9.6, 51.1] {
        record.extend_from_slice(&c.to_le_bytes());
    }
    out.extend_from_slice(&1i32.to_be_bytes());
    out.extend_from_slice(&((record.len() / 2) as i32).to_be_bytes());
    out.extend_from_slice(&record);
    out
}

pub const PRJ: &[u8] =
    br#"GEOGCS["GCS_ETRS_1989",DATUM["D_ETRS_1989",SPHEROID["GRS_1980",6378137.0,298.257222101]]]"#;

/// A JPEG of a few bytes with an EXIF: DateTimeOriginal if `time`, a GPS position (latitude, longitude) if given, and
/// always an owner (Artist "Ann Owner") and a body serial number "SN-4711", which no report may carry.
pub fn jpeg(time: bool, position: Option<(f64, f64)>) -> Vec<u8> {
    // A directory of (tag, type, count, value); a value longer than four bytes goes right after the directory.
    fn ifd(entries: &[(u16, u16, u32, Vec<u8>)], base: u32) -> Vec<u8> {
        let size = 2 + 12 * entries.len() as u32 + 4;
        let (mut head, mut data) = ((entries.len() as u16).to_le_bytes().to_vec(), Vec::new());
        for (tag, kind, count, value) in entries {
            head.extend_from_slice(&tag.to_le_bytes());
            head.extend_from_slice(&kind.to_le_bytes());
            head.extend_from_slice(&count.to_le_bytes());
            if value.len() <= 4 {
                let mut field = value.clone();
                field.resize(4, 0);
                head.extend_from_slice(&field);
            } else {
                head.extend_from_slice(&(base + size + data.len() as u32).to_le_bytes());
                data.extend_from_slice(value);
            }
        }
        head.extend_from_slice(&[0; 4]);
        head.extend_from_slice(&data);
        head
    }
    let rationals = |v: f64| {
        let s = (v * 360_000.0).round() as u32;
        [s / 360_000, 1, s / 6000 % 60, 1, s % 6000, 100]
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    let owner = b"Ann Owner\0".to_vec();
    let exif_at = 8 + 2 + 12 * 3 + 4 + owner.len() as u32;
    let when = b"2026:12:11 10:00:00\0".to_vec();
    let mut entries = vec![(0xA431, 2, 8, b"SN-4711\0".to_vec())];
    if time {
        entries.push((0x9003, 2, 20, when));
    }
    let exif = ifd(&entries, exif_at);
    let gps_at = exif_at + exif.len() as u32;
    let gps = match position {
        Some((lat, lon)) => ifd(
            &[
                (1, 2, 2, b"N\0".to_vec()),
                (2, 5, 3, rationals(lat)),
                (3, 2, 2, b"E\0".to_vec()),
                (4, 5, 3, rationals(lon)),
            ],
            gps_at,
        ),
        None => ifd(&[], gps_at),
    };
    let mut tiff = b"II*\0\x08\0\0\0".to_vec();
    tiff.extend(ifd(
        &[
            (0x013B, 2, owner.len() as u32, owner),
            (0x8769, 4, 1, exif_at.to_le_bytes().to_vec()),
            (0x8825, 4, 1, gps_at.to_le_bytes().to_vec()),
        ],
        8,
    ));
    tiff.extend(exif);
    tiff.extend(gps);
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend_from_slice(&((tiff.len() + 8) as u16).to_be_bytes());
    out.extend_from_slice(b"Exif\0\0");
    out.extend(tiff);
    out.extend_from_slice(&[0xFF, 0xDA, 0, 2, 0xFF, 0xD9]);
    out
}

/// The invented dBÜ delivery of tests/data/delivery, by file name.
pub fn delivery() -> std::collections::BTreeMap<String, Vec<u8>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/delivery");
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let path = e.unwrap().path();
            (path.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read(&path).unwrap())
        })
        .collect()
}

/// Replaces the only occurrence of `from` in `bytes`.
pub fn patch(bytes: &mut [u8], from: &[u8], to: &[u8]) {
    let found: Vec<usize> =
        bytes.windows(from.len()).enumerate().filter(|(_, w)| *w == from).map(|(i, _)| i).collect();
    assert_eq!(found.len(), 1, "{from:?} found {} times", found.len());
    bytes[found[0]..found[0] + to.len()].copy_from_slice(to);
}

/// The entries of an archive written by the test-plan script.
pub fn entries(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    let u16_at = |i: usize| usize::from(u16::from_le_bytes([archive[i], archive[i + 1]]));
    let u32_at = |i: usize| u32::from_le_bytes(archive[i..i + 4].try_into().unwrap()) as usize;
    let mut at = u32_at(archive.len() - 6);
    let mut out = Vec::new();
    while u32_at(at) == 0x0201_4b50 {
        let (compressed, name, extra, comment, local) =
            (u32_at(at + 20), u16_at(at + 28), u16_at(at + 30), u16_at(at + 32), u32_at(at + 42));
        let start = local + 30 + u16_at(local + 26) + u16_at(local + 28);
        let data = miniz_oxide::inflate::decompress_to_vec(&archive[start..start + compressed]).unwrap();
        out.push((String::from_utf8(archive[at + 46..at + 46 + name].to_vec()).unwrap(), data));
        at += 46 + name + extra + comment;
    }
    out
}
