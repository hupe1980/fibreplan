//! Edition 5.1 against the invented plan in tests/data (see tools/make_test_plans.py).

use std::sync::Arc;
use std::time::Instant;

use fibreplan::{
    Coord, Crs, Edition, Feature, Format, Geometry, Layer, LayerKind, Phase, Plan, Report, Rule, Severity,
    Value, check, compare,
};

const V: Edition = Edition::V5_1;

fn plan() -> Plan {
    Plan::from_zip(include_bytes!("data/plan.zip")).unwrap()
}

fn layer(plan: &mut Plan, kind: LayerKind) -> &mut Layer {
    plan.layers.iter_mut().find(|l| l.kind(V) == Some(kind)).unwrap()
}

fn set(plan: &mut Plan, kind: LayerKind, index: usize, field: &str, value: Value) {
    layer(plan, kind).features[index].set(field, value);
}

fn run(plan: &Plan, phase: Phase) -> Report {
    check(plan, V, phase)
}

fn rules(plan: &Plan, phase: Phase) -> Vec<(Rule, Vec<usize>)> {
    run(plan, phase)
        .findings
        .into_iter()
        .map(|f| (f.rule, f.features.iter().map(|r| r.index).collect()))
        .collect()
}

#[test]
fn the_invented_plan_meets_every_phase() {
    let plan = plan();
    // Every layer but the optional Mitverlegung.
    assert_eq!(plan.layers.len(), 7);
    assert!(
        plan.layers
            .iter()
            .all(|l| l.kind(V).is_some() && l.crs == Crs::Etrs89 && l.format == Format::Shapefile)
    );
    for phase in Phase::ALL {
        let report = run(&plan, phase);
        assert!(report.findings.is_empty(), "{report}");
    }
}

#[test]
fn reads_what_the_files_hold() {
    let plan = plan();
    let facilities = plan.layer(V, LayerKind::Facilities).unwrap();
    assert_eq!(facilities.features.len(), 6);
    let pop = &facilities.features[0];
    assert_eq!(pop.get("art"), &Value::Integer(12));
    assert_eq!(pop.get("bezeichner"), &Value::text("PoP_001"));
    assert_eq!(pop.get("art_sonst"), &Value::Null);
    assert_eq!(pop.geometry, Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }])));
    let ducts = plan.layer(V, LayerKind::Ducts).unwrap();
    assert!(matches!(ducts.features[0].get("lae_lr"), Value::Float(f) if *f > 145.0 && *f < 146.0));
    let area = plan.layer(V, LayerKind::TenderArea).unwrap();
    assert_eq!(area.features[1].get("nr_zusatz"), &Value::text("a"));
    assert_eq!(area.features[0].get("plz"), &Value::text("99999"));
}

#[test]
fn reads_geojson() {
    let layer = Layer::from_geojson(
        "3.2.2.3 Verbindungen.geojson",
        include_bytes!("data/3.2.2.3 Verbindungen.geojson"),
    )
    .unwrap();
    assert_eq!(layer.name, "3.2.2.3 Verbindungen");
    assert_eq!(layer.kind(V), Some(LayerKind::Connections));
    assert_eq!(layer.crs, Crs::Etrs89);
    assert_eq!(layer.features.len(), 3);
    assert_eq!(layer.features[2].get("anzahl_f_a"), &Value::Integer(6));
}

#[test]
fn an_archive_as_gis_programs_export_it() {
    let plan = Plan::from_zip(include_bytes!("data/incomplete.zip")).unwrap();
    let report = run(&plan, Phase::Planning);
    let rules: Vec<_> = report.findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, [Rule::ExtraFile, Rule::PartMissing, Rule::CrsNotStated], "{report}");
    assert!(report.findings[0].message.to_string().contains("Trassenbau.cpg"));
    assert!(report.findings[1].message.to_string().ends_with("es fehlt PRJ"));
}

#[test]
fn not_an_archive() {
    assert!(Plan::from_zip(b"not a zip").is_err());
    assert!(Layer::from_geojson("x", b"{\"type\":\"Feature\"}").is_err());
}

#[test]
fn damaged_files_never_panic() {
    let zip = include_bytes!("data/plan.zip");
    for len in 0..zip.len() {
        let _ = Plan::from_zip(&zip[..len]).map(|p| check(&p, V, Phase::FinalReport));
    }
    let mut flipped = zip.to_vec();
    for i in (0..flipped.len()).step_by(7) {
        flipped[i] ^= 0x5a;
        let _ = Plan::from_zip(&flipped).map(|p| check(&p, V, Phase::FinalReport));
        flipped[i] ^= 0x5a;
    }
}

