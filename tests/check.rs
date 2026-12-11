//! The checks against the invented plans in tests/data (see tools/make_test_plans.py).

use fibreplan::{Coord, Crs, Geometry, Layer, LayerKind, Phase, Plan, Rule, Severity, Value, check, compare};

fn plan() -> Plan {
    Plan::from_zip(include_bytes!("data/plan.zip")).unwrap()
}

fn layer(plan: &mut Plan, kind: LayerKind) -> &mut Layer {
    plan.layers.iter_mut().find(|l| l.kind == Some(kind)).unwrap()
}

fn set(plan: &mut Plan, kind: LayerKind, index: usize, field: &str, value: Value) {
    layer(plan, kind).features[index].attributes.insert(field.into(), value);
}

fn rules(plan: &Plan, phase: Phase) -> Vec<(Rule, Vec<usize>)> {
    check(plan, phase)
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
    assert!(plan.layers.iter().all(|l| l.kind.is_some() && l.crs == Crs::Etrs89));
    for phase in Phase::ALL {
        let report = check(&plan, phase);
        assert!(report.findings.is_empty(), "{report}");
    }
}

#[test]
fn reads_what_the_files_hold() {
    let plan = plan();
    let facilities = plan.layer(LayerKind::Facilities).unwrap();
    assert_eq!(facilities.features.len(), 6);
    let pop = &facilities.features[0];
    assert_eq!(pop.get("art"), &Value::Integer(12));
    assert_eq!(pop.get("bezeichner"), &Value::Text("PoP_001".into()));
    assert_eq!(pop.get("art_sonst"), &Value::Null);
    assert_eq!(pop.geometry, Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }])));
    let ducts = plan.layer(LayerKind::Ducts).unwrap();
    assert!(matches!(ducts.features[0].get("lae_lr"), Value::Float(f) if *f > 145.0 && *f < 146.0));
    let area = plan.layer(LayerKind::TenderArea).unwrap();
    assert_eq!(area.features[1].get("nr_zusatz"), &Value::Text("a".into()));
    assert_eq!(area.features[0].get("plz"), &Value::Text("99999".into()));
}

#[test]
fn reads_geojson() {
    let layer = Layer::from_geojson(
        "3.2.2.3 Verbindungen.geojson",
        include_bytes!("data/3.2.2.3 Verbindungen.geojson"),
    )
    .unwrap();
    assert_eq!(layer.name, "3.2.2.3 Verbindungen");
    assert_eq!(layer.kind, Some(LayerKind::Connections));
    assert_eq!(layer.crs, Crs::Etrs89);
    assert_eq!(layer.features.len(), 3);
    assert_eq!(layer.features[2].get("anzahl_f_a"), &Value::Integer(6));
}

#[test]
fn an_archive_as_gis_programs_export_it() {
    let plan = Plan::from_zip(include_bytes!("data/incomplete.zip")).unwrap();
    let report = check(&plan, Phase::Planning);
    let rules: Vec<_> = report.findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, [Rule::ExtraFile, Rule::PartMissing, Rule::CrsNotStated], "{report}");
    assert!(report.findings[0].message.contains("Trassenbau.cpg"));
    assert!(report.findings[1].message.ends_with("es fehlt PRJ"));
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
        let _ = Plan::from_zip(&zip[..len]).map(|p| check(&p, Phase::FinalReport));
    }
    let mut flipped = zip.to_vec();
    for i in (0..flipped.len()).step_by(7) {
        flipped[i] ^= 0x5a;
        let _ = Plan::from_zip(&flipped).map(|p| check(&p, Phase::FinalReport));
        flipped[i] ^= 0x5a;
    }
}

#[test]
fn empty_required_fields_are_merged_into_one_warning() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 1, "bezeichner", Value::Text("  ".into()));
    set(&mut plan, LayerKind::Facilities, 4, "bezeichner", Value::Null);
    let report = check(&plan, Phase::InterimReport);
    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!((finding.rule, finding.severity()), (Rule::FieldEmpty, Severity::Warning));
    assert_eq!(finding.field.as_deref(), Some("bezeichner"));
    assert_eq!(finding.features.iter().map(|f| f.index).collect::<Vec<_>>(), [1, 4]);
    assert_eq!(
        finding.to_string(),
        "Hinweis in 3.2.1.1 Bauten und Netztechnik, bezeichner: Pflichtfeld leer: nur in Ausnahmefällen zulässig \
         – Objekt 2 (id 2), Objekt 5 (id 5)"
    );
    // bezeichner is not yet required while planning.
    assert!(check(&plan, Phase::Planning).findings.is_empty());
}

