//! The report as people and programs read it.

use fibreplan::{Edition, LayerKind, Phase, Plan, Value, check};

fn plan() -> Plan {
    Plan::from_zip(include_bytes!("data/plan-6.0.zip")).unwrap()
}

fn broken() -> Plan {
    let mut plan = plan();
    let connections =
        plan.layers.iter_mut().find(|l| l.kind(Edition::V6_0) == Some(LayerKind::Connections)).unwrap();
    connections.features[0].set("lae_kabel", Value::Float(100.0));
    connections.features[1].set("verb_art", Value::Integer(4));
    connections.features[2].set("verb_id", Value::text("V-\u{1b}[31m"));
    plan
}

#[test]
fn errors_first_with_a_header() {
    let report = check(&broken(), Edition::V6_0, Phase::FinalReport);
    let text = report.to_string();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("GIS-NB 6.0, Phase 4 (Verwendungsnachweis): 2 Fehler, 2 Hinweise"));
    assert_eq!(
        lines.next(),
        Some("Mengen: Projektgebiet nach Vergabeverfahren 2 Adressen, Endverbraucher 2, HÜP/ApL 2")
    );
    let severities: Vec<_> = lines.map(|l| l.split(' ').next().unwrap()).collect();
    assert_eq!(severities, ["Fehler", "Fehler", "Hinweis", "Hinweis"], "{text}");
    let clean = check(&plan(), Edition::V6_0, Phase::Planning).to_string();
    assert!(clean.starts_with("GIS-NB 6.0, Phase 2 (Planung): 0 Fehler, 0 Hinweise\nMengen: "), "{clean}");
    assert_eq!(clean.lines().count(), 2, "{clean}");
}

#[test]
fn one_warning_is_one_hinweis() {
    let mut plan = plan();
    let facilities =
        plan.layers.iter_mut().find(|l| l.kind(Edition::V6_0) == Some(LayerKind::Facilities)).unwrap();
    facilities.features[0].set("lagegenau", Value::Null);
    let text = check(&plan, Edition::V6_0, Phase::FinalReport).to_string();
    assert!(text.starts_with("GIS-NB 6.0, Phase 4 (Verwendungsnachweis): 0 Fehler, 1 Hinweis\n"), "{text}");
}

#[test]
fn control_characters_are_escaped() {
    let text = check(&broken(), Edition::V6_0, Phase::FinalReport).to_string();
    assert!(!text.chars().any(|c| c.is_control() && c != '\n'), "{text:?}");
    assert!(text.contains("V-\\u{1b}[31m"), "{text}");
}

#[test]
fn json() {
    let report = check(&broken(), Edition::V6_0, Phase::FinalReport);
    let json: serde_json::Value = serde_json::from_str(&report.to_json(fibreplan::Lang::De)).unwrap();
    assert_eq!(json["edition"], "6.0");
    assert_eq!(json["phase"], 4);
    assert_eq!((json["errors"].as_u64(), json["warnings"].as_u64()), (Some(2), Some(2)));
    let unknown = &json["findings"][1];
    assert_eq!(unknown["severity"], "error");
    assert_eq!(unknown["rule"], "UnknownReference");
    assert_eq!(unknown["layer"]["kind"], "ConnectionDucts");
    assert_eq!(unknown["features"][0]["id"], serde_json::Value::Null);
    let value_not_allowed = &json["findings"][0];
    assert_eq!(value_not_allowed["rule"], "ValueNotAllowed");
    assert_eq!(value_not_allowed["layer"]["section"], "4.11");
    assert_eq!(value_not_allowed["layer"]["title"], "Verbindungen");
    assert_eq!(value_not_allowed["layer"]["file"], "4.11 Verbindungen");
    assert_eq!(value_not_allowed["field"], "verb_art");
    assert_eq!(value_not_allowed["features"][0]["index"], 1);
    assert_eq!(value_not_allowed["features"][0]["id"], "V-2");
    assert!(value_not_allowed["message"].as_str().unwrap().starts_with("Wert 4"));

    let no_plan = check(&plan(), Edition::V6_0, Phase::InterimReport);
    let json: serde_json::Value = serde_json::from_str(&no_plan.to_json(fibreplan::Lang::De)).unwrap();
    let findings = json["findings"].as_array().unwrap();
    let no_plan = findings.iter().find(|f| f["rule"] == "NoPlanInPhase").unwrap();
    assert_eq!(no_plan["layer"], serde_json::Value::Null);
    assert_eq!(no_plan["key"], "NoPlanInPhase.construction");
}

