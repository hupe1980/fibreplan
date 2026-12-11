//! ZIP archives: stored and deflated entries, no encryption, no ZIP64.

use crate::Error;

/// The most one entry may unpack to: far beyond any plan, low enough to stop a ZIP bomb.
const MAX_ENTRY: usize = 2 * 1024 * 1024 * 1024 - 1;

pub(crate) struct Entry {
    pub(crate) name: String,
    pub(crate) data: Vec<u8>,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn broken() -> Error {
    Error::Format("ZIP-Archiv beschädigt".into())
}

pub(crate) fn entries(b: &[u8]) -> Result<Vec<Entry>, Error> {
    let search_from = b.len().saturating_sub(22 + 65535);
    let end = (search_from..b.len().saturating_sub(21))
        .rev()
        .find(|&i| u32_at(b, i) == Some(0x0605_4b50))
        .ok_or_else(|| Error::Format("keine ZIP-Datei".into()))?;
    let count = u16_at(b, end + 10).ok_or_else(broken)?;
    let mut at = u32_at(b, end + 16).ok_or_else(broken)? as usize;
    if count == 0xffff || at == 0xffff_ffff {
        return Err(Error::Format("ZIP64 wird nicht unterstützt".into()));
    }
    let mut out = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
        if u32_at(b, at) != Some(0x0201_4b50) {
            return Err(broken());
        }
        let flags = u16_at(b, at + 8).ok_or_else(broken)?;
        let method = u16_at(b, at + 10).ok_or_else(broken)?;
        let compressed = u32_at(b, at + 20).ok_or_else(broken)? as usize;
        let size = u32_at(b, at + 24).ok_or_else(broken)? as usize;
        let name_len = usize::from(u16_at(b, at + 28).ok_or_else(broken)?);
        let extra_len = usize::from(u16_at(b, at + 30).ok_or_else(broken)?);
        let comment_len = usize::from(u16_at(b, at + 32).ok_or_else(broken)?);
        let local = u32_at(b, at + 42).ok_or_else(broken)? as usize;
        let raw_name = b.get(at + 46..at + 46 + name_len).ok_or_else(broken)?;
        at += 46 + name_len + extra_len + comment_len;

        let name = match core::str::from_utf8(raw_name) {
            Ok(name) => name.to_string(),
            Err(_) => raw_name.iter().map(|&c| char::from(c)).collect(),
        };
        if name.ends_with('/') {
            continue;
        }
        if flags & 1 != 0 {
            return Err(Error::Format(format!("{name}: verschlüsselt")));
        }
        if u32_at(b, local) != Some(0x0403_4b50) {
            return Err(broken());
        }
        let local_name = usize::from(u16_at(b, local + 26).ok_or_else(broken)?);
        let local_extra = usize::from(u16_at(b, local + 28).ok_or_else(broken)?);
        let start = local + 30 + local_name + local_extra;
        let raw = b.get(start..start.checked_add(compressed).ok_or_else(broken)?).ok_or_else(broken)?;
        if size > MAX_ENTRY {
            return Err(Error::Format(format!("{name}: zu groß")));
        }
        let data = match method {
            0 => raw.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, size)
                .map_err(|_| Error::Format(format!("{name}: nicht zu entpacken")))?,
            other => {
                return Err(Error::Format(format!("{name}: Kompression {other} wird nicht unterstützt")));
            }
        };
        if data.len() != size {
            return Err(Error::Format(format!("{name}: Länge stimmt nicht")));
        }
        out.push(Entry { name, data });
    }
    Ok(out)
}
