//! What makes a finding worth acting on: damage is named, correct plans are not, and one cause is one finding.

mod common;

use common::entries;
use fibreplan::{
    Arg, Coord, Edition, Geometry, Key, Lang, Layer, LayerKind, Phase, Plan, Report, Severity, Value, check,
    compare,
};

use Edition::{V5_1, V6_0};
use LayerKind::*;

const PLAN_5_1: &[u8] = include_bytes!("data/plan.zip");
const PLAN_6_0: &[u8] = include_bytes!("data/plan-6.0.zip");

fn layer(plan: &mut Plan, edition: Edition, kind: LayerKind) -> &mut Layer {
    plan.layers.iter_mut().find(|l| l.kind(edition) == Some(kind)).unwrap()
}

fn keys(report: &Report) -> Vec<Key> {
    report.findings.iter().map(|f| f.message.key()).collect()
}

fn line(points: &[(f64, f64)]) -> Vec<Coord> {
    points.iter().map(|&(x, y)| Coord { x, y }).collect()
}

#[test]
fn a_flipped_bit_is_found() {
    let files = entries(PLAN_5_1);
    let files: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
    let mut archive = common::zip(&files);
    assert_eq!(keys(&check(&Plan::from_zip(&archive).unwrap(), V5_1, Phase::FinalReport)), []);
    let at = archive.windows(7).position(|w| w == b"PoP_001").unwrap();
    archive[at] ^= 1;
    let report = check(&Plan::from_zip(&archive).unwrap(), V5_1, Phase::FinalReport);
    // One cause, one error: the layer is there, so it is not missing as well.
    assert_eq!(keys(&report), [Key::ZipChecksum], "{report}");
}

#[test]
fn renumbered_objects_are_named_in_one_finding() {
    let before = Plan::from_zip(PLAN_5_1).unwrap();
    let mut now = before.clone();
    for (feature, id) in layer(&mut now, V5_1, Trenches).features.iter_mut().zip([3, 1, 2]) {
        feature.set("id", Value::Integer(id));
    }
    let found = compare(&before, &now, V5_1);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].features.len(), 3);
    let changes = ["1 → 3", "2 → 1", "3 → 2"].map(String::from).to_vec();
    assert_eq!(found[0].message.get("changes"), Some(&Arg::Names(changes)));
}

#[test]
fn an_object_that_moved_keeps_its_id() {
    let before = Plan::from_zip(PLAN_5_1).unwrap();
    let mut now = before.clone();
    layer(&mut now, V5_1, Trenches).features[2].geometry =
        Some(Geometry::Lines(vec![line(&[(9.51, 51.01), (9.52, 51.01)])]));
    assert_eq!(compare(&before, &now, V5_1), []);
    // An id that names an object elsewhere now, and the object under a new id: renumbered.
    layer(&mut now, V5_1, Trenches).features[0].set("id", Value::Integer(3));
    layer(&mut now, V5_1, Trenches).features[2].set("id", Value::Integer(1));
    let found = compare(&before, &now, V5_1);
    assert_eq!(found[0].message.get("changes"), Some(&Arg::Names(vec!["1 → 3".into()])), "{found:?}");
    assert_eq!(found.len(), 1);
}

fn loose_ends(parts: Vec<Vec<Coord>>) -> usize {
    let mut plan = Plan::from_zip(PLAN_5_1).unwrap();
    let trenches = layer(&mut plan, V5_1, Trenches);
    let mut feature = trenches.features[0].clone();
    feature.set("id", Value::Integer(9));
    feature.geometry = Some(Geometry::Lines(parts));
    trenches.features.push(feature);
    let report = check(&plan, V5_1, Phase::FinalReport);
    report.findings.iter().filter(|f| f.message.key() == Key::LooseEnd).map(|f| f.features.len()).sum()
}

#[test]
fn a_line_that_touches_a_line_is_not_loose() {
    // The plan's first trench runs from (9.5, 51) to (9.502, 51) with no vertex between.
    let (on, off) = ((9.501, 51.0), (9.501, 51.0005));
    assert_eq!(loose_ends(vec![line(&[on, off])]), 1, "only the end in the field");
    // Two parts of one line meet in the field; the outer ends touch the trench and the PoP.
    assert_eq!(loose_ends(vec![line(&[on, off]), line(&[off, (9.5, 51.0)])]), 0);
    // A part that meets nothing keeps both its ends loose: a line does not touch itself.
    assert_eq!(loose_ends(vec![line(&[(9.51, 51.01), (9.511, 51.01), (9.512, 51.01)])]), 2);
}

