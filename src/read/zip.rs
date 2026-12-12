//! ZIP archives: stored and deflated entries, no encryption, no ZIP64.
//!
//! The directory is read first; an entry is unpacked only when its layer is read, so only one layer's files are held
//! at a time. Every entry counts against one budget for the whole archive, so an archive that unpacks to far more
//! than it holds stops at the budget, not when memory runs out. All offsets are checked: on wasm32 `usize` has 32
//! bits, and a crafted offset must not wrap.

use crate::Error;

pub(crate) struct Entry {
    pub(crate) name: String,
    method: u16,
    /// Where the compressed bytes start and how many there are.
    start: usize,
    compressed: usize,
    size: usize,
}

/// What may still be unpacked from an archive.
pub(crate) struct Budget {
    limit: usize,
    left: usize,
    exhausted: bool,
}

impl Budget {
    pub(crate) fn new(limit: usize) -> Budget {
        Budget { limit, left: limit, exhausted: false }
    }

    pub(crate) fn exhausted(&self) -> bool {
        self.exhausted
    }

    fn too_large(&mut self) -> Error {
        self.exhausted = true;
        Error::Format(format!("Archiv entpackt größer als {}, Rest nicht gelesen", size(self.limit)))
    }
}

fn size(bytes: usize) -> String {
    const MIB: usize = 1 << 20;
    if bytes >= 1 << 30 && bytes.is_multiple_of(1 << 30) {
        format!("{} GiB", bytes >> 30)
    } else if bytes >= MIB {
        format!("{} MiB", bytes / MIB)
    } else {
        format!("{bytes} Byte")
    }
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

/// `a + b + …`, or the error for a broken archive when it overflows.
fn add(parts: &[usize]) -> Result<usize, Error> {
    parts.iter().try_fold(0usize, |sum, &p| sum.checked_add(p)).ok_or_else(broken)
}

fn usize_of(v: u32) -> Result<usize, Error> {
    usize::try_from(v).map_err(|_| broken())
}

/// The entries of the archive, without unpacking them.
pub(crate) fn entries(b: &[u8]) -> Result<Vec<Entry>, Error> {
    let search_from = b.len().saturating_sub(22 + 65535);
    let end = (search_from..b.len().saturating_sub(21))
        .rev()
        .find(|&i| u32_at(b, i) == Some(0x0605_4b50))
        .ok_or_else(|| Error::Format("keine ZIP-Datei".into()))?;
    let count = u16_at(b, add(&[end, 10])?).ok_or_else(broken)?;
    let directory = u32_at(b, add(&[end, 16])?).ok_or_else(broken)?;
    if count == 0xffff || directory == 0xffff_ffff {
        return Err(Error::Format("ZIP64 wird nicht unterstützt".into()));
    }
    let mut at = usize_of(directory)?;
    // Each directory record takes at least 46 bytes: a count the bytes cannot hold is a lie.
    let mut out = Vec::with_capacity(usize::from(count).min(b.len() / 46));
    for _ in 0..count {
        let field16 = |offset: usize| -> Result<usize, Error> {
            u16_at(b, add(&[at, offset])?).map(usize::from).ok_or_else(broken)
        };
        let field32 = |offset: usize| -> Result<usize, Error> {
            usize_of(u32_at(b, add(&[at, offset])?).ok_or_else(broken)?)
        };
        if u32_at(b, at) != Some(0x0201_4b50) {
            return Err(broken());
        }
        let flags = field16(8)?;
        let method = u16::try_from(field16(10)?).map_err(|_| broken())?;
        let compressed = field32(20)?;
        let size = field32(24)?;
        let name_len = field16(28)?;
        let extra_len = field16(30)?;
        let comment_len = field16(32)?;
        let local = field32(42)?;
        let name_start = add(&[at, 46])?;
        let raw_name = b.get(name_start..add(&[name_start, name_len])?).ok_or_else(broken)?;
        at = add(&[name_start, name_len, extra_len, comment_len])?;

        // Bit 11 says UTF-8; many archivers write UTF-8 without it, old ones code page 437.
        let name = match core::str::from_utf8(raw_name) {
            Ok(name) => name.to_string(),
            Err(_) if flags & 0x800 != 0 => String::from_utf8_lossy(raw_name).into_owned(),
            Err(_) => super::cp437::decode(raw_name),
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
        let local_name = usize::from(u16_at(b, add(&[local, 26])?).ok_or_else(broken)?);
        let local_extra = usize::from(u16_at(b, add(&[local, 28])?).ok_or_else(broken)?);
        let start = add(&[local, 30, local_name, local_extra])?;
        if add(&[start, compressed])? > b.len() {
            return Err(broken());
        }
        out.push(Entry { name, method, start, compressed, size });
    }
    Ok(out)
}

impl Entry {
    /// The bytes of the entry, counted against the budget.
    pub(crate) fn unpack(&self, archive: &[u8], budget: &mut Budget) -> Result<Vec<u8>, Error> {
        if budget.exhausted {
            return Err(budget.too_large());
        }
        if self.size > budget.left {
            return Err(budget.too_large());
        }
        let raw = archive.get(self.start..add(&[self.start, self.compressed])?).ok_or_else(broken)?;
        let data = match self.method {
            0 => raw.to_vec(),
            // At most the size the directory claims, and that is within the budget: an entry that unpacks to more
            // stops here.
            8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, self.size)
                .map_err(|_| Error::Format("nicht zu entpacken".into()))?,
            other => return Err(Error::Format(format!("Kompression {other} wird nicht unterstützt"))),
        };
        if data.len() != self.size {
            return Err(Error::Format("Länge stimmt nicht".into()));
        }
        budget.left -= data.len();
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One stored entry whose directory record claims a local header at `local`.
    fn archive(local: u32, size: u32) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        b.extend_from_slice(&[0; 22]);
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.push(b'a');
        b.extend_from_slice(b"xy");
        let directory = b.len() as u32;
        b.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        b.extend_from_slice(&[0; 16]);
        b.extend_from_slice(&size.to_le_bytes()); // compressed
        b.extend_from_slice(&size.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&[0; 12]);
        b.extend_from_slice(&local.to_le_bytes());
        b.push(b'a');
        b.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        b.extend_from_slice(&[0; 6]);
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&[0; 4]);
        b.extend_from_slice(&directory.to_le_bytes());
        b.extend_from_slice(&[0; 2]);
        b
    }

    #[test]
    fn a_stored_entry() {
        let b = archive(0, 2);
        let entries = entries(&b).unwrap();
        assert_eq!(entries[0].unpack(&b, &mut Budget::new(10)).unwrap(), b"xy");
        let mut small = Budget::new(1);
        assert!(entries[0].unpack(&b, &mut small).is_err());
        assert!(small.exhausted());
    }

    #[test]
    fn offsets_near_the_end_of_the_address_space() {
        for local in [u32::MAX - 1, u32::MAX - 29, u32::MAX] {
            assert!(entries(&archive(local, 2)).is_err());
        }
        assert!(entries(&archive(0, u32::MAX - 10)).is_err());
    }
}
