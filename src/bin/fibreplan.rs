//! `fibreplan`: checks a network plan against the GIS-Nebenbestimmungen from the command line.

use std::io::Write;
use std::process::ExitCode;

use fibreplan::{Edition, Lang, Phase, Plan, check, compare};

const USAGE: &str = "\
Check a network plan against the GIS-Nebenbestimmungen of the German broadband funding.

Usage: fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--format <F>] [--lang <L>] <plan>...

Arguments:
  <plan>...            a ZIP (Shapefiles or GeoJSON) or GeoJSON files; several make one plan

Options:
  -e, --edition <E>    edition of the GIS-Nebenbestimmungen: 5.1 or 6.0 (required)
  -p, --phase <N>      1 Markterkundung, 2 Planung, 3 Zwischennachweis, 4 Verwendungsnachweis (required)
  -b, --before <plan>  the previous submission: ids that are gone become warnings
  -f, --format <F>     text (default), json (the report), geojson (the findings as points, to open in a GIS)
  -l, --lang <L>       language of the report: de (default) or en; names such as layers and fields stay German
  -h, --help           this text
  -V, --version        the version and the editions it knows

Exit status: 0 no errors (warnings may be present), 1 errors, 2 usage or unreadable file.
The report uses the terms of the GIS-Nebenbestimmungen. It never says a plan is accepted.
";

#[derive(Clone, Copy)]
enum Format {
    Text,
    Json,
    GeoJson,
}

struct Options {
    edition: Edition,
    phase: Phase,
    before: Vec<String>,
    plan: Vec<String>,
    format: Format,
    lang: Lang,
}

enum Command {
    Check(Options),
    Help,
    Version,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let (mut edition, mut phase, mut format, mut lang) = (None, None, Format::Text, Lang::De);
    let (mut before, mut plan) = (Vec::new(), Vec::new());
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        let mut value =
            |what: &str| inline.clone().or_else(|| args.next()).ok_or_else(|| format!("{name} needs {what}"));
        match name.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            "-e" | "--edition" => edition = Some(value("an edition: 5.1 or 6.0")?.parse::<Edition>()?),
            "-p" | "--phase" => {
                let v = value("a phase: 1 to 4")?;
                let p = v.parse().ok().and_then(Phase::from_number);
                phase = Some(p.ok_or_else(|| format!("unknown phase {v:?}: 1 to 4"))?);
            }
            "-b" | "--before" => before.push(value("a file")?),
            "-f" | "--format" => {
                format = match value("a format: text, json or geojson")?.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    "geojson" => Format::GeoJson,
                    other => return Err(format!("unknown format {other:?}: text, json or geojson")),
                }
            }
            "-l" | "--lang" => lang = value("a language: de or en")?.parse()?,
            "--" => plan.extend(args.by_ref()),
            flag if flag.starts_with('-') && flag.len() > 1 => return Err(format!("unknown option {flag}")),
            _ => plan.push(arg),
        }
    }
    let edition = edition.ok_or("--edition is required: 5.1 or 6.0 (the funding decision names it)")?;
    let phase = phase.ok_or("--phase is required: 1 to 4")?;
    if plan.is_empty() {
        return Err("no plan given: a ZIP or GeoJSON files".into());
    }
    Ok(Command::Check(Options { edition, phase, before, plan, format, lang }))
}

fn read(paths: &[String], lang: Lang) -> Result<Plan, String> {
    let mut plan = Plan::new();
    for path in paths {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        plan.add(path, &bytes).map_err(|e| e.text(lang))?;
    }
    Ok(plan)
}

fn run(options: Options) -> Result<bool, String> {
    let lang = options.lang;
    let plan = read(&options.plan, lang)?;
    let mut report = check(&plan, options.edition, options.phase);
    if !options.before.is_empty() {
        let before = read(&options.before, lang)?;
        report.extend(compare(&before, &plan, options.edition));
    }
    let text = match options.format {
        Format::Text => report.display(lang).to_string(),
        Format::Json => report.to_json(lang) + "\n",
        Format::GeoJson => report.to_geojson(lang) + "\n",
    };
    // A closed pipe (`| head`) is not an error worth a message.
    let _ = std::io::stdout().lock().write_all(text.as_bytes());
    Ok(report.has_errors())
}

fn main() -> ExitCode {
    match parse(std::env::args().skip(1)) {
        Ok(Command::Help) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("fibreplan {} (GIS-Nebenbestimmungen 5.1, 6.0)", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Check(options)) => match run(options) {
            Ok(false) => ExitCode::SUCCESS,
            Ok(true) => ExitCode::from(1),
            Err(e) => {
                eprintln!("fibreplan: {}", escaped(&e));
                ExitCode::from(2)
            }
        },
        Err(e) => {
            eprintln!("fibreplan: {}", escaped(&e));
            eprintln!(
                "Usage: fibreplan --edition <5.1|6.0> --phase <1-4> [--before <plan>]... [--format <F>] [--lang <L>] \
                 <plan>..."
            );
            eprintln!("Try 'fibreplan --help' for more.");
            ExitCode::from(2)
        }
    }
}

/// A message that may carry a file name or an argument, with control characters escaped so it cannot drive the
/// terminal.
fn escaped(message: &str) -> String {
    message
        .chars()
        .map(|c| if c.is_control() { c.escape_default().to_string() } else { c.to_string() })
        .collect()
}
