//! The table of a Shapefile (.dbf, dBASE III).

use std::collections::BTreeMap;

use crate::Error;
use crate::plan::Value;

pub(crate) struct Table {
    pub(crate) fields: Vec<String>,
    /// `None` for a record marked as deleted.
    pub(crate) records: Vec<Option<BTreeMap<String, Value>>>,
}

struct Column {
    name: String,
    kind: u8,
    len: usize,
}

fn short() -> Error {
    Error::Format("DBF-Datei zu kurz".into())
}

pub(crate) fn read(b: &[u8]) -> Result<Table, Error> {
    let head = b.get(..32).ok_or_else(short)?;
    let count = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
    let header_len = usize::from(u16::from_le_bytes([head[8], head[9]]));
    let record_len = usize::from(u16::from_le_bytes([head[10], head[11]]));

    let mut columns = Vec::new();
    let mut at = 32;
    while at + 32 <= header_len && b.get(at) != Some(&0x0d) {
        let d = b.get(at..at + 32).ok_or_else(short)?;
        let name_end = d[..11].iter().position(|&c| c == 0).unwrap_or(11);
        columns.push(Column {
            name: text(&d[..name_end]).trim().to_lowercase(),
            kind: d[11],
            len: usize::from(d[16]),
        });
        at += 32;
    }
    if columns.iter().map(|c| c.len).sum::<usize>() + 1 != record_len {
        return Err(Error::Format("DBF-Datei: Satzlänge passt nicht zu den Feldern".into()));
    }

    let mut records = Vec::with_capacity(count.min(b.len() / record_len.max(1)));
    for i in 0..count {
        let start = i.checked_mul(record_len).and_then(|s| s.checked_add(header_len)).ok_or_else(short)?;
        let row = b.get(start..start.checked_add(record_len).ok_or_else(short)?).ok_or_else(short)?;
        if row[0] == b'*' {
            records.push(None);
            continue;
        }
        let mut values = BTreeMap::new();
        let mut at = 1;
        for column in &columns {
            let raw = &row[at..at + column.len];
            at += column.len;
            values.insert(column.name.clone(), value(column.kind, raw));
        }
        records.push(Some(values));
    }
    Ok(Table { fields: columns.into_iter().map(|c| c.name).collect(), records })
}

fn value(kind: u8, raw: &[u8]) -> Value {
    let s = text(raw);
    let t = s.trim_matches(|c: char| c == ' ' || c == '\0');
    match kind {
        b'N' | b'F' => {
            if t.is_empty() || t.chars().all(|c| c == '*') {
                Value::Null
            } else if let Ok(i) = t.parse::<i64>() {
                Value::Integer(i)
            } else if let Ok(f) = t.parse::<f64>() {
                // "12.00" in an N(11,2) field is still a whole number for a field like lr_anzahl.
                Value::Float(f)
            } else {
                Value::Text(t.to_string())
            }
        }
        b'L' => match t {
            "T" | "t" | "Y" | "y" => Value::Integer(1),
            "F" | "f" | "N" | "n" => Value::Integer(0),
            _ => Value::Null,
        },
        _ if t.is_empty() => Value::Null,
        _ => Value::Text(t.to_string()),
    }
}

/// UTF-8 if it is valid, else Windows-1252, which GIS programs write by default.
fn text(raw: &[u8]) -> String {
    match core::str::from_utf8(raw) {
        Ok(s) => s.to_string(),
        Err(_) => raw.iter().map(|&c| if c == 0x80 { '€' } else { char::from(c) }).collect(),
    }
}
