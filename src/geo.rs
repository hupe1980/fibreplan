//! Distances on the GRS 80 ellipsoid, which ETRS89 uses.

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

/// Positions near each other, found through a grid of cells about 100 m wide.
pub(crate) struct Grid<T> {
    cells: std::collections::HashMap<(i64, i64), Vec<(Coord, T)>>,
}

const CELL: f64 = 0.001;

fn cell(c: Coord) -> (i64, i64) {
    ((c.x / CELL).floor() as i64, (c.y / CELL).floor() as i64)
}

impl<T> Grid<T> {
    pub(crate) fn new() -> Grid<T> {
        Grid { cells: std::collections::HashMap::new() }
    }

    pub(crate) fn insert(&mut self, c: Coord, value: T) {
        self.cells.entry(cell(c)).or_default().push((c, value));
    }

    /// Everything within `metres` of `c`; `metres` must stay well below the cell width.
    pub(crate) fn near(&self, c: Coord, metres: f64) -> impl Iterator<Item = &T> {
        let (cx, cy) = cell(c);
        (cx - 1..=cx + 1)
            .flat_map(move |x| (cy - 1..=cy + 1).map(move |y| (x, y)))
            .filter_map(|k| self.cells.get(&k))
            .flatten()
            .filter(move |(p, _)| distance(*p, c) <= metres)
            .map(|(_, v)| v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_distances() {
        // Along a meridian one degree of latitude near 51° N is 111.25 km on GRS 80.
        let d = distance(Coord { x: 10.0, y: 50.5 }, Coord { x: 10.0, y: 51.5 });
        assert!((d - 111_251.0).abs() < 5.0, "{d}");
        // 0.001° east at 52° N: about 68.6 m.
        let d = distance(Coord { x: 13.0, y: 52.0 }, Coord { x: 13.001, y: 52.0 });
        assert!((d - 68.69).abs() < 0.1, "{d}");
    }
}
