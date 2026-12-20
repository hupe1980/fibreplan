//! Edition 6.0 against the invented plan in tests/data (see tools/make_test_plans.py).

mod common;

use fibreplan::{
    Coord, Crs, Edition, Format, Geometry, Layer, LayerKind, Phase, Plan, Report, Rule, Severity, Value,
    check, compare,
};

const V: Edition = Edition::V6_0;

fn plan() -> Plan {
    Plan::from_zip(include_bytes!("data/plan-6.0.zip")).unwrap()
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

fn rules(report: &Report) -> Vec<(Rule, Option<&str>, Vec<usize>)> {
    report
        .findings
        .iter()
        .map(|f| (f.rule, f.field.as_deref(), f.features.iter().map(|r| r.index).collect()))
        .collect()
}

#[test]
fn the_invented_plan_meets_phases_2_and_4() {
    let plan = plan();
    assert_eq!(plan.layers.len(), 14);
    assert!(plan.layers.iter().all(|l| l.format == Format::GeoJson && l.crs == Crs::Unstated));
    let kinds: Vec<_> = plan.layers.iter().map(|l| l.kind(V).unwrap()).collect();
    for kind in V.kinds() {
        assert!(kinds.contains(kind), "{kind:?}");
    }
    for phase in [Phase::Planning, Phase::FinalReport] {
        let report = run(&plan, phase);
        assert!(report.findings.is_empty(), "{report}");
    }
}

#[test]
fn phase_1_has_no_plan_and_phase_3_is_the_delivery() {
    let report = run(&plan(), Phase::MarketSurvey);
    assert_eq!(rules(&report), [(Rule::NoPlanInPhase, None, vec![])]);
    assert!(report.findings[0].message.to_string().contains("2.3.1"));
    // A plan in phase 3: the dBÜ replaces it (2.3.3), and every file of the delivery is missing.
    let report = run(&plan(), Phase::InterimReport);
    let warning = report.findings.iter().find(|f| f.rule == Rule::NoPlanInPhase).unwrap();
    assert!(warning.message.to_string().contains("2.3.3"));
    assert_eq!(report.errors().filter(|f| f.rule == Rule::FileMissing).count(), 5, "{report}");
}

#[test]
fn geojson_only_in_wgs84() {
    let mut plan = plan();
    let trenches = layer(&mut plan, LayerKind::Trenches);
    trenches.format = Format::Shapefile;
    trenches.crs = Crs::Etrs89;
    layer(&mut plan, LayerKind::Ducts).crs = Crs::Wgs84;
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(
        rules(&report),
        [(Rule::WrongFormat, None, vec![]), (Rule::WrongCrs, None, vec![])],
        "{report}"
    );
    assert!(report.findings[1].message.to_string().ends_with("verlangt ist WGS84 (EPSG:4326)"));
}

#[test]
fn up_to_250_mbyte() {
    let mut plan = plan();
    plan.size = 250 << 20;
    assert!(run(&plan, Phase::FinalReport).findings.is_empty());
    plan.size += 1;
    assert_eq!(rules(&run(&plan, Phase::FinalReport)), [(Rule::TooLarge, None, vec![])]);
    // 5.1 allows 200.
    plan.size = 201 << 20;
    assert!(
        check(&plan, Edition::V5_1, Phase::FinalReport).findings.iter().any(|f| f.rule == Rule::TooLarge)
    );
}

#[test]
fn layers_per_phase() {
    let mut plan = plan();
    plan.layers.retain(|l| l.kind(V) != Some(LayerKind::TenderArea));
    // 4.1 is marked for phase 2 only.
    assert!(run(&plan, Phase::FinalReport).findings.is_empty());
    assert_eq!(rules(&run(&plan, Phase::Planning)), [(Rule::LayerMissing, None, vec![])]);
    plan.layers.retain(|l| l.kind(V) != Some(LayerKind::DuctNesting));
    // The auxiliary tables are phase 4.
    assert_eq!(run(&plan, Phase::FinalReport).findings[0].section, Some("4.10"));
    // Optional layers are not missed.
    plan.layers.retain(|l| !l.kind(V).is_some_and(LayerKind::is_optional));
    assert_eq!(run(&plan, Phase::FinalReport).findings.len(), 1);
}

#[test]
fn every_reference_resolves() {
    let mut plan = plan();
    set(&mut plan, LayerKind::ConnectionDucts, 0, "lr_id", Value::text("LR-9"));
    set(&mut plan, LayerKind::EndUsers, 1, "b_n_id", Value::text("BN-9"));
    set(&mut plan, LayerKind::SharedLaying, 0, "abschn_id", Value::text("T-9"));
    set(&mut plan, LayerKind::Resilience, 0, "endv_id", Value::text("E-9"));
    let report = run(&plan, Phase::FinalReport);
    let texts: Vec<_> = report
        .findings
        .iter()
        .filter(|f| f.rule == Rule::UnknownReference)
        .map(|f| (f.section, f.message.to_string()))
        .collect();
    let got: Vec<_> = texts.iter().map(|(s, m)| (*s, m.as_str())).collect();
    assert_eq!(
        got,
        [
            (Some("4.5"), "b_n_id BN-9: kein Objekt in Bauten und Netztechnik mit dieser b_n_id"),
            (Some("4.12"), "lr_id LR-9: kein Leerrohr mit dieser lr_id"),
            (Some("4.13"), "abschn_id T-9: kein Trassenabschnitt mit dieser abschn_id"),
            (Some("4.14"), "endv_id E-9: kein Endverbraucher mit dieser endv_id"),
        ],
        "{report}"
    );
    // A Mitverlegung without its own trench gives null.
    set(&mut plan, LayerKind::SharedLaying, 0, "abschn_id", Value::Null);
    assert!(run(&plan, Phase::FinalReport).findings.iter().all(|f| f.section != Some("4.13")));
}

#[test]
fn relations_must_not_go_in_circles() {
    let mut plan = plan();
    // BN-1 feeds BN-3 feeds BN-4; now BN-4 feeds BN-1.
    let links = layer(&mut plan, LayerKind::FacilityLinks);
    let mut back = links.features[0].clone();
    back.set("bn_id_auf", Value::text("BN-4"));
    back.set("bn_id_an", Value::text("BN-1"));
    links.features.push(back);
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(rules(&report), [(Rule::ReferenceCycle, Some("bn_id_auf"), vec![0, 1, 3])], "{report}");
}

#[test]
fn ducts_inside_themselves() {
    let mut plan = plan();
    let nesting = layer(&mut plan, LayerKind::DuctNesting);
    nesting.fields = vec!["lr_id_aus".to_string(), "lr_id_inn".to_string()].into();
    let mut row = fibreplan::Feature::new(nesting.fields.clone());
    row.set("lr_id_aus", Value::text("LR-2"));
    row.set("lr_id_inn", Value::text("LR-2"));
    nesting.features.push(row);
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(rules(&report), [(Rule::ReferenceCycle, Some("lr_id_aus"), vec![0])], "{report}");
}

#[test]
fn conditional_fields() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Trenches, 0, "verfahren", Value::Integer(99));
    set(&mut plan, LayerKind::Trenches, 1, "mitverleg", Value::Integer(1));
    set(&mut plan, LayerKind::Facilities, 3, "uuid", Value::Null);
    set(&mut plan, LayerKind::Ducts, 0, "lr_anzahl", Value::Null);
    let report = run(&plan, Phase::FinalReport);
    let got: Vec<_> =
        report.findings.iter().map(|f| (f.rule, f.severity, f.field.as_deref().unwrap())).collect();
    assert_eq!(
        got,
        [
            (Rule::ExplanationMissing, Severity::Error, "verf_sonst"),
            (Rule::FieldEmpty, Severity::Warning, "uuid"),
            (Rule::FieldEmpty, Severity::Warning, "mitver_art"),
            (Rule::FieldEmpty, Severity::Warning, "lr_anzahl"),
            (Rule::NoConnectionPoint, Severity::Warning, "uuid"),
        ],
        "{report}"
    );
    assert!(report.findings[1].message.to_string().starts_with("bei art 16 Pflichtfeld leer"));
}

