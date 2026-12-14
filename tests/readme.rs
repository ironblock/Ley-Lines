//! The README and the pages in `docs/` show real output. These tests run the commands
//! they show and compare. If you change what `ley` prints, the page changes in the same
//! commit.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ley_lines::{command, rules};

mod common;
use common::{have, ley_command, repository};

/// README.md and each page in `docs/`, as its path and its text.
fn pages() -> Vec<(String, String)> {
    let mut paths = vec![repository().join("README.md")];
    let mut docs: Vec<PathBuf> = fs::read_dir(repository().join("docs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .collect();
    docs.sort();
    paths.extend(docs);
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).unwrap();
            let name = path
                .strip_prefix(repository())
                .unwrap()
                .display()
                .to_string();
            (name, text)
        })
        .collect()
}

/// The fenced blocks of one language, each as its lines.
fn blocks(text: &str, language: &str) -> Vec<Vec<String>> {
    let mut found = Vec::new();
    let mut open: Option<Vec<String>> = None;
    for line in text.lines() {
        match &mut open {
            Some(lines) if line.trim_end() == "```" => {
                found.push(std::mem::take(lines));
                open = None;
            }
            Some(lines) => lines.push(line.to_string()),
            None if line.trim_end() == format!("```{language}") => open = Some(Vec::new()),
            None => {}
        }
    }
    found
}

#[test]
fn console_blocks_show_what_ley_really_prints() {
    // `blocks` finds a fence only at the start of a line. A block indented in a list would
    // not be compared, so no page may have one.
    for (page, text) in pages() {
        let opened = text
            .lines()
            .filter(|line| line.trim() == "```console")
            .count();
        assert_eq!(
            blocks(&text, "console").len(),
            opened,
            "{page} has a console block that this test would not compare"
        );
    }
    let have_tools = have(&["rg", "ast-grep"]);
    let mut compared = 0;
    for (page, block) in pages()
        .iter()
        .flat_map(|(page, text)| blocks(text, "console").into_iter().map(move |b| (page, b)))
    {
        let mut dir: PathBuf = repository().to_path_buf();
        let mut i = 0;
        while i < block.len() {
            let line = &block[i];
            i += 1;
            let Some(typed) = line.strip_prefix("$ ") else {
                assert!(
                    line.trim().is_empty(),
                    "output with no command above it: {line:?}"
                );
                continue;
            };
            let mut expected = Vec::new();
            while i < block.len() && !block[i].starts_with("$ ") {
                expected.push(block[i].as_str());
                i += 1;
            }
            let expected = expected.join("\n");
            let words = command::split(typed).unwrap();
            match words[0].as_str() {
                "cd" => {
                    dir = repository().join(&words[1]);
                    assert!(dir.is_dir(), "{typed}");
                    assert!(expected.trim().is_empty(), "`cd` prints nothing");
                }
                "ley" => {
                    let runs_programs = words.iter().any(|w| w == "check" || w == "since");
                    if runs_programs && !have_tools {
                        eprintln!("skipped: `{typed}` needs rg and ast-grep");
                        continue;
                    }
                    let output = ley_command(&dir).args(&words[1..]).output().unwrap();
                    let printed = String::from_utf8_lossy(&output.stdout);
                    assert_eq!(printed.trim_end(), expected.trim_end(), "{page}: `{typed}`");
                    compared += 1;
                }
                other => panic!("{page} shows `{other}`, which this test cannot run"),
            }
        }
    }
    assert!(
        compared >= 3,
        "only {compared} commands in the pages were compared"
    );
}

#[test]
fn rows_quoted_in_the_pages_are_rows_of_a_real_glossary() {
    let glossaries = [
        "GLOSSARY.toml",
        "examples/pipeline/GLOSSARY.toml",
        "fixtures/rejection/ley.toml",
        "fixtures/valid/retired-name.toml",
    ]
    .map(|path| fs::read_to_string(repository().join(path)).unwrap())
    .join("\n");
    let mut quoted = 0;
    for (page, block) in pages()
        .iter()
        .flat_map(|(page, text)| blocks(text, "toml").into_iter().map(move |b| (page, b)))
    {
        for row in block.join("\n").split("[[row]]") {
            let row = row.trim();
            // A row with an ellipsis is a sketch of the format, not a row.
            if row.is_empty() || row.contains('…') {
                continue;
            }
            let whole = format!("[[row]]\n{row}\n");
            assert!(
                glossaries.contains(&whole),
                "{page} quotes a row no glossary has:\n{whole}"
            );
            quoted += 1;
        }
    }
    assert!(quoted >= 3);
}

