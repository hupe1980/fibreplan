//! Whether the network hangs together: lengths, reserves, line ends, and where lines and points lie.

use std::collections::BTreeMap;

use super::{Arg, At, Findings, Key, Message, integer};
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
                out.push(at.finding(Some("art"), Some(i), Message::new(Key::HousingMissing).int("art", 30)));
            }
        }
        // One finding per site. Each HÜP/ApL is joined to the first other one at the same place, as 0.4 asked
        // whether there is any: one short look per point, however many stand together. A site is what that joins.
        let mut parent: Vec<usize> = (0..layer.features.len()).collect();
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut several = Vec::new();
        for (i, f) in layer.features.iter().enumerate() {
            if integer(f.at(art)) != Some(16) {
                continue;
            }
            let Some(c) = point(f) else { continue };
            if let Some(&j) = connection_points.near(c, SAME_PLACE).find(|&&j| j != i) {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a.max(b)] = a.min(b);
                several.push(i);
            }
        }
        let mut sites: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in several {
            let site = root(&mut parent, i);
            sites.entry(site).or_default().push(i);
        }
        for site in sites.into_values() {
            let features = site.into_iter().map(|j| at.feature_ref(j, None)).collect();
            out.push_group(at.with(
                Some("art"),
                features,
                Message::new(Key::SeveralConnectionPoints).int("art", 16),
            ));
        }
    }

    lengths(layers, edition, out);

    if layers.contains_key(&Facilities) {
        for kind in [Trenches, Ducts, Connections] {
            if let Some(&layer) = layers.get(&kind) {
                loose_ends(&At::new(layer, kind, edition), &sites, BUDGET, out);
            }
        }
    }
    if edition == Edition::V5_1 {
        along_routes(layers, BUDGET, out);
    }
}

/// The fibres of one cable of a `verb_art`, as both editions list them.
fn fibres(verb_art: i64) -> Option<i64> {
    Some(match verb_art {
        5 => 6,
        6 => 12,
        7 => 24,
        8 => 48,
        9 => 72,
        10 => 96,
        11 => 144,
        12 => 288,
        13 => 576,
        _ => return None,
    })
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
                    Some("f_a_reserv"),
                    Some(i),
                    Message::new(Key::ReserveTooLargeFibres).int("reserve", reserve).int("all", all),
                ));
            }
            // A line may stand for several cables, so a multiple fits. A count below zero is named as such.
            if let (Some(art), Some(all)) = (integer(f.at(kind)), integer(f.at(all)))
                && let Some(fibres) = fibres(art)
                && (all == 0 || all > 0 && all % fibres != 0)
            {
                let message =
                    Message::new(Key::FibreCount).int("all", all).int("art", art).int("fibres", fibres);
                out.push(at.finding(Some("anzahl_f_a"), Some(i), message));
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
                        Some("lr_reserv"),
                        Some(i),
                        Message::new(Key::ReserveTooLargeDucts).int("reserve", reserve).int("all", all),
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
    // Below zero has a finding of its own.
    if drawn == 0.0 || given < 0.0 || given >= expected * 0.99 - 1.0 {
        return;
    }
    let message = if times > 1 {
        Message::new(Key::LengthTooShortTimes).int("times", times).with("expected", Arg::Metres(expected))
    } else {
        Message::new(Key::LengthTooShort)
    };
    let message = message.with("given", Arg::Number(given)).with("drawn", Arg::Metres(drawn));
    let finding = at.finding(Some(field), Some(i), message);
    out.push(if field == "lae_kabel" && at.edition == Edition::V5_1 { finding } else { finding.warning() });
}

