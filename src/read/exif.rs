//! The EXIF of a JPEG photo: whether it states the time of capture, and its position.
//!
//! Nothing else is kept (no camera, owner, serial number or maker notes): a report carries only what 6.0 2.4.2
//! requires of a photo.

use crate::plan::Coord;

/// What a photo's first bytes say.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Photo {
    /// Whether the bytes are a JPEG.
    pub(crate) jpeg: bool,
    /// Whether the EXIF states a time of capture (DateTimeOriginal, or DateTime).
    pub(crate) time: bool,
    /// The GPS position in degrees, longitude as `x`.
    pub(crate) position: Option<Coord>,
}

/// Reads the EXIF from the first bytes of a photo.
pub(crate) fn read(head: &[u8]) -> Photo {
    let mut photo = Photo { jpeg: head.starts_with(&[0xFF, 0xD8, 0xFF]), ..Photo::default() };
    if !photo.jpeg {
        return photo;
    }
    let mut at = 2;
    // Each segment moves on by at least two bytes: the loop ends with the bytes.
    while at + 4 <= head.len() && head[at] == 0xFF {
        let marker = head[at + 1];
        if marker == 0xD9 || marker == 0xDA {
            break;
        }
        let len = usize::from(u16::from_be_bytes([head[at + 2], head[at + 3]]));
        let Some(data) = head.get(at + 4..(at + 2 + len).max(at + 4)) else { break };
        if marker == 0xE1
            && let Some(tiff) = data.strip_prefix(b"Exif\0\0")
        {
            tiff_ifds(tiff, &mut photo);
            break;
        }
        at += 2 + len.max(2);
    }
    photo
}

/// A TIFF structure in either byte order.
struct Tiff<'a> {
    b: &'a [u8],
    little: bool,
}

impl Tiff<'_> {
    fn u16(&self, at: usize) -> Option<u16> {
        let s: [u8; 2] = self.b.get(at..at.checked_add(2)?)?.try_into().ok()?;
        Some(if self.little { u16::from_le_bytes(s) } else { u16::from_be_bytes(s) })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let s: [u8; 4] = self.b.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(if self.little { u32::from_le_bytes(s) } else { u32::from_be_bytes(s) })
    }

    /// The entries of the directory at `at`: tag, type, count, and the offset of the value field.
    fn entries(&self, at: usize) -> impl Iterator<Item = (u16, u16, u32, usize)> + '_ {
        let count = self.u16(at).unwrap_or(0);
        (0..usize::from(count)).map_while(move |i| {
            let e = at + 2 + 12 * i;
            Some((self.u16(e)?, self.u16(e + 2)?, self.u32(e + 4)?, e + 8))
        })
    }

    /// Three rationals (degrees, minutes, seconds) at the offset the value field names.
    fn degrees(&self, field: usize) -> Option<f64> {
        let at = usize::try_from(self.u32(field)?).ok()?;
        let mut sum = 0.0;
        for (i, scale) in [1.0, 60.0, 3600.0].into_iter().enumerate() {
            let (n, d) = (self.u32(at + 8 * i)?, self.u32(at + 8 * i + 4)?);
            if d == 0 {
                return None;
            }
            sum += f64::from(n) / f64::from(d) / scale;
        }
        Some(sum)
    }
}

