//! Checks a network plan: `cargo run --example check -- <phase 1-4> <plan.zip | layer.geojson ...> [--before <old.zip>]`

use std::process::ExitCode;

use fibreplan::{Phase, Plan, check, compare};

fn read(paths: &[String]) -> Result<Plan, Box<dyn std::error::Error>> {
    if let [path] = paths
        && path.to_lowercase().ends_with(".zip")
    {
        return Ok(Plan::from_zip(&std::fs::read(path)?)?);
    }
    let mut plan = Plan::new();
    for path in paths {
        plan.add_geojson(path, &std::fs::read(path)?)?;
    }
    Ok(plan)
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let before = match args.iter().position(|a| a == "--before") {
        Some(i) if i + 1 < args.len() => {
            let path = args.remove(i + 1);
            args.remove(i);
            Some(read(&[path])?)
        }
        _ => None,
    };
    let Some(phase) = args.first().and_then(|p| p.parse().ok()).and_then(Phase::from_number) else {
        eprintln!("usage: check <phase 1-4> <plan.zip | layer.geojson ...> [--before <old.zip>]");
        return Ok(ExitCode::from(2));
    };
    let plan = read(&args[1..])?;
    let mut report = check(&plan, phase);
    if let Some(before) = before {
        report.findings.extend(compare(&before, &plan));
    }
    print!("{report}");
    Ok(if report.has_errors() { ExitCode::FAILURE } else { ExitCode::SUCCESS })
}
