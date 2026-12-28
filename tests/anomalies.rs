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
        // Fed like the others, so only its place is a finding.
        if edition == Edition::V5_1 {
            second.set("id_tech", Value::Integer(4));
            facilities.features.push(second);
        } else {
            facilities.features.push(second);
            let links = layer(&mut plan, edition, LayerKind::FacilityLinks);
            let mut row = links.features[0].clone();
            row.set("bn_id_an", Value::text("BN-99"));
            links.features.push(row);
        }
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

/// The rules that warn in a 5.1 plan, with the objects named.
fn found(plan: &Plan, rule: Rule) -> Vec<Vec<usize>> {
    warnings(plan, Edition::V5_1).into_iter().filter(|w| w.0 == rule).map(|w| w.2).collect()
}

/// Adds a field to a layer, empty in every feature.
fn add_field(layer: &mut Layer, field: &str) {
    let mut fields = layer.fields.to_vec();
    fields.push(field.to_string());
    layer.fields = fields.into();
    for f in &mut layer.features {
        f.set(field, Value::Null);
    }
}

/// The invented plan with the second duct gone: the second cable runs in its trench without a duct.
fn without_duct() -> Plan {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    layer(&mut plan, Edition::V5_1, LayerKind::Ducts).features.remove(1);
    plan
}

#[test]
fn a_new_connection_without_a_duct() {
    let plan = without_duct();
    assert_eq!(found(&plan, Rule::NoDuct), [vec![1]]);
    // In its trench, it is not off its route.
    assert!(found(&plan, Rule::NotAlongRoute).is_empty());
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    let finding = report.findings.iter().find(|f| f.rule == Rule::NoDuct).unwrap();
    assert!(finding.features[0].position.is_some());
    assert!(
        report.to_string().contains("ohne Leerrohr; bei oberirdischer Verlegung in v_a_sonst angeben"),
        "{report}"
    );
}

#[test]
fn an_existing_cable_a_radio_link_and_an_overhead_cable_need_no_duct() {
    for (field, value) in [
        ("zustand", Value::Integer(2)),
        ("verb_art", Value::Integer(4)),
        ("v_a_sonst", Value::text("Oberirdisch an Masten")),
        ("v_a_sonst", Value::text("Freileitung")),
    ] {
        let mut plan = without_duct();
        layer(&mut plan, Edition::V5_1, LayerKind::Connections).features[1].set(field, value);
        assert!(found(&plan, Rule::NoDuct).is_empty(), "{field}");
    }
    // A trench marked as overhead laying (verfahren 10, fakultative GIS-NB 4.1) carries the cable.
    let mut plan = without_duct();
    let trenches = layer(&mut plan, Edition::V5_1, LayerKind::Trenches);
    add_field(trenches, "verfahren");
    trenches.features[1].set("verfahren", Value::Integer(10));
    assert!(found(&plan, Rule::NoDuct).is_empty());
}

#[test]
fn without_any_duct_layer_no_duct_is_asked_about() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    plan.layers.retain(|l| l.kind(Edition::V5_1) != Some(LayerKind::Ducts));
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    assert!(!report.findings.iter().any(|f| f.rule == Rule::NoDuct), "{report}");
}

#[test]
fn a_trench_where_a_duct_already_lies() {
    for existing in [1, 3, 4] {
        let mut plan = plan(include_bytes!("data/plan.zip"));
        layer(&mut plan, Edition::V5_1, LayerKind::Ducts).features[2]
            .set("zustand", Value::Integer(existing));
        assert_eq!(found(&plan, Rule::TrenchOverExistingDuct), [vec![2]], "zustand {existing}");
    }
    // A new duct beside the existing one needs the trench.
    let mut plan = plan(include_bytes!("data/plan.zip"));
    let ducts = layer(&mut plan, Edition::V5_1, LayerKind::Ducts);
    let mut old = ducts.features[2].clone();
    old.set("zustand", Value::Integer(1));
    old.set("id", Value::Integer(99));
    ducts.features.push(old);
    assert!(found(&plan, Rule::TrenchOverExistingDuct).is_empty());
    // A duct of unknown state (zustand is required only from phase 3) is neither.
    let mut plan = self::plan(include_bytes!("data/plan.zip"));
    layer(&mut plan, Edition::V5_1, LayerKind::Ducts).features[2].set("zustand", Value::Null);
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    assert!(!report.findings.iter().any(|f| f.rule == Rule::TrenchOverExistingDuct), "{report}");
}

#[test]
fn edition_6_0_allows_cables_in_trenches() {
    // 6.0 2.5.4: Trasse_Verbindung is meant for directly buried and overhead cables.
    let mut plan = plan(include_bytes!("data/plan-6.0.zip"));
    let ducts = layer(&mut plan, Edition::V6_0, LayerKind::Ducts);
    for f in &mut ducts.features {
        f.set("zustand", Value::Integer(1));
    }
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    assert!(
        !report.findings.iter().any(|f| matches!(f.rule, Rule::NoDuct | Rule::TrenchOverExistingDuct)),
        "{report}"
    );
}

#[test]
fn one_finding_per_site() {
    let mut plan = plan(include_bytes!("data/plan.zip"));
    let facilities = layer(&mut plan, Edition::V5_1, LayerKind::Facilities);
    let sites: Vec<usize> = (0..facilities.features.len())
        .filter(|&i| facilities.features[i].get("art") == &Value::Integer(16))
        .collect();
    assert!(sites.len() >= 2);
    for (n, &i) in sites.iter().enumerate() {
        let mut second = facilities.features[i].clone();
        second.set("id", Value::Integer(90 + n as i64));
        facilities.features.push(second);
    }
    let got = warnings(&plan, Edition::V5_1);
    let several: Vec<_> = got.iter().filter(|w| w.0 == Rule::SeveralConnectionPoints).collect();
    // Two sites of two HÜP/ApL each: two findings, each naming its own two.
    assert_eq!(several.len(), 2, "{got:?}");
    assert!(several.iter().all(|w| w.2.len() == 2));
}