fn tiff_ifds(b: &[u8], photo: &mut Photo) {
    let little = match b.get(..2) {
        Some(b"II") => true,
        Some(b"MM") => false,
        _ => return,
    };
    let t = Tiff { b, little };
    let Some(ifd0) = t.u32(4).and_then(|o| usize::try_from(o).ok()) else { return };
    let (mut exif, mut gps) = (None, None);
    for (tag, _, count, field) in t.entries(ifd0) {
        match tag {
            0x0132 if count > 1 => photo.time = true,
            0x8769 => exif = t.u32(field),
            0x8825 => gps = t.u32(field),
            _ => {}
        }
    }
    // Each directory is followed once: a pointer back to an earlier one cannot loop.
    if let Some(at) = exif.and_then(|o| usize::try_from(o).ok()) {
        photo.time |= t.entries(at).any(|(tag, _, count, _)| tag == 0x9003 && count > 1);
    }
    let Some(at) = gps.and_then(|o| usize::try_from(o).ok()) else { return };
    let (mut lat, mut lon, mut south, mut west) = (None, None, false, false);
    for (tag, _, _, field) in t.entries(at) {
        match tag {
            1 => south = b.get(field) == Some(&b'S'),
            2 => lat = t.degrees(field),
            3 => west = b.get(field) == Some(&b'W'),
            4 => lon = t.degrees(field),
            _ => {}
        }
    }
    if let (Some(lat), Some(lon)) = (lat, lon) {
        let sign = |neg: bool, v: f64| if neg { -v } else { v };
        photo.position = Some(Coord { x: sign(west, lon), y: sign(south, lat) });
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A JPEG with an EXIF: DateTimeOriginal if `time`, GPS at `position` (lat, lon) if given, and an owner name.
    pub(crate) fn jpeg(time: bool, position: Option<(f64, f64)>) -> Vec<u8> {
        // Little-endian TIFF: IFD0 at 8 with Artist, ExifIFD and GPS pointers.
        let mut t = b"II*\0\x08\0\0\0".to_vec();
        let ifd0 = |t: &mut Vec<u8>, entries: &[(u16, u16, u32, u32)]| {
            t.extend_from_slice(&(entries.len() as u16).to_le_bytes());
            for &(tag, ty, count, value) in entries {
                t.extend_from_slice(&tag.to_le_bytes());
                t.extend_from_slice(&ty.to_le_bytes());
                t.extend_from_slice(&count.to_le_bytes());
                t.extend_from_slice(&value.to_le_bytes());
            }
            t.extend_from_slice(&0u32.to_le_bytes());
        };
        // IFD0: 3 entries → 2 + 36 + 4 = 42 bytes, so the Exif IFD starts at 50, the GPS IFD at 50 + 18 = 68.
        ifd0(
            &mut t,
            &[(0x013B, 2, 4, u32::from_le_bytes(*b"Ann\0")), (0x8769, 4, 1, 50), (0x8825, 4, 1, 68)],
        );
        ifd0(&mut t, &[(0x9003, 2, if time { 20 } else { 0 }, 0)]);
        // GPS IFD: 4 entries → 2 + 48 + 4 = 54 bytes, rationals from 68 + 54 = 122.
        let dms = |v: f64| {
            let s = (v * 3600.0 * 100.0).round() as u32;
            [(s / 360_000, 1), ((s / 6000) % 60, 1), (s % 6000, 100)]
        };
        if let Some((lat, lon)) = position {
            ifd0(
                &mut t,
                &[(1, 2, 2, u32::from(b'N')), (2, 5, 3, 122), (3, 2, 2, u32::from(b'E')), (4, 5, 3, 146)],
            );
            for (n, d) in dms(lat).into_iter().chain(dms(lon)) {
                t.extend_from_slice(&n.to_le_bytes());
                t.extend_from_slice(&(d as u32).to_le_bytes());
            }
        } else {
            ifd0(&mut t, &[]);
        }
        let mut app1 = b"Exif\0\0".to_vec();
        app1.extend_from_slice(&t);
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
        out.extend_from_slice(&((app1.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(&app1);
        out.extend_from_slice(&[0xFF, 0xDA, 0, 2, 0xFF, 0xD9]);
        out
    }

    #[test]
    fn time_and_position() {
        let p = read(&jpeg(true, Some((51.0005, 9.5005))));
        assert!(p.jpeg && p.time);
        let c = p.position.unwrap();
        assert!((c.y - 51.0005).abs() < 1e-5 && (c.x - 9.5005).abs() < 1e-5, "{c:?}");
        let p = read(&jpeg(false, None));
        assert!(p.jpeg && !p.time && p.position.is_none());
        assert!(!read(b"\x89PNG\r\n").jpeg);
    }

    #[test]
    fn damaged_exif_never_panics() {
        let good = jpeg(true, Some((51.0, 9.5)));
        for cut in 0..good.len() {
            let _ = read(&good[..cut]);
        }
        for i in 4..good.len() {
            let mut b = good.clone();
            b[i] ^= 0xFF;
            let _ = read(&b);
        }
    }
}