#[test]
fn empty_required_fields_are_merged_into_one_warning() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 1, "bezeichner", Value::text("  "));
    set(&mut plan, LayerKind::Facilities, 4, "bezeichner", Value::Null);
    let report = run(&plan, Phase::InterimReport);
    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!((finding.rule, finding.severity), (Rule::FieldEmpty, Severity::Warning));
    assert_eq!(finding.field.as_deref(), Some("bezeichner"));
    assert_eq!(finding.features.iter().map(|f| f.index).collect::<Vec<_>>(), [1, 4]);
    assert_eq!(
        finding.to_string(),
        "Hinweis in 3.2.1.1 Bauten und Netztechnik, bezeichner: Pflichtfeld leer: nur in Ausnahmefällen zulässig \
         – Objekt 2 (id 2), Objekt 5 (id 5)"
    );
    // bezeichner is not yet required while planning.
    assert!(run(&plan, Phase::Planning).findings.is_empty());
}

#[test]
fn values_and_types() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 0, "art", Value::Integer(20));
    set(&mut plan, LayerKind::Ducts, 0, "anzahl", Value::text("eins"));
    set(&mut plan, LayerKind::Trenches, 1, "trassenb", Value::Float(11.0));
    assert_eq!(
        rules(&plan, Phase::FinalReport),
        [(Rule::ValueNotAllowed, vec![0]), (Rule::WrongType, vec![0])]
    );
}

#[test]
fn other_needs_an_explanation() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Connections, 2, "verb_art", Value::Integer(99));
    let report = run(&plan, Phase::Planning);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].rule, Rule::ExplanationMissing);
    assert_eq!(report.findings[0].field.as_deref(), Some("v_a_sonst"));
    set(&mut plan, LayerKind::Connections, 2, "v_a_sonst", Value::text("Hybridkabel"));
    assert!(run(&plan, Phase::Planning).findings.is_empty());
}

#[test]
fn ids_are_unique() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Trenches, 2, "id", Value::Integer(1));
    assert_eq!(rules(&plan, Phase::Planning), [(Rule::DuplicateId, vec![0, 2])]);
}

#[test]
fn end_users_hang_on_network_equipment() {
    let mut plan = plan();
    set(&mut plan, LayerKind::EndUsers, 0, "id_netze", Value::Integer(77));
    set(&mut plan, LayerKind::EndUsers, 1, "id_netze", Value::Integer(2));
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(report.findings.len(), 2, "{report}");
    assert_eq!(report.findings[0].rule, Rule::UnknownReference);
    assert_eq!(report.findings[1].rule, Rule::UnexpectedReference);
    assert!(report.findings[1].message.to_string().contains("art 30"));
}

#[test]
fn feeding_must_not_go_in_circles() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 3, "id_tech", Value::Integer(5));
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(rules(&plan, Phase::FinalReport), [(Rule::ReferenceCycle, vec![3, 4])], "{report}");
    // 5.1 does not say the direction must be clear: a warning.
    assert!(report.findings.iter().all(|f| f.severity == fibreplan::Severity::Warning));
    set(&mut plan, LayerKind::Facilities, 3, "id_tech", Value::Integer(0));
    assert_eq!(rules(&plan, Phase::FinalReport), [(Rule::UnknownReference, vec![3])]);

    // Two cycles: two findings, each naming its own rows.
    set(&mut plan, LayerKind::Facilities, 3, "id_tech", Value::Integer(5));
    let own = layer(&mut plan, LayerKind::Facilities).features[0].get("id").clone();
    set(&mut plan, LayerKind::Facilities, 0, "id_tech", own);
    assert_eq!(
        rules(&plan, Phase::FinalReport),
        [(Rule::ReferenceCycle, vec![0]), (Rule::ReferenceCycle, vec![3, 4])]
    );
}

