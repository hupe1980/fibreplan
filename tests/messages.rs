//! Every message key in German and English: filled, free of German in English except names, never "accepted", and
//! documented.

use fibreplan::{Arg, Edition, Key, Lang, Message, Phase, Plan, check};

/// Names that stay German in English: layer titles and the terms the English texts keep on purpose.
fn names() -> Vec<&'static str> {
    let mut names: Vec<&str> =
        [Edition::V5_1, Edition::V6_0].iter().flat_map(|e| e.kinds().iter().map(|k| k.title())).collect();
    names.extend([
        "Projektgebiet nach Vergabeverfahren",
        "Bauten und Netztechnik",
        "Trassenbau",
        "Netzverteiler",
        "Projektträger",
        "GIS-Nebenbestimmungen",
        "Mitversorgung",
        "Sonstige",
        "Planung",
    ]);
    // Longest first, so "Bauten und Netztechnik" goes before a title that contains it is left half.
    names.sort_by_key(|n| std::cmp::Reverse(n.len()));
    names
}

/// German words that have no business in an English text.
const GERMAN: &[&str] = &[
    "der",
    "die",
    "das",
    "den",
    "dem",
    "des",
    "und",
    "oder",
    "nicht",
    "kein",
    "keine",
    "keinem",
    "mit",
    "für",
    "bei",
    "ist",
    "sind",
    "wird",
    "ein",
    "eine",
    "einem",
    "eines",
    "im",
    "auf",
    "zu",
    "als",
    "nur",
    "nach",
    "von",
    "aus",
    "Fehler",
    "Hinweis",
    "Objekt",
    "Zeile",
    "Spalte",
    "Datei",
    "fehlt",
    "leer",
    "Wert",
    "Leerrohr",
    "Verbindung",
];

/// Words that would say or imply that a plan is accepted (Principle II).
const ACCEPTANCE: &[&str] = &["accept", "approv", "angenommen", "genehmigt", "freigegeben", "akzeptiert"];

fn filled(key: Key) -> Message {
    let template = key.template(Lang::De);
    template.split('{').skip(1).filter_map(|s| s.split_once('}')).fold(Message::new(key), |m, (name, _)| {
        let value = match name {
            "phase" => Arg::Phase(Phase::Planning),
            "files" | "parts" => Arg::Names(vec!["a.cpg".into(), "b.cpg".into()]),
            _ => Arg::Int(7),
        };
        m.with(name, value)
    })
}

#[test]
fn every_key_reads_in_both_languages() {
    let names = names();
    for &key in Key::ALL {
        let message = filled(key);
        for lang in Lang::ALL {
            let text = message.text(lang);
            assert!(!text.is_empty() && !text.contains('{'), "{} {lang}: {text}", key.name());
            let lower = text.to_lowercase();
            assert!(!ACCEPTANCE.iter().any(|w| lower.contains(w)), "{} {lang}: {text}", key.name());
        }
        let mut english = message.text(Lang::En);
        for name in &names {
            english = english.replace(name, "");
        }
        for word in english.split(|c: char| !c.is_alphanumeric() && c != '_') {
            assert!(
                !GERMAN.contains(&word),
                "{}: German {word:?} in {:?}",
                key.name(),
                message.text(Lang::En)
            );
        }
        assert_ne!(message.text(Lang::De), message.text(Lang::En), "{}", key.name());
    }
}

/// Every rule has a row on the rules page; every key is in the generated table (tests/keys.rs).
#[test]
fn every_rule_is_documented() {
    let rules = include_str!("../site/content/docs/rules.md");
    for key in Key::ALL {
        let rule = format!("{:?}", key.rule());
        assert!(rules.contains(&format!("| `{rule}` |")), "{rule} is not in site/content/docs/rules.md");
    }
}

