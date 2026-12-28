//! Reading files as GIS programs and attackers write them.

mod common;

use common::{PRJ, dbf, shp, shp_line_claiming, zip};
use fibreplan::{Arg, Edition, Key, Lang, Layer, LayerKind, Phase, Plan, Rule, Severity, Value, check};

fn street(cpg: Option<&[u8]>, raw: &[u8]) -> Value {
    let table = dbf(&[("stra_name", 40)], &[&[raw]], 1);
    let layer = Layer::from_shapefile("x.shp", &shp(&[(9.5, 51.0)]), &table, Some(PRJ), cpg).unwrap();
    layer.features[0].get("stra_name").clone()
}

#[test]
fn windows_1252_with_and_without_a_code_page() {
    let cp1252 = b"\x84Stra\xdfe\x93 \x96 12 \x80";
    let text = Value::text("„Straße“ – 12 €");
    assert_eq!(street(None, cp1252), text);
    assert_eq!(street(Some(b"1252"), cp1252), text);
    assert_eq!(street(Some(b"UTF-8"), "„Straße“ – 12 €".as_bytes()), text);
    // Latin-1 has no euro sign: what the file says is what it gets.
    assert_eq!(street(Some(b"ISO-8859-1"), b"Stra\xdfe"), Value::text("Straße"));
}

#[test]
fn a_code_page_file_is_used_and_reported() {
    let plan = Plan::from_zip(include_bytes!("data/incomplete.zip")).unwrap();
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    let extra = report.findings.iter().find(|f| f.rule == Rule::ExtraFile).unwrap();
    assert_eq!(
        extra.message.to_string(),
        "im Archiv dürfen sich keine weiteren Dateien befinden (1.2): 3.2.2.1 Trassenbau.cpg"
    );
}

#[test]
fn an_archive_packed_on_a_mac() {
    let plan = Plan::from_zip(include_bytes!("data/macos.zip")).unwrap();
    assert_eq!(plan.layers.len(), 7);
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    // Two causes, two findings: seven code pages, and the macOS copies; no copy is read as a layer.
    assert_eq!(report.findings.len(), 2, "{report}");
    let keys: Vec<_> = report.findings.iter().map(|f| (f.message.key(), f.severity)).collect();
    assert_eq!(keys, [(Key::ExtraFile, Severity::Error), (Key::ExtraFileMacos, Severity::Error)]);
    assert_eq!(report.findings[0].message.to_string().matches(".cpg").count(), 7);
    let Some(Arg::Names(files)) = report.findings[0].message.get("files") else { panic!("files") };
    assert_eq!(files.len(), 7);
    assert!(
        report.findings[1]
            .message
            .text(Lang::En)
            .ends_with("macOS metadata (__MACOSX, ._*, .DS_Store), made when packing on a Mac")
    );
}

#[test]
fn extra_files_in_6_0_are_a_warning() {
    let archive = include_bytes!("data/plan-6.0.zip");
    let plan = Plan::from_zip(archive).unwrap();
    let mut with_readme = Plan::from_zip(&zip(&[("README.txt", b"Notizen")])).unwrap();
    with_readme.layers = plan.layers;
    let report = check(&with_readme, Edition::V6_0, Phase::FinalReport);
    assert_eq!(report.findings.len(), 1, "{report}");
    let extra = &report.findings[0];
    assert_eq!((extra.rule, extra.severity), (Rule::ExtraFile, Severity::Warning));
    assert_eq!(extra.message.to_string(), "weitere Dateien im Archiv, nicht geprüft: README.txt");
}

#[test]
fn the_same_layer_in_two_folders_is_two_layers() {
    let plan = Plan::from_zip(include_bytes!("data/folders.zip")).unwrap();
    assert_eq!(plan.layers.len(), 8);
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    let rules: Vec<_> = report.findings.iter().map(|f| f.rule).collect();
    assert_eq!(rules, [Rule::DuplicateLayer], "{report}");
}

#[test]
fn many_extra_files_are_counted_not_listed() {
    let names: Vec<String> = (0..1_000).map(|i| format!("notiz-{i}.txt")).collect();
    let entries: Vec<(&str, &[u8])> = names.iter().map(|n| (n.as_str(), &b""[..])).collect();
    let plan = Plan::from_zip(&zip(&entries)).unwrap();
    let report = check(&plan, Edition::V5_1, Phase::FinalReport);
    let extra = report.findings.iter().find(|f| f.rule == Rule::ExtraFile).unwrap();
    assert_eq!(extra.message.to_string().matches("notiz-").count(), 20);
    assert!(extra.message.to_string().ends_with("notiz-19.txt und 980 weitere"), "{}", extra.message);
}