#[test]
fn lengths_and_reserves() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Connections, 0, "lae_kabel", Value::Float(100.0));
    set(&mut plan, LayerKind::Connections, 1, "f_a_reserv", Value::Integer(7));
    set(&mut plan, LayerKind::Ducts, 0, "lr_reserv", Value::Integer(13));
    set(&mut plan, LayerKind::Ducts, 1, "anzahl", Value::Integer(2));
    let report = run(&plan, Phase::FinalReport);
    let got: Vec<_> = report.findings.iter().map(|f| (f.rule, f.severity)).collect();
    assert_eq!(
        got,
        [
            (Rule::LengthTooShort, Severity::Error),
            (Rule::ReserveTooLarge, Severity::Error),
            (Rule::ReserveTooLarge, Severity::Error),
            (Rule::LengthTooShort, Severity::Warning),
        ],
        "{report}"
    );
    assert!(report.findings[0].message.to_string().starts_with("100 m, kürzer als die Linie mit 140."));
    // A radio link needs no length.
    set(&mut plan, LayerKind::Connections, 0, "verb_art", Value::Integer(4));
    assert_ne!(run(&plan, Phase::FinalReport).findings[0].field.as_deref(), Some("lae_kabel"));
}

#[test]
fn line_ends_meet_sites_or_lines() {
    let mut plan = plan();
    let line = &mut layer(&mut plan, LayerKind::Connections).features[2];
    let Some(Geometry::Lines(parts)) = &mut line.geometry else { panic!() };
    parts[0][1] = Coord { x: 9.504, y: 51.002 };
    let report = run(&plan, Phase::Planning);
    let rules: Vec<_> = report.findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, [Rule::LengthTooShort, Rule::LooseEnd, Rule::NotAlongRoute, Rule::NoDuct], "{report}");
}

#[test]
fn a_distributor_needs_a_housing() {
    let mut plan = plan();
    layer(&mut plan, LayerKind::Facilities).features.remove(2);
    let report = run(&plan, Phase::Planning);
    assert_eq!(report.findings.len(), 1, "{report}");
    assert_eq!(report.findings[0].rule, Rule::HousingMissing);
    assert_eq!(report.findings[0].features[0].id.as_deref(), Some("4"));
}

#[test]
fn geometry() {
    let mut plan = plan();
    let trench = &mut layer(&mut plan, LayerKind::Trenches).features[0];
    trench.geometry = Some(Geometry::Lines(vec![vec![Coord { x: 9.5, y: 51.0 }; 2]]));
    layer(&mut plan, LayerKind::Trenches).features[1].geometry = None;
    layer(&mut plan, LayerKind::EndUsers).features[0].geometry =
        Some(Geometry::Points(vec![Coord { x: 512_345.0, y: 5_650_000.0 }]));
    let got = rules(&plan, Phase::FinalReport);
    assert_eq!(
        got,
        [
            (Rule::OutsideGermany, vec![0]),
            (Rule::InvalidGeometry, vec![0]),
            (Rule::NoGeometry, vec![1]),
            // Without those two trenches the first two ducts run along none.
            (Rule::NotAlongRoute, vec![0, 1]),
        ]
    );
    // Metres are an error and say where; degrees across the border are a warning.
    let report = run(&plan, Phase::FinalReport);
    let metres = &report.findings[0];
    assert_eq!(metres.severity, fibreplan::Severity::Error);
    assert_eq!(metres.features[0].position, Some(Coord { x: 512_345.0, y: 5_650_000.0 }));
    assert!(report.to_string().contains("Objekt 1 bei 512345.00, 5650000.00"), "{report}");
    layer(&mut plan, LayerKind::EndUsers).features[0].geometry =
        Some(Geometry::Points(vec![Coord { x: 19.94, y: 50.06 }]));
    let report = run(&plan, Phase::FinalReport);
    let abroad = report.findings.iter().find(|f| f.rule == Rule::OutsideGermany).unwrap();
    assert_eq!(
        (abroad.severity, abroad.message.to_string().as_str()),
        (fibreplan::Severity::Warning, "Koordinaten außerhalb Deutschlands")
    );
}

#[test]
fn layers_and_fields_per_phase() {
    let mut plan = plan();
    plan.layers.retain(|l| l.kind(V) != Some(LayerKind::EndUsers));
    assert!(run(&plan, Phase::Planning).findings.is_empty());
    assert_eq!(rules(&plan, Phase::InterimReport), [(Rule::LayerMissing, vec![])]);

    let mut plan = self::plan();
    drop_field(layer(&mut plan, LayerKind::Facilities), "id_tech");
    assert!(run(&plan, Phase::InterimReport).findings.is_empty());
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(
        (report.findings[0].rule, report.findings[0].field.as_deref()),
        (Rule::FieldMissing, Some("id_tech"))
    );
}

