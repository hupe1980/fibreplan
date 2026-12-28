//! Every message key provoked: for each key a change to an invented plan, delivery or file that makes fibreplan say
//! it. The list is published as site/content/docs/keys.md; `BLESS=1 cargo test --test keys` writes it again.

mod common;

use std::collections::BTreeMap;

use fibreplan::{
    Coord, Crs, Edition, Feature, Geometry, Key, Lang, LayerKind, Phase, Plan, Report, Value, check, compare,
};

const PLAN_5_1: &[u8] = include_bytes!("data/plan.zip");
const PLAN_6_0: &[u8] = include_bytes!("data/plan-6.0.zip");
const ADDRESSES: &[u8] = include_bytes!("data/addresses.csv");

use Edition::{V5_1, V6_0};
use LayerKind::*;
use Phase::{FinalReport, InterimReport, MarketSurvey, Planning};

fn keys(report: &Report) -> Vec<Key> {
    report.findings.iter().map(|f| f.message.key()).collect()
}

fn plan(edition: Edition) -> Plan {
    Plan::from_zip(if edition == V5_1 { PLAN_5_1 } else { PLAN_6_0 }).unwrap()
}

/// The plan of the edition, changed, checked for phase 4.
fn changed(edition: Edition, change: impl FnOnce(&mut Plan)) -> Vec<Key> {
    let mut plan = plan(edition);
    change(&mut plan);
    keys(&check(&plan, edition, FinalReport))
}

/// The features of a layer.
fn features(plan: &mut Plan, edition: Edition, kind: LayerKind) -> &mut Vec<Feature> {
    &mut plan.layers.iter_mut().find(|l| l.kind(edition) == Some(kind)).unwrap().features
}

/// One value of one feature, changed.
fn set(edition: Edition, kind: LayerKind, index: usize, field: &'static str, value: Value) -> Vec<Key> {
    changed(edition, |p| features(p, edition, kind)[index].set(field, value))
}

/// One geometry, changed.
fn geometry(edition: Edition, kind: LayerKind, index: usize, geometry: Option<Geometry>) -> Vec<Key> {
    changed(edition, |p| features(p, edition, kind)[index].geometry = geometry)
}

/// An auxiliary table of 6.0 with two text fields, filled.
fn table(plan: &mut Plan, kind: LayerKind, fields: [&str; 2], rows: &[[&str; 2]]) {
    let layer = plan.layers.iter_mut().find(|l| l.kind(V6_0) == Some(kind)).unwrap();
    layer.fields = fields.iter().map(|f| f.to_string()).collect();
    layer.features = rows
        .iter()
        .map(|row| {
            let mut f = Feature::new(layer.fields.clone());
            for (field, value) in fields.iter().zip(row) {
                f.set(field, Value::text(*value));
            }
            f
        })
        .collect();
}

fn point(x: f64, y: f64) -> Option<Geometry> {
    Some(Geometry::Points(vec![Coord { x, y }]))
}

/// A file read on its own and checked against 6.0 phase 2: the reader's error, or the findings.
fn read(name: &str, bytes: &[u8]) -> Vec<Key> {
    let mut plan = Plan::new();
    match plan.add(name, bytes) {
        Err(e) => vec![e.message.key()],
        Ok(()) => keys(&check(&plan, V6_0, Planning)),
    }
}

/// A ZIP archive of the entries, read and checked against 5.1 phase 2.
fn zipped(entries: &[(&str, &[u8])]) -> Vec<Key> {
    zipped_bytes(&common::zip(entries))
}

fn zipped_bytes(archive: &[u8]) -> Vec<Key> {
    match Plan::from_zip(archive) {
        Err(e) => vec![e.message.key()],
        Ok(plan) => keys(&check(&plan, V5_1, Planning)),
    }
}

/// A Shapefile layer with one point and the given SHP and DBF, in an archive.
fn shapefile(shp: &[u8], dbf: &[u8]) -> Vec<Key> {
    zipped(&[
        ("3.2.1.2 Endverbraucher.shp", shp),
        ("3.2.1.2 Endverbraucher.shx", b""),
        ("3.2.1.2 Endverbraucher.dbf", dbf),
        ("3.2.1.2 Endverbraucher.prj", common::PRJ),
    ])
}

fn dbf_one() -> Vec<u8> {
    common::dbf(&[("endkunde", 4)], &[&[b"1"]], 1)
}

fn geojson(text: &str) -> Vec<Key> {
    read("4.5 Endverbraucher.geojson", text.as_bytes())
}

fn feature(geometry: &str) -> String {
    format!(
        r#"{{"type":"FeatureCollection","features":[{{"type":"Feature","properties":{{"endv_id":"E-1"}},"geometry":{geometry}}}]}}"#
    )
}