#[test]
fn an_entry_name_cannot_drive_the_terminal() {
    let plan = Plan::from_zip(&zip(&[("\u{1b}[2J.txt", b"")])).unwrap();
    let text = check(&plan, Edition::V5_1, Phase::FinalReport).to_string();
    assert!(!text.contains('\u{1b}') && text.contains("\\u{1b}[2J.txt"), "{text}");
}

#[test]
fn extensions_in_upper_case() {
    let (points, table) = (shp(&[(9.5, 51.0)]), dbf(&[("text", 5)], &[&[b"a"]], 1));
    let archive =
        zip(&[("Notizen.SHP", &points), ("Notizen.SHX", b""), ("Notizen.DBF", &table), ("Notizen.Prj", PRJ)]);
    let plan = Plan::from_zip(&archive).unwrap();
    assert_eq!(plan.layers.len(), 1);
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    assert!(
        report.findings.iter().all(|f| f.rule != Rule::PartMissing && f.rule != Rule::ExtraFile),
        "{report}"
    );
}

#[test]
fn geojson_line_by_line_is_named() {
    let lines = b"{\"type\":\"Feature\",\"properties\":{\"verb_id\":\"V-1\"},\"geometry\":null}\n\
                  {\"type\":\"Feature\",\"properties\":{\"verb_id\":\"V-2\"},\"geometry\":null}\n";
    let error = Layer::from_geojson("4.11 Verbindungen.geojson", lines).unwrap_err();
    assert!(error.to_string().starts_with("GeoJSON zeilenweise"), "{error}");
    let mut plan = Plan::new();
    assert!(plan.add("4.11 Verbindungen.geojson", lines).unwrap_err().to_string().contains("Verbindungen"));
}

#[test]
fn a_postcode_as_number_loses_its_zero() {
    let mut plan = Plan::from_zip(include_bytes!("data/plan.zip")).unwrap();
    let area = plan.layers.iter_mut().find(|l| l.kind(Edition::V5_1) == Some(LayerKind::TenderArea)).unwrap();
    area.features[0].set("plz", Value::Integer(1234));
    let report = check(&plan, Edition::V5_1, Phase::Planning);
    let finding = &report.findings[0];
    assert_eq!((finding.rule, finding.field.as_deref()), (Rule::WrongType, Some("plz")), "{report}");
    assert!(finding.message.to_string().starts_with("Text erwartet"));
}

#[test]
fn counts_that_claim_more_than_the_bytes_hold() {
    let points = shp(&[(9.5, 51.0)]);
    let one_row = dbf(&[("a", 3)], &[&[b"x"]], 1);
    let claims_a_million = dbf(&[("a", 3)], &[&[b"x"]], 1_000_000);
    assert!(Layer::from_shapefile("x", &points, &one_row, None, None).is_ok());
    assert!(Layer::from_shapefile("x", &points, &claims_a_million, None, None).is_err());
    assert!(Layer::from_shapefile("x", &shp_line_claiming(2), &one_row, None, None).is_ok());
    for claim in [3, 1 << 28, i32::MAX, -1] {
        assert!(Layer::from_shapefile("x", &shp_line_claiming(claim), &one_row, None, None).is_err());
    }
}