#[test]
fn the_rules_page_and_the_glossary_name_the_same_rules() {
    let section = fs::read_to_string(repository().join("docs/rules.md")).unwrap();
    let on_page: BTreeSet<String> = section
        .lines()
        .filter_map(|line| {
            let (number, rest) = line.split_once(". **")?;
            number.parse::<u32>().ok()?;
            Some(rest.split_once(".**")?.0.to_string())
        })
        .collect();

    // `ley rules` prints these. They are read from GLOSSARY.toml when `ley` is built.
    let in_glossary: BTreeSet<String> = rules::rules().into_iter().map(|(name, _)| name).collect();

    assert!(on_page.len() >= 5);
    assert_eq!(on_page, in_glossary);
    assert!(
        section.contains(&format!("follows {} rules", spell(in_glossary.len()))),
        "docs/rules.md should say how many rules there are: {}",
        in_glossary.len()
    );
}

fn spell(n: usize) -> String {
    const WORDS: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve",
    ];
    WORDS
        .get(n)
        .map_or_else(|| n.to_string(), |word| word.to_string())
}

/// The anchor GitHub gives a heading: its words in lower case, joined by hyphens.
fn anchor(heading: &str) -> String {
    heading
        .trim_start_matches('#')
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// The mark of a fence line, a backtick or a tilde, and how many of it the line starts with.
fn fence(line: &str) -> Option<(char, usize)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = line.chars().take_while(|&c| c == mark).count();
    (count >= 3).then_some((mark, count))
}

/// Each line of a page, and whether it is in a fenced block. A fence line is in its block.
/// A block closes only at a line of its own mark, at least as many, and nothing else. So a
/// line of backticks inside a block opened with tildes is text, and the other way round.
fn fenced_lines(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut open: Option<(char, usize)> = None;
    text.lines().map(move |line| match (open, fence(line)) {
        (None, Some(opened)) => {
            open = Some(opened);
            (line, true)
        }
        (Some((mark, count)), Some((closing, length)))
            if closing == mark && length >= count && line.trim().chars().all(|c| c == mark) =>
        {
            open = None;
            (line, true)
        }
        (open, _) => (line, open.is_some()),
    })
}

#[test]
fn a_fence_of_the_other_mark_does_not_close_a_block() {
    let text = "~~~\n```\n# inside\n~~~\n# after\n````md\n~~~\n```\n# inside too\n````\n# last\n";
    assert_eq!(
        anchors(text),
        BTreeSet::from(["after".to_string(), "last".to_string()])
    );
}

/// The anchors of a page's headings, outside fenced blocks.
fn anchors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (line, fenced) in fenced_lines(text) {
        if !fenced {
            let hashes = line.len() - line.trim_start_matches('#').len();
            if (1..=6).contains(&hashes) && line[hashes..].starts_with(' ') {
                found.insert(anchor(line));
            }
        }
    }
    found
}

