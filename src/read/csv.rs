//! CSV as spreadsheets write it: the address list of 5.1 phase 1 (3.1.1) and the trajectory of the dBÜ (6.0 2.4.2).
//!
//! Semicolon, comma or tab, whichever the header line has most of; fields in double quotes with `""` inside; CRLF or
//! LF; UTF-8 with or without a byte order mark, else Windows-1252. Numbers with a decimal point or, as German Excel
//! writes them, a decimal comma.

use std::sync::Arc;

use super::cp1252;
use crate::Error;
use crate::check::{Key, Message};
use crate::plan::{Coord, Crs, Feature, Format, Geometry, Layer, Value};
use crate::spec::{Edition, FieldType, LayerKind};

/// A table of text cells.
pub(crate) struct Table {
    /// The header's cells, trimmed.
    pub(crate) header: Vec<String>,
    /// The rows after the header, without rows of empty cells; each with its line number (from 1).
    pub(crate) rows: Vec<(usize, Vec<String>)>,
    /// Whether the bytes were UTF-8.
    pub(crate) utf8: bool,
}

/// Reads a CSV file into cells.
pub(crate) fn table(bytes: &[u8]) -> Result<Table, Error> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let (text, utf8) = match core::str::from_utf8(bytes) {
        Ok(s) => (std::borrow::Cow::Borrowed(s), true),
        Err(_) => (std::borrow::Cow::Owned(cp1252::decode(bytes)), false),
    };
    let first = text.lines().next().unwrap_or("");
    let delimiter = [';', ',', '\t'].into_iter().max_by_key(|&d| first.matches(d).count()).unwrap_or(',');
    let mut records = Vec::new();
    let (mut record, mut cell) = (Vec::new(), String::new());
    let (mut quoted, mut line, mut start) = (false, 1usize, 1usize);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.trim().is_empty() => {
                cell.clear();
                quoted = true;
            }
            '\n' if quoted => {
                line += 1;
                cell.push(c);
            }
            c if c == delimiter && !quoted => record.push(std::mem::take(&mut cell)),
            '\r' if !quoted && chars.peek() == Some(&'\n') => {}
            '\n' | '\r' if !quoted => {
                record.push(std::mem::take(&mut cell));
                records.push((start, std::mem::take(&mut record)));
                line += 1;
                start = line;
            }
            c => cell.push(c),
        }
    }
    if quoted {
        return Err(Error::from(Message::new(Key::CsvQuote).int("line", start)));
    }
    if !cell.is_empty() || !record.is_empty() {
        record.push(cell);
        records.push((start, record));
    }
    let mut records = records.into_iter().filter(|(_, r)| r.iter().any(|c| !c.trim().is_empty()));
    let Some((_, header)) = records.next() else {
        return Err(Error::new(Key::CsvEmpty));
    };
    let header = header.into_iter().map(|h| h.trim().to_string()).collect();
    let rows = records.map(|(n, r)| (n, r.into_iter().map(|c| c.trim().to_string()).collect())).collect();
    Ok(Table { header, rows, utf8 })
}

/// A number with a decimal point or a decimal comma; `None` for anything else.
pub(crate) fn number(cell: &str) -> Option<f64> {
    let cell = cell.trim();
    let parsed = if cell.contains(',') && !cell.contains('.') {
        cell.replacen(',', ".", 1).parse::<f64>()
    } else {
        cell.parse::<f64>()
    };
    parsed.ok().filter(|n| n.is_finite())
}

/// Whether a table is the address list of 3.1.1 rather than a trajectory: it names an address.
pub(crate) fn is_address_list(table: &Table) -> bool {
    table.header.iter().any(|h| {
        let h = h.to_ascii_lowercase();
        matches!(h.as_str(), "uuid" | "stra_name" | "plz" | "ortsname")
    })
}

/// What reading an address list found besides the layer: `x` and `y` swapped, not UTF-8.
pub(crate) struct AddressList {
    pub(crate) layer: Layer,
    pub(crate) swapped: bool,
    pub(crate) utf8: bool,
}

