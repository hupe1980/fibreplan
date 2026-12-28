//! One version everywhere: the manifests share it, and what cannot read a manifest is compared here.

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The rest of the first line that starts with `prefix`, without quotes.
fn after<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.lines().find_map(|l| l.strip_prefix(prefix)).unwrap_or_default().trim_matches('"')
}

#[test]
fn the_changelog_the_citation_and_the_site_name_this_version() {
    let release = after(include_str!("../CHANGELOG.md"), "## ");
    let (version, date) = release.split_once(' ').unwrap();
    assert_eq!(version, VERSION, "CHANGELOG.md");
    let citation = include_str!("../CITATION.cff");
    assert_eq!(after(citation, "version: "), VERSION, "CITATION.cff");
    assert_eq!(after(citation, "date-released: "), date.trim_matches(['(', ')']), "CITATION.cff");
    assert_eq!(after(include_str!("../site/config.toml"), "version = "), VERSION, "site/config.toml");
}

#[test]
fn a_panic_in_a_wheel_unwinds() {
    // The release profile aborts, which would end the Python interpreter: every wheel is built with `wheel`.
    let wheel = include_str!("../Cargo.toml").split("[profile.wheel]").nth(1).unwrap();
    assert_eq!(after(wheel, "panic = "), "unwind");
    assert_eq!(after(include_str!("../python/pyproject.toml"), "profile = "), "wheel");
    assert!(!include_str!("../.github/workflows/python.yml").contains("--release"));
}

#[test]
fn the_release_builds_what_was_reviewed() {
    let workflows = [
        include_str!("../.github/workflows/ci.yml"),
        include_str!("../.github/workflows/python.yml"),
        include_str!("../.github/workflows/release.yml"),
    ];
    for workflow in workflows {
        for action in workflow.lines().filter_map(|l| l.trim_start_matches([' ', '-']).strip_prefix("uses: "))
        {
            let pin = action.split_once('@').map(|(_, pin)| pin.split(' ').next().unwrap());
            let digest = |pin: &str| pin.len() == 40 && pin.bytes().all(|b| b.is_ascii_hexdigit());
            assert!(action.starts_with("./") || pin.is_some_and(digest), "not pinned by digest: {action}");
        }
        // crates.io and PyPI know the workflow by its identity: no token is stored.
        assert!(!workflow.contains("secrets."), "{workflow}");
    }
    let wheels = workflows[1].matches("command: build").count();
    assert_eq!(workflows[1].matches("args: --locked").count(), wheels, "wheels are built from Cargo.lock");
    assert!(workflows[2].contains("cargo publish --locked"));
}