#[test]
fn values_per_table() {
    let mut plan = plan();
    // One field per table: a value the edition dropped, a type, a value list.
    set(&mut plan, LayerKind::Connections, 0, "verb_art", Value::Integer(4));
    set(&mut plan, LayerKind::Ducts, 0, "lr_art", Value::Integer(1));
    set(&mut plan, LayerKind::Facilities, 0, "b_n_id", Value::Integer(1));
    set(&mut plan, LayerKind::EndUsers, 0, "endkunde", Value::Integer(19));
    set(&mut plan, LayerKind::ResilientFacilities, 0, "resi_art", Value::Integer(6));
    let report = run(&plan, Phase::FinalReport);
    let errors: Vec<_> =
        report.errors().map(|f| (f.rule, f.section.unwrap(), f.field.as_deref().unwrap())).collect();
    assert!(errors.contains(&(Rule::ValueNotAllowed, "4.11", "verb_art")), "{report}");
    assert!(errors.contains(&(Rule::ValueNotAllowed, "4.9", "lr_art")));
    assert!(errors.contains(&(Rule::WrongType, "4.2", "b_n_id")));
    assert!(errors.contains(&(Rule::ValueNotAllowed, "4.4", "resi_art")));
    assert!(!errors.iter().any(|e| e.2 == "endkunde"));
}