#[test]
fn layers_are_recognised_by_their_fields() {
    let mut plan = plan();
    for layer in &mut plan.layers {
        let renamed =
            Layer::new("export_7", layer.format, layer.crs.clone(), layer.fields.clone(), Vec::new());
        assert_eq!(renamed.kind(V), layer.kind(V));
    }
    let unknown = Layer::new("Notizen", Format::Shapefile, Crs::Etrs89, vec!["text".to_string()], Vec::new());
    plan.push(unknown);
    assert_eq!(rules(&plan, Phase::Planning), [(Rule::UnknownLayer, vec![])]);
}

#[test]
fn ids_should_stay_across_phases() {
    let before = plan();
    let mut after = plan();
    layer(&mut after, LayerKind::Connections).features.remove(1);
    set(&mut after, LayerKind::Connections, 1, "id", Value::Integer(4));
    let found = compare(&before, &after, V);
    // Connection 2 is gone; connection 3 is at its place under id 4: the same object under a new id.
    assert_eq!(found.len(), 2, "{found:?}");
    let changed = found.iter().find(|f| f.rule == Rule::IdChanged).unwrap();
    assert_eq!(changed.features[0].id.as_deref(), Some("4"));
    assert_eq!(
        changed.message.text(fibreplan::Lang::En),
        "another id than in the previous submission at the same place: 3 → 4; the id is kept for the same object"
    );
    let gone = found.iter().find(|f| f.rule == Rule::IdGone).unwrap();
    let ids: Vec<_> = gone.features.iter().map(|f| f.id.clone().unwrap()).collect();
    assert_eq!(ids, ["2"]);
}

/// A layer without one of its fields, as a GIS program exports it when the field was deleted.
fn drop_field(layer: &mut Layer, name: &str) {
    let fields: Arc<[String]> = layer.fields.iter().filter(|f| *f != name).cloned().collect();
    for feature in &mut layer.features {
        let mut copy = Feature::new(fields.clone());
        for field in fields.iter() {
            copy.set(field, feature.get(field).clone());
        }
        copy.geometry = feature.geometry.take();
        *feature = copy;
    }
    layer.fields = fields;
}

#[test]
fn a_long_feeding_chain_is_quick() {
    let mut plan = plan();
    let facilities = layer(&mut plan, LayerKind::Facilities);
    let template = facilities.features[5].clone();
    let n = 100_000;
    assert_eq!(template.get("art"), &Value::Integer(16));
    for i in 0..n {
        let mut f = template.clone();
        f.set("id", Value::Integer(1000 + i));
        f.set("id_tech", Value::Integer(if i == 0 { 1 } else { 999 + i }));
        f.set("bezeichner", Value::text(format!("HUEP_{i}")));
        facilities.features.push(f);
    }
    // Close the chain into a circle at its end.
    let last = facilities.features.len() - 1;
    facilities.features[last - n as usize + 1].set("id_tech", Value::Integer(1000 + n - 1));
    let start = Instant::now();
    let report = run(&plan, Phase::FinalReport);
    // The walk of 0.1 was quadratic: hours for this chain. Unoptimised builds are some ten times slower.
    let limit = if cfg!(debug_assertions) { 20.0 } else { 2.0 };
    assert!(start.elapsed().as_secs_f64() < limit, "{:?}", start.elapsed());
    let cycle = report.findings.iter().find(|f| f.rule == Rule::ReferenceCycle).unwrap();
    assert_eq!(cycle.features.len(), n as usize);
    // All copies stand at the template's place: one site, one finding that names every HÜP/ApL there.
    let sites: Vec<_> = report.findings.iter().filter(|f| f.rule == Rule::SeveralConnectionPoints).collect();
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].features.len(), n as usize + 1);
}

#[test]
fn a_layer_twice_and_a_point_among_lines() {
    let mut plan = plan();
    let mut copy = plan.layers.iter().find(|l| l.kind(V) == Some(LayerKind::EndUsers)).unwrap().clone();
    copy.name = "Endverbraucher Kopie".into();
    plan.push(copy);
    let got: Vec<Rule> = rules(&plan, Phase::FinalReport).into_iter().map(|(rule, _)| rule).collect();
    assert_eq!(got, [Rule::DuplicateLayer]);

    let mut plan = self::plan();
    // A connection drawn as a point at its start: no line, so nothing else about it is measured.
    layer(&mut plan, LayerKind::Connections).features[0].geometry =
        Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }]));
    assert_eq!(rules(&plan, Phase::FinalReport), [(Rule::WrongGeometry, vec![0])]);
}
