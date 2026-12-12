//! Distances on the GRS 80 ellipsoid, which ETRS89 uses (WGS84 differs by less than a millimetre in length), and
//! indexes for positions and lines near each other.

use crate::plan::Coord;

const A: f64 = 6_378_137.0;
const F: f64 = 1.0 / 298.257_222_101;
const B: f64 = A * (1.0 - F);

/// The geodesic distance in metres (Vincenty's inverse formula).
pub(crate) fn distance(p: Coord, q: Coord) -> f64 {
    if p == q {
        return 0.0;
    }
    let l = (q.x - p.x).to_radians();
    let u1 = ((1.0 - F) * p.y.to_radians().tan()).atan();
    let u2 = ((1.0 - F) * q.y.to_radians().tan()).atan();
    let (sin_u1, cos_u1) = u1.sin_cos();
    let (sin_u2, cos_u2) = u2.sin_cos();
    let mut lambda = l;
    for _ in 0..100 {
        let (sin_l, cos_l) = lambda.sin_cos();
        let sin_sigma =
            ((cos_u2 * sin_l).powi(2) + (cos_u1 * sin_u2 - sin_u1 * cos_u2 * cos_l).powi(2)).sqrt();
        if sin_sigma == 0.0 {
            return 0.0;
        }
        let cos_sigma = sin_u1 * sin_u2 + cos_u1 * cos_u2 * cos_l;
        let sigma = sin_sigma.atan2(cos_sigma);
        let sin_alpha = cos_u1 * cos_u2 * sin_l / sin_sigma;
        let cos2_alpha = 1.0 - sin_alpha * sin_alpha;
        let cos_2sm = if cos2_alpha == 0.0 { 0.0 } else { cos_sigma - 2.0 * sin_u1 * sin_u2 / cos2_alpha };
        let c = F / 16.0 * cos2_alpha * (4.0 + F * (4.0 - 3.0 * cos2_alpha));
        let previous = lambda;
        lambda = l
            + (1.0 - c)
                * F
                * sin_alpha
                * (sigma + c * sin_sigma * (cos_2sm + c * cos_sigma * (-1.0 + 2.0 * cos_2sm * cos_2sm)));
        if (lambda - previous).abs() < 1e-12 {
            let u2 = cos2_alpha * (A * A - B * B) / (B * B);
            let a = 1.0 + u2 / 16384.0 * (4096.0 + u2 * (-768.0 + u2 * (320.0 - 175.0 * u2)));
            let b = u2 / 1024.0 * (256.0 + u2 * (-128.0 + u2 * (74.0 - 47.0 * u2)));
            let delta = b
                * sin_sigma
                * (cos_2sm
                    + b / 4.0
                        * (cos_sigma * (-1.0 + 2.0 * cos_2sm * cos_2sm)
                            - b / 6.0
                                * cos_2sm
                                * (-3.0 + 4.0 * sin_sigma * sin_sigma)
                                * (-3.0 + 4.0 * cos_2sm * cos_2sm)));
            return B * a * (sigma - delta);
        }
    }
    // Nearly antipodal points, which a plan in Germany never has: a sphere is close enough.
    let (dy, dx) = ((q.y - p.y).to_radians(), (q.x - p.x).to_radians());
    let h =
        (dy / 2.0).sin().powi(2) + p.y.to_radians().cos() * q.y.to_radians().cos() * (dx / 2.0).sin().powi(2);
    2.0 * 6_371_008.8 * h.sqrt().asin()
}