/// The invented delivery, changed, checked against 6.0 phase 3; every file with its true size.
fn delivery(change: impl FnOnce(&mut BTreeMap<String, Vec<u8>>)) -> Vec<Key> {
    delivery_sized(change, |_| None)
}

fn delivery_sized(
    change: impl FnOnce(&mut BTreeMap<String, Vec<u8>>),
    size: impl Fn(&str) -> Option<u64>,
) -> Vec<Key> {
    let mut files = common::delivery();
    change(&mut files);
    let mut plan = Plan::new();
    for (name, bytes) in &files {
        if let Err(e) = plan.add_head(name, bytes, size(name).unwrap_or(bytes.len() as u64)) {
            return vec![e.message.key()];
        }
    }
    keys(&check(&plan, V6_0, InterimReport))
}

fn edit(files: &mut BTreeMap<String, Vec<u8>>, name: &str, from: &str, to: &str) {
    let text = String::from_utf8(files[name].clone()).unwrap();
    assert!(text.contains(from), "{from} not in {name}");
    files.insert(name.to_string(), text.replace(from, to).into_bytes());
}

/// A trajectory of `rows` positions `step` metres apart along a straight line, then `back` positions back, at `hz`.
fn trajectory(rows: usize, step: f64, back: usize, hz: f64, time: impl Fn(usize, f64) -> f64) -> Vec<u8> {
    let mut out = String::from(
        "gps_seconds,lon,lat,alt,roll,pitch,yaw,heading,positioningMode,solutionType,satellitesRover,satellitesValid,PDOP\n",
    );
    for i in 0..rows + back {
        let along = if i < rows { i as f64 } else { (2 * rows - i - 2) as f64 };
        let t = time(i, 432_000.0 + i as f64 / hz);
        out.push_str(&format!(
            "{t:.2},{:.3},5650701.5,101.2,0.1,-0.4,90,90,RTK,fixed,14,12,1.3\n",
            535_000.0 + along * step
        ));
    }
    out.into_bytes()
}

fn las_patch(files: &mut BTreeMap<String, Vec<u8>>, from: &[u8], to: &[u8]) {
    common::patch(files.get_mut("scan.las").unwrap(), from, to);
}

/// The previous submission, then the plan, of 5.1.
fn compared(previous: Plan, plan: Plan, edition: Edition) -> Vec<Key> {
    compare(&previous, &plan, edition).iter().map(|f| f.message.key()).collect()
}

fn addresses(change: impl FnOnce(String) -> String, phase: Phase) -> Vec<Key> {
    let text: String = ADDRESSES.iter().map(|&b| b as char).collect();
    let text = change(text);
    let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
    let mut plan = Plan::new();
    plan.add("adressen.csv", &bytes).unwrap();
    keys(&check(&plan, V5_1, phase))
}

/// What provokes a key, and the keys fibreplan then says.
struct Case {
    key: Key,
    how: &'static str,
    run: Box<dyn Fn() -> Vec<Key>>,
}

/// Keys that need a plan too large for a test of the whole program: provoked by a unit test with a small budget.
const UNIT: [(Key, &str, &str); 3] = [
    (
        Key::CheckSkippedEnds,
        "a layer with loose ends and more than 5 000 000 line pieces",
        "src/check/network.rs",
    ),
    (
        Key::CheckSkippedPieces,
        "a 5.1 plan of more than 5 000 000 line pieces in trenches and ducts",
        "src/check/network.rs",
    ),
    (
        Key::CheckSkippedWork,
        "a 5.1 plan whose lines need more than 200 000 000 steps to compare",
        "src/check/network.rs",
    ),
];

macro_rules! cases {
    ($($key:ident: $how:literal => $run:expr;)*) => {
        vec![$(Case { key: Key::$key, how: $how, run: Box::new(move || $run) },)*]
    };
}

