//! Reading files as GIS programs and attackers write them.

mod common;

use common::{PRJ, dbf, shp, shp_line_claiming, zip};
use fibreplan::{Edition, Layer, LayerKind, Phase, Plan, Rule, Value, check};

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
    assert!(extra.message.ends_with("Trassenbau.cpg (Zeichensatz UTF-8 verwendet)"), "{report}");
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
    assert!(finding.message.starts_with("Text erwartet"));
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
