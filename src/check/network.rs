//! Whether the network hangs together: lengths, reserves, line ends, and where lines and points lie.

use std::collections::BTreeMap;

use super::{At, Findings, Rule, integer};
use crate::geo::{self, Grid, Segments};
use crate::plan::{Coord, Feature, Geometry, Layer};
use crate::spec::{Edition, LayerKind};

use LayerKind::*;

/// How far apart two positions may be, in metres, and still count as the same place: a line end and a point, or two
/// points at one site.
pub const SAME_PLACE: f64 = 2.0;

/// The single point of a feature, if it has one in Germany.
fn point(feature: &Feature) -> Option<Coord> {
    match &feature.geometry {
        Some(Geometry::Points(points)) if points.len() == 1 && geo::in_germany(points[0]) => Some(points[0]),
        _ => None,
    }
}

/// The parts of a line feature, if they all lie in Germany.
fn lines(feature: &Feature) -> &[Vec<Coord>] {
    match &feature.geometry {
        Some(Geometry::Lines(parts)) if parts.iter().flatten().all(|c| geo::in_germany(*c)) => parts,
        _ => &[],
    }
}

fn drawn(feature: &Feature) -> f64 {
    lines(feature).iter().map(|l| geo::length(l)).sum()
}

pub(super) fn check(layers: &BTreeMap<LayerKind, &Layer>, edition: Edition, out: &mut Findings) {
    // Every site, and apart the housings and connection points, so a look-up for them meets only them.
    let (mut sites, mut housings, mut connection_points) = (Grid::new(), Grid::new(), Grid::new());
    if let Some(&layer) = layers.get(&Facilities) {
        let art = layer.column("art");
        for (i, f) in layer.features.iter().enumerate() {
            if let Some(c) = point(f) {
                sites.insert(c, ());
                match integer(f.at(art)) {
                    Some(30) => housings.insert(c, ()),
                    Some(16) => connection_points.insert(c, i),
                    _ => {}
                }
            }
        }
        let at = At::new(layer, Facilities, edition);
        for (i, f) in layer.features.iter().enumerate() {
            let (Some(art), Some(c)) = (integer(f.at(art)), point(f)) else { continue };
            // 5.1: a distributor (11–14) is housed; 6.0 no longer says so.
            if edition == Edition::V5_1
                && (11..=14).contains(&art)
                && housings.near(c, SAME_PLACE).next().is_none()
            {
                out.push(at.finding(
                    Rule::HousingMissing,
                    Some("art"),
                    Some(i),
                    "Netzverteiler ohne Gehäuse (art 30) am selben Standort",
                ));
            }
            if art == 16 && connection_points.near(c, SAME_PLACE).any(|&j| j != i) {
                out.push(at.finding(
                    Rule::SeveralConnectionPoints,
                    Some("art"),
                    Some(i),
                    "mehrere HÜP/ApL (art 16) am selben Standort",
                ));
            }
        }
    }

    lengths(layers, edition, out);

    if layers.contains_key(&Facilities) {
        for kind in [Trenches, Ducts, Connections] {
            if let Some(&layer) = layers.get(&kind) {
                loose_ends(&At::new(layer, kind, edition), &sites, out);
            }
        }
    }
    if edition == Edition::V5_1 {
        along_routes(layers, BUDGET, out);
    }
}

