//! The `fibreplan` command.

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
    let errors = fibreplan(&["--edition", "6.0", "--phase", "3", "tests/data/plan-6.0.zip"]);
    assert_eq!(errors.status.code(), Some(1));
    assert!(stdout(&errors).contains("dBÜ"));
    let warnings = fibreplan(&["--edition=5.1", "--phase=2", "tests/data/incomplete.zip"]);
    assert_eq!(warnings.status.code(), Some(1));
    for usage in [
        &["-p", "4", "tests/data/plan.zip"][..],
        &["-e", "5.0", "-p", "4", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "5", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "4"],
        &["-e", "5.1", "-p", "4", "--frobnicate", "tests/data/plan.zip"],
        &["-e", "5.1", "-p", "4", "tests/data/nonexistent.zip"],
        &["-e", "5.1", "-p", "4", "Cargo.toml"],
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
    assert!(text.contains("Bauten und Netztechnik: für die Phase 4"));
}

#[test]
fn before_and_json() {
    let out =
        fibreplan(&["-e", "5.1", "-p", "4", "--json", "-b", "tests/data/plan.zip", "tests/data/plan.zip"]);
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
