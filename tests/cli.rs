//! The `fibreplan` command.

mod common;

use std::process::{Command, Output};

fn fibreplan(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_fibreplan"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn exit_codes() {
    let clean = fibreplan(&["-e", "6.0", "-p", "4", "tests/data/plan-6.0.zip"]);
    assert_eq!(clean.status.code(), Some(0), "{}", stdout(&clean));
    // 6.0 phase 3 checks the dBÜ delivery (2.3.3): a plan alone is a warning, and the delivery's files are missing.
    let no_plan = fibreplan(&["--edition", "6.0", "--phase", "3", "tests/data/plan-6.0.zip"]);
    assert_eq!(no_plan.status.code(), Some(1));
    assert!(stdout(&no_plan).contains("dBÜ") && stdout(&no_plan).contains("Pflichtdatei fehlt: Punktwolke"));
    let errors = fibreplan(&["--edition=5.1", "--phase=2", "tests/data/incomplete.zip"]);
    assert_eq!(errors.status.code(), Some(1));
    for usage in [
        &["-p", "4", "tests/data/plan.zip"][..],
        &["-e", "5.0", "-p", "4", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "5", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "4"],
        &["-e", "5.1", "-p", "4", "--frobnicate", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "4", "tests/data/nonexistent.zip"],
        &["-e", "5.1", "-p", "4", "Cargo.toml"],
        &["-e", "5.1", "-p", "4", "-f", "xml", "tests/data/plan.zip"],
    ] {
        let out = fibreplan(usage);
        assert_eq!(out.status.code(), Some(2), "{usage:?}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("fibreplan: "));
    }
}

#[test]
fn geojson_files_make_one_plan() {
    let out = fibreplan(&["-e", "5.1", "-p", "4", "tests/data/3.2.2.3 Verbindungen.geojson"]);
    let text = stdout(&out);
    assert!(text.starts_with("GIS-NB 5.1, Phase 4 (Verwendungsnachweis): "), "{text}");
    assert!(text.contains("Bauten und Netztechnik: fehlt; für die Phase 4"));
}

/// A new folder with the plan of 5.1 as a GIS exports it: the parts of each Shapefile side by side.
fn exported(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("fibreplan-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let archive = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plan.zip")).unwrap();
    for (name, data) in common::entries(&archive) {
        std::fs::write(dir.join(name), data).unwrap();
    }
    dir
}

#[test]
fn a_folder_as_the_gis_exports_it() {
    let dir = exported("folder");
    std::fs::write(dir.join("3.2.2.1 Trassenbau.qmd"), b"<qgis/>").unwrap();
    std::fs::write(dir.join(".DS_Store"), b"\0").unwrap();
    let out = fibreplan(&["-e", "5.1", "-p", "4", dir.to_str().unwrap()]);
    std::fs::remove_dir_all(&dir).unwrap();
    let text = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("einzureichen in einem ZIP-Archiv") && text.contains("Trassenbau.qmd"), "{text}");
    assert_eq!(text.matches("Hinweis").count(), 3, "two findings and the summary: {text}");
}

#[test]
fn a_file_of_no_known_type_in_a_folder() {
    let dir = exported("unknown");
    std::fs::write(dir.join("Netz.gpkg"), b"SQLite").unwrap();
    let out = fibreplan(&["-e", "5.1", "-p", "4", dir.to_str().unwrap()]);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("Netz.gpkg"));
}

#[test]
fn findings_as_geojson() {
    let out = fibreplan(&["-e", "5.1", "-p", "4", "--format", "geojson", "tests/data/loose-end.zip"]);
    assert_eq!(out.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["type"], "FeatureCollection");
    let points = json["features"].as_array().unwrap();
    assert_eq!(points.len(), 3);
    for point in points {
        assert_eq!(point["geometry"]["coordinates"], serde_json::json!([9.504, 51.001]));
        assert_eq!(point["properties"]["rule"], "LooseEnd");
        assert_eq!(point["properties"]["object"], 4);
    }
}

#[test]
fn before_and_json() {
    let out = fibreplan(&[
        "-e",
        "5.1",
        "-p",
        "4",
        "-f",
        "json",
        "-b",
        "tests/data/plan.zip",
        "tests/data/plan.zip",
    ]);
    assert_eq!(out.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["findings"].as_array().unwrap().len(), 0);
    assert_eq!(json["edition"], "5.1");
}

#[test]
fn help_and_version() {
    let help = fibreplan(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(stdout(&help).contains("--edition"));
    let version = stdout(&fibreplan(&["-V"]));
    assert!(version.starts_with(&format!("fibreplan {}", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn errors_cannot_drive_the_terminal() {
    let dir = std::env::temp_dir().join(format!("fibreplan-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("\u{1b}[2Jnetz.geojson");
    std::fs::write(&file, "junk").unwrap();
    for output in [fibreplan(&["-e", "6.0", "-p", "4", file.to_str().unwrap()]), fibreplan(&["--\u{1b}[2J"])]
    {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(output.status.code(), Some(2));
        assert!(!stderr.contains('\u{1b}') && stderr.contains("\\u{1b}[2J"), "{stderr:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn english_on_request() {
    let out = fibreplan(&["-e", "5.1", "-p", "2", "--lang", "en", "tests/data/loose-end.zip"]);
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    assert!(text.starts_with("GIS-NB 5.1, phase 2 (Planung): 0 errors, 3 warnings\n"), "{text}");
    assert!(
        text.contains("Warning in 3.2.2.1 Trassenbau: line end without a point of Bauten und Netztechnik"),
        "{text}"
    );
    assert!(text.contains("object 4 (id 4) at 9.504000, 51.001000"), "{text}");
    let json =
        stdout(&fibreplan(&["-e", "5.1", "-p", "2", "-l", "en", "-f", "json", "tests/data/loose-end.zip"]));
    assert!(json.contains(r#""lang":"en""#) && json.contains(r#""key":"LooseEnd""#), "{json}");
    let unreadable = fibreplan(&["-e", "5.1", "-p", "4", "--lang=en", "Cargo.toml"]);
    assert_eq!(unreadable.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&unreadable.stderr).contains("not valid GeoJSON"));
    let wrong = fibreplan(&["-e", "5.1", "-p", "2", "--lang", "fr", "tests/data/plan.zip"]);
    assert_eq!(wrong.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&wrong.stderr).contains("unknown language \"fr\": de or en"));
}

#[test]
fn a_folder_is_its_files() {
    let output = fibreplan(&["-e", "6.0", "-p", "3", "tests/data/delivery"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "GIS-NB 6.0, Phase 3 (Zwischennachweis): 0 Fehler, 0 Hinweise\n");
    let output = fibreplan(&["-e", "5.1", "-p", "1", "--lang", "en", "tests/data/addresses.csv"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains("Counts: Projektgebiet nach Markterkundungsverfahren 2 addresses"),
        "{}",
        stdout(&output)
    );
}