fn lengths(layers: &BTreeMap<LayerKind, &Layer>, edition: Edition, out: &mut Findings) {
    if let Some(&layer) = layers.get(&Connections) {
        let at = At::new(layer, Connections, edition);
        let (kind, length) = (layer.column("verb_art"), layer.column("lae_kabel"));
        let (all, reserve) = (layer.column("anzahl_f_a"), layer.column("f_a_reserv"));
        for (i, f) in layer.features.iter().enumerate() {
            // A radio link (5.1 verb_art 4) has no cable length.
            if integer(f.at(kind)) != Some(4) {
                too_short(&at, i, "lae_kabel", f.at(length).as_number(), drawn(f), 1, out);
            }
            if let (Some(all), Some(reserve)) = (integer(f.at(all)), integer(f.at(reserve)))
                && reserve > all
            {
                out.push(at.finding(
                    Rule::ReserveTooLarge,
                    Some("f_a_reserv"),
                    Some(i),
                    format!("Reserve {reserve} größer als anzahl_f_a {all}"),
                ));
            }
        }
    }
    if let Some(&layer) = layers.get(&Ducts) {
        let at = At::new(layer, Ducts, edition);
        let (count, length) = (layer.column("anzahl"), layer.column("lae_lr"));
        let (per, reserve) = (layer.column("lr_anzahl"), layer.column("lr_reserv"));
        for (i, f) in layer.features.iter().enumerate() {
            let bundles = integer(f.at(count)).unwrap_or(1).max(1);
            if edition == Edition::V5_1 {
                too_short(&at, i, "lae_lr", f.at(length).as_number(), drawn(f), bundles, out);
            }
            // lr_reserv counts the spare tubes of all bundles of the line.
            if let (Some(per), Some(reserve)) = (integer(f.at(per)), integer(f.at(reserve))) {
                let all = per.saturating_mul(bundles);
                if reserve > all {
                    out.push(at.finding(
                        Rule::ReserveTooLarge,
                        Some("lr_reserv"),
                        Some(i),
                        format!("Reserve {reserve} größer als lr_anzahl mal anzahl ({all})"),
                    ));
                }
            }
        }
    }
    if edition == Edition::V6_0
        && let Some(&layer) = layers.get(&SharedLaying)
    {
        let at = At::new(layer, SharedLaying, edition);
        let length = layer.column("lae_mit");
        for (i, f) in layer.features.iter().enumerate() {
            too_short(&at, i, "lae_mit", f.at(length).as_number(), drawn(f), 1, out);
        }
    }
}

/// A given length shorter than the line drawn, times the lines it stands for. A metre and one percent are allowed for
/// rounding. An error for 5.1 `lae_kabel`; a warning otherwise, where the text implies it but does not say it.
fn too_short(
    at: &At<'_>,
    i: usize,
    field: &str,
    given: Option<f64>,
    drawn: f64,
    times: i64,
    out: &mut Findings,
) {
    let Some(given) = given else { return };
    let expected = drawn * times as f64;
    if drawn == 0.0 || given >= expected * 0.99 - 1.0 {
        return;
    }
    let message = if times > 1 {
        format!("{given} m, die Linie mit {drawn:.1} m mal anzahl {times} ergibt {expected:.1} m")
    } else {
        format!("{given} m, kürzer als die Linie mit {drawn:.1} m")
    };
    let finding = at.finding(Rule::LengthTooShort, Some(field), Some(i), message);
    out.push(if field == "lae_kabel" && at.edition == Edition::V5_1 { finding } else { finding.warning() });
}

fn loose_ends(at: &At<'_>, sites: &Grid<()>, out: &mut Findings) {
    let mut vertices: Grid<usize> = Grid::new();
    for (i, f) in at.layer.features.iter().enumerate() {
        for c in lines(f).iter().flatten() {
            vertices.insert(*c, i);
        }
    }
    for (i, f) in at.layer.features.iter().enumerate() {
        // A closed line has no end.
        let ends = lines(f)
            .iter()
            .filter_map(|part| Some([*part.first()?, *part.last()?]))
            .filter(|[first, last]| first != last)
            .flatten();
        // Each loose end is named with its position, so findings of trench, duct and cable at one place match.
        for end in ends {
            let at_site = sites.near(end, SAME_PLACE).next().is_some();
            let at_line = vertices.near(end, SAME_PLACE).any(|&j| j != i);
            if !at_site && !at_line {
                out.push(at.finding_at(
                    Rule::LooseEnd,
                    i,
                    end,
                    "Linienende ohne Punkt aus Bauten und Netztechnik und ohne Anschluss an eine andere Linie",
                ));
            }
        }
    }
}

/// How far a line may lie from its route and still run along it, in metres.
const ALONG: f64 = 5.0;
/// A line is off its route when more than this share of it is, and more than [`OFF_ROUTE_METRES`].
const OFF_ROUTE_SHARE: f64 = 0.2;
const OFF_ROUTE_METRES: f64 = 10.0;
/// The most route pieces indexed, and the most distances measured; past either the check is skipped and says so.
const BUDGET: Budget = Budget { pieces: 5_000_000, work: 200_000_000 };

#[derive(Clone, Copy)]
struct Budget {
    pieces: usize,
    work: usize,
}