#[test]
fn each_link_between_the_pages_leads_somewhere() {
    let root = repository().canonicalize().unwrap();
    let mut followed = 0;
    let mut read = pages();
    let mut others: Vec<String> = [
        "AGENTS.md",
        "CHANGELOG.md",
        "CONTRIBUTING.md",
        "SECURITY.md",
    ]
    .map(String::from)
    .to_vec();
    let mut design: Vec<String> = fs::read_dir(repository().join("design"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "md"))
        .map(|path| format!("design/{}", path.file_name().unwrap().to_string_lossy()))
        .collect();
    design.sort();
    others.extend(design);
    for other in others {
        read.push((
            other.to_string(),
            fs::read_to_string(repository().join(other)).unwrap(),
        ));
    }
    for (page, text) in read {
        // A link written as `[text][label]` would not be followed here. A label for a web
        // address, as CHANGELOG.md has for each version, leads off the repository anyway.
        for (line, fenced) in fenced_lines(&text) {
            let label = line.trim_start().starts_with('[') && line.contains("]:");
            assert!(
                fenced || !label || line.contains("]: https://"),
                "{page} defines a link label, which this test does not follow: {line}"
            );
        }
        let dir = repository().join(&page).parent().unwrap().to_path_buf();
        for (_, rest) in text.match_indices("](").map(|(i, _)| text.split_at(i + 2)) {
            let Some(target) = rest.split(')').next() else {
                continue;
            };
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let (path, fragment) = target.split_once('#').unwrap_or((target, ""));
            let (file, linked) = if path.is_empty() {
                (repository().join(&page), text.clone())
            } else {
                let file = dir.join(path);
                assert!(
                    file.exists(),
                    "{page} links to {target}, which is not there"
                );
                // GitHub reads a link from the page's place in the repository, and
                // a `..` above the root leads nowhere there.
                let mut depth = Path::new(&page).components().count() - 1;
                for part in Path::new(path).components() {
                    match part {
                        std::path::Component::ParentDir => {
                            assert!(depth > 0, "{page} links to {target}, above the repository");
                            depth -= 1;
                        }
                        std::path::Component::Normal(_) => depth += 1,
                        _ => {}
                    }
                }
                assert!(
                    !Path::new(path)
                        .components()
                        .any(|part| part.as_os_str().eq_ignore_ascii_case(".git")),
                    "{page} links to {target}, inside `.git`"
                );
                let real = file.canonicalize().unwrap();
                assert!(
                    real.starts_with(&root) && !real.starts_with(root.join("target")),
                    "{page} links to {target}, which is not a file of this repository"
                );
                let linked = if file.is_file() {
                    fs::read_to_string(&file).unwrap_or_default()
                } else {
                    String::new()
                };
                (file, linked)
            };
            if !fragment.is_empty() {
                assert!(
                    anchors(&linked).contains(fragment),
                    "{page} links to {target}, and {} has no heading for #{fragment}",
                    file.display()
                );
            }
            followed += 1;
        }
    }
    assert!(followed >= 20, "only {followed} links were followed");
}

/// The help of `ley since` and comments in the code name pages in `docs/` by path, as
/// `docs/since.md` in backticks. The link test reads only Markdown, so this test checks
/// that each such page is there.
#[test]
fn each_page_the_code_names_is_there() {
    let mut named = 0;
    for dir in ["src", "tests"] {
        let mut files = vec![repository().join(dir)];
        while let Some(path) = files.pop() {
            if path.is_dir() {
                files.extend(
                    fs::read_dir(&path)
                        .unwrap()
                        .map(|entry| entry.unwrap().path()),
                );
                continue;
            }
            if !path.extension().is_some_and(|e| e == "rs") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for (_, rest) in text
                .match_indices("`docs/")
                .map(|(i, _)| text.split_at(i + 1))
            {
                let Some(page) = rest.split('`').next() else {
                    continue;
                };
                if !page.ends_with(".md") || page.contains(' ') {
                    continue;
                }
                // The example's own `docs/glossary.md` is a page of the example, not of docs/.
                if page == "docs/glossary.md" {
                    continue;
                }
                assert!(
                    repository().join(page).is_file(),
                    "{} names {page}, which is not there",
                    path.display()
                );
                named += 1;
            }
        }
    }
    assert!(
        named >= 5,
        "only {named} pages named in the code were found"
    );
}

/// The README is for a person who is deciding whether to use `ley`, and then for a new
/// user. A detail goes on a page in `docs/`. Without a limit, the README grows again, one
/// accurate sentence at a time. Words are counted as `wc -w` counts them, code included.
const README_WORDS: usize = 1200;

#[test]
fn the_readme_stays_short() {
    let text = fs::read_to_string(repository().join("README.md")).unwrap();
    let words = text.split_whitespace().count();
    assert!(
        words <= README_WORDS,
        "README.md has {words} words, and the limit is {README_WORDS}. \
         Move the detail to its page in `docs/`, as AGENTS.md says."
    );
}
