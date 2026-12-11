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
    let severities: Vec<_> = lines.map(|l| l.split(' ').next().unwrap()).collect();
    assert_eq!(severities, ["Fehler", "Fehler", "Hinweis", "Hinweis"], "{text}");
    let clean = check(&plan(), Edition::V6_0, Phase::Planning).to_string();
    assert_eq!(clean, "GIS-NB 6.0, Phase 2 (Planung): 0 Fehler, 0 Hinweise\n");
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
    let json: serde_json::Value = serde_json::from_str(&report.to_json()).unwrap();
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
    let json: serde_json::Value = serde_json::from_str(&no_plan.to_json()).unwrap();
    assert_eq!(json["findings"][0]["layer"], serde_json::Value::Null);
    assert_eq!(json["findings"][0]["rule"], "NoPlanInPhase");
}

#[test]
fn never_says_accepted() {
    for (plan, edition) in [(plan(), Edition::V6_0), (broken(), Edition::V6_0)] {
        for phase in Phase::ALL {
            let report = check(&plan, edition, phase);
            for text in [report.to_string(), report.to_json()] {
                let lower = text.to_lowercase();
                for word in ["akzeptiert", "angenommen", "genehmigt", "bestanden", "accepted", "valid"] {
                    assert!(!lower.contains(word), "{word} in {text}");
                }
            }
        }
    }
}
