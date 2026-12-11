//! `CHANGELOG.md` keeps step with the version in `Cargo.toml`.

const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// The headings of released versions, newest first, as `X.Y.Z`.
fn versions() -> Vec<&'static str> {
    CHANGELOG
        .lines()
        .filter_map(|line| line.strip_prefix("## ["))
        .filter_map(|rest| rest.split_once("] - ").map(|(version, _)| version))
        .collect()
}

#[test]
fn the_newest_version_in_the_changelog_is_the_crate_version() {
    let versions = versions();
    assert_eq!(
        versions.first().copied(),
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
fn each_version_has_a_link() {
    for version in versions() {
        let link = format!("[{version}]: https://github.com/ironblock/Ley-Lines/");
        assert!(
            CHANGELOG.lines().any(|line| line.starts_with(&link)),
            "CHANGELOG.md has no link for {version}"
        );
    }
}
