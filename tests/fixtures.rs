//! Every refusal has fixtures: glossaries that `ley` reads, and glossaries that it refuses.
//! Each refused glossary says, in its first lines, which refusal it earns and why.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ley_lines::glossary::{self, REFUSALS};
use ley_lines::{command, shape, show};

fn files(dir: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures in {}", dir.display());
    files
}

#[test]
fn valid_glossaries_earn_no_refusal() {
    for file in files("fixtures/valid") {
        let text = fs::read_to_string(&file).unwrap();
        if let Err(problems) = glossary::parse(&text) {
            panic!("{} should be valid, but: {problems:#?}", file.display());
        }
    }
}

/// The refusal an invalid fixture names in its first line: `# refused: <refusal>`.
fn refusal_named(file: &Path, text: &str) -> String {
    let first = text.lines().next().unwrap_or("");
    let refusal = first.strip_prefix("# refused: ").unwrap_or_else(|| {
        panic!(
            "{}: the first line must be `# refused: <refusal>`",
            file.display()
        )
    });
    let reason = text.lines().nth(1).unwrap_or("");
    assert!(
        reason.starts_with("# ") && reason.len() > 12,
        "{}: the second line must say why, in plain words",
        file.display()
    );
    refusal.trim().to_string()
}

#[test]
fn invalid_glossaries_earn_exactly_the_refusal_they_name() {
    for file in files("fixtures/invalid") {
        let text = fs::read_to_string(&file).unwrap();
        let refusal = refusal_named(&file, &text);
        assert!(
            REFUSALS.contains(&refusal.as_str()),
            "{}: `{refusal}` is not a refusal",
            file.display()
        );
        let problems = glossary::parse(&text).err().unwrap_or_else(|| {
            panic!("{} should earn `{refusal}`, but it is read", file.display())
        });
        let earned: BTreeSet<&str> = problems.iter().map(|p| p.refusal).collect();
        assert_eq!(
            earned,
            BTreeSet::from([refusal.as_str()]),
            "{}: {problems:#?}",
            file.display()
        );
        for problem in &problems {
            assert!(problem.line >= 1 && problem.line <= text.lines().count());
        }
    }
}

#[test]
fn every_refusal_has_a_fixture_that_earns_it() {
    let covered: BTreeSet<String> = files("fixtures/invalid")
        .iter()
        .map(|file| refusal_named(file, &fs::read_to_string(file).unwrap()))
        .collect();
    for refusal in REFUSALS {
        assert!(
            covered.contains(refusal),
            "no fixture in fixtures/invalid earns `{refusal}`"
        );
    }
}

#[test]
fn a_problem_names_the_line_its_row_starts_on() {
    let text = "[[row]]\nname = \"a\"\nrun = \"rg a src\"\nshows = \"a\"\n\n# a comment\n[[row]]\nname = \"b\"\n";
    let problems = glossary::parse(text).unwrap_err();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].line, 7);
    assert_eq!(problems[0].refusal, "empty-row");
}

#[test]
fn every_problem_in_a_glossary_is_reported_at_once() {
    let text = "[[row]]\nname = \"a\"\n\n[[row]]\nname = \"b\"\nrun = \"rg b src\"\n\n[[row]]\nnam = \"c\"\n";
    let problems = glossary::parse(text).unwrap_err();
    let lines: Vec<usize> = problems.iter().map(|p| p.line).collect();
    assert_eq!(lines, [1, 4, 8, 8, 8]);
}

#[derive(serde::Deserialize)]
struct Commands {
    command: Vec<Case>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    run: String,
    argv: Option<Vec<String>>,
    not_checked: Option<String>,
    why: Option<String>,
}

fn commands() -> Vec<Case> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/commands.toml");
    toml::from_str::<Commands>(&fs::read_to_string(path).unwrap())
        .unwrap()
        .command
}

#[test]
fn commands_run_or_are_not_checked_as_the_fixture_says() {
    for case in commands() {
        let made = command::split(&case.run).and_then(|words| shape::plan(&words));
        match (&case.argv, &case.not_checked) {
            (Some(argv), None) => {
                let plan =
                    made.unwrap_or_else(|why| panic!("{:?} was not checked: {why}", case.run));
                assert_eq!(&plan.argv, argv, "{:?}", case.run);
            }
            (None, Some(not_checked)) => {
                let why = made
                    .err()
                    .unwrap_or_else(|| panic!("{:?} should not be checked", case.run));
                assert!(
                    why.contains(not_checked),
                    "{:?} was not checked because: {why}",
                    case.run
                );
                assert!(
                    case.why.as_ref().is_some_and(|w| w.len() > 12),
                    "{:?}: a command that is not checked says why, in plain words",
                    case.run
                );
            }
            _ => panic!("{:?}: give `argv` or `not_checked`, not both", case.run),
        }
    }
}

/// `ley` and a real shell must split every command `ley` accepts into the same words.
/// Otherwise a row would mean one thing to `ley check` and another to its reader.
#[cfg(unix)]
#[test]
fn ley_splits_words_the_way_sh_does() {
    let mut cases: Vec<String> = commands().into_iter().map(|case| case.run).collect();
    cases.extend(
        [
            r#"rg "say \"hi\"" src"#,
            r#"rg "a\.b" src"#,
            r"rg it\'s src",
            r"rg 'it'\''s' src",
            "rg '' src",
            r#"rg "a b"'c d'e src"#,
            r#"rg "back\\slash" src"#,
            "rg 'tab\there' src",
        ]
        .map(String::from),
    );
    let mut compared = 0;
    for run in cases {
        let Ok(words) = command::split(&run) else {
            continue;
        };
        let script = format!("printf '%s\\0' {run}");
        let output = std::process::Command::new("sh")
            .arg("-c")
            .arg(&script)
            .output()
            .expect("sh is needed for this test");
        assert!(output.status.success(), "sh refused {run:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let mut from_sh: Vec<&str> = text.split('\0').collect();
        assert_eq!(from_sh.pop(), Some(""), "{run:?}");
        assert_eq!(words, from_sh, "{run:?}");
        compared += 1;
    }
    assert!(compared >= 15, "only {compared} commands were compared");
}

/// `ley show` marks a command exactly when `ley check` would report it as not checked.
#[test]
fn ley_show_marks_each_command_that_is_not_checked() {
    for case in commands() {
        let run = toml::Value::String(case.run.clone());
        let text = format!("[[row]]\nname = \"a\"\nrun = {run}\nshows = \"the x\"\n");
        // Every command in the fixture is one that a glossary may hold.
        let rows = glossary::parse(&text)
            .unwrap_or_else(|problems| panic!("{:?}: {problems:?}", case.run));
        let shown = show::sentences(&rows[0]);
        let marked = shown.contains("`ley check` does not run this command");
        assert_eq!(
            marked,
            case.not_checked.is_some(),
            "{:?}:\n{shown}",
            case.run
        );
    }
}
