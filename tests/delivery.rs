//! The delivery of the digital construction supervision (6.0 2.4) in phase 3: the invented scan passes, a scan of
//! gigabytes is checked from its head, damaged files never panic, and the report carries nothing a photo does not
//! need to say.

mod common;

use fibreplan::{Edition, Lang, Phase, Plan, check};

fn plan(files: &std::collections::BTreeMap<String, Vec<u8>>, size: impl Fn(&str, usize) -> u64) -> Plan {
    let mut plan = Plan::new();
    for (name, bytes) in files {
        let head = Plan::head_len(name).map_or(&bytes[..], |n| &bytes[..n.min(bytes.len())]);
        plan.add_head(name, head, size(name, bytes.len())).unwrap();
    }
    plan
}

#[test]
fn the_invented_scan_passes() {
    let report = check(&plan(&common::delivery(), |_, n| n as u64), Edition::V6_0, Phase::InterimReport);
    assert!(report.findings.is_empty(), "{report}");
    assert_eq!(report.to_string(), "GIS-NB 6.0, Phase 3 (Zwischennachweis): 0 Fehler, 0 Hinweise\n");
}

#[test]
fn a_point_cloud_of_gigabytes_is_read_from_its_head() {
    assert_eq!(Plan::head_len("Scan 7.LAZ"), Some(1 << 20));
    assert_eq!(Plan::head_len("vector.geojson"), None);
    let size = |name: &str, n: usize| if name == "scan.las" { 3 << 30 } else { n as u64 };
    let report = check(&plan(&common::delivery(), size), Edition::V6_0, Phase::InterimReport);
    assert!(report.findings.is_empty(), "{report}");
}

#[test]
fn every_cut_of_every_file_is_a_finding_or_an_error() {
    let files = common::delivery();
    for (name, bytes) in &files {
        for len in 0..bytes.len() {
            let mut cut = files.clone();
            cut.insert(name.clone(), bytes[..len].to_vec());
            let mut plan = Plan::new();
            for (n, b) in &cut {
                let _ = plan.add_head(n, b, b.len() as u64);
            }
            let _ = check(&plan, Edition::V6_0, Phase::InterimReport).to_json(Lang::En);
        }
    }
}

#[test]
fn the_report_names_no_exif_values() {
    let mut files = common::delivery();
    files.insert("photo-01.jpg".into(), common::jpeg(false, Some((48.85, 2.35))));
    let json = check(&plan(&files, |_, n| n as u64), Edition::V6_0, Phase::InterimReport).to_json(Lang::En);
    assert!(json.contains("ExifMissing.time") && json.contains("OutsideGermany.photo"), "{json}");
    // The photo's own position is not repeated in the text: only that it is outside Germany.
    assert!(!json.contains("48.85") && !json.contains("2.35"), "{json}");
}

#[test]
fn delivery_files_outside_phase_3_are_named_not_checked() {
    let mut plan = Plan::from_zip(include_bytes!("data/plan-6.0.zip")).unwrap();
    plan.add("scan.las", &common::delivery()["scan.las"]).unwrap();
    let report = check(&plan, Edition::V6_0, Phase::FinalReport);
    let keys: Vec<_> = report.findings.iter().map(|f| f.message.key().name()).collect();
    assert_eq!(keys, ["ExtraFile.delivery"], "{report}");
}

#[test]
fn owner_and_serial_number_never_reach_a_report() {
    let mut changed = common::delivery();
    for i in 1..=20 {
        changed.insert(format!("photo-{i:02}.jpg"), common::jpeg(true, Some((51.001, 9.495))));
    }
    changed.insert("photo-02.jpg".into(), common::jpeg(false, Some((48.85, 2.35))));
    assert!(changed["photo-02.jpg"].windows(9).any(|w| w == b"Ann Owner"), "the photo has an owner");
    let report = check(&plan(&changed, |_, n| n as u64), Edition::V6_0, Phase::InterimReport);
    assert!(!report.findings.is_empty());
    for lang in Lang::ALL {
        for text in [report.to_json(lang), report.to_geojson(lang), report.display(lang).to_string()] {
            assert!(!text.contains("Ann Owner") && !text.contains("SN-4711"), "{text}");
        }
    }
}

#[test]
fn a_texture_name_cannot_drive_the_terminal_or_reach_a_file() {
    let mut files = common::delivery();
    files.insert("scan.mtl".into(), b"newmtl ground\nmap_Kd \x1b[2J../../../etc/passwd\n".to_vec());
    let report = check(&plan(&files, |_, n| n as u64), Edition::V6_0, Phase::InterimReport);
    // A texture is named by its file name alone: neither the escape nor the path survives.
    let text = report.to_string();
    assert!(text.contains("Texturdatei passwd fehlt"), "{text}");
    assert!(!text.contains('\x1b') && !text.contains("../"), "{text}");
    // The command opens only its arguments: the named file is missing, never read.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_fibreplan"))
        .args(["-e", "6.0", "-p", "3", "tests/data/delivery/scan.las"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(out.contains("Trajektorie") && !out.contains("scan.mtl"), "{out}");
}

#[test]
fn what_2_4_only_describes_is_a_warning() {
    // No confidence dimension, two photos, a path of 110 m that ends 10 m from its start: three warnings, no error.
    let mut files = common::delivery();
    files.retain(|n, _| !n.starts_with("photo-") || n.as_str() < "photo-03");
    let las = files.get_mut("scan.las").unwrap();
    let at = las.windows(10).position(|w| w == b"Confidence").unwrap();
    las[at..at + 10].copy_from_slice(b"Intensity2");
    let mut csv = String::from(
        "gps_seconds,lon,lat,alt,roll,pitch,yaw,heading,positioningMode,solutionType,satellitesRover,satellitesValid,PDOP\n",
    );
    for i in 0..111 {
        let along = if i <= 60 { i } else { 120 - i };
        csv.push_str(&format!(
            "{:.1},{},5650701.5,101,0,0,90,90,RTK,fixed,14,12,1.3\n",
            i as f64 * 0.2,
            535_000 + along
        ));
    }
    files.insert("trajectory.csv".into(), csv.into_bytes());
    let report = check(&plan(&files, |_, n| n as u64), Edition::V6_0, Phase::InterimReport);
    let keys: Vec<_> = report.findings.iter().map(|f| f.message.key().name()).collect();
    assert_eq!(report.errors().count(), 0, "{report}");
    for key in ["PointCloudField.confidence", "FewPhotos", "ScanLength.path"] {
        assert!(keys.contains(&key), "{key}: {report}");
    }
}

#[test]
fn the_command_reads_the_head_of_a_3_gb_point_cloud() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("delivery-3gb");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes) in common::delivery() {
        std::fs::write(dir.join(&name), bytes).unwrap();
    }
    // Sparse: 3 GB on paper, a few blocks on disk. Reading it whole would take seconds and gigabytes.
    std::fs::OpenOptions::new().write(true).open(dir.join("scan.las")).unwrap().set_len(3 << 30).unwrap();
    let started = std::time::Instant::now();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_fibreplan"))
        .args(["-e", "6.0", "-p", "3"])
        .arg(&dir)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{out}");
    assert_eq!(out, "GIS-NB 6.0, Phase 3 (Zwischennachweis): 0 Fehler, 0 Hinweise\n");
    assert!(started.elapsed() < std::time::Duration::from_secs(5), "{:?}", started.elapsed());
    std::fs::remove_dir_all(&dir).unwrap();
}