/// The length of a line in metres.
pub(crate) fn length(line: &[Coord]) -> f64 {
    line.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// Whether a position lies in or near Germany: a plan in degrees of ETRS89 must.
pub(crate) fn in_germany(c: Coord) -> bool {
    (5.5..=15.6).contains(&c.x) && (47.2..=55.1).contains(&c.y)
}

/// Positions near each other, found through a grid of cells 7 to 11 m wide: a look-up within [`SAME_PLACE`]
/// (2 m) meets nine cells, so even a dense town centre leaves few candidates.
///
/// [`SAME_PLACE`]: crate::SAME_PLACE
pub(crate) struct Grid<T> {
    cells: std::collections::HashMap<(i64, i64), Vec<(Coord, T)>>,
}

/// The cell of [`Segments`], in degrees: about 70 by 110 m in Germany.
const CELL: f64 = 0.001;
/// The cell of [`Grid`], in degrees: about 7 by 11 m in Germany.
const POINT_CELL: f64 = 0.0001;

/// The most positions one look-up of [`Grid::near`] examines.
const CANDIDATES: usize = 4096;

fn cell(c: Coord) -> (i64, i64) {
    cell_of(c, CELL)
}

fn cell_of(c: Coord, size: f64) -> (i64, i64) {
    ((c.x / size).floor() as i64, (c.y / size).floor() as i64)
}

impl<T> Grid<T> {
    pub(crate) fn new() -> Grid<T> {
        Grid { cells: std::collections::HashMap::new() }
    }

    pub(crate) fn insert(&mut self, c: Coord, value: T) {
        self.cells.entry(cell_of(c, POINT_CELL)).or_default().push((c, value));
    }

    /// Everything within `metres` of `c`; `metres` must stay well below the cell width.
    ///
    /// At most [`CANDIDATES`] positions are looked at: a real plan never has that many within twenty metres, and a
    /// crafted one with a million points at one place stays linear.
    pub(crate) fn near(&self, c: Coord, metres: f64) -> impl Iterator<Item = &T> {
        let (cx, cy) = cell_of(c, POINT_CELL);
        (cx - 1..=cx + 1)
            .flat_map(move |x| (cy - 1..=cy + 1).map(move |y| (x, y)))
            .filter_map(|k| self.cells.get(&k))
            .flatten()
            .take(CANDIDATES)
            .filter(move |(p, _)| distance(*p, c) <= metres)
            .map(|(_, v)| v)
    }
}

/// Metres per degree of latitude, and of longitude at the equator, close enough for distances of a few metres.
const METRES_PER_DEGREE_Y: f64 = 110_574.0;
const METRES_PER_DEGREE_X: f64 = 111_320.0;

/// A position in metres east and north of `origin`, on a plane: within 0.1 % over a hundred metres.
fn local(origin: Coord, c: Coord) -> (f64, f64) {
    let x = (c.x - origin.x) * METRES_PER_DEGREE_X * origin.y.to_radians().cos();
    let y = (c.y - origin.y) * METRES_PER_DEGREE_Y;
    (x, y)
}

/// The distance in metres from `p` to the segment `a`–`b`.
pub(crate) fn to_segment(p: Coord, a: Coord, b: Coord) -> f64 {
    let (ax, ay) = local(p, a);
    let (bx, by) = local(p, b);
    let (dx, dy) = (bx - ax, by - ay);
    let squared = dx * dx + dy * dy;
    let t = if squared == 0.0 { 0.0 } else { (-(ax * dx + ay * dy) / squared).clamp(0.0, 1.0) };
    (ax + t * dx).hypot(ay + t * dy)
}

fn between(a: Coord, b: Coord, t: f64) -> Coord {
    Coord { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t }
}

/// Line segments cut into pieces of at most [`PIECE`] metres, each with a tag, found through the same grid as
/// [`Grid`].
pub(crate) struct Segments<T> {
    cells: std::collections::HashMap<(i64, i64), Vec<usize>>,
    pieces: Vec<(Coord, Coord, T)>,
    budget: usize,
}

/// The longest piece in metres: shorter than a cell is wide, so a piece touches at most four cells.
const PIECE: f64 = 50.0;
/// The longest stretch one sample stands for, in metres.
const SAMPLE: f64 = 10.0;

/// Points along the segment `a`–`b`, at most [`SAMPLE`] metres apart, each with the length it stands for.
pub(crate) fn samples(a: Coord, b: Coord) -> impl Iterator<Item = (Coord, f64)> {
    let length = distance(a, b);
    let n = (length / SAMPLE).ceil().max(1.0) as usize;
    (0..n).map(move |k| (between(a, b, (k as f64 + 0.5) / n as f64), length / n as f64))
}

impl<T: Copy> Segments<T> {
    pub(crate) fn new(budget: usize) -> Segments<T> {
        Segments { cells: std::collections::HashMap::new(), pieces: Vec::new(), budget }
    }

    /// Adds a line; `false` once more pieces than the budget would be needed.
    pub(crate) fn insert(&mut self, line: &[Coord], tag: T) -> bool {
        for w in line.windows(2) {
            let n = (distance(w[0], w[1]) / PIECE).ceil().max(1.0);
            if n > (self.budget - self.pieces.len()) as f64 {
                return false;
            }
            let n = n as usize;
            for k in 0..n {
                let (a, b) = (
                    between(w[0], w[1], k as f64 / n as f64),
                    between(w[0], w[1], (k + 1) as f64 / n as f64),
                );
                let index = self.pieces.len();
                self.pieces.push((a, b, tag));
                let ((x0, y0), (x1, y1)) = (cell(a), cell(b));
                for x in x0.min(x1)..=x0.max(x1) {
                    for y in y0.min(y1)..=y0.max(y1) {
                        self.cells.entry((x, y)).or_default().push(index);
                    }
                }
            }
        }
        true
    }

    /// Whether a piece whose tag `accept`s lies within `metres` of `p`; `None` once `work` (pieces measured against)
    /// runs out.
    pub(crate) fn covers(
        &self,
        p: Coord,
        metres: f64,
        work: &mut usize,
        accept: impl Fn(T) -> bool,
    ) -> Option<bool> {
        let (cx, cy) = cell(p);
        for i in (cx - 1..=cx + 1)
            .flat_map(|x| (cy - 1..=cy + 1).map(move |y| (x, y)))
            .filter_map(|k| self.cells.get(&k))
            .flatten()
        {
            let (a, b, tag) = self.pieces[*i];
            if !accept(tag) {
                continue;
            }
            *work = work.checked_sub(1)?;
            if to_segment(p, a, b) <= metres {
                return Some(true);
            }
        }
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dense_area_hides_no_neighbour() {
        // 5,000 vertices within 100 m, and the one 1 m away from the look-up is found.
        let mut grid = Grid::new();
        for i in 0..5_000 {
            let f = f64::from(i);
            grid.insert(Coord { x: 9.5 + (f % 70.0) * 0.00001, y: 51.0 + (f / 70.0).floor() * 0.00001 }, i);
        }
        let probe = Coord { x: 9.5007, y: 51.0007 };
        grid.insert(Coord { x: 9.50071, y: 51.0007 }, 99_999);
        assert!(grid.near(probe, 2.0).any(|&i| i == 99_999));
    }

    #[test]
    fn known_distances() {
        // Along a meridian one degree of latitude near 51° N is 111.25 km on GRS 80.
        let d = distance(Coord { x: 10.0, y: 50.5 }, Coord { x: 10.0, y: 51.5 });
        assert!((d - 111_251.0).abs() < 5.0, "{d}");
        // 0.001° east at 52° N: about 68.6 m.
        let d = distance(Coord { x: 13.0, y: 52.0 }, Coord { x: 13.001, y: 52.0 });
        assert!((d - 68.69).abs() < 0.1, "{d}");
    }

    #[test]
    fn segments() {
        let a = Coord { x: 9.5, y: 51.0 };
        let b = Coord { x: 9.502, y: 51.0 };
        // 3 m north of the middle of a 140 m segment.
        let p = Coord { x: 9.501, y: 51.0 + 3.0 / METRES_PER_DEGREE_Y };
        assert!((to_segment(p, a, b) - 3.0).abs() < 0.01);
        let mut s = Segments::new(100);
        assert!(s.insert(&[a, b], 'a'));
        assert_eq!(s.pieces.len(), 3);
        let off = |s: &Segments<char>, from: Coord, to: Coord, accept: char, work: &mut usize| {
            samples(from, to).try_fold(0.0, |off, (p, m)| {
                Some(if s.covers(p, 5.0, work, |t| t == accept)? { off } else { off + m })
            })
        };
        assert_eq!(off(&s, a, b, 'a', &mut 1000), Some(0.0));
        // Pieces of another tag count neither as cover nor as work.
        assert!((off(&s, a, b, 'b', &mut 0).unwrap() - distance(a, b)).abs() < 0.01);
        let shifted = |c: Coord| Coord { x: c.x, y: c.y + 20.0 / METRES_PER_DEGREE_Y };
        assert!((off(&s, shifted(a), shifted(b), 'a', &mut 1000).unwrap() - distance(a, b)).abs() < 0.5);
        assert!(off(&s, shifted(a), shifted(b), 'a', &mut 3).is_none());
        assert!(!Segments::new(2).insert(&[a, b], ()));
    }
}
