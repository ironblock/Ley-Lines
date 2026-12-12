//! The README shows real output. These tests run the commands it shows and compare.
//! If you change what `ley` prints, the README changes in the same commit.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use ley_lines::{command, rules};

mod common;
use common::{have, ley_command, repository};

fn readme() -> String {
    fs::read_to_string(repository().join("README.md")).unwrap()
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
    let have_tools = have(&["rg", "ast-grep"]);
    let mut compared = 0;
    for block in blocks(&readme(), "console") {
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
                    assert_eq!(
                        printed.trim_end(),
                        expected.trim_end(),
                        "README.md: `{typed}`"
                    );
                    compared += 1;
                }
                other => panic!("README.md shows `{other}`, which this test cannot run"),
            }
        }
    }
    assert!(
        compared >= 3,
        "only {compared} commands in README.md were compared"
    );
}

#[test]
fn rows_quoted_in_the_readme_are_rows_of_a_real_glossary() {
    let glossaries = [
        "GLOSSARY.toml",
        "examples/pipeline/GLOSSARY.toml",
        "fixtures/rejection/ley.toml",
        "fixtures/valid/retired-name.toml",
    ]
    .map(|path| fs::read_to_string(repository().join(path)).unwrap())
    .join("\n");
    let mut quoted = 0;
    for block in blocks(&readme(), "toml") {
        for row in block.join("\n").split("[[row]]") {
            let row = row.trim();
            // A row with an ellipsis is a sketch of the format, not a row.
            if row.is_empty() || row.contains('…') {
                continue;
            }
            let whole = format!("[[row]]\n{row}\n");
            assert!(
                glossaries.contains(&whole),
                "README.md quotes a row no glossary has:\n{whole}"
            );
            quoted += 1;
        }
    }
    assert!(quoted >= 3);
}

#[test]
fn the_readme_and_the_glossary_name_the_same_rules() {
    let text = readme();
    let section = text
        .split("\n## The rules\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("README.md has a section named `The rules`");
    let in_readme: BTreeSet<String> = section
        .lines()
        .filter_map(|line| {
            let (number, rest) = line.split_once(". **")?;
            number.parse::<u32>().ok()?;
            Some(rest.split_once(".**")?.0.to_string())
        })
        .collect();

    // `ley rules` prints these. They are read from GLOSSARY.toml when `ley` is built.
    let in_glossary: BTreeSet<String> = rules::rules().into_iter().map(|(name, _)| name).collect();

    assert!(in_readme.len() >= 5);
    assert_eq!(in_readme, in_glossary);
    assert!(
        section.contains(&format!("follows {} rules", spell(in_glossary.len()))),
        "README.md should say how many rules there are: {}",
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
