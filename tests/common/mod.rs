//! Builders for files the tests craft byte by byte: stored ZIP archives, DBF tables and point Shapefiles.

#![allow(dead_code)]

/// A ZIP archive of stored entries. The reader does not check CRCs, so they stay zero.
pub fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    zip_with(
        entries
            .iter()
            .map(|&(name, data)| (name, data, 0u16, data.len() as u32))
            .collect::<Vec<_>>()
            .as_slice(),
    )
}

/// A ZIP archive with the method and the unpacked size given for each entry.
pub fn zip_with(entries: &[(&str, &[u8], u16, u32)]) -> Vec<u8> {
    let (mut out, mut directory) = (Vec::new(), Vec::new());
    for &(name, data, method, size) in entries {
        let local = out.len() as u32;
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&[20, 0, 0, 0]);
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 8]);
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        directory.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        directory.extend_from_slice(&[20, 0, 20, 0, 0, 0]);
        directory.extend_from_slice(&method.to_le_bytes());
        directory.extend_from_slice(&[0; 8]);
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