#[test]
fn phase_marks() {
    let mut plan = plan();
    // lagegenau is marked for phase 4 only; b_n_id for both.
    set(&mut plan, LayerKind::Facilities, 0, "lagegenau", Value::Null);
    assert!(run(&plan, Phase::Planning).findings.is_empty());
    assert_eq!(rules(&run(&plan, Phase::FinalReport)), [(Rule::FieldEmpty, Some("lagegenau"), vec![0])]);
}

#[test]
fn an_auxiliary_table_with_geometry_is_accepted() {
    let mut plan = plan();
    let links = layer(&mut plan, LayerKind::FacilityLinks);
    links.features[0].geometry = Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }]));
    links.crs = Crs::Other("EPSG:25832".into());
    assert!(run(&plan, Phase::FinalReport).findings.is_empty());
}

#[test]
fn lines_in_the_air() {
    let mut plan = plan();
    layer(&mut plan, LayerKind::ConnectionDucts).features.remove(1);
    layer(&mut plan, LayerKind::TrenchDucts).features.remove(2);
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(
        rules(&report),
        [(Rule::NotAssigned, Some("verb_id"), vec![1]), (Rule::NotAssigned, Some("lr_id"), vec![2])],
        "{report}"
    );
    assert!(report.findings.iter().all(|f| f.severity == Severity::Warning));
}

#[test]
fn addresses_in_the_project_area() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 4, "uuid", Value::text("a9"));
    set(&mut plan, LayerKind::EndUsers, 0, "uuid", Value::text("a8"));
    // The PoP has no address: not asked about.
    set(&mut plan, LayerKind::Facilities, 0, "uuid", Value::text("zz"));
    let report = run(&plan, Phase::FinalReport);
    let got: Vec<_> = report.findings.iter().map(|f| (f.rule, f.section)).collect();
    assert_eq!(
        got,
        [
            (Rule::NotInProjectArea, Some("4.2")),
            (Rule::NotInProjectArea, Some("4.5")),
            // The HÜP/ApL of a2 now names a9: a2 has none.
            (Rule::NoConnectionPoint, Some("4.1")),
        ],
        "{report}"
    );
    assert_eq!(report.findings[2].features[0].id.as_deref(), Some("a2"));
    // Phase 2 asks the same; phase 3 checks the dBÜ delivery instead.
    assert!(run(&plan, Phase::Planning).findings.iter().any(|f| f.rule == Rule::NoConnectionPoint));
}

#[test]
fn counts() {
    let report = run(&plan(), Phase::FinalReport);
    let c = report.counts;
    assert_eq!(
        (c.survey_area, c.tender_area, c.end_users, c.connection_points),
        (None, Some(2), Some(2), Some(2))
    );
    assert_eq!(
        c.line(fibreplan::Lang::En).as_deref(),
        Some("Counts: Projektgebiet nach Vergabeverfahren 2 addresses, Endverbraucher 2, HÜP/ApL 2")
    );
    assert!(
        report
            .to_json(fibreplan::Lang::De)
            .contains(r#""counts":{"connectionPoints":2,"endUsers":2,"surveyArea":null,"tenderArea":2}"#)
    );
    assert_eq!(fibreplan::Counts::default().line(fibreplan::Lang::De), None);
}

#[test]
fn lengths_are_warnings() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Connections, 0, "lae_kabel", Value::Float(100.0));
    set(&mut plan, LayerKind::SharedLaying, 0, "lae_mit", Value::Float(10.0));
    set(&mut plan, LayerKind::Ducts, 0, "lr_reserv", Value::Integer(13));
    let report = run(&plan, Phase::FinalReport);
    let got: Vec<_> =
        report.findings.iter().map(|f| (f.rule, f.severity, f.field.as_deref().unwrap())).collect();
    assert_eq!(
        got,
        [
            (Rule::ReserveTooLarge, Severity::Error, "lr_reserv"),
            (Rule::LengthTooShort, Severity::Warning, "lae_kabel"),
            (Rule::LengthTooShort, Severity::Warning, "lae_mit"),
        ],
        "{report}"
    );
}