#[test]
fn truth_is_no_number_and_no_text() {
    let mut plan = Plan::from_zip(PLAN_6_0).unwrap();
    let sites = layer(&mut plan, V6_0, Facilities);
    sites.features[0].set("kollokatio", Value::Bool(true));
    sites.features[0].set("bezeichner", Value::Bool(false));
    let report = check(&plan, V6_0, Phase::FinalReport);
    assert_eq!(keys(&report), [Key::WrongTypeInteger, Key::WrongTypeTextBool]);
    let layer = Layer::from_geojson(
        "x",
        br#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"a":true},"geometry":null}]}"#,
    );
    assert_eq!(layer.unwrap().features[0].get("a"), &Value::Bool(true));
}

#[test]
fn an_address_without_uuid_gets_one_on_submission() {
    let mut plan = Plan::from_zip(PLAN_5_1).unwrap();
    layer(&mut plan, V5_1, TenderArea).features[0].set("uuid", Value::Null);
    assert_eq!(keys(&check(&plan, V5_1, Phase::FinalReport)), []);
}

#[test]
fn a_mistake_in_every_object_does_not_bury_the_rest() {
    let mut plan = Plan::from_zip(PLAN_6_0).unwrap();
    let table = layer(&mut plan, V6_0, ConnectionDucts);
    for i in 0..500 {
        let mut row = table.features[0].clone();
        row.set("lr_id", Value::text(format!("X{i}")));
        table.features.push(row);
    }
    let report = check(&plan, V6_0, Phase::FinalReport);
    assert_eq!(report.findings.len(), 500);
    let text = report.display(Lang::En).to_string();
    assert_eq!(text.lines().count(), 2 + 10 + 1, "{text}");
    assert!(text.ends_with("  … and 490 more of this kind (all in the JSON report)\n"), "{text}");

    // Ids given twice are one finding: each object carries its id.
    let mut plan = Plan::from_zip(PLAN_6_0).unwrap();
    let ducts = layer(&mut plan, V6_0, Ducts);
    let copies = ducts.features.clone();
    ducts.features.extend(copies);
    let report = check(&plan, V6_0, Phase::FinalReport);
    assert_eq!(keys(&report), [Key::DuplicateId]);
    let ids: Vec<_> = report.findings[0].features.iter().filter_map(|f| f.id.as_deref()).collect();
    assert_eq!(ids, ["LR-1", "LR-1", "LR-2", "LR-2", "LR-3", "LR-3"]);
}

#[test]
fn a_deleted_record_counts_as_the_gis_counts() {
    let mut dbf = common::dbf(&[("endkunde", 4)], &[&[b"x"], &[b"x"], &[b"x"], &[b"x"]], 4);
    let first = 32 + 32 + 1;
    dbf[first] = b'*';
    dbf[first + 2 * 5] = b'*';
    let shp = common::shp(&[(9.5, 51.0); 4]);
    let layer =
        Layer::from_shapefile("3.2.1.2 Endverbraucher.shp", &shp, &dbf, Some(common::PRJ), None).unwrap();
    assert_eq!([layer.record(0), layer.record(1)], [1, 3]);
    let mut plan = Plan::new();
    plan.push(layer);
    let report = check(&plan, V5_1, Phase::FinalReport);
    let wrong = report.findings.iter().find(|f| f.message.key() == Key::WrongTypeInteger).unwrap();
    assert_eq!(wrong.features.iter().map(|f| f.index).collect::<Vec<_>>(), [1, 3]);
}

/// The findings of a plan apart from the Hinweis to pack it.
fn unpacked(report: &Report) -> Vec<Key> {
    let not_packed: Vec<_> =
        report.findings.iter().filter(|f| f.message.key() == Key::NotPacked).map(|f| f.severity).collect();
    assert_eq!(not_packed, [Severity::Warning]);
    keys(report).into_iter().filter(|k| *k != Key::NotPacked).collect()
}