#[test]
fn values_and_types() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 0, "art", Value::Integer(20));
    set(&mut plan, LayerKind::Ducts, 0, "anzahl", Value::Text("eins".into()));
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
    let report = check(&plan, Phase::Planning);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].rule, Rule::ExplanationMissing);
    assert_eq!(report.findings[0].field.as_deref(), Some("v_a_sonst"));
    set(&mut plan, LayerKind::Connections, 2, "v_a_sonst", Value::Text("Hybridkabel".into()));
    assert!(check(&plan, Phase::Planning).findings.is_empty());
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
    let report = check(&plan, Phase::FinalReport);
    assert_eq!(report.findings.len(), 2, "{report}");
    assert_eq!(report.findings[0].rule, Rule::UnknownReference);
    assert_eq!(report.findings[1].rule, Rule::UnexpectedReference);
    assert!(report.findings[1].message.contains("art 30"));
}

#[test]
fn feeding_must_not_go_in_circles() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 3, "id_tech", Value::Integer(5));
    let report = check(&plan, Phase::FinalReport);
    assert_eq!(rules(&plan, Phase::FinalReport), [(Rule::ReferenceCycle, vec![3, 4])], "{report}");
    set(&mut plan, LayerKind::Facilities, 3, "id_tech", Value::Integer(0));
    assert_eq!(rules(&plan, Phase::FinalReport), [(Rule::UnknownReference, vec![3])]);
}

#[test]
fn lengths_and_reserves() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Connections, 0, "lae_kabel", Value::Float(100.0));
    set(&mut plan, LayerKind::Connections, 1, "f_a_reserv", Value::Integer(7));
    set(&mut plan, LayerKind::Ducts, 0, "lr_reserv", Value::Integer(13));
    set(&mut plan, LayerKind::Ducts, 1, "anzahl", Value::Integer(2));
    let report = check(&plan, Phase::FinalReport);
    let got: Vec<_> = report.findings.iter().map(|f| (f.rule, f.severity())).collect();
    assert_eq!(
        got,
        [
            (Rule::CableTooShort, Severity::Error),
            (Rule::ReserveTooLarge, Severity::Error),
            (Rule::ReserveTooLarge, Severity::Error),
            (Rule::DuctTooShort, Severity::Warning),
        ],
        "{report}"
    );
    assert!(report.findings[0].message.starts_with("100 m, kürzer als die Linie mit 140."));
    // A radio link needs no length.
    set(&mut plan, LayerKind::Connections, 0, "verb_art", Value::Integer(4));
    assert_ne!(check(&plan, Phase::FinalReport).findings[0].rule, Rule::CableTooShort);
}

#[test]
fn line_ends_meet_sites_or_lines() {
    let mut plan = plan();
    let line = &mut layer(&mut plan, LayerKind::Connections).features[2];
    let Some(Geometry::Lines(parts)) = &mut line.geometry else { panic!() };
    parts[0][1] = Coord { x: 9.504, y: 51.002 };
    let report = check(&plan, Phase::Planning);
    assert_eq!(report.findings.len(), 2, "{report}");
    assert_eq!(report.findings[0].rule, Rule::CableTooShort);
    assert_eq!(report.findings[1].rule, Rule::LooseEnd);
}

#[test]
fn a_distributor_needs_a_housing() {
    let mut plan = plan();
    layer(&mut plan, LayerKind::Facilities).features.remove(2);
    let report = check(&plan, Phase::Planning);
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
        [(Rule::OutsideGermany, vec![0]), (Rule::InvalidGeometry, vec![0]), (Rule::NoGeometry, vec![1]),]
    );
}

#[test]
fn layers_and_fields_per_phase() {
    let mut plan = plan();
    plan.layers.retain(|l| l.kind != Some(LayerKind::EndUsers));
    assert!(check(&plan, Phase::Planning).findings.is_empty());
    assert_eq!(rules(&plan, Phase::InterimReport), [(Rule::LayerMissing, vec![])]);

    let mut plan = self::plan();
    let facilities = layer(&mut plan, LayerKind::Facilities);
    facilities.fields.retain(|f| f != "id_tech");
    for f in &mut facilities.features {
        f.attributes.remove("id_tech");
    }
    assert!(check(&plan, Phase::InterimReport).findings.is_empty());
    let report = check(&plan, Phase::FinalReport);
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
        let fields = layer.fields.clone();
        let renamed = Layer::new("export_7", layer.crs.clone(), fields, Vec::new());
        if layer.kind == Some(LayerKind::SurveyArea) {
            assert_eq!(renamed.kind, Some(LayerKind::SurveyArea));
        }
        assert_eq!(renamed.kind, layer.kind);
    }
    let unknown = Layer::new("Notizen", Crs::Etrs89, vec!["text".into()], Vec::new());
    plan.push(unknown);
    assert_eq!(rules(&plan, Phase::Planning), [(Rule::UnknownLayer, vec![])]);
}

#[test]
fn ids_should_stay_across_phases() {
    let before = plan();
    let mut after = plan();
    layer(&mut after, LayerKind::Connections).features.remove(1);
    set(&mut after, LayerKind::Connections, 1, "id", Value::Integer(4));
    let gone = compare(&before, &after);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].rule, Rule::IdGone);
    let ids: Vec<_> = gone[0].features.iter().map(|f| f.id.clone().unwrap()).collect();
    assert_eq!(ids, ["2", "3"]);
}
