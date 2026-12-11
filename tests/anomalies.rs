//! What reviewers ask about beyond the text (checklist of the authority, 2025-07-01): always warnings.

use fibreplan::{Coord, Edition, Geometry, Layer, LayerKind, Phase, Plan, Rule, Severity, Value, check};

fn plan(file: &[u8]) -> Plan {
    Plan::from_zip(file).unwrap()
}

fn layer(plan: &mut Plan, edition: Edition, kind: LayerKind) -> &mut Layer {
    plan.layers.iter_mut().find(|l| l.kind(edition) == Some(kind)).unwrap()
}

/// Moves a line north by some metres.
fn shift(layer: &mut Layer, index: usize, metres: f64) {
    let Some(Geometry::Lines(parts)) = &mut layer.features[index].geometry else { panic!() };
    for c in parts.iter_mut().flatten() {
        c.y += metres / 110_574.0;
    }
}

fn warnings(plan: &Plan, edition: Edition) -> Vec<(Rule, Option<LayerKind>, Vec<usize>)> {
    let report = check(plan, edition, Phase::FinalReport);
    assert!(report.findings.iter().all(|f| f.severity == Severity::Warning), "{report}");
    report.findings.iter().map(|f| (f.rule, f.kind, f.features.iter().map(|r| r.index).collect())).collect()
}

#[test]
fn a_connection_beside_its_duct() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    // 15 m off its duct and trench, running east: its ends are loose as well.
    shift(layer(&mut plan, Edition::V5_1, LayerKind::Connections), 2, 15.0);
    let got = warnings(&plan, Edition::V5_1);
    assert!(got.contains(&(Rule::NotAlongRoute, Some(LayerKind::Connections), vec![2])), "{got:?}");
    // 3 m is a digitising offset, not a finding.
    let mut plan = self::plan(include_bytes!("data/plan.zip"));
    shift(layer(&mut plan, Edition::V5_1, LayerKind::Connections), 2, 3.0);
    assert!(!warnings(&plan, Edition::V5_1).iter().any(|w| w.0 == Rule::NotAlongRoute));
}

#[test]
fn a_duct_beside_its_trench() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    let trenches = layer(&mut plan, Edition::V5_1, LayerKind::Trenches);
    shift(trenches, 2, 30.0);
    let got = warnings(&plan, Edition::V5_1);
    assert!(got.contains(&(Rule::NotAlongRoute, Some(LayerKind::Ducts), vec![2])), "{got:?}");
}

#[test]
fn a_radio_link_needs_no_duct() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    let connections = layer(&mut plan, Edition::V5_1, LayerKind::Connections);
    shift(connections, 2, 40.0);
    connections.features[2].set("verb_art", Value::Integer(4));
    assert!(!warnings(&plan, Edition::V5_1).iter().any(|w| w.0 == Rule::NotAlongRoute));
}

#[test]
fn two_connection_points_at_one_building() {
    for (file, edition) in [
        (&include_bytes!("data/plan.zip")[..], Edition::V5_1),
        (include_bytes!("data/plan-6.0.zip"), Edition::V6_0),
    ] {
        let mut plan = plan(file);
        let facilities = layer(&mut plan, edition, LayerKind::Facilities);
        let last = facilities.features.len() - 1;
        let mut second = facilities.features[last].clone();
        let id = if edition == Edition::V5_1 { "id" } else { "b_n_id" };
        second.set(id, if edition == Edition::V5_1 { Value::Integer(99) } else { Value::text("BN-99") });
        second.geometry = Some(Geometry::Points(vec![Coord { x: 9.503, y: 51.001 + 1.0 / 110_574.0 }]));
        facilities.features.push(second);
        let got = warnings(&plan, edition);
        assert_eq!(got, [(Rule::SeveralConnectionPoints, Some(LayerKind::Facilities), vec![last, last + 1])]);
    }
}

#[test]
fn ids_need_not_start_at_one_nor_follow_each_other() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    let trenches = layer(&mut plan, Edition::V5_1, LayerKind::Trenches);
    for (f, id) in trenches.features.iter_mut().zip([907, 13, 500]) {
        f.set("id", Value::Integer(id));
    }
    assert!(check(&plan, Edition::V5_1, Phase::FinalReport).findings.is_empty());
}
