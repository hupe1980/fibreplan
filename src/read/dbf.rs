//! The table of a Shapefile (.dbf, dBASE III).

use crate::Error;
use crate::check::Key;
use crate::plan::Value;
use crate::read::Encoding;

pub(crate) struct Table {
    pub(crate) fields: Vec<String>,
    /// The values in the order of the fields; `None` for a record marked as deleted.
    pub(crate) records: Vec<Option<Vec<Value>>>,
}

struct Column {
    name: String,
    kind: u8,
    len: usize,
}

fn short() -> Error {
    Error::new(Key::DbfTooShort)
}

pub(crate) fn read(b: &[u8], encoding: Encoding) -> Result<Table, Error> {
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
            name: encoding.decode(&d[..name_end]).trim().to_lowercase(),
            kind: d[11],
            len: usize::from(d[16]),
        });
        at += 32;
    }
    if columns.iter().map(|c| c.len).sum::<usize>() + 1 != record_len {
        return Err(Error::new(Key::DbfRecordLength));
    }

    let mut records = Vec::with_capacity(count.min(b.len() / record_len.max(1)));
    for i in 0..count {
        let start = i.checked_mul(record_len).and_then(|s| s.checked_add(header_len)).ok_or_else(short)?;
        let row = b.get(start..start.checked_add(record_len).ok_or_else(short)?).ok_or_else(short)?;
        if row[0] == b'*' {
            records.push(None);
            continue;
        }
        let mut values = Vec::with_capacity(columns.len());
        let mut at = 1;
        for column in &columns {
            let raw = &row[at..at + column.len];
            at += column.len;
            values.push(value(column.kind, raw, encoding));
        }
        records.push(Some(values));
    }
    Ok(Table { fields: columns.into_iter().map(|c| c.name).collect(), records })
}

fn value(kind: u8, raw: &[u8], encoding: Encoding) -> Value {
    // Binary numbers of Visual FoxPro and dBASE 7: integer and autoincrement, double, currency.
    match (kind, raw.len()) {
        (b'I' | b'+', 4) => {
            return Value::Integer(i64::from(i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]])));
        }
        (b'O', 8) => return Value::Float(f64::from_le_bytes(raw.try_into().unwrap_or([0; 8]))),
        (b'Y', 8) => {
            return Value::Float(i64::from_le_bytes(raw.try_into().unwrap_or([0; 8])) as f64 / 10_000.0);
        }
        _ => {}
    }
    let s = encoding.decode(raw);
    let t = s.trim_matches(|c: char| c == ' ' || c == '\0');
    match kind {
        b'N' | b'F' => {
            if t.is_empty() || t.chars().all(|c| c == '*') {
                Value::Null
            } else if let Ok(i) = t.parse::<i64>() {
                Value::Integer(i)
            } else if let Some(f) = t.parse::<f64>().ok().filter(|f| f.is_finite()) {
                // "12.00" in an N(11,2) field is still a whole number for a field like lr_anzahl.
                Value::Float(f)
            } else {
                Value::text(t)
            }
        }
        b'L' => match t {
            "T" | "t" | "Y" | "y" => Value::Bool(true),
            "F" | "f" | "N" | "n" => Value::Bool(false),
            _ => Value::Null,
        },
        _ if t.is_empty() => Value::Null,
        _ => Value::text(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_numbers() {
        assert_eq!(value(b'I', &(-7i32).to_le_bytes(), Encoding::Guess), Value::Integer(-7));
        assert_eq!(value(b'+', &12i32.to_le_bytes(), Encoding::Guess), Value::Integer(12));
        assert_eq!(value(b'O', &2.5f64.to_le_bytes(), Encoding::Guess), Value::Float(2.5));
        assert_eq!(value(b'Y', &25_000i64.to_le_bytes(), Encoding::Guess), Value::Float(2.5));
    }

    #[test]
    fn words_are_no_numbers_and_truth_is_no_count() {
        assert_eq!(value(b'N', b"  nan", Encoding::Guess), Value::text("nan"));
        assert_eq!(value(b'N', b"  inf", Encoding::Guess), Value::text("inf"));
        assert_eq!(value(b'N', b" 1.50", Encoding::Guess), Value::Float(1.5));
        assert_eq!(value(b'L', b"T", Encoding::Guess), Value::Bool(true));
        assert_eq!(value(b'L', b"?", Encoding::Guess), Value::Null);
    }
}