#[test]
fn loose_shapefile_parts_in_any_order() {
    for archive in [PLAN_5_1, include_bytes!("data/qgis.zip"), include_bytes!("data/openjump.zip")] {
        let packed = Plan::from_zip(archive).unwrap();
        let mut files = entries(archive);
        for _ in 0..2 {
            let mut plan = Plan::new();
            for (name, data) in &files {
                plan.add(&format!("export/{name}"), data).unwrap();
            }
            for layer in &packed.layers {
                let mut same = plan.layers.iter().find(|l| l.name == layer.name).unwrap().clone();
                same.crs = layer.crs.clone();
                assert_eq!(&same, layer);
            }
            let sidecars = files.iter().any(|(n, _)| n.ends_with(".qmd"));
            let expected: &[Key] = if sidecars { &[Key::ExtraFileLoose] } else { &[] };
            assert_eq!(unpacked(&check(&plan, V5_1, Phase::FinalReport)), expected);
            files.reverse();
        }
    }
}

#[test]
fn parts_of_two_folders_never_mix() {
    let files = entries(PLAN_5_1);
    let mut plan = Plan::new();
    for folder in ["alt", "neu"] {
        for (name, data) in files.iter().filter(|(n, _)| n.starts_with("3.2.2.1")) {
            plan.add(&format!("{folder}/{name}"), data).unwrap();
        }
    }
    assert_eq!(plan.layers.len(), 2);
    // Without the paths, the second file of a name is an error, never a mixture.
    let mut plan = Plan::new();
    let (name, data) = &files[0];
    plan.add(name, data).unwrap();
    let error = plan.add(name, data).unwrap_err();
    assert_eq!(error.message.key(), Key::ShapefilePartTwice);
}

#[test]
fn a_loose_layer_with_a_part_missing_or_damaged() {
    let mut plan = Plan::new();
    for (name, data) in entries(PLAN_5_1) {
        if name == "3.2.2.1 Trassenbau.shx" || name == "3.2.2.2 Leerrohre.shp" {
            continue;
        }
        let data = if name == "3.2.2.3 Verbindungen.dbf" { &data[..40] } else { &data[..] };
        plan.add(&name, data).unwrap();
    }
    let report = check(&plan, V5_1, Phase::FinalReport);
    let mut found = unpacked(&report);
    found.sort();
    // No layer is named as missing on top: each cause once.
    assert_eq!(found, [Key::PartMissing, Key::PartMissing, Key::DbfTooShort], "{report}");
}

#[test]
fn counts_that_make_no_sense() {
    let found = |art: i64, all: i64| {
        let mut plan = Plan::from_zip(PLAN_6_0).unwrap();
        let cable = &mut layer(&mut plan, V6_0, Connections).features[0];
        cable.set("verb_art", Value::Integer(art));
        cable.set("anzahl_f_a", Value::Integer(all));
        cable.set("f_a_reserv", Value::Integer(0));
        keys(&check(&plan, V6_0, Phase::FinalReport))
    };
    assert_eq!(found(11, 144), []);
    assert_eq!(found(11, 288), [], "a line may stand for two cables");
    assert_eq!(found(11, 100), [Key::FibreCount]);
    assert_eq!(found(5, 0), [Key::FibreCount]);
    assert_eq!(found(5, -6)[0], Key::ReserveTooLargeFibres);
    assert!(found(5, -6).contains(&Key::NegativeValue) && !found(5, -6).contains(&Key::FibreCount));
}

#[test]
fn a_loose_part_cut_anywhere_is_a_finding_or_an_error() {
    let files = entries(PLAN_5_1);
    let parts: Vec<_> = files.iter().filter(|(n, _)| n.starts_with("3.2.2.2")).collect();
    for (cut, whole) in parts.iter().enumerate() {
        for len in 0..whole.1.len() {
            let mut plan = Plan::new();
            for (i, (name, data)) in parts.iter().enumerate() {
                let data = if i == cut { &data[..len] } else { &data[..] };
                let _ = plan.add(name, data);
            }
            let _ = check(&plan, V5_1, Phase::FinalReport).to_string();
        }
    }
}