#[test]
fn the_report_in_english() {
    let plan = Plan::from_zip(include_bytes!("data/incomplete.zip")).unwrap();
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    let text = report.display(Lang::En).to_string();
    assert!(text.starts_with("GIS-NB 5.1, phase 2 (Planung): 2 errors, 1 warning\n"), "{text}");
    assert!(text.contains("Error in 3.2.2.1 Trassenbau: PRJ missing"), "{text}");
    assert!(text.contains("Warning in 3.2.2.1 Trassenbau: no coordinate reference system stated"), "{text}");
    // German stays as it was, with the file in front of the reason.
    let german = report.to_string();
    assert!(german.starts_with("GIS-NB 5.1, Phase 2 (Planung): 2 Fehler, 1 Hinweis\n"), "{german}");
    assert!(german.contains("Fehler in 3.2.2.1 Trassenbau: es fehlt PRJ"), "{german}");
}

#[test]
fn json_carries_key_values_and_message() {
    let plan = Plan::from_zip(include_bytes!("data/incomplete.zip")).unwrap();
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    let json: serde_json::Value = serde_json::from_str(&report.to_json(Lang::En)).unwrap();
    assert_eq!(json["lang"], "en");
    assert_eq!(json["summary"], "GIS-NB 5.1, phase 2 (Planung): 2 errors, 1 warning");
    let extra = &json["findings"][0];
    assert_eq!(extra["key"], "ExtraFile");
    assert_eq!(extra["values"]["files"], serde_json::json!(["3.2.2.1 Trassenbau.cpg"]));
    assert_eq!(extra["message"], "the archive must hold no other files (1.2): 3.2.2.1 Trassenbau.cpg");
    let missing = &json["findings"][1];
    assert_eq!(
        (&missing["key"], &missing["values"]["parts"]),
        (&"PartMissing".into(), &serde_json::json!(["PRJ"]))
    );
    assert_eq!(missing["layer"]["file"], "3.2.2.1 Trassenbau");
}

#[test]
fn reader_errors_in_english() {
    let mut plan = Plan::new();
    let error = plan.add("netz/Trassenbau.shp", b"").unwrap_err();
    assert_eq!(error.message.key(), Key::ShapefilePart);
    assert_eq!(
        error.text(Lang::En),
        "Trassenbau.shp: part of a Shapefile; all its parts belong together in one ZIP archive (5.1 1.2)"
    );
    let error = plan.add("t.geojson", br#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{},"geometry":{"type":"Point","coordinates":[1]}}]}"#).unwrap_err();
    assert_eq!(error.message.key(), Key::PositionTooShort);
    assert!(
        error.text(Lang::En).starts_with("t.geojson: not valid GeoJSON: object 1: position with fewer"),
        "{error}"
    );
    assert!(
        error.to_string().starts_with("t.geojson: kein gültiges GeoJSON: Objekt 1: Position mit weniger"),
        "{error}"
    );
    let error = plan
        .add("t.geojson", br#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":7}]}"#)
        .unwrap_err();
    assert_eq!(error.message.key(), Key::JsonTypeValue);
    assert!(
        error.text(Lang::En).contains("properties as an object expected, found: number `7`"),
        "{}",
        error.text(Lang::En)
    );
}

#[test]
fn plan_text_cannot_steer_a_terminal_in_any_language() {
    let mut plan = Plan::new();
    plan.push(fibreplan::Layer::new(
        "evil\x1b[31m",
        fibreplan::Format::GeoJson,
        fibreplan::Crs::Unstated,
        std::sync::Arc::from(Vec::<String>::new()),
        Vec::new(),
    ));
    let report = check(&plan, Edition::V6_0, Phase::Planning);
    for lang in Lang::ALL {
        let text = report.display(lang).to_string();
        assert!(!text.contains('\x1b'), "{text:?}");
        assert!(text.contains("evil\\u{1b}[31m"), "{text:?}");
    }
}

#[test]
fn geojson_points_carry_key_and_message_not_values() {
    let plan = Plan::from_zip(include_bytes!("data/loose-end.zip")).unwrap();
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    let points: serde_json::Value = serde_json::from_str(&report.to_geojson(Lang::En)).unwrap();
    let properties = &points["features"][0]["properties"];
    assert_eq!(properties["key"], "LooseEnd");
    assert!(properties["message"].as_str().unwrap().starts_with("line end without a point"));
    assert!(properties.get("values").is_none());
}