#[test]
fn offsets_near_the_end_of_the_address_space() {
    let good = zip(&[("a.geojson", b"{}")]);
    // The directory starts after the local header (30 bytes, the name, the data); its local offset is at +42.
    let directory = 30 + "a.geojson".len() + 2;
    for offset in [u32::MAX, u32::MAX - 29, u32::MAX - 46, 0x8000_0000] {
        let mut bad = good.clone();
        bad[directory + 42..directory + 46].copy_from_slice(&offset.to_le_bytes());
        assert!(Plan::from_zip(&bad).is_err());
    }
    // The end record pointing past the end.
    let mut bad = good.clone();
    let end = bad.len() - 22;
    bad[end + 16..end + 20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(Plan::from_zip(&bad).is_err());
}

#[test]
fn an_unreadable_file_is_named_once_in_german() {
    let message = |name: &str, bytes: &[u8]| Plan::new().add(name, bytes).unwrap_err().to_string();
    assert_eq!(
        message("a/b.geojson", b"junk"),
        "b.geojson: kein gültiges GeoJSON: kein JSON an dieser Stelle (Zeile 1, Spalte 1)"
    );
    assert_eq!(
        message("b.geojson", br#"{"type":"FeatureCollection","features":"x"}"#),
        r#"b.geojson: kein gültiges GeoJSON: eine Liste von Features erwartet, gefunden: Text "x" (Zeile 1, Spalte 42)"#
    );
    assert!(
        message("b.geojson", br#"{"type":"FeatureCollection","features":["#)
            .contains("Datei endet mitten im JSON")
    );
    assert!(message("plan.zip", b"PK junk").starts_with("plan.zip: "));
}

#[test]
fn a_file_name_cannot_drive_the_terminal() {
    let layer =
        Layer::from_geojson("\u{1b}[2Jnetz", br#"{"type":"FeatureCollection","features":[]}"#).unwrap();
    let mut plan = Plan::new();
    plan.push(layer);
    let text = check(&plan, Edition::V6_0, Phase::FinalReport).to_string();
    assert!(!text.contains('\u{1b}'), "{text}");
    assert!(text.contains("\\u{1b}[2J"), "{text}");
}

#[test]
fn a_cp437_entry_name_reads_right_and_stays_harmless() {
    // An old archiver: no UTF-8 flag, umlauts in code page 437, and an escape sequence.
    let mut archive = zip(&[("\u{1b}[2JQQQ.txt", b"")]);
    let at = archive.windows(3).position(|w| w == b"QQQ").unwrap();
    archive[at..at + 3].copy_from_slice(b"\x84\x94\x81");
    let central = archive.windows(3).rposition(|w| w == b"QQQ").unwrap();
    archive[central..central + 3].copy_from_slice(b"\x84\x94\x81");
    let text = check(&Plan::from_zip(&archive).unwrap(), Edition::V5_1, Phase::FinalReport).to_string();
    assert!(!text.contains('\u{1b}') && text.contains("\\u{1b}[2Jäöü.txt"), "{text}");
}

#[test]
fn the_address_list_as_a_spreadsheet_writes_it() {
    let mut plan = Plan::new();
    plan.add("Adressen.CSV", include_bytes!("data/addresses.csv")).unwrap();
    let layer = &plan.layers[0];
    assert_eq!(layer.kind(Edition::V5_1), Some(LayerKind::SurveyArea));
    let a1 = &layer.features[0];
    assert_eq!(a1.get("stra_name"), &Value::text("Lindenstraße"));
    assert_eq!(a1.get("x"), &Value::Float(51.001));
    assert_eq!(a1.get("y"), &Value::Float(9.502));
    assert_eq!(a1.get("plz"), &Value::text("99999"));
    assert_eq!(a1.get("nr"), &Value::Integer(3));
    let report = check(&plan, Edition::V5_1, Phase::MarketSurvey);
    let keys: Vec<Key> = report.findings.iter().map(|f| f.message.key()).collect();
    assert_eq!(keys, [Key::Encoding], "{report}");
    assert_eq!(report.counts.survey_area, Some(2));
    // Outside 5.1 phase 1 a CSV is the wrong format: in another phase, and in 6.0, which allows GeoJSON only.
    let later = check(&plan, Edition::V5_1, Phase::Planning);
    assert!(later.findings.iter().any(|f| f.message.key() == Key::WrongFormatCsvPhase), "{later}");
    let six = check(&plan, Edition::V6_0, Phase::Planning);
    let wrong = six.findings.iter().find(|f| f.message.key() == Key::WrongFormat).unwrap();
    assert_eq!(wrong.message.text(Lang::En), "CSV, only GeoJSON is allowed (2.2)");
}

#[test]
fn plans_as_qgis_and_openjump_write_them() {
    // The widths, kinds and extra files of real exports by QGIS 4.4.0 and OpenJUMP 2.4.1: only the files beside the
    // four parts break 5.1 1.2.
    for (archive, network) in
        [(&include_bytes!("data/qgis.zip")[..], "Geh_001"), (include_bytes!("data/openjump.zip"), "Gehäuse")]
    {
        let plan = Plan::from_zip(archive).unwrap();
        let report = check(&plan, Edition::V5_1, Phase::FinalReport);
        let keys: Vec<Key> = report.findings.iter().map(|f| f.message.key()).collect();
        assert_eq!(keys, [Key::ExtraFile], "{report}");
        let ducts = plan.layer(Edition::V5_1, LayerKind::Ducts).unwrap();
        assert!(matches!(ducts.features[0].get("lae_lr"), Value::Float(_)));
        let sites = plan.layer(Edition::V5_1, LayerKind::Facilities).unwrap();
        assert!(sites.features.iter().any(|f| f.get("bezeichner") == &Value::text(network)), "{network}");
    }
}
