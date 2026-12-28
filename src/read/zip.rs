//! ZIP archives: stored and deflated entries, no encryption, no ZIP64.
//!
//! The directory is read first; an entry is unpacked only when its layer is read, so only one layer's files are held
//! at a time. Every entry counts against one budget for the whole archive, so an archive that unpacks to far more
//! than it holds stops at the budget, not when memory runs out. All offsets are checked: on wasm32 `usize` has 32
//! bits, and a crafted offset must not wrap.

use crate::Error;
use crate::check::{Arg, Key, Message};

pub(crate) struct Entry {
    pub(crate) name: String,
    method: u16,
    /// Where the compressed bytes start and how many there are.
    start: usize,
    compressed: usize,
    size: usize,
    crc: u32,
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
        Error::from(Message::new(Key::ZipTooLarge).with("limit", Arg::Bytes(self.limit as u64)))
    }
}

/// CRC-32 as ZIP uses it (polynomial 0xEDB88320), eight bytes at a time.
fn crc32(data: &[u8]) -> u32 {
    const TABLES: [[u32; 256]; 8] = {
        let mut t = [[0u32; 256]; 8];
        let mut i = 0;
        while i < 256 {
            let (mut c, mut bit) = (i as u32, 0);
            while bit < 8 {
                c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                bit += 1;
            }
            t[0][i] = c;
            i += 1;
        }
        let mut i = 256;
        while i < 8 * 256 {
            let c = t[i / 256 - 1][i % 256];
            t[i / 256][i % 256] = (c >> 8) ^ t[0][(c & 0xFF) as usize];
            i += 1;
        }
        t
    };
    static T: [[u32; 256]; 8] = TABLES;
    let mut crc = !0u32;
    let (chunks, rest) = data.as_chunks::<8>();
    for c in chunks {
        let low = (crc ^ u32::from_le_bytes([c[0], c[1], c[2], c[3]])).to_le_bytes();
        crc = T[7][usize::from(low[0])]
            ^ T[6][usize::from(low[1])]
            ^ T[5][usize::from(low[2])]
            ^ T[4][usize::from(low[3])]
            ^ T[3][usize::from(c[4])]
            ^ T[2][usize::from(c[5])]
            ^ T[1][usize::from(c[6])]
            ^ T[0][usize::from(c[7])];
    }
    for &b in rest {
        crc = (crc >> 8) ^ T[0][((crc ^ u32::from(b)) & 0xFF) as usize];
    }
    !crc
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

fn broken() -> Error {
    Error::new(Key::ZipBroken)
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
        .ok_or_else(|| Error::new(Key::NotZip))?;
    let count = u16_at(b, add(&[end, 10])?).ok_or_else(broken)?;
    let directory = u32_at(b, add(&[end, 16])?).ok_or_else(broken)?;
    if count == 0xffff || directory == 0xffff_ffff {
        return Err(Error::new(Key::Zip64));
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
        let crc = u32_at(b, add(&[at, 16])?).ok_or_else(broken)?;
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
            return Err(Error::from(Message::new(Key::ZipEncrypted).text_value("entry", name)));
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
        out.push(Entry { name, method, start, compressed, size, crc });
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
                .map_err(|_| Error::new(Key::ZipInflate))?,
            other => return Err(Error::from(Message::new(Key::ZipMethod).int("method", other))),
        };
        if data.len() != self.size {
            return Err(Error::new(Key::ZipLength));
        }
        // A fuzzer cannot guess a checksum: checked, it would never see what lies behind.
        if !cfg!(fuzzing) && crc32(&data) != self.crc {
            return Err(Error::new(Key::ZipChecksum));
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
        b.extend_from_slice(&[0; 12]);
        b.extend_from_slice(&crc32(b"xy").to_le_bytes());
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
    fn checksums() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b"The quick brown fox jumps over the lazy dog"), 0x414F_A339);
        let mut b = archive(0, 2);
        b[31] ^= 1;
        let entries = entries(&b).unwrap();
        let error = entries[0].unpack(&b, &mut Budget::new(10)).unwrap_err();
        assert_eq!(error.message.key(), Key::ZipChecksum);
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