fn cases() -> Vec<Case> {
    let p51 = || plan(V5_1);
    cases! {
        NoPlanInPhaseMarketSurvey: "the 6.0 plan checked for phase 1" =>
            keys(&check(&plan(V6_0), V6_0, MarketSurvey));
        NoPlanInPhaseConstruction: "the 6.0 plan checked for phase 3" =>
            keys(&check(&plan(V6_0), V6_0, InterimReport));
        TooLarge: "a 5.1 submission of 201 MByte" => changed(V5_1, |p| p.size = 201 << 20);
        TooLargePhoto: "a photo of 11 MByte" =>
            delivery_sized(|_| {}, |name| (name == "photo-01.jpg").then_some(11 << 20));
        WrongFormat: "a 6.0 layer as a Shapefile" => changed(V6_0, |p| p.layers[5].format = fibreplan::Format::Shapefile);
        WrongFormatCsvPhase: "the address list as CSV in 5.1 phase 2" => addresses(|t| t, Planning);
        WrongFormatPhoto: "a photo that is no JPEG" => delivery(|f| { f.insert("photo-01.jpg".into(), b"GIF89a".to_vec()); });
        ExtraFile: "a `.cpg` in a 5.1 archive" =>
            zipped_bytes(include_bytes!("data/incomplete.zip"));
        ExtraFileUnchecked: "a `.txt` in a 6.0 archive" => {
            let mut plan = Plan::new();
            plan.add("plan.zip", &common::zip(&[("4.6 Trassenbau.geojson", br#"{"type":"FeatureCollection","features":[]}"#), ("liesmich.txt", b"x")])).unwrap();
            keys(&check(&plan, V6_0, Planning))
        };
        ExtraFileDelivery: "a point cloud with the 5.1 plan" => changed(V5_1, |p| {
            p.add("scan.las", &common::delivery()["scan.las"]).unwrap();
        });
        ExtraFileMacos: "a 5.1 archive packed on a Mac" => zipped_bytes(include_bytes!("data/macos.zip"));
        ExtraFileMacosUnchecked: "a 6.0 archive packed on a Mac" => {
            let mut plan = Plan::new();
            plan.add("plan.zip", &common::zip(&[("4.6 Trassenbau.geojson", br#"{"type":"FeatureCollection","features":[]}"#), ("__MACOSX/._4.6 Trassenbau.geojson", b"x")])).unwrap();
            keys(&check(&plan, V6_0, Planning))
        };
        PartMissing: "a Shapefile without its PRJ" => zipped_bytes(include_bytes!("data/incomplete.zip"));
        WrongCrs: "a 5.1 layer in EPSG:25832" => changed(V5_1, |p| p.layers[0].crs = Crs::Other("EPSG:25832".into()));
        WrongCrsPointCloud: "a point cloud in EPSG:4647" =>
            delivery(|f| las_patch(f, &[0x00, 0x0C, 0, 0, 1, 0, 0xE8, 0x64], &[0x00, 0x0C, 0, 0, 1, 0, 0x27, 0x12]));
        WrongCrsTrajectory: "a trajectory in degrees" =>
            delivery(|f| edit(f, "trajectory.csv", "535000.000,5650701.500", "9.495,51.001"));
        CrsNotStated: "a Shapefile without its PRJ" => zipped_bytes(include_bytes!("data/incomplete.zip"));
        CrsNotStatedRfc7946: "a 5.1 GeoJSON layer without `crs`" => {
            let text = include_str!("data/3.2.2.3 Verbindungen.geojson");
            let mut json: serde_json::Value = serde_json::from_str(text).unwrap();
            json.as_object_mut().unwrap().remove("crs");
            let mut plan = Plan::new();
            plan.add("3.2.2.3 Verbindungen.geojson", json.to_string().as_bytes()).unwrap();
            keys(&check(&plan, V5_1, Planning))
        };
        CrsNotStatedPointCloud: "a point cloud without GeoTIFF keys" =>
            delivery(|f| las_patch(f, b"LASF_Projection", b"LASF_Xrojection"));
        OutsideGermanyMetres: "a 5.1 site in metres" => geometry(V5_1, Facilities, 0, point(535_000.0, 5_650_000.0));
        OutsideGermany: "a 5.1 site in Paris" => geometry(V5_1, Facilities, 0, point(2.35, 48.85));
        OutsideGermanyPhoto: "a photo taken in Paris" =>
            delivery(|f| { f.insert("photo-01.jpg".into(), common::jpeg(true, Some((48.85, 2.35)))); });
        OutsideGermanyOrigin: "vector data whose origin is in Paris" =>
            delivery(|f| edit(f, "vector.geojson", "9.495,\n     51.001", "2.35,\n     48.85"));
        OtherEdition: "the 5.1 plan checked against 6.0" => keys(&check(&plan(V5_1), V6_0, Planning));
        UnknownLayer: "a GeoJSON file that is no layer" => read("notizen.geojson", br#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"notiz":"x"},"geometry":null}]}"#);
        DuplicateLayer: "5.1 Trassenbau in two folders" => zipped_bytes(include_bytes!("data/folders.zip"));
        LayerMissing: "the 5.1 plan without Trassenbau" =>
            changed(V5_1, |p| p.layers.retain(|l| l.kind(V5_1) != Some(Trenches)));
        FieldMissing: "5.1 Verbindungen without `anzahl_f_a`" => changed(V5_1, |p| {
            let layer = p.layers.iter_mut().find(|l| l.kind(V5_1) == Some(Connections)).unwrap();
            layer.fields = layer.fields.iter().map(|f| if f == "anzahl_f_a" { "anzahl".to_string() } else { f.clone() }).collect();
        });
        FieldMissingTrajectory: "a trajectory without DOP" => delivery(|f| edit(f, "trajectory.csv", "PDOP", "P"));
        FieldMissingVectorData: "vector data without E-Akte" => delivery(|f| edit(f, "vector.geojson", "e_akte", "akte"));
        FieldEmpty: "5.1 `anzahl_f_a` empty" => set(V5_1, Connections, 0, "anzahl_f_a", Value::Null);
        FieldEmptyNull: "6.0 `lagegenau` null" => set(V6_0, Facilities, 0, "lagegenau", Value::Null);
        FieldEmptyIf: "5.1 `lr_anzahl` empty for a bundle" => set(V5_1, Ducts, 0, "lr_anzahl", Value::Null);
        FieldEmptyIfNull: "6.0 `lr_anzahl` null for a bundle" => set(V6_0, Ducts, 0, "lr_anzahl", Value::Null);
        ExplanationMissing: "5.1 `lr_art` 99 without `lr_sonst`" => set(V5_1, Ducts, 1, "lr_art", Value::Integer(99));
        WrongTypeInteger: "5.1 `anzahl_f_a` 1.5" => set(V5_1, Connections, 0, "anzahl_f_a", Value::Float(1.5));
        WrongTypeNumber: "5.1 `lae_kabel` as text" => set(V5_1, Connections, 0, "lae_kabel", Value::text("lang"));
        WrongTypeText: "5.1 `plz` as a number" => set(V5_1, TenderArea, 0, "plz", Value::Integer(1067));
        ValueNotAllowed: "5.1 `verb_art` 77" => set(V5_1, Connections, 0, "verb_art", Value::Integer(77));
        ExtraFileLoose: "a `.qmd` of QGIS beside the layers" => {
            let mut plan = p51();
            plan.add("3.2.2.1 Trassenbau.qmd", b"<qgis/>").unwrap();
            keys(&check(&plan, V5_1, FinalReport))
        };
        NotPacked: "a 5.1 Shapefile as separate files" => {
            let mut plan = Plan::new();
            plan.add("3.2.2.1 Trassenbau.shp", b"").unwrap();
            keys(&check(&plan, V5_1, FinalReport))
        };
        WrongTypeTextBool: "a 6.0 `bezeichner` that is `true`" =>
            set(V6_0, Facilities, 0, "bezeichner", Value::Bool(true));
        NegativeValue: "a 6.0 `anzahl` of -3" => set(V6_0, Ducts, 0, "anzahl", Value::Integer(-3));
        FibreCount: "100 fibres on a cable of 144" => set(V6_0, Connections, 0, "anzahl_f_a", Value::Integer(100));
        NotFed: "a 6.0 HÜP/ApL without its row in 4.3" => changed(V6_0, |p| { features(p, V6_0, FacilityLinks).pop(); });
        NotFedIdTech: "a 5.1 HÜP/ApL with `id_tech` -1" => set(V5_1, Facilities, 4, "id_tech", Value::Integer(-1));
        DuplicateId: "two 5.1 trenches with `id` 1" => set(V5_1, Trenches, 1, "id", Value::Integer(1));
        NoGeometry: "a 5.1 site without geometry" => geometry(V5_1, Facilities, 0, None);
        WrongGeometryPoint: "a line in 5.1 Bauten und Netztechnik" =>
            geometry(V5_1, Facilities, 0, Some(Geometry::Lines(vec![vec![Coord { x: 9.5, y: 51.0 }, Coord { x: 9.6, y: 51.0 }]])));
        WrongGeometryLine: "a point in 5.1 Trassenbau" => geometry(V5_1, Trenches, 0, point(9.5, 51.0));
        InvalidGeometryOnePoint: "a 5.1 trench of one point" =>
            geometry(V5_1, Trenches, 0, Some(Geometry::Lines(vec![vec![Coord { x: 9.5, y: 51.0 }]])));
        InvalidGeometryEmptyPoint: "a 5.1 site without coordinates" =>
            geometry(V5_1, Facilities, 0, Some(Geometry::Points(vec![])));
        WrongGeometryMultiPoint: "a 5.1 site of two points" => geometry(V5_1, Facilities, 0, Some(Geometry::Points(vec![Coord { x: 9.5, y: 51.0 }, Coord { x: 9.6, y: 51.0 }])));
        InvalidGeometryNotFinite: "a 5.1 site at NaN" => geometry(V5_1, Facilities, 0, point(f64::NAN, 51.0));
        UnknownReference: "6.0 Verbindung_Leerrohr naming no connection" =>
            set(V6_0, ConnectionDucts, 0, "verb_id", Value::text("V-9"));
        UnknownReferenceIdTech: "5.1 `id_tech` 99" => set(V5_1, Facilities, 3, "id_tech", Value::Integer(99));
        UnexpectedReference: "5.1 `id_netze` naming a housing" => set(V5_1, EndUsers, 0, "id_netze", Value::Integer(2));
        UnexpectedReferenceEmpty: "5.1 `id_netze` naming a site without `art`" =>
            set(V5_1, Facilities, 4, "art", Value::Null);
        ReferenceCycle: "5.1 `id_tech` in a circle" => set(V5_1, Facilities, 0, "id_tech", Value::Integer(4));
        ReferenceCycleFeeding: "6.0 Hilfstabelle Bauten_Netztechnik in a circle" =>
            set(V6_0, FacilityLinks, 1, "bn_id_an", Value::text("BN-1"));
        ReferenceCycleNesting: "6.0 ducts pulled into each other" =>
            changed(V6_0, |p| table(p, DuctNesting, ["lr_id_aus", "lr_id_inn"], &[["LR-2", "LR-3"], ["LR-3", "LR-2"]]));
        NotAssignedConnection: "a 6.0 connection in no duct" => set(V6_0, ConnectionDucts, 2, "verb_id", Value::text("V-1"));
        NotAssignedDuct: "a 6.0 duct in no trench" => set(V6_0, TrenchDucts, 2, "lr_id", Value::text("LR-1"));
        NotInProjectArea: "a 6.0 end user with an unknown `uuid`" => set(V6_0, EndUsers, 0, "uuid", Value::text("zz"));
        CableInTrenchAndDuct: "a 6.0 connection in Trasse_Verbindung and Verbindung_Leerrohr" =>
            changed(V6_0, |p| table(p, TrenchConnections, ["abschn_id", "verb_id"], &[["T-1", "V-1"]]));
        LengthTooShort: "5.1 `lae_kabel` 1 m" => set(V5_1, Connections, 0, "lae_kabel", Value::Float(1.0));
        LengthTooShortTimes: "5.1 `lae_lr` of one duct for two (`anzahl` 2)" => changed(V5_1, |p| {
            features(p, V5_1, Ducts)[1].set("anzahl", Value::Integer(2));
        });
        ReserveTooLargeFibres: "5.1 `f_a_reserv` over `anzahl_f_a`" =>
            set(V5_1, Connections, 0, "f_a_reserv", Value::Integer(1000));
        ReserveTooLargeDucts: "5.1 `lr_reserv` over `lr_anzahl`" => set(V5_1, Ducts, 0, "lr_reserv", Value::Integer(1000));
        LooseEnd: "5.1 lines that end at no site" => zipped_bytes(include_bytes!("data/loose-end.zip"));
        HousingMissing: "a 5.1 PoP without its housing" => changed(V5_1, |p| { features(p, V5_1, Facilities).remove(1); });
        SeveralConnectionPoints: "two 5.1 HÜP/ApL at one site" =>
            geometry(V5_1, Facilities, 5, point(9.5020, 51.0010));
        NotAlongRoute: "a 5.1 connection 100 m off its trench" => changed(V5_1, |p| {
            let shifted = Geometry::Lines(vec![vec![Coord { x: 9.5000, y: 51.0010 }, Coord { x: 9.5020, y: 51.0010 }]]);
            features(p, V5_1, Connections)[0].geometry = Some(shifted);
        });
        NotAlongRouteDuct: "a 5.1 duct 100 m off its trench" => changed(V5_1, |p| {
            let shifted = Geometry::Lines(vec![vec![Coord { x: 9.5000, y: 51.0010 }, Coord { x: 9.5020, y: 51.0010 }]]);
            features(p, V5_1, Ducts)[0].geometry = Some(shifted);
        });
        NoDuct: "a new 5.1 connection along a trench without a duct" => changed(V5_1, |p| { features(p, V5_1, Ducts).remove(2); });
        TrenchOverExistingDuct: "Trassenbau along an existing 5.1 duct" => set(V5_1, Ducts, 2, "zustand", Value::Integer(1));
        CheckSkippedCrs: "a point cloud whose coordinate system lies beyond the bytes read" =>
            delivery(|f| f.get_mut("scan.las").unwrap().truncate(375));
        CheckSkippedPrevious: "a 5.1 plan as the previous submission of a 6.0 plan" =>
            compared(p51(), plan(V6_0), V6_0);
        IdGone: "a 5.1 trench gone since the previous submission" => {
            let mut now = p51();
            features(&mut now, V5_1, Trenches).remove(2);
            compared(p51(), now, V5_1)
        };
        IdChanged: "a 5.1 trench with a new `id`" => {
            let mut now = p51();
            features(&mut now, V5_1, Trenches)[2].set("id", Value::Integer(9));
            compared(p51(), now, V5_1)
        };
        NoConnectionPoint: "a 6.0 address no HÜP/ApL names" => set(V6_0, Facilities, 4, "uuid", Value::text("a1"));
        CoordinatesSwapped: "the address list with `x` and `y` swapped" =>
            addresses(|t| t.replacen(";x;y;", ";y;x;", 1), MarketSurvey);
        Encoding: "the address list in Windows-1252" => addresses(|t| t, MarketSurvey);
        FileMissingPointCloud: "the delivery without its point cloud" => delivery(|f| { f.remove("scan.las"); });
        FileMissingTrajectory: "the delivery without its trajectory" => delivery(|f| { f.remove("trajectory.csv"); });
        FileMissingMesh: "the delivery without its mesh" => delivery(|f| { f.remove("scan.obj"); });
        FileMissingPhotos: "the delivery without photos" => delivery(|f| f.retain(|n, _| !n.starts_with("photo-")));
        FileMissingVectorData: "the delivery without vector data" => delivery(|f| { f.remove("vector.geojson"); });
        FileMissingMaterial: "a mesh without its MTL" => delivery(|f| { f.remove("scan.mtl"); });
        FileMissingTexture: "a material without its texture" => delivery(|f| { f.remove("scan.jpg"); });
        FileMissingNoMaterial: "a mesh that names no MTL" => delivery(|f| edit(f, "scan.obj", "mtllib scan.mtl\n", ""));
        PointCloudFieldGpsTime: "a point cloud of point format 2" => delivery(|f| f.get_mut("scan.las").unwrap()[104] = 2);
        PointCloudFieldRgb: "a point cloud of point format 6" => delivery(|f| f.get_mut("scan.las").unwrap()[104] = 6);
        PointCloudFieldConfidence: "a point cloud without a confidence dimension" =>
            delivery(|f| las_patch(f, b"Confidence", b"Intensity2"));
        HeightSystem: "a point cloud in DHHN92" =>
            delivery(|f| las_patch(f, &[0x00, 0x10, 0, 0, 1, 0, 0x9D, 0x1E], &[0x00, 0x10, 0, 0, 1, 0, 0x97, 0x16]));
        HeightSystemNotStated: "a point cloud without a height system" =>
            delivery(|f| las_patch(f, &[0x00, 0x10, 0, 0, 1, 0, 0x9D, 0x1E], &[0x01, 0x10]));
        RecordingRate: "a trajectory at 2 Hz" =>
            delivery(|f| { f.insert("trajectory.csv".into(), trajectory(41, 1.0, 0, 2.0, |_, t| t)); });
        RecordingRateGap: "a trajectory with a gap of 1 s" =>
            delivery(|f| { f.insert("trajectory.csv".into(), trajectory(41, 1.0, 0, 5.0, |i, t| if i > 20 { t + 1.0 } else { t })); });
        RecordingRateBackwards: "a trajectory whose time goes back" =>
            delivery(|f| { f.insert("trajectory.csv".into(), trajectory(41, 1.0, 0, 5.0, |i, t| if i == 20 { t - 1.0 } else { t })); });
        ScanLengthTooLong: "a scan of 120 m" =>
            delivery(|f| { f.insert("trajectory.csv".into(), trajectory(121, 1.0, 0, 5.0, |_, t| t)); });
        ScanLengthTooShort: "a point cloud of 1 m" => delivery(|f| {
            let las = f.get_mut("scan.las").unwrap();
            las[179..187].copy_from_slice(&535_001.0f64.to_le_bytes());
            las[195..203].copy_from_slice(&5_650_701.0f64.to_le_bytes());
        });
        ScanLengthPath: "a scan 60 m out and 50 m back" =>
            delivery(|f| { f.insert("trajectory.csv".into(), trajectory(61, 1.0, 50, 5.0, |_, t| t)); });
        ExifMissingTime: "a photo without its time" =>
            delivery(|f| { f.insert("photo-01.jpg".into(), common::jpeg(false, Some((51.001, 9.495)))); });
        ExifMissingPosition: "a photo without its position" =>
            delivery(|f| { f.insert("photo-01.jpg".into(), common::jpeg(true, None)); });
        FewPhotos: "two photos along 40 m" => delivery(|f| f.retain(|n, _| !n.starts_with("photo-") || n.as_str() < "photo-03"));
        AccuracyTooLow: "vector data stating 20 cm" => delivery(|f| edit(f, "vector.geojson", "0.05", "0.2"));
        ShapefilePartTwice: "the same DBF added twice" => {
            let mut plan = Plan::new();
            plan.add("3.2.2.1 Trassenbau.dbf", b"").unwrap();
            vec![plan.add("3.2.2.1 Trassenbau.DBF", b"").unwrap_err().message.key()]
        };
        ShpDbfCount: "an SHP of two points with a DBF of one record" =>
            shapefile(&common::shp(&[(9.5, 51.0), (9.6, 51.0)]), &dbf_one());
        ShpTooShort: "an SHP cut off in a record" => {
            let shp = common::shp(&[(9.5, 51.0)]);
            shapefile(&shp[..shp.len() - 4], &dbf_one())
        };
        ShpNegativeCount: "an SHP record of negative length" => {
            let mut shp = common::shp(&[(9.5, 51.0)]);
            shp[104..108].copy_from_slice(&(-1i32).to_be_bytes());
            shapefile(&shp, &dbf_one())
        };
        NotShp: "an SHP without its file code" => shapefile(&[0; 100], &dbf_one());
        ShpPartOrder: "an SHP line whose parts go backwards" => {
            let mut shp = common::shp(&[]);
            let mut record = 3i32.to_le_bytes().to_vec();
            record.extend_from_slice(&[0; 32]);
            for n in [2i32, 2, 1, 0] {
                record.extend_from_slice(&n.to_le_bytes());
            }
            for c in [9.5f64, 51.0, 9.6, 51.0] {
                record.extend_from_slice(&c.to_le_bytes());
            }
            shp.extend_from_slice(&1i32.to_be_bytes());
            shp.extend_from_slice(&((record.len() / 2) as i32).to_be_bytes());
            shp.extend_from_slice(&record);
            shapefile(&shp, &dbf_one())
        };
        ShpShapeType: "an SHP of shape type 31 (MultiPatch)" => {
            let mut shp = common::shp(&[(9.5, 51.0)]);
            shp[108..112].copy_from_slice(&31i32.to_le_bytes());
            shapefile(&shp, &dbf_one())
        };
        DbfTooShort: "a DBF of ten bytes" => shapefile(&common::shp(&[(9.5, 51.0)]), &[3; 10]);
        DbfRecordLength: "a DBF whose record length does not fit its fields" => {
            let mut dbf = dbf_one();
            dbf[10] += 1;
            shapefile(&common::shp(&[(9.5, 51.0)]), &dbf)
        };
        ZipTooLarge: "an archive larger than the budget unpacked" =>
            match Plan::from_zip_with_budget(PLAN_5_1, 1000) {
                Ok(plan) => keys(&check(&plan, V5_1, Planning)),
                Err(e) => vec![e.message.key()],
            };
        ZipBroken: "an archive whose directory points nowhere" => {
            let mut zip = common::zip(&[("a.geojson", b"{}")]);
            let n = zip.len();
            zip[n - 6..n - 2].copy_from_slice(&1000u32.to_le_bytes());
            read("plan.zip", &zip)
        };
        NotZip: "a `.zip` that is none" => read("plan.zip", b"hello");
        Zip64: "a ZIP64 archive" => {
            let mut zip = common::zip(&[]);
            let n = zip.len();
            zip[n - 12..n - 10].copy_from_slice(&[0xFF, 0xFF]);
            read("plan.zip", &zip)
        };
        ZipEncrypted: "an encrypted entry" => {
            let mut zip = common::zip(&[("a.geojson", b"{}")]);
            let directory = zip.windows(4).position(|w| w == [0x50, 0x4b, 0x01, 0x02]).unwrap();
            zip[directory + 8] |= 1;
            read("plan.zip", &zip)
        };
        ZipInflate: "an entry that does not inflate" =>
            read("plan.zip", &common::zip_with(&[("a.geojson", &[0xFF; 8], 8, 100)]));
        ZipMethod: "an entry compressed with method 12 (bzip2)" =>
            read("plan.zip", &common::zip_with(&[("a.geojson", b"{}", 12, 2)]));
        ZipLength: "an entry shorter than its stated size" =>
            read("plan.zip", &common::zip_with(&[("a.geojson", b"{}", 0, 3)]));
        ZipChecksum: "an entry with one bit flipped" => {
            let mut zip = common::zip(&[("a.geojson", b"{}")]);
            let at = zip.windows(2).position(|w| w == b"{}").unwrap();
            zip[at] ^= 1;
            read("plan.zip", &zip)
        };
        GeoJsonLines: "GeoJSON with one feature per line" =>
            geojson("{\"type\":\"Feature\",\"properties\":{},\"geometry\":null}\n{\"type\":\"Feature\",\"properties\":{},\"geometry\":null}\n");
        GeoJsonFeature: "a single Feature" => geojson(r#"{"type":"Feature","properties":{},"geometry":null}"#);
        GeoJsonNoCollection: "a GeoJSON geometry alone" => geojson(r#"{"type":"Point","coordinates":[9.5,51.0]}"#);
        JsonEnd: "GeoJSON cut off" => geojson(r#"{"type":"FeatureCollection","features":["#);
        JsonSyntax: "a word where JSON belongs" => geojson(r#"{"type":"FeatureCollection","features":[x]}"#);
        JsonType: "`properties` as a list" =>
            geojson(r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":[],"geometry":null}]}"#);
        JsonTypeValue: "`properties` as a number" =>
            geojson(r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":7,"geometry":null}]}"#);
        Json: "a geometry `type` that is a number" => geojson(&feature(r#"{"type":7,"coordinates":[9.5,51.0]}"#));
        GeometryType: "a geometry of type Circle" => geojson(&feature(r#"{"type":"Circle","coordinates":[9.5,51.0]}"#));
        CoordinatesNotList: "`coordinates` as a number" => geojson(&feature(r#"{"type":"Point","coordinates":7}"#));
        CoordinateNotNumber: "a position of lists" => geojson(&feature(r#"{"type":"Point","coordinates":[[9.5],[51.0]]}"#));
        PositionTooShort: "a position of one number" => geojson(&feature(r#"{"type":"Point","coordinates":[9.5]}"#));
        NotLas: "a point cloud that is no LAS" => delivery(|f| { f.insert("scan.las".into(), b"junk".to_vec()); });
        CsvEmpty: "a CSV of blank lines" => read("adressen.csv", b"\n \r\n\n");
        CsvQuote: "a CSV with a quote not closed" => read("adressen.csv", b"uuid;plz\n\"a1;99999\n");
    }
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// A template with its values in italics, as the rules page shows them.
fn shown(template: &str) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        let (name, tail) = after.split_once('}').unwrap();
        out.push_str(before);
        out.push('*');
        out.push_str(name);
        out.push('*');
        rest = tail;
    }
    out.push_str(rest);
    cell(&out)
}

fn values(template: &str) -> String {
    let mut names: Vec<&str> = Vec::new();
    for part in template.split('{').skip(1) {
        let name = part.split_once('}').unwrap().0;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if names.is_empty() {
        "–".into()
    } else {
        names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
    }
}

#[test]
fn every_key_is_provoked_and_published() {
    let cases = cases();
    let mut how: BTreeMap<Key, String> = BTreeMap::new();
    let mut failed = Vec::new();
    for case in &cases {
        let found = (case.run)();
        if !found.contains(&case.key) {
            failed.push(format!("{}: {} gives {:?}", case.key.name(), case.how, found));
        }
        assert!(how.insert(case.key, case.how.to_string()).is_none(), "{} twice", case.key.name());
    }
    for (key, text, file) in UNIT {
        let source =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
        assert!(source.contains(&format!("{key:?}")), "{file} does not provoke {}", key.name());
        how.insert(key, format!("{text} (provoked in `{file}`)"));
    }
    assert!(failed.is_empty(), "not provoked:\n{}", failed.join("\n"));
    let missing: Vec<&str> = Key::ALL.iter().filter(|k| !how.contains_key(k)).map(|k| k.name()).collect();
    assert!(missing.is_empty(), "no case for {missing:?}");

    let mut page = String::from(
        "+++\ntitle = \"Message keys\"\ndescription = \"Every finding key of fibreplan with its values, its German and English text, and a plan that provokes it.\"\nweight = 35\n\n[extra]\nsearch_title = \"Message keys of the GIS-NB plan checker\"\n+++\n\n",
    );
    page.push_str(
        "<!-- Written by tests/keys.rs: `BLESS=1 cargo test --test keys`. Do not edit. -->\n\n\
         Each finding and each file that cannot be read carries one of these keys. The test that writes this page\n\
         makes fibreplan say every one of them, from a change to the [invented plans](@/docs/getting-started.md) or\n\
         from crafted bytes: a key listed here is a key a plan can provoke. The German text is authoritative; values\n\
         are in *italics*. What each rule means and its basis: [Rules](@/docs/rules.md).\n\n\
         | Key | Values | Deutsch | English | Provoked by |\n|---|---|---|---|---|\n",
    );
    for &key in Key::ALL {
        page.push_str(&format!(
            "| `{}` | {} | {} | {} | {} |\n",
            key.name(),
            values(key.template(Lang::De)),
            shown(key.template(Lang::De)),
            shown(key.template(Lang::En)),
            cell(&how[&key]),
        ));
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("site/content/docs/keys.md");
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, &page).unwrap();
    } else {
        let published = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            published == page,
            "site/content/docs/keys.md is stale: run `BLESS=1 cargo test --test keys`"
        );
    }
}