#[test]
fn text_ids_kept_across_phases() {
    let before = plan();
    let mut after = plan();
    set(&mut after, LayerKind::Ducts, 2, "lr_id", Value::text("LR-3a"));
    let found = compare(&before, &after, V);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].rule, found[0].features[0].id.as_deref()), (Rule::IdChanged, Some("LR-3a")));
    // Removed and nothing at its place: gone.
    let mut after = plan();
    layer(&mut after, LayerKind::Ducts).features.remove(2);
    let found = compare(&before, &after, V);
    assert_eq!((found[0].rule, found[0].features[0].id.as_deref()), (Rule::IdGone, Some("LR-3")));
}

#[test]
fn two_objects_at_one_place_are_not_paired() {
    // Two HÜP/ApL at one site, both under new ids: which is which cannot be told, so both ids are gone.
    let mut before = plan();
    let facilities = layer(&mut before, LayerKind::Facilities);
    let site = facilities.features.iter().position(|f| f.get("art") == &Value::Integer(16)).unwrap();
    let twin = facilities.features[site].clone();
    facilities.features.push(twin);
    let last = facilities.features.len() - 1;
    facilities.features[last].set("b_n_id", Value::text("twin"));
    let mut after = before.clone();
    set(&mut after, LayerKind::Facilities, site, "b_n_id", Value::text("new-1"));
    set(&mut after, LayerKind::Facilities, last, "b_n_id", Value::text("new-2"));
    let found = compare(&before, &after, V);
    assert!(found.iter().all(|f| f.rule == Rule::IdGone), "{found:?}");
    assert_eq!(found.iter().map(|f| f.features.len()).sum::<usize>(), 2);
}

#[test]
fn a_previous_submission_of_the_other_edition_is_not_compared() {
    let previous = Plan::from_zip(include_bytes!("data/plan.zip")).unwrap();
    let found = compare(&previous, &plan(), V);
    assert_eq!((found.len(), found[0].message.key()), (1, fibreplan::Key::CheckSkippedPrevious));
    assert!(compare(&Plan::new(), &plan(), V).is_empty());
}

#[test]
fn a_plan_of_the_other_edition_is_named() {
    let plan_5_1 = Plan::from_zip(include_bytes!("data/plan.zip")).unwrap();
    let report = run(&plan_5_1, Phase::FinalReport);
    // The hint opens the report: it explains the missing layers after it.
    let hint = &report.findings[0];
    assert_eq!(hint.rule, Rule::OtherEdition);
    assert!(report.findings[1..].iter().all(|f| f.rule == Rule::LayerMissing));
    assert!(report.has_errors());
    assert!(hint.message.to_string().contains("Version 5.1"));
    assert!(report.findings.iter().all(|f| f.rule != Rule::UnknownLayer));
    let report = check(&plan(), Edition::V5_1, Phase::FinalReport);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.rule == Rule::OtherEdition && f.message.to_string().contains("Version 6.0"))
    );
}

#[test]
fn damaged_files_never_panic() {
    let zip = include_bytes!("data/plan-6.0.zip");
    for len in (0..zip.len()).step_by(3) {
        let _ = Plan::from_zip(&zip[..len]).map(|p| check(&p, V, Phase::FinalReport));
    }
    let mut flipped = zip.to_vec();
    for i in (0..flipped.len()).step_by(5) {
        flipped[i] ^= 0x5a;
        let _ = Plan::from_zip(&flipped).map(|p| check(&p, V, Phase::FinalReport));
        flipped[i] ^= 0x5a;
    }
}

/// A layer without one of its fields, as a GeoJSON writer that leaves out null values exports it.
fn drop_field(layer: &mut Layer, name: &str) {
    let fields: std::sync::Arc<[String]> = layer.fields.iter().filter(|f| *f != name).cloned().collect();
    for feature in &mut layer.features {
        let mut copy = fibreplan::Feature::new(fields.clone());
        for field in fields.iter() {
            copy.set(field, feature.get(field).clone());
        }
        copy.geometry = feature.geometry.take();
        *feature = copy;
    }
    layer.fields = fields;
}

/// A duct kind that is a bundle (`Need::If` for `lr_anzahl`).
const BUNDLE: i64 = 11;