#[test]
fn never_says_accepted() {
    for (plan, edition) in [(plan(), Edition::V6_0), (broken(), Edition::V6_0)] {
        for phase in Phase::ALL {
            let report = check(&plan, edition, phase);
            for text in [report.to_string(), report.to_json(fibreplan::Lang::De)] {
                let lower = text.to_lowercase();
                for word in ["akzeptiert", "angenommen", "genehmigt", "bestanden", "accepted", "valid"] {
                    assert!(!lower.contains(word), "{word} in {text}");
                }
            }
        }
    }
}

fn loose_end() -> fibreplan::Report {
    let plan = Plan::from_zip(include_bytes!("data/loose-end.zip")).unwrap();
    check(&plan, Edition::V5_1, Phase::FinalReport)
}

#[test]
fn one_place_in_three_layers_has_one_position() {
    let report = loose_end();
    let positions: Vec<_> = report.findings.iter().map(|f| f.features[0].position).collect();
    assert_eq!(positions.len(), 3, "{report}");
    assert!(positions.iter().all(|p| *p == Some(fibreplan::Coord { x: 9.504, y: 51.001 })));
    let kinds: Vec<_> = report.findings.iter().map(|f| f.kind.unwrap()).collect();
    assert_eq!(kinds, [LayerKind::Trenches, LayerKind::Ducts, LayerKind::Connections]);
}

#[test]
fn a_line_loose_at_both_ends_is_named_twice() {
    let mut plan = Plan::from_zip(include_bytes!("data/loose-end.zip")).unwrap();
    let trenches =
        plan.layers.iter_mut().find(|l| l.kind(Edition::V5_1) == Some(LayerKind::Trenches)).unwrap();
    let a = fibreplan::Coord { x: 9.51, y: 51.01 };
    let b = fibreplan::Coord { x: 9.511, y: 51.01 };
    trenches.features[3].geometry = Some(fibreplan::Geometry::Lines(vec![vec![a, b]]));
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    let trench = report.findings.iter().find(|f| f.kind == Some(LayerKind::Trenches)).unwrap();
    let ends: Vec<_> = trench.features.iter().map(|r| (r.index, r.position)).collect();
    assert_eq!(ends, [(3, Some(a)), (3, Some(b))]);
}

#[test]
fn positions_in_json_and_geojson() {
    let report = loose_end();
    let json: serde_json::Value = serde_json::from_str(&report.to_json(fibreplan::Lang::De)).unwrap();
    assert_eq!(json["findings"][0]["features"][0]["position"], serde_json::json!([9.504, 51.001]));
    let points: serde_json::Value = serde_json::from_str(&report.to_geojson(fibreplan::Lang::De)).unwrap();
    assert_eq!(points["type"], "FeatureCollection");
    let first = &points["features"][0];
    assert_eq!(first["geometry"], serde_json::json!({"type": "Point", "coordinates": [9.504, 51.001]}));
    assert_eq!(first["properties"]["severity"], "warning");
    assert_eq!(first["properties"]["section"], "3.2.2.1");
    assert_eq!(first["properties"]["layer"], "Trassenbau");
    assert_eq!(first["properties"]["object"], 4);
    assert_eq!(first["properties"]["id"], "4");
}

#[test]
fn geojson_leaves_out_what_has_no_place_in_germany() {
    // Findings of tables, of the whole layer, and positions in metres have no point.
    let mut plan = plan();
    let users = plan.layers.iter_mut().find(|l| l.kind(Edition::V6_0) == Some(LayerKind::EndUsers)).unwrap();
    users.features[0].geometry =
        Some(fibreplan::Geometry::Points(vec![fibreplan::Coord { x: 512_345.0, y: 5_650_000.0 }]));
    let links =
        plan.layers.iter_mut().find(|l| l.kind(Edition::V6_0) == Some(LayerKind::FacilityLinks)).unwrap();
    links.features[0].set("bn_id_auf", Value::text("BN-99"));
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    assert!(report.findings.len() >= 2, "{report}");
    let points: serde_json::Value = serde_json::from_str(&report.to_geojson(fibreplan::Lang::De)).unwrap();
    assert_eq!(points["features"].as_array().unwrap().len(), 0, "{}", report.to_geojson(fibreplan::Lang::De));
}

#[test]
fn text_shows_positions_only_for_places() {
    let mut plan = plan();
    let facilities =
        plan.layers.iter_mut().find(|l| l.kind(Edition::V6_0) == Some(LayerKind::Facilities)).unwrap();
    facilities.features[0].set("lagegenau", Value::Null);
    let text = check(&plan, Edition::V6_0, Phase::FinalReport).to_string();
    assert!(!text.contains(" bei "), "{text}");
    assert!(loose_end().to_string().contains("Objekt 4 (id 4) bei 9.504000, 51.001000"));
}