/// 5.1: a cable lies in a duct or a trench, a duct in a trench. Reviewers ask about a line that runs elsewhere: a
/// clear offset between the layers, or a new connection without a duct (checklist of the authority, 2025-07-01).
fn along_routes(layers: &BTreeMap<LayerKind, &Layer>, budget: Budget, out: &mut Findings) {
    let routes = |kinds: &[LayerKind]| -> Option<Result<Segments, ()>> {
        let present: Vec<&Layer> = kinds.iter().filter_map(|k| layers.get(k).copied()).collect();
        if present.is_empty() {
            return None;
        }
        let mut segments = Segments::new(budget.pieces);
        for layer in present {
            for f in &layer.features {
                for part in lines(f) {
                    if !segments.insert(part) {
                        return Some(Err(()));
                    }
                }
            }
        }
        Some(Ok(segments))
    };
    let checks: [(LayerKind, &[LayerKind], &str); 2] = [
        (
            Connections,
            &[Ducts, Trenches],
            "verläuft nicht entlang eines Leerrohrs oder Trassenabschnitts (Verbindung ohne Leerrohr oder deutlicher \
             Versatz)",
        ),
        (Ducts, &[Trenches], "verläuft nicht entlang eines Trassenabschnitts (deutlicher Versatz)"),
    ];
    for (kind, along, message) in checks {
        let Some(&layer) = layers.get(&kind) else { continue };
        let at = At::new(layer, kind, Edition::V5_1);
        let segments = match routes(along) {
            None => continue,
            Some(Ok(segments)) => segments,
            Some(Err(())) => {
                out.push(at.finding(
                    Rule::CheckSkipped,
                    None,
                    None,
                    format!(
                        "Verlauf entlang der Trassen nicht geprüft: mehr als {} Linienstücke",
                        budget.pieces
                    ),
                ));
                continue;
            }
        };
        let radio = layer.column("verb_art");
        let mut work = budget.work;
        'features: for (i, f) in layer.features.iter().enumerate() {
            if kind == Connections && integer(f.at(radio)) == Some(4) {
                continue;
            }
            let (mut total, mut off) = (0.0, 0.0);
            for part in lines(f) {
                for w in part.windows(2) {
                    let Some((length, uncovered)) = segments.uncovered(w[0], w[1], ALONG, &mut work) else {
                        out.push(at.finding(
                            Rule::CheckSkipped,
                            None,
                            None,
                            "Verlauf entlang der Trassen nicht zu Ende geprüft: Netz zu groß für diese Prüfung",
                        ));
                        break 'features;
                    };
                    total += length;
                    off += uncovered;
                }
            }
            if off > OFF_ROUTE_METRES && off > total * OFF_ROUTE_SHARE {
                out.push(at.finding(Rule::NotAlongRoute, None, Some(i), message));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::plan::{Crs, Format, Value};

    fn layer(name: &str, field: &str, lines: &[[(f64, f64); 2]]) -> Layer {
        let fields: Arc<[String]> = vec![field.to_string()].into();
        let features = lines
            .iter()
            .map(|line| {
                let mut f = Feature::new(fields.clone());
                f.set(field, Value::Integer(1));
                f.geometry = Some(Geometry::Lines(vec![line.iter().map(|&(x, y)| Coord { x, y }).collect()]));
                f
            })
            .collect();
        Layer::new(name, Format::GeoJson, Crs::Etrs89, fields, features)
    }

    fn skipped(budget: Budget) -> Vec<String> {
        let trenches = layer("Trassenbau", "trassenb", &[[(9.5, 51.0), (9.51, 51.0)]]);
        let ducts = layer("Leerrohre", "lr_art", &[[(9.5, 51.0), (9.51, 51.0)], [(9.5, 51.0), (9.51, 51.0)]]);
        let layers = BTreeMap::from([(Trenches, &trenches), (Ducts, &ducts)]);
        let mut out = Findings::new();
        along_routes(&layers, budget, &mut out);
        out.list.iter().filter(|f| f.rule == Rule::CheckSkipped).map(|f| f.message.clone()).collect()
    }

    #[test]
    fn a_check_over_budget_says_so() {
        assert!(skipped(BUDGET).is_empty());
        // A trench of 700 m is 14 pieces of 50 m.
        assert_eq!(
            skipped(Budget { pieces: 5, work: BUDGET.work }),
            ["Verlauf entlang der Trassen nicht geprüft: mehr als 5 Linienstücke"]
        );
        assert_eq!(
            skipped(Budget { pieces: BUDGET.pieces, work: 3 }),
            ["Verlauf entlang der Trassen nicht zu Ende geprüft: Netz zu groß für diese Prüfung"]
        );
    }
}
