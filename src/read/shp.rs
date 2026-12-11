//! The geometry file of a Shapefile (.shp).

use crate::Error;
use crate::plan::{Coord, Geometry};

struct Cursor<'a> {
    b: &'a [u8],
}

impl Cursor<'_> {
    fn bytes<const N: usize>(&self, at: usize) -> Result<[u8; N], Error> {
        self.b.get(at..at.checked_add(N).ok_or_else(short)?).and_then(|s| s.try_into().ok()).ok_or_else(short)
    }
    fn i32_le(&self, at: usize) -> Result<i32, Error> {
        self.bytes(at).map(i32::from_le_bytes)
    }
    fn i32_be(&self, at: usize) -> Result<i32, Error> {
        self.bytes(at).map(i32::from_be_bytes)
    }
    fn f64_le(&self, at: usize) -> Result<f64, Error> {
        self.bytes(at).map(f64::from_le_bytes)
    }
    fn coord(&self, at: usize) -> Result<Coord, Error> {
        Ok(Coord { x: self.f64_le(at)?, y: self.f64_le(at + 8)? })
    }
}

fn short() -> Error {
    Error::Format("SHP-Datei zu kurz".into())
}

fn count(n: i32) -> Result<usize, Error> {
    usize::try_from(n).map_err(|_| Error::Format("SHP-Datei: negative Anzahl".into()))
}

/// One entry per record, in order; `None` for a null shape.
pub(crate) fn read(b: &[u8]) -> Result<Vec<Option<Geometry>>, Error> {
    let c = Cursor { b };
    if c.i32_be(0)? != 9994 {
        return Err(Error::Format("keine SHP-Datei".into()));
    }
    let mut out = Vec::new();
    let mut at = 100;
    while at + 8 <= b.len() {
        let len = count(c.i32_be(at + 4)?)?.checked_mul(2).ok_or_else(short)?;
        let content = at + 8;
        let end = content.checked_add(len).ok_or_else(short)?;
        let record = Cursor { b: b.get(content..end).ok_or_else(short)? };
        out.push(shape(&record)?);
        at = end;
    }
    Ok(out)
}

fn shape(c: &Cursor<'_>) -> Result<Option<Geometry>, Error> {
    let kind = c.i32_le(0)?;
    Ok(Some(match kind {
        0 => return Ok(None),
        1 | 11 | 21 => Geometry::Points(vec![c.coord(4)?]),
        8 | 18 | 28 => {
            let n = count(c.i32_le(36)?)?;
            if c.b.len() < n.checked_mul(16).and_then(|p| p.checked_add(40)).ok_or_else(short)? {
                return Err(short());
            }
            Geometry::Points((0..n).map(|i| c.coord(40 + 16 * i)).collect::<Result<_, _>>()?)
        }
        3 | 13 | 23 | 5 | 15 | 25 => {
            let parts = count(c.i32_le(36)?)?;
            let points = count(c.i32_le(40)?)?;
            let first = parts.checked_mul(4).and_then(|p| p.checked_add(44)).ok_or_else(short)?;
            let needed = points.checked_mul(16).and_then(|p| p.checked_add(first)).ok_or_else(short)?;
            if c.b.len() < needed {
                return Err(short());
            }
            let mut starts =
                (0..parts).map(|i| c.i32_le(44 + 4 * i).and_then(count)).collect::<Result<Vec<_>, _>>()?;
            starts.push(points);
            let rings = starts
                .windows(2)
                .map(|w| {
                    if w[0] > w[1] || w[1] > points {
                        return Err(Error::Format("SHP-Datei: Teile in falscher Reihenfolge".into()));
                    }
                    (w[0]..w[1]).map(|i| c.coord(first + 16 * i)).collect()
                })
                .collect::<Result<Vec<Vec<Coord>>, _>>()?;
            if matches!(kind, 3 | 13 | 23) { Geometry::Lines(rings) } else { Geometry::Polygons(rings) }
        }
        other => {
            return Err(Error::Format(format!("SHP-Datei: Geometrietyp {other} wird nicht unterstützt")));
        }
    }))
}
