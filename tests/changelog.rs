//! `CHANGELOG.md` keeps step with the version in `Cargo.toml`, and its
//! headings and links have the forms that `CONTRIBUTING.md` gives.

const CHANGELOG: &str = include_str!("../CHANGELOG.md");
const REPOSITORY: &str = "https://github.com/ironblock/Ley-Lines";

/// Each released version and its day, newest first, from headings such as
/// `## [0.2.0] - 2026-12-11`.
fn releases() -> Vec<(&'static str, &'static str)> {
    CHANGELOG
        .lines()
        .filter_map(|line| line.strip_prefix("## ["))
        .filter_map(|rest| rest.split_once("] - "))
        .collect()
}

#[test]
fn the_newest_version_in_the_changelog_is_the_crate_version() {
    assert_eq!(
        releases().first().map(|(version, _)| *version),
        Some(env!("CARGO_PKG_VERSION")),
        "the newest version in CHANGELOG.md is not the version in Cargo.toml"
    );
}

#[test]
fn the_changelog_has_a_section_for_what_is_not_released() {
    let first = CHANGELOG.lines().find(|line| line.starts_with("## "));
    assert_eq!(first, Some("## [Unreleased]"));
}

#[test]
fn each_heading_gives_a_day() {
    for (version, day) in releases() {
        let shape: String = day
            .chars()
            .map(|c| if c.is_ascii_digit() { 'D' } else { c })
            .collect();
        assert_eq!(
            shape, "DDDD-DD-DD",
            "the heading of {version} gives {day:?}, not a day such as 2026-12-11"
        );
    }
}

#[test]
fn each_version_has_its_link() {
    let releases = releases();
    let newest = releases.first().expect("CHANGELOG.md names no version").0;
    let mut links = vec![format!(
        "[Unreleased]: {REPOSITORY}/compare/v{newest}...HEAD"
    )];
    for (i, (version, _)) in releases.iter().enumerate() {
        links.push(match releases.get(i + 1) {
            Some((older, _)) => format!("[{version}]: {REPOSITORY}/compare/v{older}...v{version}"),
            None => format!("[{version}]: {REPOSITORY}/releases/tag/v{version}"),
        });
    }
    for link in links {
        assert!(
            CHANGELOG.lines().any(|line| line == link),
            "CHANGELOG.md has no line {link:?}"
        );
    }
}