/// A line end is fine at a site, or on another line of the layer or another part of its own. Nearly every end lies on
/// a vertex, which the grid finds; only the rest is measured against the lines between the vertices.
fn loose_ends(at: &At<'_>, sites: &Grid<()>, budget: Budget, out: &mut Findings) {
    let parts = || {
        let features = at.layer.features.iter().enumerate();
        features.flat_map(|(i, f)| lines(f).iter().enumerate().map(move |(part, line)| ((i, part), line)))
    };
    let mut vertices: Grid<(usize, usize)> = Grid::new();
    for (tag, line) in parts() {
        for c in line {
            vertices.insert(*c, tag);
        }
    }
    let mut open = Vec::new();
    for (tag, line) in parts() {
        let (Some(&first), Some(&last)) = (line.first(), line.last()) else { continue };
        // A closed line has no end.
        if first == last {
            continue;
        }
        for end in [first, last] {
            if sites.near(end, SAME_PLACE).next().is_none()
                && !vertices.near(end, SAME_PLACE).any(|&other| other != tag)
            {
                open.push((tag, end));
            }
        }
    }
    if open.is_empty() {
        return;
    }
    let skipped = || at.finding(None, None, Message::new(Key::CheckSkippedEnds));
    let mut index = Segments::new(budget.pieces);
    if !parts().all(|(tag, line)| index.insert(line, tag)) {
        out.push(skipped());
        return;
    }
    let mut work = budget.work;
    for (tag, end) in open {
        match index.covers(end, SAME_PLACE, &mut work, |other| other != tag) {
            Some(true) => {}
            // Each loose end is named with its position, so findings of trench, duct and cable at one place match.
            Some(false) => out.push(at.finding_at(tag.0, end, Message::new(Key::LooseEnd))),
            None => {
                out.push(skipped());
                return;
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

/// What a piece of the route index is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Piece {
    /// Trassenbau; `overhead` with the optional `verfahren` 10 (fakultative GIS-NB 4.1).
    Trench { overhead: bool },
    /// Leerrohre by `zustand`: 1, 3, 4 existing; 2 new; otherwise unknown (not required in phase 2).
    Duct(State),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Existing,
    New,
    Unknown,
}

impl Piece {
    fn is_trench(self) -> bool {
        matches!(self, Piece::Trench { .. })
    }
    fn is_duct(self) -> bool {
        matches!(self, Piece::Duct(_))
    }
}

/// Whether `v_a_sonst` marks an overhead cable, as the authority's checklist advises.
fn overhead(text: Option<&str>) -> bool {
    let text = text.unwrap_or_default().to_lowercase();
    ["oberirdisch", "aufständer", "freileitung"].iter().any(|w| text.contains(w))
}

/// The length of a line off its route, and the first position off.
type Off = (f64, Option<Coord>);

/// For each of `N` measures, the length of the line that is off and the first position off; `None` once the work
/// budget runs out. `off` says for a sample which measures it is off for.
fn measure<const N: usize>(
    feature: &Feature,
    mut off: impl FnMut(Coord) -> Option<[bool; N]>,
) -> Option<(f64, [Off; N])> {
    let mut total = 0.0;
    let mut result = [(0.0, None); N];
    for part in lines(feature) {
        for w in part.windows(2) {
            for (p, metres) in geo::samples(w[0], w[1]) {
                total += metres;
                for (r, is_off) in result.iter_mut().zip(off(p)?) {
                    if is_off {
                        r.0 += metres;
                        r.1.get_or_insert(p);
                    }
                }
            }
        }
    }
    Some((total, result))
}

/// Off its route: more than [`OFF_ROUTE_METRES`] and more than [`OFF_ROUTE_SHARE`] of the line.
fn is_off(total: f64, (off, at): Off) -> Option<Coord> {
    at.filter(|_| off > OFF_ROUTE_METRES && off > total * OFF_ROUTE_SHARE)
}

/// 5.1: a cable lies in a duct or a trench, a duct in a trench. Reviewers ask (checklist of the authority, 2025-07-01)
/// about a clear offset between the layers (`NotAlongRoute`), a new connection without a duct (`NoDuct`), and new
/// civil works where a duct already lies (`TrenchOverExistingDuct`). One index of trench and duct pieces and one work
/// budget serve all three.
fn along_routes(layers: &BTreeMap<LayerKind, &Layer>, budget: Budget, out: &mut Findings) {
    let (trenches, ducts) = (layers.get(&Trenches).copied(), layers.get(&Ducts).copied());
    // The layers checked, each only with something to compare it with.
    let checked: Vec<(LayerKind, &Layer)> = [
        (Connections, trenches.is_some() || ducts.is_some()),
        (Ducts, trenches.is_some()),
        (Trenches, ducts.is_some()),
    ]
    .into_iter()
    .filter_map(|(kind, wanted)| Some((kind, *layers.get(&kind).filter(|_| wanted)?)))
    .collect();
    if checked.is_empty() {
        return;
    }

    let mut index = Segments::new(budget.pieces);
    let mut fits = true;
    if let Some(layer) = trenches {
        let method = layer.column("verfahren");
        for f in &layer.features {
            let piece = Piece::Trench { overhead: integer(f.at(method)) == Some(10) };
            fits = fits && lines(f).iter().all(|part| index.insert(part, piece));
        }
    }
    if let Some(layer) = ducts {
        let state = layer.column("zustand");
        for f in &layer.features {
            let piece = Piece::Duct(match integer(f.at(state)) {
                Some(1 | 3 | 4) => State::Existing,
                Some(2) => State::New,
                _ => State::Unknown,
            });
            fits = fits && lines(f).iter().all(|part| index.insert(part, piece));
        }
    }
    if !fits {
        for (kind, layer) in checked {
            out.push(At::new(layer, kind, Edition::V5_1).finding(
                None,
                None,
                Message::new(Key::CheckSkippedPieces).int("pieces", budget.pieces),
            ));
        }
        return;
    }

    let mut work = budget.work;
    let mut covers = |p: Coord, accept: fn(Piece) -> bool| index.covers(p, ALONG, &mut work, accept);
    for (kind, layer) in checked {
        let at = At::new(layer, kind, Edition::V5_1);
        let (art, state, other) =
            (layer.column("verb_art"), layer.column("zustand"), layer.column("v_a_sonst"));
        for (i, f) in layer.features.iter().enumerate() {
            let measured = match kind {
                Connections => {
                    // A radio link (verb_art 4) runs in no duct or trench.
                    if integer(f.at(art)) == Some(4) {
                        continue;
                    }
                    let new = ducts.is_some()
                        && integer(f.at(state)) == Some(1)
                        && !overhead(f.at(other).as_text());
                    measure(f, |p| {
                        let route = covers(p, |t| t.is_trench() || t.is_duct())?;
                        let duct =
                            !new || covers(p, |t| t.is_duct() || t == Piece::Trench { overhead: true })?;
                        Some([!route, !duct])
                    })
                }
                Ducts => measure(f, |p| Some([!covers(p, Piece::is_trench)?, false])),
                _ => measure(f, |p| {
                    let existing = covers(p, |t| t == Piece::Duct(State::Existing))?;
                    Some([false, existing && !covers(p, |t| t == Piece::Duct(State::New))?])
                }),
            };
            let Some((total, [route, second])) = measured else {
                out.push(at.finding(None, None, Message::new(Key::CheckSkippedWork)));
                return;
            };
            if let Some(p) = is_off(total, route) {
                let key = if kind == Connections { Key::NotAlongRoute } else { Key::NotAlongRouteDuct };
                out.push(at.finding_at(i, p, Message::new(key)));
            }
            if let Some(p) = is_off(total, second) {
                let key = if kind == Connections { Key::NoDuct } else { Key::TrenchOverExistingDuct };
                out.push(at.finding_at(i, p, Message::new(key)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::Rule;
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

    /// The rules found with a budget; the ducts are existing, so a full check finds the trench along them.
    fn found(budget: Budget) -> Vec<(Rule, String)> {
        let trenches = layer("Trassenbau", "trassenb", &[[(9.5, 51.0), (9.51, 51.0)]]);
        let ducts =
            layer("Leerrohre", "zustand", &[[(9.5, 51.0), (9.51, 51.0)], [(9.5, 51.0), (9.51, 51.0)]]);
        let layers = BTreeMap::from([(Trenches, &trenches), (Ducts, &ducts)]);
        let mut out = Findings::new();
        along_routes(&layers, budget, &mut out);
        out.list.iter().map(|f| (f.rule, f.message.to_string())).collect()
    }

    #[test]
    fn a_check_over_budget_says_so() {
        let rules = |budget| found(budget).into_iter().map(|(rule, _)| rule).collect::<Vec<_>>();
        assert_eq!(rules(BUDGET), [Rule::TrenchOverExistingDuct]);
        // Ducts and trenches are both checked, so both are named as left out, and nothing else is reported.
        let skipped = "Lage zu Trassen und Leerrohren nicht geprüft: mehr als 5 Linienstücke".to_string();
        assert_eq!(
            found(Budget { pieces: 5, work: BUDGET.work }),
            [(Rule::CheckSkipped, skipped.clone()), (Rule::CheckSkipped, skipped)]
        );
        // Out of work, the check stops at once: one finding.
        let unfinished =
            "Lage zu Trassen und Leerrohren nicht zu Ende geprüft: Netz zu groß für diese Prüfung";
        assert_eq!(
            found(Budget { pieces: BUDGET.pieces, work: 3 }),
            [(Rule::CheckSkipped, unfinished.to_string())]
        );
    }

    #[test]
    fn line_ends_over_budget_are_named() {
        let trenches = layer("Trassenbau", "trassenb", &[[(9.5, 51.0), (9.51, 51.0)]]);
        let keys = |budget| {
            let mut out = Findings::new();
            loose_ends(&At::new(&trenches, Trenches, Edition::V5_1), &Grid::new(), budget, &mut out);
            out.list.iter().map(|f| (f.message.key(), f.features.len())).collect::<Vec<_>>()
        };
        assert_eq!(keys(BUDGET), [(Key::LooseEnd, 2)]);
        assert_eq!(keys(Budget { pieces: 5, work: BUDGET.work }), [(Key::CheckSkippedEnds, 0)]);
    }
}