#[test]
fn a_layer_with_an_id_as_well_is_recognised() {
    let mut plan = plan();
    // QGIS adds an `id` to every feature.
    let ducts = layer(&mut plan, LayerKind::Ducts);
    ducts.fields = ducts.fields.iter().cloned().chain(["id".to_string()]).collect();
    for (i, f) in ducts.features.iter_mut().enumerate() {
        f.set("id", Value::Integer(i as i64 + 1));
    }
    assert!(plan.layers.iter().any(|l| l.has("id") && l.kind(V) == Some(LayerKind::Ducts)));
    let report = run(&plan, Phase::FinalReport);
    assert!(report.findings.is_empty(), "{report}");
}

#[test]
fn a_conditional_field_left_out_of_every_feature() {
    let mut plan = plan();
    // No duct is a bundle: a writer that drops nulls leaves lr_anzahl and lr_reserv out of the file.
    for f in &mut layer(&mut plan, LayerKind::Ducts).features {
        f.set("lr_art", Value::Integer(2));
    }
    drop_field(layer(&mut plan, LayerKind::Ducts), "lr_anzahl");
    drop_field(layer(&mut plan, LayerKind::Ducts), "lr_reserv");
    let report = run(&plan, Phase::FinalReport);
    assert!(report.findings.is_empty(), "{report}");
    // Where the condition holds, the field is empty, not missing.
    set(&mut plan, LayerKind::Ducts, 0, "lr_art", Value::Integer(BUNDLE));
    let report = run(&plan, Phase::FinalReport);
    let got: Vec<_> = report.findings.iter().map(|f| (f.rule, f.field.as_deref())).collect();
    assert!(got.contains(&(Rule::FieldEmpty, Some("lr_anzahl"))), "{report}");
    assert!(!got.iter().any(|(r, _)| *r == Rule::FieldMissing), "{report}");
}

#[test]
fn an_explanation_only_in_the_phases_marked() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Ducts, 0, "lr_art", Value::Integer(99));
    set(&mut plan, LayerKind::Ducts, 0, "lr_sonst", Value::Null);
    let explained = |phase| run(&plan, phase).findings.iter().any(|f| f.rule == Rule::ExplanationMissing);
    assert!(!explained(Phase::Planning));
    assert!(explained(Phase::FinalReport));
}

#[test]
fn the_text_null_is_empty() {
    let mut plan = plan();
    set(&mut plan, LayerKind::Facilities, 0, "lagegenau", Value::text("NULL"));
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(rules(&report), [(Rule::FieldEmpty, Some("lagegenau"), vec![0])], "{report}");
}

#[test]
fn a_cable_in_a_trench_and_a_duct() {
    let mut plan = plan();
    let in_duct = layer(&mut plan, LayerKind::ConnectionDucts).features[0].get("verb_id").clone();
    let direct = layer(&mut plan, LayerKind::TrenchConnections);
    direct.fields = vec!["abschn_id".to_string(), "verb_id".to_string()].into();
    let mut row = fibreplan::Feature::new(direct.fields.clone());
    row.set("abschn_id", Value::text("T-1"));
    row.set("verb_id", in_duct);
    direct.features.push(row);
    let report = run(&plan, Phase::FinalReport);
    let found = report.findings.iter().find(|f| f.rule == Rule::CableInTrenchAndDuct).expect("finding");
    assert_eq!(found.severity, Severity::Warning);
    assert!(found.message.to_string().ends_with("(2.5.4)"));
}

#[test]
fn cycles_cite_the_direction() {
    let mut plan = plan();
    let links = layer(&mut plan, LayerKind::FacilityLinks);
    let mut back = links.features[0].clone();
    back.set("bn_id_auf", Value::text("BN-4"));
    back.set("bn_id_an", Value::text("BN-1"));
    links.features.push(back);
    let report = run(&plan, Phase::FinalReport);
    assert!(
        report
            .findings
            .iter()
            .all(|f| f.severity == Severity::Error && f.message.to_string().ends_with("(2.5.3)"))
    );
}

#[test]
fn a_resilient_facility_with_an_unknown_id_is_a_warning() {
    let mut plan = plan();
    set(&mut plan, LayerKind::ResilientFacilities, 0, "b_n_id", Value::text("BN-99"));
    let report = run(&plan, Phase::FinalReport);
    assert_eq!(rules(&report), [(Rule::UnknownReference, Some("b_n_id"), vec![0])], "{report}");
    assert_eq!(report.findings[0].severity, Severity::Warning);
}