/// The layer 3.1.1 of 5.1 from a CSV: each row a point at `y` (longitude), `x` (latitude), as the table says. Cells
/// are typed by the table's fields; a cell that does not parse stays text, so the check names it.
pub(crate) fn address_list(name: &str, table: Table) -> AddressList {
    let fields: Arc<[String]> =
        table.header.iter().map(|h| h.to_ascii_lowercase()).collect::<Vec<_>>().into();
    let spec = LayerKind::SurveyArea.fields(Edition::V5_1);
    let types: Vec<Option<FieldType>> =
        fields.iter().map(|f| spec.iter().find(|s| s.name == f.as_str()).map(|s| s.field_type)).collect();
    let column = |name: &str| fields.iter().position(|f| f == name);
    let (x, y) = (column("x"), column("y"));
    let cell = |row: &[String], i: Option<usize>| i.and_then(|i| row.get(i)).and_then(|c| number(c));
    // Germany spans 47.2–55.1° N and 5.8–15.1° E: the ranges do not overlap, so the order shows.
    let (mut right, mut wrong) = (0usize, 0usize);
    for (_, row) in &table.rows {
        if let (Some(a), Some(b)) = (cell(row, x), cell(row, y)) {
            let latitude = |v: f64| (47.0..=55.5).contains(&v);
            let longitude = |v: f64| (5.5..=15.5).contains(&v);
            if latitude(a) && longitude(b) {
                right += 1;
            } else if longitude(a) && latitude(b) {
                wrong += 1;
            }
        }
    }
    let swapped = wrong > right;
    let features = table
        .rows
        .iter()
        .map(|(_, row)| {
            let values = fields
                .iter()
                .enumerate()
                .map(|(i, _)| typed(row.get(i).map_or("", String::as_str), types[i]))
                .collect();
            let geometry = match (cell(row, x), cell(row, y)) {
                (Some(a), Some(b)) => {
                    let (lat, lon) = if swapped { (b, a) } else { (a, b) };
                    Some(Geometry::Points(vec![Coord { x: lon, y: lat }]))
                }
                _ => None,
            };
            Feature::from_parts(fields.clone(), values, geometry)
        })
        .collect();
    // 5.1 1.2 defines the CSV in ETRS89 (EPSG:4258); a CSV cannot state it.
    let layer = Layer::new(name, Format::Csv, Crs::Etrs89, fields, features);
    AddressList { layer, swapped, utf8: table.utf8 }
}

fn typed(cell: &str, field_type: Option<FieldType>) -> Value {
    if cell.is_empty() {
        return Value::Null;
    }
    match field_type {
        Some(FieldType::Integer) => cell.parse::<i64>().map_or_else(|_| Value::text(cell), Value::Integer),
        Some(FieldType::Float) => number(cell).map_or_else(|| Value::text(cell), Value::Float),
        _ => Value::text(cell),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimiters_quotes_and_line_ends() {
        let t = table(b"\xEF\xBB\xBFa;b;c\r\n1;\"x;\"\"y\"\"\";3\r\n\r\n4;5;6").unwrap();
        assert_eq!(t.header, ["a", "b", "c"]);
        assert_eq!(t.rows[0], (2, vec!["1".into(), "x;\"y\"".into(), "3".into()]));
        assert_eq!(t.rows[1].0, 4);
        assert!(t.utf8);
        let t = table(b"a,b\n1,2").unwrap();
        assert_eq!(t.rows[0].1, ["1", "2"]);
        assert!(!table(b"a;b\nM\xFCnchen;2").unwrap().utf8);
        assert_eq!(table(b"a;b\n\"open;2").err().unwrap().message.key(), Key::CsvQuote);
        assert_eq!(table(b"\n \r\n\n").err().unwrap().message.key(), Key::CsvEmpty);
    }

    #[test]
    fn numbers() {
        assert_eq!(number("51,0001"), Some(51.0001));
        assert_eq!(number(" 9.5 "), Some(9.5));
        assert_eq!(number("1,000.5"), None);
        assert_eq!(number("NaN"), None);
    }
}
