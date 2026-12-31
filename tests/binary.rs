//! Run the built `ley` against real files, with the real `rg`, `ast-grep` and `git`.
//!
//! A test that needs a program skips itself when the program is missing, and says so.
//! So does a test that needs the shell to limit memory, when it cannot. Set
//! LEY_TEST_REQUIRE_TOOLS=1 to make each of these a failure instead.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ley_lines::glossary;

mod common;
use common::{
    History, example, example_without_glossary, have, ley, ley_command, repository, stderr, stdout,
};

#[test]
fn this_repositorys_own_glossary_holds() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let output = ley(repository(), &["check", "--strict"]);
    assert!(output.status.success(), "{}", stdout(&output));
}

#[test]
fn the_example_holds() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let (_holder, dir) = example();
    let output = ley(&dir, &["check", "--strict"]);
    assert!(output.status.success(), "{}", stdout(&output));
    assert_eq!(stdout(&output), "13 rows: 11 hold, 2 have no command.\n");
}

/// A place with two error classes, two rows that name one each, and a row that lists them.
fn error_classes(source: &str) -> String {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join("src")).unwrap();
    fs::write(holder.path().join("src/errors.ts"), source).unwrap();
    rows(
        holder.path(),
        &[
            "name = \"error class\"\nrun = \"ast-grep outline --type class --match 'Error$' src\"\nshows = \"each error class\"\ncount = \"some\"",
            "name = \"MissingFileError\"\nrun = \"ast-grep outline --type class --match '^MissingFileError$' src\"\nshows = \"the class of this error\"",
            "name = \"ParseError\"\nrun = \"ast-grep outline --type class --match '^ParseError$' src\"\nshows = \"the class of this error\"",
        ],
    );
    let printed = stdout(&ley(holder.path(), &["check"]));
    // The commands are the same each time, so only the other lines are compared.
    printed
        .lines()
        .filter(|line| !line.starts_with("    "))
        .map(|line| format!("{line}\n"))
        .collect()
}

#[test]
fn a_set_may_grow_and_a_name_that_goes_is_reported() {
    if !have(&["ast-grep"]) {
        return;
    }
    let missing = "export class MissingFileError extends Error {}\n";
    let parse = "export class ParseError extends Error {}\n";
    let limit = "export class LimitError extends Error {}\n";
    let other = "export class Button {}\n";

    assert_eq!(
        error_classes(&format!("{missing}{parse}{other}")),
        "3 rows: 3 hold.\n"
    );
    // One more is not a fault.
    assert_eq!(
        error_classes(&format!("{missing}{parse}{limit}")),
        "3 rows: 3 hold.\n"
    );
    // A renamed class is, though the set is as large as before.
    assert_eq!(
        error_classes(&format!(
            "{}{parse}",
            missing.replace("MissingFileError", "NoFileError")
        )),
        "ley.toml:7: differs: \"MissingFileError\": the row says 1 result, the command showed 0\n\
         3 rows: 2 hold, 1 differs.\n"
    );
    // The set is gone, and another class stays.
    assert_eq!(
        error_classes(other),
        "ley.toml:1: differs: \"error class\": the row says 1 result or more, the command showed 0\n\
         ley.toml:7: differs: \"MissingFileError\": the row says 1 result, the command showed 0\n\
         ley.toml:12: differs: \"ParseError\": the row says 1 result, the command showed 0\n\
         3 rows: 3 differ.\n"
    );
}

#[test]
fn a_moved_file_changes_nothing() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let (_holder, dir) = example();
    fs::create_dir_all(dir.join("services/billing/types")).unwrap();
    fs::rename(
        dir.join("services/quillon/stage.ts"),
        dir.join("services/billing/types/stage.ts"),
    )
    .unwrap();
    let output = ley(&dir, &["check", "--strict"]);
    assert!(output.status.success(), "{}", stdout(&output));
}

#[test]
fn a_changed_place_is_reported() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let (_holder, dir) = example();
    let pipeline = dir.join("pipeline.toml");
    let text = fs::read_to_string(&pipeline).unwrap();
    let without_publish = text.replace("[stage.publish]\nplatform = \"larkspur\"\n", "");
    assert_ne!(text, without_publish);
    fs::write(&pipeline, without_publish).unwrap();

    let output = ley(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    let expected = "\
GLOSSARY.toml:47: differs: \"publish\": the row says 1 result, the command showed 0
    rg -n -F -x '[stage.publish]' pipeline.toml
13 rows: 10 hold, 1 differs, 2 have no command.
";
    assert_eq!(printed, expected);

    // The README shows this output. Keep the two the same.
    let readme = fs::read_to_string(repository().join("README.md")).unwrap();
    assert!(
        readme.contains(expected),
        "README.md should show exactly what `ley check` prints here:\n{expected}"
    );
}

#[test]
fn a_renamed_thing_is_reported() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let (_holder, dir) = example();
    let file = dir.join("services/quillon/stage.ts");
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("interface Stage", "interface Step")).unwrap();
    let output = ley(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("differs: \"stage\": the row says 1 result, the command showed 0"),
        "{}",
        stdout(&output)
    );
}

/// Two rows a small model wrote on its first try, with only `ley --help` to go on.
/// Both show the right number of results. Both also put the answer into `shows`,
/// where it would go out of date while the row went on holding.
#[test]
fn a_row_that_repeats_what_its_command_printed_is_reported() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    let (_holder, dir) = example();
    let glossary = dir.join("GLOSSARY.toml");
    let text = fs::read_to_string(&glossary).unwrap();
    let added = format!(
        "{text}\n[[row]]\nname = \"Larkspur\"\nrun = \"rg -n -F Larkspur docs/glossary.md\"\nshows = \"the line of the glossary page that defines Larkspur as the streaming platform\"\n\n[[row]]\nname = \"extensions\"\nrun = \"rg -n -F packageManager extensions/package.json\"\nshows = \"the package manager the extensions directory declares: npm@10.8.0\"\n"
    );
    fs::write(&glossary, added).unwrap();

    let output = ley(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(
        printed.contains(
            "restates: \"Larkspur\": `shows` repeats `streaming platform`, which the command printed."
        ),
        "{printed}"
    );
    assert!(
        printed.contains(
            "restates: \"extensions\": `shows` repeats `npm@10.8.0`, which the command printed."
        ),
        "{printed}"
    );
    assert!(
        printed.ends_with("15 rows: 11 hold, 2 restate, 2 have no command.\n"),
        "{printed}"
    );
}

#[test]
fn the_program_describes_the_file_and_the_rules_itself() {
    let dir = repository();
    let help = stdout(&ley(dir, &["--help"]));
    for key in glossary::KEYS {
        assert!(
            help.contains(&format!("\n  {key}")) || help.contains(&format!(", {key} ")),
            "`ley --help` does not describe `{key}`"
        );
    }
    let rules = stdout(&ley(dir, &["rules"]));
    assert!(
        rules.starts_with("show, do not state\n    A row gives a command that shows the thing"),
        "{rules}"
    );
    assert!(rules.contains("\nno stored output\n"));
}

#[test]
fn a_missing_program_is_reported_and_never_passed_over() {
    let (holder, dir) = example();
    let empty = holder.path().join("no-programs");
    fs::create_dir(&empty).unwrap();
    let output = ley_command(&dir)
        .arg("check")
        .env("PATH", &empty)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(printed.contains("could not run: \"Quillon\": `rg` was not found on PATH"));
    assert!(printed.contains("could not run: \"stage\": `ast-grep` was not found on PATH"));
    assert!(printed.ends_with("13 rows: 11 could not run, 2 have no command.\n"));
}

#[test]
fn a_command_with_no_shape_is_shown_and_not_run() {
    let dir = repository().join("fixtures/valid");
    let loose = ley(&dir, &["--glossary", "command-with-no-shape.toml", "check"]);
    assert!(loose.status.success());
    assert!(stdout(&loose).contains("not checked: \"stage count\": `|` needs a shell"));
    let strict = ley(
        &dir,
        &[
            "--glossary",
            "command-with-no-shape.toml",
            "check",
            "--strict",
        ],
    );
    assert_eq!(strict.status.code(), Some(1));
    let shown = ley(
        &dir,
        &[
            "--glossary",
            "command-with-no-shape.toml",
            "show",
            "stage count",
        ],
    );
    assert!(stdout(&shown).contains("    rg -c -F '[stage.' pipeline.toml | sort\n"));
    // `ley show` says that `ley check` does not run it, with the reason `ley check` gives.
    assert!(stdout(&shown).contains(
        "  `ley check` does not run this command, so it never checks `shows`. \
         The reason: `|` needs a shell, and `ley` starts none.\n"
    ));
}

#[test]
fn a_source_on_a_command_does_not_make_it_checked() {
    let dir = repository().join("fixtures/valid");
    let strict = ley(
        &dir,
        &[
            "--glossary",
            "command-with-a-source.toml",
            "check",
            "--strict",
        ],
    );
    assert_eq!(strict.status.code(), Some(1));
    assert!(stdout(&strict).contains("not checked: \"stage count\": `|` needs a shell"));
}

#[test]
fn a_refused_glossary_runs_nothing() {
    let dir = repository().join("fixtures/invalid");
    for command in ["check", "show"] {
        let output = ley(&dir, &["--glossary", "source-missing.toml", command]);
        assert_eq!(output.status.code(), Some(1));
        let printed = stdout(&output);
        assert!(printed.starts_with("source-missing.toml:3: \"Quillon\": `is` needs `said`"));
        assert!(printed.ends_with("1 problem in the glossary. Nothing was run.\n"));
    }
}

#[test]
fn with_no_glossary_ley_says_so() {
    let holder = tempfile::tempdir().unwrap();
    // A `.git` of its own keeps the search in this directory, wherever TMPDIR is.
    fs::create_dir(holder.path().join(".git")).unwrap();
    let output = ley(holder.path(), &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no GLOSSARY.toml or ley.toml in"));
}

/// The fields of a row that `ley show` lists as "Quillon  what it is".
const A_DEFINITION: &str = "\
name = \"Quillon\"
is = \"the codename for the nightly billing run\"
said = [{ by = \"maintainer\", on = 2026-11-10 }]";

#[test]
fn a_glossary_above_the_current_directory_in_the_repository_is_found() {
    let holder = tempfile::tempdir().unwrap();
    let repo = holder.path().join("repo");
    let deep = repo.join("services").join("quillon");
    fs::create_dir_all(&deep).unwrap();
    fs::create_dir(repo.join(".git")).unwrap();
    one_row(&repo, A_DEFINITION);

    let output = ley(&deep, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Quillon  what it is\n");
}

#[test]
fn a_glossary_above_the_repository_root_is_not_found() {
    // Under either name.
    for name in ["GLOSSARY.toml", "ley.toml"] {
        let holder = tempfile::tempdir().unwrap();
        // `ley` names a directory as the system does, with no link in the way.
        let above = holder.path().canonicalize().unwrap();
        fs::write(above.join(name), format!("[[row]]\n{A_DEFINITION}\n")).unwrap();
        let repo = above.join("repo");
        let src = repo.join("src");
        fs::create_dir_all(&src).unwrap();
        fs::create_dir(repo.join(".git")).unwrap();

        let output = ley(&src, &["show"]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert_eq!(
            stderr(&output),
            format!(
                "ley: no GLOSSARY.toml or ley.toml in {}, in the repository root {}, or in any directory between them\n",
                src.display(),
                repo.display()
            ),
            "{name}"
        );

        // At the root, the current directory and the root are one, and named once.
        let output = ley(&repo, &["check"]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert_eq!(
            stderr(&output),
            format!(
                "ley: no GLOSSARY.toml or ley.toml in {}, the repository root\n",
                repo.display()
            ),
            "{name}"
        );

        // `--glossary` names the file, and no search is made. So does `--ledger`,
        // the flag's name in 0.1.0.
        for flag in ["--glossary", "--ledger"] {
            let output = ley(&src, &[flag, &format!("../../{name}"), "show"]);
            assert!(
                output.status.success(),
                "{name} {flag}: {}",
                stderr(&output)
            );
            assert_eq!(stdout(&output), "Quillon  what it is\n", "{name} {flag}");
        }
    }
}

#[test]
fn the_help_does_not_show_the_old_name_of_the_flag() {
    let dir = tempfile::tempdir().unwrap();
    let output = ley(dir.path(), &["--help"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("--glossary <FILE>"));
    assert!(!stdout(&output).contains("--ledger"));
}

#[test]
fn a_git_file_marks_the_root_as_a_git_directory_does() {
    // A linked worktree or a submodule has a `.git` file in place of the directory.
    let holder = tempfile::tempdir().unwrap();
    let above = holder.path().canonicalize().unwrap();
    one_row(&above, A_DEFINITION);
    let worktree = above.join("worktree");
    let src = worktree.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        worktree.join(".git"),
        "gitdir: ../main/.git/worktrees/worktree\n",
    )
    .unwrap();

    let output = ley(&src, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        format!(
            "ley: no GLOSSARY.toml or ley.toml in {}, in the repository root {}, or in any directory between them\n",
            src.display(),
            worktree.display()
        )
    );

    // A glossary at the root is found from below it.
    one_row(&worktree, A_DEFINITION);
    let output = ley(&src, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Quillon  what it is\n");
}

/// A new directory with no `.git` entry at or above it, with the path `ley` will see
/// for it. A place is judged by `ley`'s own `stop`, so this helper and `ley` cannot
/// disagree. A temporary directory usually has no `.git` above it, but it does when
/// TMPDIR is inside a checkout. So the usual places for temporary files are tried too.
/// None when no place here will do.
fn outside_any_repository() -> Option<(tempfile::TempDir, PathBuf)> {
    let places = [
        std::env::temp_dir(),
        PathBuf::from("/tmp"),
        PathBuf::from("/var/tmp"),
    ];
    for place in places {
        let Ok(holder) = tempfile::tempdir_in(&place) else {
            continue;
        };
        let dir = holder.path().canonicalize().unwrap();
        if matches!(glossary::stop(&dir), glossary::Stop::Outside) {
            return Some((holder, dir));
        }
    }
    None
}

#[test]
fn with_no_git_above_ley_looks_in_the_current_directory_only() {
    let Some((_holder, place)) = outside_any_repository() else {
        eprintln!("skipped: could not make a temporary directory with no .git at or above it");
        return;
    };
    let sub = place.join("sub");
    fs::create_dir(&sub).unwrap();

    // Under either name.
    for name in ["GLOSSARY.toml", "ley.toml"] {
        let path = place.join(name);
        fs::write(&path, format!("[[row]]\n{A_DEFINITION}\n")).unwrap();

        // The glossary is found from its own directory.
        let output = ley(&place, &["show"]);
        assert!(output.status.success(), "{name}: {}", stderr(&output));
        assert_eq!(stdout(&output), "Quillon  what it is\n", "{name}");

        // From the directory below it, it is not.
        let output = ley(&sub, &["show"]);
        assert_eq!(output.status.code(), Some(2), "{name}");
        assert_eq!(
            stderr(&output),
            format!(
                "ley: no GLOSSARY.toml or ley.toml in {}, and no directory at or above it holds .git, so no other directory was searched\n",
                sub.display()
            ),
            "{name}"
        );
        fs::remove_file(&path).unwrap();
    }
}

/// A repository with a glossary at its root, and the path of its empty directory `sub`.
fn a_repository_with_a_glossary(holder: &tempfile::TempDir) -> (PathBuf, PathBuf) {
    // `ley` names a directory as the system does, with no link in the way.
    let repo = holder.path().canonicalize().unwrap().join("repo");
    let sub = repo.join("sub");
    fs::create_dir_all(&sub).unwrap();
    fs::create_dir(repo.join(".git")).unwrap();
    one_row(&repo, A_DEFINITION);
    (repo, sub)
}

/// What `ley` says when the nearest entry of either name is `what`, and is not read.
fn not_read(what: &str) -> String {
    format!(
        "ley: {what}. It is the nearest GLOSSARY.toml or ley.toml, so ley reads no glossary above it.\n"
    )
}

/// Run `ley` in `dir`, and stop it if it has not finished within a minute. A test of
/// something that could make `ley` wait must not wait for ever itself.
fn ley_or_stop(dir: &Path, args: &[&str]) -> std::process::Output {
    let mut command = ley_command(dir);
    command.args(args);
    finish_or_stop(command)
}

/// Run a command that runs `ley`, and stop it if it has not finished within a minute.
fn finish_or_stop(mut command: Command) -> std::process::Output {
    let mut child = command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed().as_secs() > 60 {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{command:?} took over a minute");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    child.wait_with_output().unwrap()
}

#[test]
fn a_ley_toml_that_is_a_directory_stops_the_search() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    fs::create_dir(sub.join("ley.toml")).unwrap();

    for command in ["show", "check", "since"] {
        let output = ley(&sub, &[command]);
        assert_eq!(output.status.code(), Some(2), "{command}");
        assert_eq!(stdout(&output), "", "{command}");
        assert_eq!(
            stderr(&output),
            not_read("ley.toml is a directory, not a file")
        );
    }
}

#[cfg(unix)]
#[test]
fn a_ley_toml_that_is_a_named_pipe_is_not_read() {
    // Reading a named pipe waits until something writes to it. Nothing does here.
    if !have(&["mkfifo"]) {
        return;
    }
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    let made = Command::new("mkfifo")
        .arg(sub.join("ley.toml"))
        .status()
        .unwrap();
    assert!(made.success());

    for command in ["show", "check", "since"] {
        let output = ley_or_stop(&sub, &[command]);
        assert_eq!(output.status.code(), Some(2), "{command}");
        assert_eq!(stdout(&output), "", "{command}");
        assert_eq!(stderr(&output), not_read("ley.toml is a pipe, not a file"));
    }
}

#[test]
fn a_ley_toml_that_cannot_be_read_stops_the_search() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    fs::write(sub.join("ley.toml"), b"\xff").unwrap();

    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read("ley.toml: stream did not contain valid UTF-8")
    );

    // Named with --glossary, it was not found by a search, and nothing is said of one.
    let output = ley(&sub, &["--glossary", "ley.toml", "show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        stderr(&output),
        "ley: ley.toml: stream did not contain valid UTF-8\n"
    );
}

#[test]
fn a_glossary_larger_than_ley_reads_is_not_read() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    // A row after a comment, in a file of `size` bytes.
    let glossary_of = |size: usize| {
        let row = format!("\n[[row]]\n{ANOTHER_DEFINITION}\n");
        format!("#{}{row}", "x".repeat(size - 1 - row.len()))
    };
    // `ley` reads a glossary of 1 MiB.
    fs::write(sub.join("ley.toml"), glossary_of(1 << 20)).unwrap();
    let output = ley(&sub, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Larkspur  what it is\n");

    // And not one of a byte more.
    fs::write(sub.join("ley.toml"), glossary_of((1 << 20) + 1)).unwrap();
    let too_large = "ley.toml holds more than 1 MiB, the most that ley reads of a glossary";

    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), not_read(too_large));

    // Named with --glossary, it was not found by a search, and nothing is said of one.
    let output = ley(&sub, &["--glossary", "ley.toml", "show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stderr(&output), format!("ley: {too_large}\n"));

    // A file that never ends.
    #[cfg(unix)]
    {
        let output = ley_or_stop(&sub, &["--glossary", "/dev/zero", "show"]);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(
            stderr(&output),
            "ley: /dev/zero holds more than 1 MiB, the most that ley reads of a glossary\n"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_found_glossary_that_is_not_a_file_once_open_is_not_read() {
    // As if the entry changed after the search looked at it. `ley` opens it, sees that
    // it is a device now, and does not read it. Read as a glossary, /dev/null would have
    // no rows, and `check --strict` would pass with nothing checked.
    let null = Path::new("/dev/null");
    match glossary::load_found(null) {
        Err(glossary::LoadError::Unreadable(why)) => assert_eq!(
            why,
            "/dev/null changed after ley looked at it, and is not a file now"
        ),
        Err(glossary::LoadError::Problems(problems)) => panic!("refused: {problems:?}"),
        Ok(read) => panic!("read {} rows from /dev/null", read.rows.len()),
    }
    // What `--glossary` names is read whatever kind of entry it is.
    assert!(glossary::load(null).unwrap().rows.is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn a_ley_toml_that_is_a_link_to_a_file_with_no_end_is_not_read_to_its_end() {
    // The file system calls this an empty file, but reading it gives far more than any
    // glossary holds.
    let endless = Path::new("/proc/self/pagemap");
    if !endless.exists() {
        common::skip(&format!("this system has no {}", endless.display()));
        return;
    }
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    std::os::unix::fs::symlink(endless, sub.join("ley.toml")).unwrap();

    let output = ley_or_stop(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read("ley.toml holds more than 1 MiB, the most that ley reads of a glossary")
    );
}

#[cfg(unix)]
#[test]
fn a_ley_toml_that_is_a_link_to_no_file_is_not_read() {
    use std::os::unix::fs::symlink;
    let holder = tempfile::tempdir().unwrap();
    let (repo, sub) = a_repository_with_a_glossary(&holder);
    let entry = sub.join("ley.toml");

    // Read as a glossary, /dev/null would have no rows, and `check --strict` would pass
    // with nothing checked. /dev/zero would never end.
    symlink("/dev/null", &entry).unwrap();
    let output = ley(&sub, &["check", "--strict"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read("ley.toml is a link to /dev/null, which is a device, not a file")
    );
    fs::remove_file(&entry).unwrap();

    // A link that leads to itself cannot be followed. The file system's words differ
    // from one system to another.
    symlink("ley.toml", &entry).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with(
            "ley: ley.toml is a link to ley.toml, and the file system could not say what that \
             is. It is the nearest GLOSSARY.toml or ley.toml, so ley reads no glossary above it. \
             The file system said: "
        ),
        "{}",
        stderr(&output)
    );
    fs::remove_file(&entry).unwrap();

    // A link at the root that leads nowhere: the glossary it named is gone, and no other
    // is read.
    fs::rename(repo.join("ley.toml"), repo.join("old.toml")).unwrap();
    symlink("gone.toml", repo.join("ley.toml")).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read(&format!(
            "{} is a link to gone.toml, and the link leads nowhere",
            repo.join("ley.toml").display()
        ))
    );

    // A link to another link, which is there and leads nowhere.
    symlink("gone.toml", sub.join("first")).unwrap();
    symlink("first", &entry).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read("ley.toml is a link to first, and the link leads nowhere")
    );
    fs::remove_file(&entry).unwrap();

    // A link to a file is read.
    symlink("../old.toml", &entry).unwrap();
    let output = ley(&sub, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Quillon  what it is\n");
}

/// The fields of a second row, which `ley show` lists as "Larkspur  what it is". A test
/// with two glossaries gives each a different row, to show which one was read.
const ANOTHER_DEFINITION: &str = "\
name = \"Larkspur\"
is = \"the streaming platform\"
said = [{ by = \"maintainer\", on = 2026-11-10 }]";

/// A glossary with one row, named GLOSSARY.toml.
fn one_glossary_row(dir: &Path, fields: &str) {
    fs::write(dir.join("GLOSSARY.toml"), format!("[[row]]\n{fields}\n")).unwrap();
}

/// What `ley` says when `dir` holds both names.
fn both(dir: &Path) -> String {
    format!(
        "ley: {} holds both GLOSSARY.toml and ley.toml. ley does not choose between them, so it reads no glossary. Keep one of them.\n",
        dir.display()
    )
}

/// What `ley` says when `dir` holds both names, and `links` says which are links, as
/// "GLOSSARY.toml is a link".
fn both_with_links(dir: &Path, links: &str) -> String {
    format!(
        "ley: {} holds both GLOSSARY.toml and ley.toml, and {links}. ley does not choose between them, so it reads no glossary, even when both lead to one file. Keep one of them.\n",
        dir.display()
    )
}

#[test]
fn a_glossary_toml_is_found_and_a_ley_toml_where_there_is_none() {
    let holder = tempfile::tempdir().unwrap();
    let repo = holder.path().join("repo");
    let deep = repo.join("services").join("quillon");
    fs::create_dir_all(&deep).unwrap();
    fs::create_dir(repo.join(".git")).unwrap();
    one_glossary_row(&repo, A_DEFINITION);

    let output = ley(&deep, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Quillon  what it is\n");

    fs::remove_file(repo.join("GLOSSARY.toml")).unwrap();
    one_row(&repo, ANOTHER_DEFINITION);
    let output = ley(&deep, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Larkspur  what it is\n");
}

#[test]
fn the_nearest_directory_is_read_whichever_name_it_holds() {
    let holder = tempfile::tempdir().unwrap();
    let (repo, sub) = a_repository_with_a_glossary(&holder);

    // A GLOSSARY.toml below a ley.toml is read, and the ley.toml is not.
    one_glossary_row(&sub, ANOTHER_DEFINITION);
    let output = ley(&sub, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Larkspur  what it is\n");

    // A ley.toml below a GLOSSARY.toml is read, and the GLOSSARY.toml is not.
    fs::remove_file(sub.join("GLOSSARY.toml")).unwrap();
    fs::rename(repo.join("ley.toml"), repo.join("GLOSSARY.toml")).unwrap();
    one_row(&sub, ANOTHER_DEFINITION);
    let output = ley(&sub, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Larkspur  what it is\n");

    // From the root, the GLOSSARY.toml there is the nearest.
    let output = ley(&repo, &["show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Quillon  what it is\n");
}

#[test]
fn a_directory_that_holds_both_names_is_not_read() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    one_glossary_row(&sub, ANOTHER_DEFINITION);
    one_row(&sub, ANOTHER_DEFINITION);
    let deep = sub.join("deep");
    fs::create_dir(&deep).unwrap();

    // Neither is read, and neither is the glossary at the root above them.
    for dir in [&sub, &deep] {
        for command in ["show", "check", "since"] {
            let output = ley(dir, &[command]);
            assert_eq!(output.status.code(), Some(2), "{command}");
            assert_eq!(stdout(&output), "", "{command}");
            assert_eq!(stderr(&output), both(&sub), "{command}");
        }
    }

    // `--glossary` names one of them, and no search is made.
    let output = ley(&sub, &["--glossary", "GLOSSARY.toml", "show"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "Larkspur  what it is\n");
}

#[test]
fn a_glossary_toml_that_is_a_directory_stops_the_search() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    fs::create_dir(sub.join("GLOSSARY.toml")).unwrap();

    for command in ["show", "check", "since"] {
        let output = ley(&sub, &[command]);
        assert_eq!(output.status.code(), Some(2), "{command}");
        assert_eq!(stdout(&output), "", "{command}");
        assert_eq!(
            stderr(&output),
            not_read("GLOSSARY.toml is a directory, not a file")
        );
    }
}

#[test]
fn run_from_inside_a_glossary_toml_directory_ley_names_it_in_full() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    let inside = sub.join("GLOSSARY.toml");
    fs::create_dir(&inside).unwrap();

    let output = ley(&inside, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        not_read(&format!("{} is a directory, not a file", inside.display()))
    );
}

#[cfg(unix)]
#[test]
fn a_glossary_toml_that_leads_nowhere_beside_a_ley_toml_counts_as_both() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    one_row(&sub, ANOTHER_DEFINITION);
    std::os::unix::fs::symlink("gone.toml", sub.join("GLOSSARY.toml")).unwrap();

    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        both_with_links(&sub, "GLOSSARY.toml is a link")
    );
}

#[cfg(unix)]
#[test]
fn two_names_that_lead_to_one_file_count_as_both() {
    // There is one file. `ley` says which names are symbolic links, and reads neither
    // all the same. Two hard links to one file are two names, and no link is named.
    use std::os::unix::fs::symlink;
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    one_row(&sub, ANOTHER_DEFINITION);

    // GLOSSARY.toml is a link to the ley.toml beside it.
    symlink("ley.toml", sub.join("GLOSSARY.toml")).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        both_with_links(&sub, "GLOSSARY.toml is a link")
    );
    fs::remove_file(sub.join("GLOSSARY.toml")).unwrap();

    // And the other way round.
    fs::rename(sub.join("ley.toml"), sub.join("GLOSSARY.toml")).unwrap();
    symlink("GLOSSARY.toml", sub.join("ley.toml")).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), both_with_links(&sub, "ley.toml is a link"));
    fs::remove_file(sub.join("GLOSSARY.toml")).unwrap();
    fs::remove_file(sub.join("ley.toml")).unwrap();

    // Each is a link to the glossary at the root.
    symlink("../ley.toml", sub.join("GLOSSARY.toml")).unwrap();
    symlink("../ley.toml", sub.join("ley.toml")).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), both_with_links(&sub, "each is a link"));
    fs::remove_file(sub.join("GLOSSARY.toml")).unwrap();
    fs::remove_file(sub.join("ley.toml")).unwrap();

    // GLOSSARY.toml is a hard link to the ley.toml beside it.
    one_row(&sub, ANOTHER_DEFINITION);
    fs::hard_link(sub.join("ley.toml"), sub.join("GLOSSARY.toml")).unwrap();
    let output = ley(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), both(&sub));
}

#[cfg(unix)]
#[test]
fn a_glossary_toml_that_is_a_named_pipe_beside_a_ley_toml_is_not_opened() {
    // Opening a named pipe to read waits until something opens it to write. Nothing does
    // here.
    if !have(&["mkfifo"]) {
        return;
    }
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    one_row(&sub, ANOTHER_DEFINITION);
    let made = Command::new("mkfifo")
        .arg(sub.join("GLOSSARY.toml"))
        .status()
        .unwrap();
    assert!(made.success());

    let output = ley_or_stop(&sub, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), both(&sub));
}

#[test]
fn with_no_git_above_a_directory_that_holds_both_names_is_not_read() {
    let Some((_holder, place)) = outside_any_repository() else {
        eprintln!("skipped: could not make a temporary directory with no .git at or above it");
        return;
    };
    one_glossary_row(&place, A_DEFINITION);
    one_row(&place, ANOTHER_DEFINITION);

    let output = ley(&place, &["show"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), both(&place));
}

#[cfg(target_os = "linux")]
#[test]
fn where_ley_cannot_look_in_the_current_directory_it_does_not_say_there_is_no_glossary() {
    // The path of this current directory is longer than the system allows, so `ley`
    // cannot look in it by that path. It holds a glossary. `ley` does not say it has none,
    // and reads no glossary above it.
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    one_row(holder.path(), A_DEFINITION);
    // `cd -P` takes one short step at a time, so the shell reaches a directory that no
    // one path can name.
    let script = "\
        name=$(printf '%0200d' 0)
        i=0
        while [ $i -lt 25 ]; do mkdir $name && cd -P $name || exit 9; i=$((i+1)); done
        printf '%s' \"$1\" > ley.toml || exit 9
        exec \"$0\" show";
    let output = Command::new("sh")
        .args(["-c", script, common::LEY])
        .arg(format!("[[row]]\n{A_DEFINITION}\n"))
        .current_dir(holder.path())
        .output()
        .unwrap();
    let said = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{said}");
    assert_eq!(stdout(&output), "");
    assert!(
        said.starts_with("ley: the file system could not say whether /"),
        "{said}"
    );
    assert!(
        said.contains(
            " holds GLOSSARY.toml, so ley reads no glossary in that directory or above it. The file system said: "
        ),
        "{said}"
    );
}

const HISTORY_GLOSSARY: &str = "\
[[row]]
name = \"alpha\"
run = \"rg -n -F alpha src\"
shows = \"the line with alpha\"

[[row]]
name = \"beta\"
run = \"rg -n -F beta src\"
shows = \"the line with beta\"

[[row]]
name = \"gamma\"
run = \"rg -n -F gamma src\"
shows = \"the line with gamma\"

[[row]]
name = \"delta\"
is = \"a word with no command\"
said = [{ by = \"maintainer\", on = 2026-11-10 }]
";

#[test]
fn since_walks_back_through_history_and_does_not_bisect() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    let first = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    history.commit("src/words.txt", "alpha\nbeta\n", "2026-02-01");
    // beta holds, breaks, and holds again. Its run starts at the last of these.
    history.commit("src/words.txt", "alpha\n", "2026-03-01");
    let again = history.commit("src/words.txt", "alpha\nbeta\n", "2026-04-01");
    history.commit("ley.toml", HISTORY_GLOSSARY, "2026-05-01");

    let output = ley(&history.dir, &["since"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let printed = stdout(&output);
    let (first, again) = (&first[..12], &again[..12]);
    let expected = format!(
        "\
ley.toml:1: \"alpha\": true since at least 2026-01-01 (commit {first}, the oldest commit here): new
ley.toml:6: \"beta\": true since at least 2026-04-01 (commit {again}, held at 2 commits): new
ley.toml:11: \"gamma\": does not hold at the current commit (the command showed 0): nothing recorded
Recorded 2 rows in ley.toml.
"
    );
    assert_eq!(printed, expected);

    // The glossary now carries the dates, as two new lines in each block. Nothing else changed.
    let text = fs::read_to_string(history.dir.join("ley.toml")).unwrap();
    let expected = HISTORY_GLOSSARY
        .replace(
            "shows = \"the line with alpha\"\n",
            &format!("shows = \"the line with alpha\"\nsince = 2026-01-01\nsha = \"{first}\"\n"),
        )
        .replace(
            "shows = \"the line with beta\"\n",
            &format!("shows = \"the line with beta\"\nsince = 2026-04-01\nsha = \"{again}\"\n"),
        );
    assert_eq!(text, expected);
    let rows = glossary::parse(&text).unwrap();
    let alpha = rows[0].pointer().unwrap().since.as_ref().unwrap();
    assert_eq!(alpha.date.to_string(), "2026-01-01");

    // `ley show` prints the date.
    let shown = stdout(&ley(&history.dir, &["show", "beta"]));
    assert!(shown.contains(&format!(
        "  True since at least 2026-04-01 (commit {again}).\n"
    )));

    // A second run finds the same thing and writes nothing.
    let output = ley(&history.dir, &["since"]);
    assert!(
        stdout(&output).ends_with("Nothing to record.\n"),
        "{}",
        stdout(&output)
    );
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        text
    );

    // The walk registered no working tree, and no other file changed.
    assert_eq!(history.git(&["worktree", "list"], "").lines().count(), 1);
    assert_eq!(history.git(&["status", "--porcelain"], ""), " M ley.toml");
}

/// A glossary with one row, for the tests below. `fields` is the row's lines.
fn one_row(dir: &Path, fields: &str) {
    fs::write(dir.join("ley.toml"), format!("[[row]]\n{fields}\n")).unwrap();
}

// The next tests each come from a review of this program. Every case was reproduced
// before it was fixed.

#[test]
fn a_rule_whose_severity_is_error_is_counted_and_not_failed() {
    if !have(&["ast-grep"]) {
        return;
    }
    let (_holder, dir) = example_without_glossary();
    // ast-grep then ends with "Error: 1 error(s) found in code." That is a count of matches.
    one_row(
        &dir,
        r#"name = "interface"
run = "ast-grep scan --inline-rules '{id: r, language: ts, severity: error, rule: {kind: interface_declaration}}' services"
shows = "each interface under services""#,
    );
    let output = ley(&dir, &["check"]);
    assert_eq!(stdout(&output), "1 row: 1 holds.\n");
    assert!(output.status.success());
}

const QUILLON: &str = r#"name = "Quillon"
run = "rg -n -F Quillon docs/glossary.md"
shows = "the line of the glossary page that defines Quillon""#;

#[test]
fn a_personal_ripgrep_configuration_changes_nothing() {
    if !have(&["rg"]) {
        return;
    }
    let (holder, dir) = example_without_glossary();
    let config = holder.path().join("ripgreprc");
    fs::write(&config, "--context=1\n--smart-case\n").unwrap();
    one_row(&dir, QUILLON);
    let output = ley_command(&dir)
        .arg("check")
        .env("RIPGREP_CONFIG_PATH", &config)
        .output()
        .unwrap();
    assert_eq!(stdout(&output), "1 row: 1 holds.\n");
}

#[test]
fn an_empty_line_that_rg_prints_is_a_result() {
    if !have(&["rg"]) {
        return;
    }
    let (_holder, dir) = example_without_glossary();
    fs::write(dir.join("blanks.txt"), "\n\n\n").unwrap();
    one_row(
        &dir,
        "name = \"blank\"\nrun = \"rg -x '' blanks.txt\"\nshows = \"each empty line of the file\"\ncount = 0",
    );
    assert_eq!(showed(&dir), [3]);
}

#[test]
fn show_lists_a_name_once_whatever_its_capitals() {
    let holder = tempfile::tempdir().unwrap();
    fs::write(
        holder.path().join("ley.toml"),
        "[[row]]\nname = \"Stage\"\nrun = \"rg -n a src\"\nshows = \"a\"\n\n[[row]]\nname = \"stage\"\nrun = \"rg -n b src\"\nshows = \"b\"\n",
    )
    .unwrap();
    assert_eq!(
        stdout(&ley(holder.path(), &["show"])),
        "Stage  how to see it\n"
    );
}

#[test]
fn show_names_each_name_when_a_partial_match_finds_several() {
    // A row with only a command never says its name. When a partial match brings up
    // rows of two names, each name's rows come together, under a sentence `ley`
    // writes, in the order the names first appear in the glossary: here "Since" comes
    // first, though "sentences" sorts first.
    let holder = tempfile::tempdir().unwrap();
    fs::write(
        holder.path().join("ley.toml"),
        "[[row]]\nname = \"Since\"\nrun = \"rg -n b src\"\nshows = \"b\"\n\n\
         [[row]]\nname = \"sentences\"\nrun = \"rg -n a src\"\nshows = \"a\"\n\n\
         [[row]]\nname = \"since\"\nis = \"a date\"\nsaid = [{ by = \"a tester\", on = 2026-12-01 }]\n\n\
         [[row]]\nname = \"sentences\"\nrun = \"rg -n c src\"\nshows = \"c\"\n",
    )
    .unwrap();
    assert_eq!(
        stdout(&ley(holder.path(), &["show", "nce"])),
        "Rows named \"Since\":\n\
         If you run\n    rg -n b src\nit will show you b: 1 result.\n\n\
         since is a date.\n  Said by a tester on 2026-12-01.\n\n\
         Rows named \"sentences\":\n\
         If you run\n    rg -n a src\nit will show you a: 1 result.\n\n\
         If you run\n    rg -n c src\nit will show you c: 1 result.\n"
    );
    // One name, matched exactly or in part, prints as it always has, with no heading.
    let since = "If you run\n    rg -n b src\nit will show you b: 1 result.\n\n\
                 since is a date.\n  Said by a tester on 2026-12-01.\n";
    assert_eq!(stdout(&ley(holder.path(), &["show", "since"])), since);
    assert_eq!(stdout(&ley(holder.path(), &["show", "SINCE"])), since);
    assert_eq!(
        stdout(&ley(holder.path(), &["show", "sentenc"])),
        "If you run\n    rg -n a src\nit will show you a: 1 result.\n\n\
         If you run\n    rg -n c src\nit will show you c: 1 result.\n"
    );
}

/// A glossary with one row about `alpha`, and any further lines the row carries.
fn alpha_glossary(more: &str) -> String {
    format!(
        "[[row]]\nname = \"alpha\"\nrun = \"rg -n -F alpha src\"\nshows = \"the line with alpha\"\n{more}"
    )
}

/// The two lines `ley since` writes.
fn recorded(date: &str, commit: &str) -> String {
    format!("since = {date}\nsha = \"{}\"\n", &commit[..12])
}

#[test]
fn since_keeps_a_recorded_date_in_a_shallow_clone() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    let first = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    history.commit("ley.toml", &alpha_glossary(""), "2026-02-01");
    assert!(ley(&history.dir, &["since"]).status.success());
    let text = fs::read_to_string(history.dir.join("ley.toml")).unwrap();
    assert_eq!(text, alpha_glossary(&recorded("2026-01-01", &first)));
    history.commit("ley.toml", &text, "2026-03-01");

    // A clone with one commit sees the row hold from 2026-03-01. That is no reason
    // to say the fact is newer than it is.
    let shallow = history.clone_to("shallow", &["--depth", "1"]);
    let output = ley(&shallow, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": the recorded date is kept: this clone holds only part of the history, and cannot place the commit the row records\nNothing to record.\n"
    );
    assert_eq!(fs::read_to_string(shallow.join("ley.toml")).unwrap(), text);
}

#[test]
fn since_leaves_a_row_as_it_is_when_a_shallow_clone_cannot_place_its_commit() {
    if !have(&["rg", "git"]) {
        return;
    }
    // The case in #46. The row held, broke and held again, all after the recorded commit.
    let history = History::new();
    let held = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    // The second row records a date and no commit.
    let glossary = format!(
        "{}\n{}",
        alpha_glossary(&recorded("2026-01-01", &held)),
        "[[row]]\nname = \"alpha by day\"\nrun = \"rg -n -F alpha src\"\nshows = \"the line with alpha\"\nsince = 2026-01-01\n"
    );
    history.commit("ley.toml", &glossary, "2026-01-02");
    let broke = history.commit("src/words.txt", "beta\n", "2026-02-01");
    let again = history.commit("src/words.txt", "alpha\n", "2026-03-01");
    history.commit("src/other.txt", "other\n", "2026-04-01");

    // The full history places the recorded commit, and shows the break after it.
    let full = format!(
        "ley.toml:1: \"alpha\": true since at least 2026-03-01 (commit {again}, held at 2 commits): moved later, because the row did not hold at commit {broke}\n\
         ley.toml:8: \"alpha by day\": true since at least 2026-01-01: the date is kept, and the commit is now {again}, the oldest at which the walk found the row to hold\n\
         2 rows would change.\n",
        again = &again[..12],
        broke = &broke[..12]
    );
    assert_eq!(stdout(&ley(&history.dir, &["since", "--dry-run"])), full);

    // A clone of the last three commits holds the break, and not the recorded commit.
    // It leaves both rows as they are, so a full clone can still move the date later.
    let shallow = history.clone_to("shallow", &["--depth", "3"]);
    let output = ley(&shallow, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": the recorded date is kept: this clone holds only part of the history, and cannot place the commit the row records\n\
         ley.toml:8: \"alpha by day\": the recorded date is kept: this clone holds only part of the history, and the row records no commit\n\
         Nothing to record.\n"
    );
    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(shallow.join("ley.toml")).unwrap(),
        glossary
    );
    assert_eq!(stdout(&ley(&history.dir, &["since", "--dry-run"])), full);
}

/// A repository whose `GLOSSARY.toml` is a link to `target`, with its first commit, where
/// the row holds.
#[cfg(unix)]
fn history_with_a_linked_glossary(target: &str) -> (History, String) {
    let history = History::new();
    let first = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    std::os::unix::fs::symlink(target, history.dir.join("GLOSSARY.toml")).unwrap();
    (history, first)
}

#[cfg(unix)]
#[test]
fn since_writes_no_file_outside_the_repository_through_a_link() {
    if !have(&["rg", "git"]) {
        return;
    }
    let (history, _) = history_with_a_linked_glossary("../elsewhere.toml");
    let elsewhere = history.dir.with_file_name("elsewhere.toml");
    fs::write(&elsewhere, alpha_glossary("")).unwrap();
    history.commit_all("2026-02-01");
    let expected = format!(
        "ley: GLOSSARY.toml leads to {}, which is outside the repository {}. `ley since` writes no file outside the repository, so nothing was written\n",
        elsewhere.canonicalize().unwrap().display(),
        history.dir.canonicalize().unwrap().display()
    );
    // The search finds the link, or `--glossary` names it. The repository made the
    // link either way.
    for args in [&["since"][..], &["--glossary", "GLOSSARY.toml", "since"]] {
        let output = ley(&history.dir, args);
        assert_eq!(stderr(&output), expected, "{args:?}");
        assert_eq!(stdout(&output), "", "{args:?}");
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert_eq!(fs::read_to_string(&elsewhere).unwrap(), alpha_glossary(""));
    }
}

#[cfg(unix)]
#[test]
fn since_writes_no_file_inside_git_through_a_link() {
    if !have(&["rg", "git"]) {
        return;
    }
    let (history, _) = history_with_a_linked_glossary(".git/ley.toml");
    let inside = history.dir.join(".git/ley.toml");
    fs::write(&inside, alpha_glossary("")).unwrap();
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stderr(&output),
        format!(
            "ley: GLOSSARY.toml leads to {}, which is inside `.git`. `ley since` writes no file inside `.git`, so nothing was written\n",
            inside.canonicalize().unwrap().display()
        )
    );
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(fs::read_to_string(&inside).unwrap(), alpha_glossary(""));
}

#[cfg(unix)]
#[test]
fn since_writes_through_a_link_that_stays_in_the_repository() {
    if !have(&["rg", "git"]) {
        return;
    }
    let (history, first) = history_with_a_linked_glossary("docs/GLOSSARY.toml");
    fs::create_dir(history.dir.join("docs")).unwrap();
    fs::write(history.dir.join("docs/GLOSSARY.toml"), alpha_glossary("")).unwrap();
    history.commit_all("2026-02-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        format!(
            "GLOSSARY.toml:1: \"alpha\": true since at least 2026-01-01 (commit {}, the oldest commit here): new\nRecorded 1 row in GLOSSARY.toml.\n",
            &first[..12]
        )
    );
    assert!(output.status.success());
    // The file the link leads to is written, and the link is still a link.
    assert_eq!(
        fs::read_to_string(history.dir.join("docs/GLOSSARY.toml")).unwrap(),
        alpha_glossary(&recorded("2026-01-01", &first))
    );
    let link = fs::symlink_metadata(history.dir.join("GLOSSARY.toml")).unwrap();
    assert!(link.file_type().is_symlink());
}

#[cfg(unix)]
#[test]
fn since_follows_no_directory_link_into_another_repository() {
    if !have(&["rg", "git"]) {
        return;
    }
    // Another repository, with a glossary whose row holds there.
    let other = History::new();
    other.commit("src/words.txt", "alpha\n", "2026-01-01");
    other.commit("GLOSSARY.toml", &alpha_glossary(""), "2026-01-02");
    // This repository holds a link to it, and `--glossary` names a path through the link.
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    std::os::unix::fs::symlink(&other.dir, history.dir.join("docs")).unwrap();
    history.commit_all("2026-02-01");
    let output = ley(&history.dir, &["--glossary", "docs/GLOSSARY.toml", "since"]);
    assert_eq!(
        stderr(&output),
        format!(
            "ley: docs leads to {}, which is outside the repository {}. `ley since` writes no file outside the repository, so nothing was written\n",
            other.dir.canonicalize().unwrap().display(),
            history.dir.canonicalize().unwrap().display()
        )
    );
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(other.dir.join("GLOSSARY.toml")).unwrap(),
        alpha_glossary("")
    );

    // A directory link that stays in the repository is followed.
    let history = History::new();
    fs::create_dir_all(history.dir.join("handbook/src")).unwrap();
    let first = history.commit("handbook/src/words.txt", "alpha\n", "2026-01-01");
    fs::write(
        history.dir.join("handbook/GLOSSARY.toml"),
        alpha_glossary(""),
    )
    .unwrap();
    std::os::unix::fs::symlink("handbook", history.dir.join("docs")).unwrap();
    history.commit_all("2026-02-01");
    // So is a link that is in no repository, as `/tmp` is on macOS.
    let alias = history.dir.with_file_name("alias");
    std::os::unix::fs::symlink(&history.dir, &alias).unwrap();
    let named = alias.join("docs/GLOSSARY.toml");
    let named = named.to_str().unwrap();
    let output = ley(&history.dir, &["--glossary", named, "since"]);
    assert_eq!(
        stdout(&output),
        format!(
            "{named}:1: \"alpha\": true since at least 2026-01-01 (commit {}, the oldest commit here): new\nRecorded 1 row in {named}.\n",
            &first[..12]
        )
    );
    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(history.dir.join("handbook/GLOSSARY.toml")).unwrap(),
        alpha_glossary(&recorded("2026-01-01", &first))
    );
}

#[cfg(unix)]
#[test]
fn since_follows_no_link_in_a_folder_that_git_does_not_accept() {
    if !have(&["rg", "git"]) {
        return;
    }
    let other = History::new();
    other.commit("src/words.txt", "alpha\n", "2026-01-01");
    other.commit("GLOSSARY.toml", &alpha_glossary(""), "2026-01-02");
    // A folder whose `.git` names a git directory that is not there, with a link in it.
    let holder = tempfile::tempdir().unwrap();
    let fake = holder.path().join("fake");
    fs::create_dir(&fake).unwrap();
    fs::write(fake.join(".git"), "gitdir: /nonexistent\n").unwrap();
    std::os::unix::fs::symlink(&other.dir, fake.join("docs")).unwrap();
    let output = ley(
        holder.path(),
        &["--glossary", "fake/docs/GLOSSARY.toml", "since"],
    );
    assert_eq!(
        stderr(&output),
        format!(
            "ley: fake/docs is a link in {}, which holds `.git`, but git does not accept that folder as a repository. `ley since` follows no link there, so nothing was written\n",
            fake.canonicalize().unwrap().display()
        )
    );
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(other.dir.join("GLOSSARY.toml")).unwrap(),
        alpha_glossary("")
    );
}

#[cfg(unix)]
#[test]
fn since_writes_no_file_that_git_counts_as_part_of_another_repository() {
    if !have(&["rg", "git"]) {
        return;
    }
    let refused = |history: &History, inner: &str| {
        let output = ley(&history.dir, &["since"]);
        let root = history.dir.canonicalize().unwrap();
        assert_eq!(
            stderr(&output),
            format!(
                "ley: GLOSSARY.toml leads to {}, which git does not count as part of the repository {}. `ley since` writes no file outside the repository, so nothing was written\n",
                root.join(inner).join("GLOSSARY.toml").display(),
                root.display()
            )
        );
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(
            fs::read_to_string(history.dir.join(inner).join("GLOSSARY.toml")).unwrap(),
            alpha_glossary("")
        );
    };

    // A repository inside this one's directory, which this one ignores.
    let (history, _) = history_with_a_linked_glossary("nested/GLOSSARY.toml");
    fs::write(history.dir.join(".gitignore"), "nested/\n").unwrap();
    history.commit_all("2026-02-01");
    history.git(&["init", "--quiet", "nested"], "");
    fs::write(history.dir.join("nested/GLOSSARY.toml"), alpha_glossary("")).unwrap();
    refused(&history, "nested");

    // A submodule.
    let sub = History::new();
    sub.commit("GLOSSARY.toml", &alpha_glossary(""), "2026-01-01");
    let (history, _) = history_with_a_linked_glossary("sub/GLOSSARY.toml");
    let url = format!("file://{}", sub.dir.display());
    history.git(&["submodule", "add", "--quiet", &url, "sub"], "");
    history.commit_all("2026-02-01");
    refused(&history, "sub");
}

#[cfg(unix)]
#[test]
fn since_writes_only_a_file() {
    if !have(&["rg", "git", "mkfifo"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    let made = Command::new("mkfifo")
        .arg(history.dir.join("glossary.pipe"))
        .status()
        .unwrap();
    assert!(made.success());
    // Something writes the glossary into the pipe, and `ley` reads it from there. The
    // thread is not joined: if `ley` never opened the pipe, a join would wait forever.
    let pipe = history.dir.join("glossary.pipe");
    std::thread::spawn(move || fs::write(pipe, alpha_glossary("")));
    // Before `ley since` refused a pipe, it waited on it without end.
    let output = ley_or_stop(&history.dir, &["--glossary", "glossary.pipe", "since"]);
    assert_eq!(
        stderr(&output),
        "ley: glossary.pipe is not a file. `ley since` writes only a file, so nothing was written\n"
    );
    assert_eq!(output.status.code(), Some(2));
}

#[cfg(unix)]
#[test]
fn since_does_not_write_through_a_link_put_in_the_glossarys_place_during_the_walk() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    history.commit("ley.toml", &alpha_glossary(""), "2026-02-01");
    // A file outside the repository with the same text.
    let elsewhere = history.dir.with_file_name("elsewhere.toml");
    fs::write(&elsewhere, alpha_glossary("")).unwrap();

    // An rg that puts a link to that file in the glossary's place, the first time it runs.
    // PATH holds only git and rg, so the script names `ln` in full.
    let glossary = history.dir.join("ley.toml");
    let bin = history.dir.with_file_name("bin");
    let script = format!(
        "#!/bin/sh\nif [ ! -L '{glossary}' ]; then /bin/ln -sf '{elsewhere}' '{glossary}'; fi\nexec '{rg}' \"$@\"\n",
        glossary = glossary.display(),
        elsewhere = elsewhere.display(),
        rg = common::path_of("rg")
    );
    common::path_with_git_and(&bin, &[("rg", &script)]);
    let output = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert!(
        fs::symlink_metadata(&glossary)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        stderr(&output),
        "ley: ley.toml changed while `ley since` was reading history; nothing was written. Run it again\n"
    );
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(fs::read_to_string(&elsewhere).unwrap(), alpha_glossary(""));
}

#[cfg(unix)]
#[test]
fn since_reads_no_more_of_the_glossary_than_it_needs_before_it_writes() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    history.commit("ley.toml", &alpha_glossary(""), "2026-02-01");

    // An rg that makes the glossary grow during the walk, the first time it runs. The
    // glossary stays the same file. After the text it held comes a byte that is not
    // UTF-8, and then zeros, to 64 MiB in all.
    //
    // Read to its end, the file is not text at all. PATH holds only git and rg, so the
    // script names `dd` in full.
    let glossary = history.dir.join("ley.toml");
    let ran = history.dir.with_file_name("ran");
    let bin = history.dir.with_file_name("bin");
    let script = format!(
        "#!/bin/sh\nif [ ! -e '{ran}' ]; then\n  : > '{ran}'\n  printf '\\377' >> '{glossary}'\n  /bin/dd if=/dev/zero of='{glossary}' bs=1 count=0 seek={size} 2>/dev/null\nfi\nexec '{rg}' \"$@\"\n",
        ran = ran.display(),
        glossary = glossary.display(),
        size = 64 << 20,
        rg = common::path_of("rg")
    );
    common::path_with_git_and(&bin, &[("rg", &script)]);
    let output = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert_eq!(fs::metadata(&glossary).unwrap().len(), 64 << 20);
    assert_eq!(
        stderr(&output),
        "ley: ley.toml changed while `ley since` was reading history; nothing was written. Run it again\n"
    );
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn since_moves_a_date_later_only_past_a_commit_where_the_row_broke() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "beta\n", "2026-01-01");
    let was = history.commit("src/words.txt", "alpha\nbeta\n", "2026-02-01");
    let broke = history.commit("src/words.txt", "beta\n", "2026-03-01");
    let again = history.commit("src/words.txt", "alpha\nbeta\n", "2026-04-01");
    let glossary = alpha_glossary(&recorded("2026-02-01", &was));
    history.commit("ley.toml", &glossary, "2026-05-01");

    let printed = stdout(&ley(&history.dir, &["since"]));
    assert_eq!(
        printed,
        format!(
            "ley.toml:1: \"alpha\": true since at least 2026-04-01 (commit {}, held at 2 commits): moved later, because the row did not hold at commit {}\nRecorded 1 row in ley.toml.\n",
            &again[..12],
            &broke[..12]
        )
    );
    let text = fs::read_to_string(history.dir.join("ley.toml")).unwrap();
    assert_eq!(text, alpha_glossary(&recorded("2026-04-01", &again)));
}

#[test]
fn since_keeps_the_date_when_the_recorded_commit_is_gone() {
    if !have(&["rg", "git"]) {
        return;
    }
    // As after a squash: the recorded commit is not in this history, and the commit
    // before the row starts to hold is older than the recorded date.
    let history = History::new();
    history.commit("src/words.txt", "other\n", "2026-01-01");
    fs::write(history.dir.join("src/words.txt"), "alpha\n").unwrap();
    let glossary = alpha_glossary("since = 2026-01-15\nsha = \"0123456789ab\"\n");
    let squashed = history.commit("ley.toml", &glossary, "2026-05-01");

    let printed = stdout(&ley(&history.dir, &["since"]));
    assert_eq!(
        printed,
        format!(
            "ley.toml:1: \"alpha\": true since at least 2026-01-15: the date is kept, and the commit is now {}, the oldest at which the walk found the row to hold\nRecorded 1 row in ley.toml.\n",
            &squashed[..12]
        )
    );
    let text = fs::read_to_string(history.dir.join("ley.toml")).unwrap();
    assert_eq!(text, alpha_glossary(&recorded("2026-01-15", &squashed)));

    // From a third review: the next run must find nothing left to do. The row keeps
    // a date that is older than its commit, and that is not a difference.
    let printed = stdout(&ley(&history.dir, &["since"]));
    assert_eq!(
        printed,
        format!(
            "ley.toml:1: \"alpha\": true since at least 2026-01-15 (commit {}, held at 1 commit): unchanged\nNothing to record.\n",
            &squashed[..12]
        )
    );
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        text
    );
}

#[test]
fn since_removes_the_date_of_a_row_that_no_longer_holds() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "other\n", "2026-01-01");
    let glossary = alpha_glossary("since = 2025-06-01\nsha = \"0123456789ab\"\n");
    history.commit("ley.toml", &glossary, "2026-02-01");

    let output = ley(&history.dir, &["since"]);
    assert!(output.status.success());
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": does not hold at the current commit (the command showed 0): the recorded date is removed\nRecorded 1 row in ley.toml.\n"
    );
    let text = fs::read_to_string(history.dir.join("ley.toml")).unwrap();
    assert_eq!(text, alpha_glossary(""));
}

#[cfg(unix)]
#[test]
fn since_says_so_when_a_program_could_not_run() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    let glossary = alpha_glossary("since = 2026-01-01\nsha = \"0123456789ab\"\n");
    history.commit("ley.toml", &glossary, "2026-02-01");

    // A PATH that has git and nothing else.
    let bin = history.dir.with_file_name("only-git");
    common::path_with_git_and(&bin, &[]);
    let output = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": could not run: `rg` was not found on PATH\nNothing to record.\n"
    );
    assert_eq!(output.status.code(), Some(1));
    // The date it had is left alone: nothing showed it to be wrong.
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        glossary
    );
}

// The next tests come from a second review.

#[test]
fn since_run_from_a_git_hook_leaves_the_users_checkout_alone() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    history.commit("src/words.txt", "alpha\nmore\n", "2026-02-01");
    history.commit("ley.toml", &alpha_glossary(""), "2026-03-01");
    let head = history.git(&["rev-parse", "HEAD"], "");

    // Git sets these when it runs a hook. They name the user's own repository.
    let output = ley_command(&history.dir)
        .args(["since", "--dry-run"])
        .env("GIT_DIR", history.dir.join(".git"))
        .env("GIT_INDEX_FILE", ".git/index")
        .env("GIT_PREFIX", "")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout(&output).contains("true since at least 2026-01-01"),
        "{}",
        stdout(&output)
    );

    assert_eq!(
        history.git(&["symbolic-ref", "--short", "HEAD"], ""),
        "main"
    );
    assert_eq!(history.git(&["rev-parse", "HEAD"], ""), head);
    assert_eq!(history.git(&["status", "--porcelain"], ""), "");
}

#[test]
fn since_sees_a_break_on_the_very_day_it_has_recorded() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "other\n", "2026-01-09");
    let was = history.commit("src/words.txt", "alpha\n", "2026-01-10T08:00:00+00:00");
    let broke = history.commit("src/words.txt", "other\n", "2026-01-10T16:00:00+00:00");
    fs::write(history.dir.join("src/words.txt"), "alpha\n").unwrap();
    let glossary = alpha_glossary(&recorded("2026-01-10", &was));
    let again = history.commit("ley.toml", &glossary, "2026-01-12");

    let printed = stdout(&ley(&history.dir, &["since"]));
    assert_eq!(
        printed,
        format!(
            "ley.toml:1: \"alpha\": true since at least 2026-01-12 (commit {}, held at 1 commit): moved later, because the row did not hold at commit {}\nRecorded 1 row in ley.toml.\n",
            &again[..12],
            &broke[..12]
        )
    );
}

#[test]
fn a_personal_list_of_ignored_files_changes_nothing() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    one_row(
        &history.dir,
        "name = \"alpha\"\nrun = \"rg -l -F alpha src\"\nshows = \"the files with alpha\"",
    );
    // A reader who ignores every .txt file, on their own machine only.
    let home = history.dir.with_file_name("home");
    fs::create_dir_all(home.join("config/git")).unwrap();
    fs::write(home.join("config/git/ignore"), "*.txt\n").unwrap();
    let personal = |command: &mut Command| {
        command
            .current_dir(&history.dir)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("config"));
    };
    // With that list, the row's command shows that reader nothing...
    let mut alone = Command::new("rg");
    alone.args(["-l", "-F", "alpha", "src"]);
    personal(&mut alone);
    assert_eq!(String::from_utf8_lossy(&alone.output().unwrap().stdout), "");
    // ...and `ley check` still counts what the repository holds.
    let mut check = ley_command(&history.dir);
    check.arg("check");
    personal(&mut check);
    assert_eq!(stdout(&check.output().unwrap()), "1 row: 1 holds.\n");
}

#[test]
fn a_source_cannot_forge_a_second_row_when_it_is_printed() {
    let dir = repository().join("fixtures/invalid");
    let output = ley(
        &dir,
        &["--glossary", "source-on-two-lines.toml", "show", "Quillon"],
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains("`by` is a name on one line"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn since_needs_a_git_repository() {
    if !have(&["git"]) {
        return;
    }
    let (_holder, dir) = example();
    let output = ley(&dir, &["since"]);
    assert_eq!(output.status.code(), Some(2));
    // The reason is given in git's own words, whatever it is.
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.starts_with("ley: `ley since` reads git history, and git could not read any in "),
        "{said}"
    );
    assert!(said.contains("not a git repository"), "{said}");
}

// The next tests come from a third review.

/// A glossary of several rows, for the tests below. Each entry is one row's lines.
/// How many results each row's command shows, in order. A row takes no number above 1, so
/// each row here says `count = 0`, and `ley check` reports the number it found.
fn showed(dir: &Path) -> Vec<u64> {
    let printed = stdout(&ley(dir, &["check", "-v"]));
    printed
        .lines()
        .filter(|line| line.starts_with("ley.toml:"))
        .map(|line| {
            if line.ends_with(" (0 results)") {
                return 0;
            }
            line.rsplit_once(": the row says 0 results, the command showed ")
                .and_then(|(_, number)| number.parse().ok())
                .unwrap_or_else(|| panic!("{printed}"))
        })
        .collect()
}

fn rows(dir: &Path, rows: &[&str]) {
    let blocks: Vec<String> = rows.iter().map(|row| format!("[[row]]\n{row}\n")).collect();
    fs::write(dir.join("ley.toml"), blocks.join("\n")).unwrap();
}

#[test]
fn a_path_that_is_not_there_is_reported_and_never_counted_as_nothing() {
    if !have(&["rg", "ast-grep"]) {
        return;
    }
    // Given a path that does not exist, ast-grep prints nothing and exits the way it
    // does when it finds no match. A row that says `count = 0` must not hold for it.
    let (_holder, dir) = example_without_glossary();
    rows(
        &dir,
        &[
            "name = \"a\"\nrun = \"rg -n Stage nowhere\"\nshows = \"the lines that mention Stage\"\ncount = 0",
            "name = \"b\"\nrun = \"ast-grep run -p 'interface $A { $$$ }' nowhere\"\nshows = \"each interface\"\ncount = 0",
            "name = \"c\"\nrun = \"ast-grep scan --inline-rules '{id: r, language: ts, rule: {kind: interface_declaration}}' nowhere\"\nshows = \"each interface\"\ncount = 0",
            "name = \"d\"\nrun = \"ast-grep outline --type interface nowhere\"\nshows = \"each interface\"\ncount = 0",
        ],
    );
    let output = ley(&dir, &["check"]);
    let printed = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{printed}");
    assert!(printed.ends_with("4 rows: 4 could not run.\n"), "{printed}");
    for name in ["a", "b", "c", "d"] {
        assert!(
            printed.contains(&format!("could not run: \"{name}\": ")),
            "{printed}"
        );
    }
}

#[test]
fn a_rule_that_is_switched_off_matches_nothing() {
    if !have(&["ast-grep"]) {
        return;
    }
    // `ley` passes no flag that changes a rule's severity. One such flag would make
    // the "error(s) found" line go away, and would also switch this rule back on.
    let (_holder, dir) = example_without_glossary();
    one_row(
        &dir,
        r#"name = "interface"
run = "ast-grep scan --inline-rules '{id: r, language: ts, severity: off, rule: {kind: interface_declaration}}' services"
shows = "each interface under services"
count = 0"#,
    );
    assert_eq!(stdout(&ley(&dir, &["check"])), "1 row: 1 holds.\n");
}

#[cfg(unix)]
#[test]
fn a_second_run_that_fails_is_reported_and_not_passed_over() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    // For an ast-grep row `ley` counts JSON, then runs the command once more to see
    // the text a reader would see. This ast-grep fails on that second run.
    let (holder, dir) = example_without_glossary();
    let bin = holder.path().join("bin");
    let script = format!(
        "#!/bin/sh\ncase \" $* \" in\n*\" --json=stream \"*) exec '{}' \"$@\" ;;\n*) echo 'Error: no plain text today' >&2; exit 2 ;;\nesac\n",
        common::path_of("ast-grep")
    );
    common::path_with_git_and(&bin, &[("ast-grep", &script)]);
    one_row(
        &dir,
        "name = \"stage\"\nrun = \"ast-grep outline --type interface --match '^Stage$' services\"\nshows = \"the interface that every stage implements\"",
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let output = ley_command(&dir)
        .arg("check")
        .env("PATH", path)
        .output()
        .unwrap();
    assert_eq!(
        stdout(&output),
        "ley.toml:1: could not run: \"stage\": ast-grep said: Error: no plain text today\n    ast-grep outline --type interface --match '^Stage$' services\n1 row: 1 could not run.\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

/// `ley` keeps what a program prints in memory. So it reads at most 16 MiB of each
/// stream. A program that prints more is stopped at once, not after 60 seconds, and its
/// row could not run.
#[cfg(unix)]
#[test]
fn a_program_that_prints_too_much_is_stopped() {
    if !have(&["git"]) {
        return;
    }
    let most = ley_lines::run::MOST_PRINTED;
    let row = "name = \"Quillon\"\nrun = \"rg -n -F Quillon docs/glossary.md\"\nshows = \"the line of the glossary page that defines Quillon\"";
    let stopped = "ley.toml:1: could not run: \"Quillon\": `rg` printed more than 16 MiB, so ley stopped it\n    rg -n -F Quillon docs/glossary.md\n1 row: 1 could not run.\n";
    // What the program does, and what `ley check` then says. After it prints, each
    // program but the first waits until something stops it. The last one never stops
    // printing.
    let cases = [
        (format!("head -c {most} /dev/zero"), "1 row: 1 holds.\n"),
        (
            format!("head -c {} /dev/zero\nexec sleep 600", most + 1),
            stopped,
        ),
        (
            format!("head -c {} /dev/zero >&2\nexec sleep 600", most + 1),
            stopped,
        ),
        ("exec cat /dev/zero".to_string(), stopped),
    ];
    for (print, expected) in cases {
        let (holder, dir) = example_without_glossary();
        let bin = holder.path().join("bin");
        let started = holder.path().join("started");
        // The script finds `head`, `sleep` and `cat` where the test does.
        let script = format!(
            "#!/bin/sh\nPATH='{}'\necho $$ > '{}'\n{print}\n",
            std::env::var("PATH").unwrap(),
            started.display(),
        );
        common::path_with_git_and(&bin, &[("rg", &script)]);
        one_row(&dir, row);
        let mut command = ley_command(&dir);
        command.arg("check").env("PATH", &bin);
        let output = finish_or_stop(command);
        assert_eq!(stdout(&output), expected, "{print}");

        // The program is not left running.
        let process = fs::read_to_string(&started).unwrap();
        let running = Command::new("kill")
            .args(["-0", process.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success();
        if running {
            let _ = Command::new("kill").args(["-9", process.trim()]).status();
        }
        assert!(!running, "{print}: the program was left running");
    }
}

/// `ley` stops only the program it started. A program it starts in turn can hold the
/// output open after the first one ends. `ley` then waits for 2 seconds, not until the
/// output ends, and the row could not run.
#[cfg(unix)]
#[test]
fn output_that_stays_open_after_its_program_ends_is_not_waited_for() {
    if !have(&["git"]) {
        return;
    }
    let most = ley_lines::run::MOST_PRINTED;
    let row = "name = \"Quillon\"\nrun = \"rg -n -F Quillon docs/glossary.md\"\nshows = \"the line of the glossary page that defines Quillon\"";
    let said = |why: &str| {
        format!(
            "ley.toml:1: could not run: \"Quillon\": `rg` {why}\n    rg -n -F Quillon docs/glossary.md\n1 row: 1 could not run.\n"
        )
    };
    let open = said("ended, and its output did not end within 2 seconds");
    let too_much = said("printed more than 16 MiB, so ley stopped it");
    // What the program leaves running, and what `ley check` may say. The second one also
    // prints more than `ley` reads. Which of the two `ley` sees first turns on the speed of
    // the machine.
    let cases = [
        ("sleep 600".to_string(), vec![&open]),
        (
            format!("head -c {} /dev/zero; exec sleep 600", most + 1),
            vec![&open, &too_much],
        ),
    ];
    for (left, expected) in cases {
        let (holder, dir) = example_without_glossary();
        let bin = holder.path().join("bin");
        let pid = holder.path().join("left-running");
        /// Stops what the program left running when the test ends, however it ends.
        struct LeftRunning(PathBuf);
        impl Drop for LeftRunning {
            fn drop(&mut self) {
                if let Ok(pid) = fs::read_to_string(&self.0) {
                    let _ = Command::new("kill").args(["-9", pid.trim()]).status();
                }
            }
        }
        let _left = LeftRunning(pid.clone());
        // The script finds `head` and `sleep` where the test does.
        let script = format!(
            "#!/bin/sh\nPATH='{}'\n( {left} ) &\necho $! > '{}'\nexit 0\n",
            std::env::var("PATH").unwrap(),
            pid.display(),
        );
        common::path_with_git_and(&bin, &[("rg", &script)]);
        one_row(&dir, row);
        let mut command = ley_command(&dir);
        command.arg("check").env("PATH", &bin);
        let started = std::time::Instant::now();
        let output = finish_or_stop(command);
        assert!(
            expected.contains(&&stdout(&output)),
            "{left}: {}",
            stdout(&output)
        );
        assert!(started.elapsed().as_secs() < 30, "{left}");
    }
}

#[test]
fn a_key_cannot_forge_a_line_of_output() {
    let dir = repository().join("fixtures/invalid");
    let output = ley(
        &dir,
        &["--glossary", "unknown-key-that-forges-a-line.toml", "check"],
    );
    let printed = stdout(&output);
    assert_eq!(output.status.code(), Some(1));
    // One line for the problem and one for the count. The key added none, and no
    // character that a terminal would act on came through.
    assert_eq!(printed.lines().count(), 2, "{printed}");
    assert!(!printed.contains('\u{1b}'), "{printed:?}");
    assert!(
        printed.contains("`evil\\u{a}ley.toml:1: forged\\u{1b}[31m` is not a key a row has"),
        "{printed}"
    );
}

#[test]
fn since_gives_one_answer_whether_or_not_the_old_commit_is_still_there() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/other.txt", "other\n", "2026-01-01");
    // A branch on which the row first holds, and where its date is recorded.
    history.git(&["switch", "--quiet", "--create", "work"], "");
    let on_branch = history.commit("src/words.txt", "alpha\n", "2026-01-02");
    // The main line moves on, then takes the branch as one squashed commit.
    history.git(&["switch", "--quiet", "main"], "");
    history.commit("src/more.txt", "more\n", "2026-01-03");
    history.git(&["merge", "--squash", "--quiet", "work"], "");
    let glossary = alpha_glossary(&recorded("2026-01-02", &on_branch));
    let squashed = history.commit("ley.toml", &glossary, "2026-01-05");
    history.git(&["branch", "--quiet", "-D", "work"], "");

    // This repository still has the branch's commit, though no branch leads to it.
    // A fresh clone does not have it. Both must say the same thing: the commit
    // before the squash is no sign that the row broke after it was recorded.
    let expected = format!(
        "ley.toml:1: \"alpha\": true since at least 2026-01-02: the date is kept, and the commit is now {}, the oldest at which the walk found the row to hold\n1 row would change.\n",
        &squashed[..12]
    );
    assert_eq!(
        stdout(&ley(&history.dir, &["since", "--dry-run"])),
        expected
    );
    let fresh = history.clone_to("fresh", &[]);
    assert!(
        Command::new("git")
            .args(["cat-file", "-e", &on_branch])
            .current_dir(&fresh)
            .env_remove("GIT_DIR")
            .output()
            .is_ok_and(|output| !output.status.success()),
        "the fresh clone should not have the branch's commit"
    );
    assert_eq!(stdout(&ley(&fresh, &["since", "--dry-run"])), expected);
}

#[test]
fn since_keeps_a_commit_that_was_merged_in() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/other.txt", "other\n", "2026-01-01");
    history.git(&["switch", "--quiet", "--create", "work"], "");
    let on_branch = history.commit("src/words.txt", "alpha\n", "2026-01-02");
    history.git(&["switch", "--quiet", "main"], "");
    history.commit("src/more.txt", "more\n", "2026-01-03");
    history.git(
        &["merge", "--quiet", "--no-ff", "--message", "merge", "work"],
        "2026-01-04T12:00:00+00:00",
    );
    let glossary = alpha_glossary(&recorded("2026-01-02", &on_branch));
    history.commit("ley.toml", &glossary, "2026-01-05");

    // The walk follows the main line, where the row does not hold before the merge.
    // The recorded commit is on the line that was merged in. It is in this history,
    // and the commit where the row does not hold does not come after it.
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": the recorded date is kept: the row is not seen to break at or after the commit it records\nNothing to record.\n"
    );
    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        glossary
    );
}

#[cfg(unix)]
#[test]
fn since_does_not_take_a_command_that_could_not_run_for_a_break() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    let first = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    let second = history.commit("src/stop-here", "", "2026-02-01");
    fs::remove_file(history.dir.join("src/stop-here")).unwrap();
    history.commit("src/words.txt", "alpha\nmore\n", "2026-03-01");
    let glossary = alpha_glossary(&recorded("2026-01-01", &first));
    history.commit("ley.toml", &glossary, "2026-04-01");

    // An rg that is stopped before it can answer, at the one commit that has the marker.
    let bin = history.dir.with_file_name("bin");
    let script = format!(
        "#!/bin/sh\nif [ -e src/stop-here ]; then kill -9 $$; fi\nexec '{}' \"$@\"\n",
        common::path_of("rg")
    );
    common::path_with_git_and(&bin, &[("rg", &script)]);
    let output = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .output()
        .unwrap();
    // The row held at every commit, so its date is right. Nothing showed otherwise:
    // the walk only could not look.
    assert_eq!(
        stdout(&output),
        format!(
            "ley.toml:1: \"alpha\": the recorded date is kept: the walk could not go further back\n    the walk stopped at commit {}, where the command could not run: `rg` was stopped by a signal\nNothing to record.\n",
            &second[..12]
        )
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        glossary
    );
}

#[test]
fn since_takes_a_path_that_was_not_there_yet_for_a_break() {
    if !have(&["rg", "git"]) {
        return;
    }
    // Before `src/deep` existed, the path the row names is not there, so `ley` does not
    // start the program. At that commit the row did not hold.
    let history = History::new();
    history.commit("src/words.txt", "other\n", "2026-01-01");
    fs::create_dir_all(history.dir.join("src/deep")).unwrap();
    let made = history.commit("src/deep/words.txt", "alpha\n", "2026-02-01");
    one_row(
        &history.dir,
        "name = \"alpha\"\nrun = \"rg -n -F alpha src/deep\"\nshows = \"the line with alpha\"",
    );
    history.commit_all("2026-03-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        format!(
            "ley.toml:1: \"alpha\": true since at least 2026-02-01 (commit {}, held at 2 commits): new\nRecorded 1 row in ley.toml.\n",
            &made[..12]
        )
    );
    assert!(output.status.success());
}

/// A repository with a glossary, and with work in progress that the walk must not
/// disturb: a staged file, a changed file and a new file.
fn history_with_work_in_progress(commits: usize) -> History {
    let history = History::new();
    for n in 0..commits {
        let day = format!("2026-01-01T00:{:02}:{:02}+00:00", n / 60, n % 60);
        history.commit("src/words.txt", &format!("alpha\n{n}\n"), &day);
    }
    history.commit("ley.toml", &alpha_glossary(""), "2026-03-01");
    fs::write(history.dir.join("src/staged.txt"), "staged\n").unwrap();
    history.git(&["add", "src/staged.txt"], "");
    fs::write(history.dir.join("src/words.txt"), "alpha\nnot saved\n").unwrap();
    fs::write(history.dir.join("notes.txt"), "not tracked\n").unwrap();
    history
}

#[cfg(unix)]
#[test]
fn since_writes_nothing_into_the_repository_and_runs_none_of_its_hooks() {
    use std::os::unix::fs::PermissionsExt;
    if !have(&["rg", "git"]) {
        return;
    }
    let history = history_with_work_in_progress(3);
    // Hooks that leave a mark when git runs them.
    let log = history.dir.with_file_name("hooks-ran");
    for hook in ["post-checkout", "post-index-change"] {
        let path = history.dir.join(".git/hooks").join(hook);
        let script = format!("#!/bin/sh\necho {hook} >> '{}'\n", log.display());
        fs::write(&path, script).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let (files, status) = history.snapshot();
    assert_eq!(
        status,
        ["A  src/staged.txt", " M src/words.txt", "?? notes.txt"]
    );
    assert!(!log.exists(), "taking the snapshot ran a hook");

    let output = ley(&history.dir, &["since"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout(&output).contains("true since at least 2026-01-01"),
        "{}",
        stdout(&output)
    );

    assert!(
        !log.exists(),
        "`ley since` ran: {}",
        fs::read_to_string(&log).unwrap_or_default()
    );
    let (files_after, status_after) = history.snapshot();
    // The index, HEAD, the branches and every other file git keeps are the same,
    // byte for byte. No working tree was registered.
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        files_after.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &files {
        assert!(files_after[name] == *bytes, ".git/{name} changed");
    }
    // The user's work in progress is as it was, and the glossary is the one file that changed.
    assert_eq!(
        status_after,
        [
            " M ley.toml",
            "A  src/staged.txt",
            " M src/words.txt",
            "?? notes.txt"
        ]
    );
    assert_eq!(
        fs::read_to_string(history.dir.join("src/words.txt")).unwrap(),
        "alpha\nnot saved\n"
    );
}

#[cfg(unix)]
#[test]
fn a_since_that_is_stopped_half_way_leaves_nothing_in_the_repository() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = history_with_work_in_progress(3);
    let (files, status) = history.snapshot();
    // The walk's own temporary directory goes here, so the test can look for it.
    let temporary = history.dir.with_file_name("temporary");
    fs::create_dir(&temporary).unwrap();
    // An rg that never answers: it says which process it is, and waits. So the walk
    // is sure to be half way when it is stopped, however fast or slow the machine.
    let waiting = history.dir.with_file_name("rg-is-waiting");
    let bin = history.dir.with_file_name("bin");
    let script = format!(
        "#!/bin/sh\necho $$ > '{}'\nexec '{}' 600\n",
        waiting.display(),
        common::path_of("sleep")
    );
    common::path_with_git_and(&bin, &[("rg", &script)]);

    let mut child = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .env("TMPDIR", &temporary)
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    /// Stops the waiting rg when the test ends, however it ends.
    struct Waiting(u32);
    impl Drop for Waiting {
        fn drop(&mut self) {
            let _ = Command::new("kill")
                .args(["-9", &self.0.to_string()])
                .status();
        }
    }
    let started = std::time::Instant::now();
    let _rg = loop {
        let said = fs::read_to_string(&waiting).unwrap_or_default();
        if let Ok(process) = said.trim().parse::<u32>() {
            break Waiting(process);
        }
        let ended = child.try_wait().unwrap().is_some();
        if ended || started.elapsed().as_secs() > 60 {
            let _ = child.kill();
            let _ = child.wait();
            panic!("`ley since` did not start rg: ended early ({ended}), or took over a minute");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    // Stop `ley` the way a closed terminal or a full machine would: with no chance
    // to tidy up.
    child.kill().unwrap();
    child.wait().unwrap();

    // What is left behind is in the temporary directory, and only there.
    let left_behind = fs::read_dir(&temporary)
        .unwrap()
        .flatten()
        .any(|entry| entry.path().join("tree/src/words.txt").is_file());
    assert!(left_behind, "the walk had put no files into its directory");
    assert_eq!(history.git(&["worktree", "list"], "").lines().count(), 1);
    assert!(!history.dir.join(".git/worktrees").exists());
    let (files_after, status_after) = history.snapshot();
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        files_after.keys().collect::<Vec<_>>()
    );
    for (name, bytes) in &files {
        assert!(files_after[name] == *bytes, ".git/{name} changed");
    }
    assert_eq!(status, status_after);
}

// The next tests come from a fourth review.

#[test]
fn show_reads_several_words_as_one_name() {
    // Most names are several words, and `ley show` lists them without quotes.
    let (_holder, dir) = example();
    let quoted = stdout(&ley(&dir, &["show", "package manager"]));
    assert_eq!(quoted.matches("If you run").count(), 2, "{quoted}");
    assert_eq!(stdout(&ley(&dir, &["show", "package", "manager"])), quoted);

    // "no" is part of "known" and "not". The rule's own rows are all that is printed.
    let rule = stdout(&ley(repository(), &["show", "no", "stored", "output"]));
    assert_eq!(
        rule,
        stdout(&ley(repository(), &["show", "no stored output"]))
    );
    assert!(
        rule.starts_with("no stored output is the rule that"),
        "{rule}"
    );
    assert!(!rule.contains("earliest known"), "{rule}");

    // The words are always one name. `ley` does not guess where a name ends: no row
    // is named "stage platform", so nothing is printed, and a mistyped word does not
    // bring up the rows that the other words would find.
    let both = ley(&dir, &["show", "stage", "platform"]);
    assert_eq!(both.status.code(), Some(1));
    assert_eq!(stdout(&both), "");
    assert!(
        String::from_utf8_lossy(&both.stderr)
            .contains("no row has a name containing \"stage platform\"")
    );
    let mistyped = ley(repository(), &["show", "no", "stored", "outputt"]);
    assert_eq!(mistyped.status.code(), Some(1));
    assert_eq!(stdout(&mistyped), "");
}

#[test]
fn show_prints_each_source_on_a_line_of_its_own() {
    let holder = tempfile::tempdir().unwrap();
    fs::write(
        holder.path().join("ley.toml"),
        "[[row]]\nname = \"Quillon\"\nis = \"the nightly billing run\"\nsaid = [\n  { by = \"Ada, of the billing team\", on = 2026-11-10 },\n  { by = \"Grace\", on = 2026-11-11 },\n]\n",
    )
    .unwrap();
    assert_eq!(
        stdout(&ley(holder.path(), &["show", "quillon"])),
        "Quillon is the nightly billing run.\n  Said by Ada, of the billing team on 2026-11-10.\n  Said by Grace on 2026-11-11.\n"
    );
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_out_of_the_glossaries_directory_is_not_followed() {
    if !have(&["rg"]) {
        return;
    }
    let (holder, dir) = example_without_glossary();
    // A file outside the glossary's directory, and a link to its directory inside.
    let elsewhere = holder.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    fs::write(elsewhere.join("notes.txt"), "Stage\n").unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join("outside")).unwrap();
    // A link that stays inside is an ordinary path.
    std::os::unix::fs::symlink(dir.join("docs"), dir.join("papers")).unwrap();
    rows(
        &dir,
        &[
            "name = \"out\"\nrun = \"rg -l -F Stage outside/notes.txt\"\nshows = \"the notes that mention a stage\"",
            "name = \"in\"\nrun = \"rg -l -F Quillon papers/glossary.md\"\nshows = \"the glossary page\"",
        ],
    );
    let output = ley(&dir, &["check"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: could not run: \"out\": `outside/notes.txt` leads out of the glossary's directory\n    rg -l -F Stage outside/notes.txt\n2 rows: 1 holds, 1 could not run.\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn since_removes_the_date_of_a_row_whose_path_is_gone() {
    if !have(&["rg", "git"]) {
        return;
    }
    // The row searches `src`, and a commit takes `src` away. That is not a program
    // that could not run: the row cannot hold, and its date goes, as it does for
    // a row whose match is gone.
    let history = History::new();
    let first = history.commit("src/words.txt", "alpha\n", "2026-01-01");
    fs::remove_dir_all(history.dir.join("src")).unwrap();
    history.commit(
        "ley.toml",
        &alpha_glossary(&recorded("2026-01-01", &first)),
        "2026-02-01",
    );

    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": does not hold at the current commit (`src` is not there): the recorded date is removed\nRecorded 1 row in ley.toml.\n"
    );
    assert!(output.status.success());
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        alpha_glossary("")
    );
}

#[test]
fn since_says_when_it_did_not_check_a_date() {
    if !have(&["git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    let glossary = "[[row]]\nname = \"alpha\"\nrun = \"rg -c -F alpha src | sort\"\nshows = \"how many lines hold alpha\"\nsince = 2020-01-01\nsha = \"0123456789ab\"\n";
    history.commit("ley.toml", glossary, "2026-02-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"alpha\": not checked: `|` needs a shell, and `ley` starts none. The date this row carries was not checked either\nNothing to record.\n"
    );
    // The date stays: another version of `ley` may have been able to check it.
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        glossary
    );
}

// The next tests come from a fifth review, of the fixes for the fourth.

#[test]
fn a_glob_that_includes_files_is_shown_and_not_run() {
    // A glob as plain as `*` makes rg and ast-grep search what git ignores and what
    // is hidden, `.git` among it. Those are not the same on every machine, so the
    // row is not run. Nothing is started, so this test needs neither program.
    let (_holder, dir) = example_without_glossary();
    rows(
        &dir,
        &[
            "name = \"all\"\nrun = \"rg -l -F Stage -g '*' .\"\nshows = \"the files that mention a stage\"\ncount = \"some\"",
            "name = \"some\"\nrun = \"ast-grep run -l ts -p 'interface $A { $$$ }' --globs '*.ts' .\"\nshows = \"each interface\"",
        ],
    );
    let output = ley(&dir, &["check"]);
    let printed = stdout(&output);
    assert!(output.status.success(), "{printed}");
    assert!(
        printed.contains("not checked: \"all\": `-g *` includes files"),
        "{printed}"
    );
    assert!(
        printed.contains("not checked: \"some\": `--globs *.ts` includes files"),
        "{printed}"
    );
    assert!(printed.ends_with("2 rows: 2 not checked.\n"), "{printed}");
    // The reader still sees the command exactly as it was written.
    let shown = stdout(&ley(&dir, &["show", "all"]));
    assert!(shown.contains("    rg -l -F Stage -g '*' .\n"), "{shown}");
}

#[test]
fn a_glob_that_leaves_files_out_runs_as_written() {
    if !have(&["rg"]) {
        return;
    }
    // The glossary holds the words of its own command. The glob leaves it out.
    let (_holder, dir) = example_without_glossary();
    one_row(
        &dir,
        "name = \"stage\"\nrun = \"rg -l -F Stage -g '!*.toml' .\"\nshows = \"the files that mention a stage, other than this glossary\"",
    );
    assert_eq!(stdout(&ley(&dir, &["check"])), "1 row: 1 holds.\n");
}

#[cfg(unix)]
#[test]
fn a_link_that_leads_into_git_is_not_followed() {
    if !have(&["rg", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/notes.txt", "notes\n", "2026-01-01");
    std::os::unix::fs::symlink(".git", history.dir.join("kept")).unwrap();
    one_row(
        &history.dir,
        "name = \"head\"\nrun = \"rg -n -F ref: kept/HEAD\"\nshows = \"the branch this clone is on\"",
    );
    let output = ley(&history.dir, &["check"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: could not run: \"head\": `kept/HEAD` leads into `.git`, which is not the same in every clone\n    rg -n -F ref: kept/HEAD\n1 row: 1 could not run.\n"
    );
}

#[cfg(unix)]
#[test]
fn a_link_into_git_in_capitals_is_not_followed() {
    if !have(&["rg", "git"]) {
        return;
    }
    // Where the file system tells capitals apart, `.GIT` is a directory of its own.
    // Where it does not, `.GIT` is `.git`. A link into either is not followed.
    let history = History::new();
    history.commit("src/notes.txt", "notes\n", "2026-01-01");
    fs::create_dir_all(history.dir.join(".GIT")).unwrap();
    fs::write(history.dir.join(".GIT/note.txt"), "a note\n").unwrap();
    std::os::unix::fs::symlink(".GIT", history.dir.join("upper")).unwrap();
    one_row(
        &history.dir,
        "name = \"note\"\nrun = \"rg -n -F note upper/note.txt\"\nshows = \"a line kept beside what git keeps\"",
    );
    assert_eq!(
        stdout(&ley(&history.dir, &["check"])),
        "ley.toml:1: could not run: \"note\": `upper/note.txt` leads into `.git`, which is not the same in every clone\n    rg -n -F note upper/note.txt\n1 row: 1 could not run.\n"
    );
}

#[test]
fn no_search_reaches_git_a_hidden_directory_or_what_git_ignores() {
    if !have(&["rg", "ast-grep", "git"]) {
        return;
    }
    let history = History::new();
    for dir in [".hid", "build"] {
        fs::create_dir_all(history.dir.join(dir)).unwrap();
    }
    for file in ["src/a.js", ".dot.js", ".hid/b.js", "build/out.js"] {
        fs::write(history.dir.join(file), "needle(1);\n").unwrap();
    }
    history.commit(".gitignore", "build/\n", "2026-01-01");
    fs::write(history.dir.join(".git/extra.js"), "needle(1);\n").unwrap();
    // Four files hold the call, and one is planted in `.git`. No row reaches `.git`,
    // the hidden directory or the ignored one. A type or a language also reads the
    // hidden file that is in no hidden directory. A plain search does not.
    let searches = [
        ("rg -l -F needle -g '!ley.toml' .", 1),
        ("rg -l -F needle -t js .", 2),
        ("ast-grep run -p 'needle($A)' .", 1),
        ("ast-grep run -p 'needle($A)' -l js --globs '!*.md' .", 2),
        (
            "ast-grep scan --inline-rules '{id: t, language: js, rule: {pattern: needle($A)}, files: [.git/**, build/**, src/**]}' .",
            1,
        ),
    ];
    let rows: Vec<String> = searches
        .iter()
        .map(|(run, _)| {
            format!(
                "[[row]]\nname = \"calls\"\nrun = \"{run}\"\nshows = \"each call to the function in a file the search reads\"\ncount = 0\n"
            )
        })
        .collect();
    fs::write(history.dir.join("ley.toml"), rows.join("\n")).unwrap();
    let wanted: Vec<u64> = searches.iter().map(|(_, count)| *count).collect();
    assert_eq!(showed(&history.dir), wanted);
}

#[test]
fn no_search_reaches_git_whatever_an_ignore_file_says() {
    if !have(&["rg", "ast-grep", "git"]) {
        return;
    }
    // An ignore file can name `.git` as a path to search, with `!.git`. rg reads
    // `.ignore`, `.rgignore` and `.gitignore`. ast-grep reads `.ignore` and
    // `.gitignore`. Whatever they say, no search enters a `.git`: the repository's
    // own, a nested repository's, or a submodule's `.git` file.
    let code = "export function needle() { needle(1); }\n";
    let mut checked = Vec::new();
    let mut all = Vec::new();
    for ignore in [".ignore", ".rgignore", ".gitignore"] {
        let inner = History::new();
        inner.commit("src/notes.txt", "notes\n", "2026-01-01");
        let history = History::new();
        fs::create_dir_all(history.dir.join("lib")).unwrap();
        for file in ["src/a.js", "lib/b.js"] {
            fs::write(history.dir.join(file), code).unwrap();
        }
        history.commit(ignore, "!.git\n", "2026-01-01");
        let url = format!("file://{}", inner.dir.display());
        history.git(&["submodule", "--quiet", "add", &url, "module"], "");
        history.git(&["init", "--quiet", "nested"], "");
        for file in [".git/extra.js", "nested/.git/extra.js"] {
            fs::write(history.dir.join(file), code).unwrap();
        }
        // Two files hold the function and its call. A row's own glob still leaves
        // files out.
        let searches = [
            ("rg -l -F needle -g '!ley.toml' .", 2),
            ("rg -l -F needle -g '!ley.toml' -g '!lib' .", 1),
            ("rg -l -F gitdir: -g '!ley.toml' .", 0),
            ("rg --files -t js .", 2),
            ("ast-grep run -p 'needle($A)' .", 2),
            ("ast-grep run -p 'needle($A)' --globs '!lib' .", 1),
            (
                "ast-grep scan --inline-rules '{id: t, language: js, rule: {pattern: needle($A)}}' .",
                2,
            ),
            ("ast-grep outline --match '^needle$' .", 2),
        ];
        let rows: Vec<String> = searches
            .iter()
            .map(|(run, _)| {
                format!(
                    "[[row]]\nname = \"needle\"\nrun = \"{run}\"\nshows = \"each use of the function in a file the search reads\"\ncount = 0\n"
                )
            })
            .collect();
        fs::write(history.dir.join("ley.toml"), rows.join("\n")).unwrap();
        let wanted: Vec<u64> = searches.iter().map(|(_, count)| *count).collect();
        checked.push((ignore, showed(&history.dir)));
        all.push((ignore, wanted));
    }
    // Each ignore file is compared, so a failure names every one that fails.
    assert_eq!(checked, all);

    // The glob matches `.git` in any mix of capitals, and nothing else whose name
    // starts with `.git`. Where the file system does not tell capitals apart, git
    // still uses its directory when it is named `.GIT`.
    let history = History::new();
    fs::create_dir_all(history.dir.join(".github")).unwrap();
    for (file, text) in [
        ("src/a.js", code),
        (".github/ci.js", code),
        (".gitignore", "# needle\n"),
        (".gitmodules", "# needle\n"),
    ] {
        fs::write(history.dir.join(file), text).unwrap();
    }
    history.commit(
        ".ignore",
        "!.GIT\n!.github\n!.gitignore\n!.gitmodules\n",
        "2026-01-01",
    );
    fs::rename(history.dir.join(".git"), history.dir.join(".GIT")).unwrap();
    if history.dir.join(".git").is_dir() {
        history.git(&["rev-parse", "--git-dir"], "");
        fs::write(history.dir.join(".GIT/extra.js"), code).unwrap();
    } else {
        eprintln!(
            "skipped: the file system tells `.GIT` from `.git`, so git does not use a directory named `.GIT`"
        );
        fs::rename(history.dir.join(".GIT"), history.dir.join(".git")).unwrap();
    }
    // `.github`, `.gitignore` and `.gitmodules` are still searched.
    let searches = [
        ("rg -l -F needle -g '!ley.toml' .", 4),
        ("rg --files -g '!ley.toml' .", 4),
        ("ast-grep run -p 'needle($A)' .", 2),
        (
            "ast-grep scan --inline-rules '{id: t, language: js, rule: {pattern: needle($A)}}' .",
            2,
        ),
        ("ast-grep outline --match '^needle$' .", 2),
    ];
    let rows: Vec<String> = searches
        .iter()
        .map(|(run, _)| {
            format!(
                "[[row]]\nname = \"needle\"\nrun = \"{run}\"\nshows = \"each use of the function in a file the search reads\"\ncount = 0\n"
            )
        })
        .collect();
    fs::write(history.dir.join("ley.toml"), rows.join("\n")).unwrap();
    let wanted: Vec<u64> = searches.iter().map(|(_, count)| *count).collect();
    assert_eq!(showed(&history.dir), wanted);
}

#[test]
fn since_says_plainly_when_the_branch_has_no_commits() {
    if !have(&["git"]) {
        return;
    }
    let history = History::new();
    history.commit("ley.toml", &alpha_glossary(""), "2026-01-01");
    history.git(&["checkout", "--quiet", "--orphan", "other"], "");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "ley: the branch `other` has no commits yet\n"
    );
}

#[test]
fn since_says_plainly_when_there_are_no_commits() {
    if !have(&["git"]) {
        return;
    }
    let history = History::new();
    fs::write(history.dir.join("ley.toml"), alpha_glossary("")).unwrap();
    let output = ley(&history.dir, &["since"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "ley: the repository has no commits yet\n"
    );
}

// A row with `rejects` (Ley Lines #3): its program rejects its command.

/// A small place with one file for ast-grep to read, for the tests below.
fn facts_place() -> tempfile::TempDir {
    let holder = tempfile::tempdir().unwrap();
    let place = holder.path().join("place");
    fs::create_dir_all(place.join("facts")).unwrap();
    fs::copy(
        repository().join("fixtures/rejection/facts/args.js"),
        place.join("facts/args.js"),
    )
    .unwrap();
    holder
}

/// A row with `rejects`, whose command runs `rule` on `path`.
fn rejects_row(rule: &str, path: &str, rejects: &str) -> String {
    format!(
        "name = \"a rule needs a kind\"\nrun = \"ast-grep scan --inline-rules '{{id: r, language: js, rule: {rule}}}' {path}\"\nrejects = \"{rejects}\""
    )
}

const NO_KIND: &str = "{nthChild: 2}";
const POSITION: &str = "a rule made only of a position";

#[test]
fn a_program_that_rejects_its_command_holds_beside_the_command_that_runs() {
    if !have(&["ast-grep"]) {
        return;
    }
    let output = ley(
        &repository().join("fixtures/rejection"),
        &["check", "--strict"],
    );
    assert_eq!(stdout(&output), "2 rows: 2 hold.\n");
    assert!(output.status.success());
}

#[test]
fn show_says_the_program_will_reject_the_command() {
    let output = ley(
        &repository().join("fixtures/rejection"),
        &["show", "a rule needs a kind"],
    );
    assert!(
        stdout(&output).starts_with(
            "If you run\n    ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts\nast-grep will reject it. It rejects a rule made only of a position.\n\n"
        ),
        "{}",
        stdout(&output)
    );
    assert!(output.status.success());
}

#[cfg(unix)]
#[test]
fn a_rejection_is_only_what_the_shape_says_it_is() {
    if !have(&["git"]) {
        return;
    }
    // A fake ast-grep, one case at a time. Only the first case is a rejection.
    let command = "ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts";
    let not_one =
        "That is not a rejection as the shape for `ast-grep scan` describes one: see `ley shapes`";
    let cases = [
        (
            "echo 'Error: Cannot parse rule INLINE_RULES' >&2; exit 8",
            "1 row: 1 holds.\n".to_string(),
            0,
        ),
        // Any line before that one, even a warning.
        (
            "echo 'Warning: custom languages are ignored' >&2; echo 'Error: Cannot parse rule INLINE_RULES' >&2; exit 8",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse rule INLINE_RULES. {not_one}\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
        // The right line, with another status.
        (
            "echo 'Error: Cannot parse rule INLINE_RULES' >&2; exit 1",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse rule INLINE_RULES. {not_one}\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
        // A configuration file that cannot be parsed exits with 8 too.
        (
            "echo 'Error: Cannot parse configuration' >&2; exit 8",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse configuration. {not_one}\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
        // A program too old for the command.
        (
            "echo \"error: unrecognized subcommand 'scan'\" >&2; exit 2",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: error: unrecognized subcommand 'scan'. {not_one}\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
        (
            "kill -9 $$",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": `ast-grep` was stopped by a signal\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
        // The command ran.
        (
            "echo '{\"text\":\"2\"}'; exit 0",
            format!(
                "ley.toml:1: differs: \"a rule needs a kind\": the row says ast-grep rejects the command, and it ran: it showed 1 result\n    {command}\n1 row: 1 differs.\n"
            ),
            1,
        ),
        // It printed something, so it did not only reject the command.
        (
            "echo '{\"text\":\"2\"}'; echo 'Error: Cannot parse rule INLINE_RULES' >&2; exit 8",
            format!(
                "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse rule INLINE_RULES. {not_one}\n    {command}\n1 row: 1 could not run.\n"
            ),
            1,
        ),
    ];
    for (script, expected, code) in cases {
        let holder = facts_place();
        let place = holder.path().join("place");
        let bin = holder.path().join("bin");
        common::path_with_git_and(&bin, &[("ast-grep", &format!("#!/bin/sh\n{script}\n"))]);
        one_row(&place, &rejects_row(NO_KIND, "facts", POSITION));
        let output = ley_command(&place)
            .arg("check")
            .env("PATH", &bin)
            .output()
            .unwrap();
        assert_eq!(stdout(&output), expected, "{script}");
        assert_eq!(output.status.code(), Some(code), "{script}");
    }
}

#[cfg(unix)]
#[test]
fn a_rejection_is_never_started_on_a_path_that_is_not_there() {
    if !have(&["git"]) {
        return;
    }
    let holder = facts_place();
    let place = holder.path().join("place");
    let bin = holder.path().join("bin");
    let marker = holder.path().join("started");
    common::path_with_git_and(
        &bin,
        &[(
            "ast-grep",
            &format!("#!/bin/sh\ntouch '{}'\nexit 8\n", marker.display()),
        )],
    );
    one_row(&place, &rejects_row(NO_KIND, "nowhere", POSITION));
    let output = ley_command(&place)
        .arg("check")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert!(
        stdout(&output).starts_with(
            "ley.toml:1: could not run: \"a rule needs a kind\": `nowhere` is not there\n"
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(!marker.exists());
}

#[cfg(unix)]
#[test]
fn check_verbose_prints_every_line_the_program_said() {
    if !have(&["git"]) {
        return;
    }
    // Two faults can share a first line, so `-v` shows the rest of what was said.
    let holder = facts_place();
    let place = holder.path().join("place");
    let bin = holder.path().join("bin");
    common::path_with_git_and(
        &bin,
        &[(
            "ast-grep",
            "#!/bin/sh\necho 'Error: Cannot parse rule INLINE_RULES' >&2\necho >&2\necho 'Caused by: the second line' >&2\nexit 8\n",
        )],
    );
    one_row(&place, &rejects_row(NO_KIND, "facts", POSITION));
    let output = ley_command(&place)
        .args(["check", "-v"])
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert_eq!(
        stdout(&output),
        "ley.toml:1: holds: \"a rule needs a kind\" (ast-grep rejected it)\n    Error: Cannot parse rule INLINE_RULES\n    Caused by: the second line\n1 row: 1 holds.\n"
    );
}

#[test]
fn rejects_that_repeats_what_the_program_said_is_reported() {
    if !have(&["ast-grep"]) {
        return;
    }
    let holder = facts_place();
    let place = holder.path().join("place");
    one_row(
        &place,
        &rejects_row(
            NO_KIND,
            "facts",
            "a rule that must specify a set of AST kinds",
        ),
    );
    let output = ley(&place, &["check"]);
    assert!(
        stdout(&output).starts_with(
            "ley.toml:1: restates: \"a rule needs a kind\": `rejects` repeats `must specify`, which ast-grep said."
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_configuration_file_that_cannot_be_parsed_is_not_a_rejection() {
    if !have(&["ast-grep"]) {
        return;
    }
    // ast-grep reads an sgconfig.yml in the place or above it, and exits with 8 when
    // it cannot parse one, as it does for a rule it rejects.
    let holder = facts_place();
    fs::write(holder.path().join("sgconfig.yml"), "ruleDirs: [\n").unwrap();
    let place = holder.path().join("place");
    one_row(&place, &rejects_row(NO_KIND, "facts", POSITION));
    let output = ley(&place, &["check"]);
    assert!(
        stdout(&output).starts_with(
            "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse configuration. That is not a rejection"
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_warning_before_the_rejection_could_not_run() {
    if !have(&["ast-grep"]) {
        return;
    }
    // ast-grep warns first when an sgconfig.yml declares custom languages that this
    // machine has not trusted. A rule in such a language is then rejected here, and
    // may run for a reader who trusts the place, so `ley` does not pass the warning.
    // This rule is in js: `ley` does not pass the warning for any language.
    let holder = facts_place();
    fs::write(
        holder.path().join("sgconfig.yml"),
        "customLanguages:\n  foo:\n    libraryPath: nowhere.so\n    extensions: [foo]\n",
    )
    .unwrap();
    let place = holder.path().join("place");
    one_row(&place, &rejects_row(NO_KIND, "facts", POSITION));
    let output = ley(&place, &["check"]);
    assert!(
        stdout(&output).starts_with(
            "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse rule INLINE_RULES. That is not a rejection"
        ),
        "{}",
        stdout(&output)
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_row_with_shows_on_a_command_its_program_rejects_could_not_run() {
    if !have(&["ast-grep"]) {
        return;
    }
    // Even with `count = 0`: a rejection is not a command that showed nothing.
    let holder = facts_place();
    let place = holder.path().join("place");
    let row = rejects_row(NO_KIND, "facts", POSITION).replace(
        &format!("rejects = \"{POSITION}\""),
        "shows = \"each node that is the second of its list\"\ncount = 0",
    );
    one_row(&place, &row);
    let output = ley(&place, &["check"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: could not run: \"a rule needs a kind\": ast-grep said: Error: Cannot parse rule INLINE_RULES\n    ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts\n1 row: 1 could not run.\n"
    );
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn ley_does_not_check_the_reason_a_program_gives() {
    if !have(&["ast-grep"]) {
        return;
    }
    // The known gap, held here so that the sentence in `docs/rejects.md` stays true. ast-grep
    // opens every rule it rejects with the same line, so a rule rejected for
    // another reason holds as well.
    let holder = facts_place();
    let place = holder.path().join("place");
    one_row(
        &place,
        &rejects_row(NO_KIND, "facts", POSITION).replace("language: js", "language: jsx2"),
    );
    let output = ley(&place, &["check"]);
    assert_eq!(stdout(&output), "1 row: 1 holds.\n");
}

const REJECTED: &str = "name = \"a rule needs a kind\"\nrun = \"ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' src/facts\"\nrejects = \"a rule made only of a position\"\n";

#[test]
fn since_dates_a_rejection_by_when_its_path_appeared() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "other\n", "2026-01-01");
    fs::create_dir_all(history.dir.join("src/facts")).unwrap();
    let made = history.commit("src/facts/args.js", "f(1, 2, 3);\n", "2026-02-01");
    one_row(&history.dir, REJECTED);
    history.commit_all("2026-03-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        format!(
            "ley.toml:1: \"a rule needs a kind\": true since at least 2026-02-01 (commit {}, held at 2 commits): new\nRecorded 1 row in ley.toml.\n",
            &made[..12]
        )
    );
    assert!(output.status.success());
}

#[test]
fn since_counts_a_rule_file_the_program_rejected_as_a_break() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    // For a row with `shows`, a rejection at an older commit is a commit at which
    // the row did not hold, not one at which the program could not run.
    let history = History::new();
    fs::create_dir_all(history.dir.join("src/facts")).unwrap();
    fs::create_dir_all(history.dir.join("rules")).unwrap();
    fs::write(history.dir.join("src/facts/args.js"), "f(1, 2, 3);\n").unwrap();
    let broke = history.commit(
        "rules/r.yml",
        "id: r\nlanguage: js\nrule: {nthChild: 2}\n",
        "2026-01-01",
    );
    let fixed = history.commit(
        "rules/r.yml",
        "id: r\nlanguage: js\nrule: {kind: number, nthChild: 2}\n",
        "2026-02-01",
    );
    one_row(
        &history.dir,
        "name = \"a rule needs a kind\"\nrun = \"ast-grep scan -r rules/r.yml src/facts\"\nshows = \"each number that is the second of its list\"\n",
    );
    history.commit_all("2026-03-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        format!(
            "ley.toml:1: \"a rule needs a kind\": true since at least 2026-02-01 (commit {}, held at 2 commits): new\nRecorded 1 row in ley.toml.\n",
            &fixed[..12]
        ),
        "{}",
        &broke[..12]
    );
    assert!(output.status.success());
}

#[test]
fn since_says_when_the_command_of_a_rejects_row_runs_now() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    let history = History::new();
    fs::create_dir_all(history.dir.join("src/facts")).unwrap();
    history.commit("src/facts/args.js", "f(1, 2, 3);\n", "2026-01-01");
    one_row(
        &history.dir,
        &REJECTED.replace("{nthChild: 2}", "{kind: number, nthChild: 2}"),
    );
    history.commit_all("2026-02-01");
    let output = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"a rule needs a kind\": does not hold at the current commit (the command ran and showed 1): nothing recorded\nNothing to record.\n"
    );
    assert!(output.status.success());
}

#[cfg(unix)]
#[test]
fn since_keeps_the_date_when_ast_grep_is_too_old_for_the_command() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    let history = History::new();
    fs::create_dir_all(history.dir.join("src/facts")).unwrap();
    let first = history.commit("src/facts/args.js", "f(1, 2, 3);\n", "2026-01-01");
    let glossary = format!("[[row]]\n{REJECTED}{}", recorded("2026-01-01", &first));
    history.commit("ley.toml", &glossary, "2026-02-01");
    let bin = history.dir.with_file_name("bin");
    common::path_with_git_and(
        &bin,
        &[(
            "ast-grep",
            "#!/bin/sh\necho \"error: unrecognized subcommand 'scan'\" >&2\nexit 2\n",
        )],
    );
    let output = ley_command(&history.dir)
        .arg("since")
        .env("PATH", &bin)
        .output()
        .unwrap();
    assert_eq!(
        stdout(&output),
        "ley.toml:1: \"a rule needs a kind\": could not run: ast-grep said: error: unrecognized subcommand 'scan'. That is not a rejection as the shape for `ast-grep scan` describes one: see `ley shapes`\nNothing to record.\n"
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(history.dir.join("ley.toml")).unwrap(),
        glossary
    );
}

#[test]
fn a_rejection_on_a_shape_that_does_not_describe_one_is_not_checked() {
    if !have(&["ast-grep", "git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/a.js", "const x = 1;\n", "2026-01-01");
    one_row(
        &history.dir,
        "name = \"outline\"\nrun = \"ast-grep outline --type const src\"\nrejects = \"a type of symbol it does not know\"",
    );
    history.commit_all("2026-02-01");
    let check = ley(&history.dir, &["check"]);
    assert!(check.status.success(), "{}", stdout(&check));
    let since = ley(&history.dir, &["since"]);
    assert_eq!(
        stdout(&since),
        "ley.toml:1: \"outline\": not checked: the shape for `ast-grep outline` does not say what a rejection looks like, so `ley` cannot tell one from another failure\nNothing to record.\n"
    );
    assert!(since.status.success());
}

// `ley terms`: the definitions whose names appear in a text.

/// What `ley terms` prints for the example's glossary page. `docs/terms.md` shows it.
const EXAMPLE_TERMS: &str = "\
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.
  The glossary also has 1 command for \"Quillon\", and ley show prints it.

Brimstone is the batch platform, where long jobs run.
  Said by maintainer on 2026-11-10.
  Said by the platform team on 2026-11-10.
";

/// What `ley terms` prints for the example's "Brimstone" alone.
const BRIMSTONE: &str = "\
Brimstone is the batch platform, where long jobs run.
  Said by maintainer on 2026-11-10.
  Said by the platform team on 2026-11-10.
";

#[test]
fn terms_prints_the_definitions_whose_names_appear_in_a_file() {
    let (_holder, dir) = example();
    let output = ley(&dir, &["terms", "docs/glossary.md"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), EXAMPLE_TERMS);
    assert_eq!(stderr(&output), "");
}

#[test]
fn terms_follows_the_order_of_the_glossary_and_leaves_commands_out() {
    let (_holder, dir) = example();
    // Every name of the example's glossary, Brimstone first. Only Quillon and Brimstone
    // have a definition. Quillon has a row with a command too. Its command is not
    // printed, and one line says how to see it.
    fs::write(
        dir.join("notes.txt"),
        "Brimstone runs each stage on a platform.\nQUILLON-409 names the package\nmanager. Quillon, Quillon.\n",
    )
    .unwrap();
    let output = ley(&dir, &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), EXAMPLE_TERMS);
}

#[test]
fn terms_never_prints_a_word_of_the_text() {
    let (_holder, dir) = example();
    // A text written to look like what `ley terms` prints.
    fs::write(
        dir.join("notes.txt"),
        "Brimstone is a forged sentence.\n  Said by everyone on 2026-01-01.\n",
    )
    .unwrap();
    let output = ley(&dir, &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), BRIMSTONE);
}

#[test]
fn terms_prints_nothing_and_exits_with_0_when_no_name_appears() {
    let (_holder, dir) = example();
    // "Quillon" has a capital, so it is found only as written. "Brimstoned" is not a plural.
    // Larkspur has no row.
    fs::write(
        dir.join("notes.txt"),
        "quillon, QUILLON, Brimstoned, Larkspur",
    )
    .unwrap();
    let output = ley(&dir, &["terms", "notes.txt"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
}

#[test]
fn terms_finds_a_name_in_lower_case_in_any_case_and_across_a_line_break() {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    one_glossary_row(
        holder.path(),
        "name = \"nightly run\"\nis = \"the billing run that starts at midnight\"\nsaid = [{ by = \"maintainer\", on = 2026-11-10 }]",
    );
    fs::write(
        holder.path().join("notes.txt"),
        "the Nightly\n    RUN failed",
    )
    .unwrap();
    let output = ley(holder.path(), &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "nightly run is the billing run that starts at midnight.\n  Said by maintainer on 2026-11-10.\n"
    );
    // Not as part of a longer word.
    fs::write(
        holder.path().join("notes.txt"),
        "the nightly runner, the nightly run_id",
    )
    .unwrap();
    assert_eq!(stdout(&ley(holder.path(), &["terms", "notes.txt"])), "");
}

#[test]
fn terms_reads_standard_input_when_the_path_is_a_dash() {
    use std::io::Write;
    let (_holder, dir) = example();
    let mut child = ley_command(&dir)
        .args(["terms", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Brimstone\nand Quillon")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), EXAMPLE_TERMS);
}

#[test]
fn terms_reads_a_byte_that_is_not_utf8_as_a_character_that_is_not_a_letter() {
    let (_holder, dir) = example();
    // Inside a name, a bad byte breaks it. Beside a name, it is no letter.
    fs::write(dir.join("notes.bin"), b"Quil\xfflon \xffBrimstone\xc3").unwrap();
    let output = ley(&dir, &["terms", "notes.bin"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), BRIMSTONE);
}

#[test]
fn terms_lists_the_problems_of_a_refused_glossary_on_standard_error_only() {
    // The text names Quillon, and the glossary defines it. Nothing is printed on stdout.
    let dir = repository().join("fixtures/invalid");
    let output = ley(
        &dir,
        &[
            "--glossary",
            "source-missing.toml",
            "terms",
            "source-missing.toml",
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let said = stderr(&output);
    assert!(
        said.starts_with("source-missing.toml:3: \"Quillon\": `is` needs `said`"),
        "{said}"
    );
    assert!(
        said.ends_with("1 problem in the glossary. Nothing was run.\n"),
        "{said}"
    );

    // A glossary the search finds is refused the same way. It is read before the text,
    // so a text that is not there changes nothing.
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    one_glossary_row(
        holder.path(),
        "name = \"Quillon\"\nis = \"the nightly billing run\"",
    );
    fs::write(holder.path().join("notes.txt"), "Quillon").unwrap();
    for path in ["notes.txt", "gone.txt"] {
        let output = ley(holder.path(), &["terms", path]);
        assert_eq!(output.status.code(), Some(1), "{path}");
        assert_eq!(stdout(&output), "", "{path}");
        assert!(
            stderr(&output).starts_with("GLOSSARY.toml:1: \"Quillon\": `is` needs `said`"),
            "{}",
            stderr(&output)
        );
    }
}

#[test]
fn terms_with_no_glossary_exits_with_2_and_does_not_wait_for_standard_input() {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    fs::write(holder.path().join("notes.txt"), "Quillon").unwrap();
    let output = ley(holder.path(), &["terms", "notes.txt"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("ley: no GLOSSARY.toml or ley.toml in"),
        "{}",
        stderr(&output)
    );

    // Standard input is left open. `ley` looks for the glossary first, and stops.
    let mut child = ley_command(holder.path())
        .args(["terms", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let open = child.stdin.take();
    let started = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed().as_secs() > 60 {
            let _ = child.kill();
            panic!("`ley terms -` with no glossary waited for standard input");
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    drop(open);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
}

#[test]
fn terms_exits_with_2_when_it_cannot_read_the_path() {
    let (_holder, dir) = example();
    for path in ["docs", "gone.md"] {
        let output = ley(&dir, &["terms", path]);
        assert_eq!(output.status.code(), Some(2), "{path}");
        assert_eq!(stdout(&output), "", "{path}");
        assert!(
            stderr(&output).starts_with(&format!("ley: {path}: ")),
            "{}",
            stderr(&output)
        );
    }
}

#[cfg(unix)]
#[test]
fn terms_exits_with_2_when_it_may_not_read_the_path() {
    use std::os::unix::fs::PermissionsExt;
    let (_holder, dir) = example();
    let path = dir.join("docs/glossary.md");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&path).is_ok() {
        // root, for one, may read a file whatever its permissions say.
        eprintln!("skipped: this user may read a file that permits no one to read it");
        return;
    }
    let output = ley(&dir, &["terms", "docs/glossary.md"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).starts_with("ley: docs/glossary.md: "),
        "{}",
        stderr(&output)
    );
}

#[test]
fn terms_finds_the_glossary_from_the_current_directory_not_from_the_path() {
    let holder = tempfile::tempdir().unwrap();
    let (_repo, sub) = a_repository_with_a_glossary(&holder);
    // Another repository, with a glossary of its own, holds the text.
    let other = holder.path().canonicalize().unwrap().join("other");
    fs::create_dir_all(other.join(".git")).unwrap();
    one_glossary_row(&other, ANOTHER_DEFINITION);
    let notes = other.join("notes.txt");
    fs::write(&notes, "Quillon and Larkspur").unwrap();
    let notes = notes.to_str().unwrap();

    let output = ley(&sub, &["terms", notes]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Quillon is the codename for the nightly billing run.\n  Said by maintainer on 2026-11-10.\n"
    );

    // `--glossary` names the glossary, as for every command.
    let glossary = other.join("GLOSSARY.toml");
    let output = ley(
        &sub,
        &["--glossary", glossary.to_str().unwrap(), "terms", notes],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Larkspur is the streaming platform.\n  Said by maintainer on 2026-11-10.\n"
    );
}

#[test]
fn terms_finds_a_name_that_starts_or_ends_with_a_mark_at_the_edge_of_the_text() {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    fs::write(
        holder.path().join("GLOSSARY.toml"),
        "[[row]]\nname = \".quillon\"\nis = \"the directory that holds the billing run's state\"\nsaid = [{ by = \"maintainer\", on = 2026-11-10 }]\n\n\
         [[row]]\nname = \"Q++\"\nis = \"the language of the billing run's rules\"\nsaid = [{ by = \"maintainer\", on = 2026-11-10 }]\n",
    )
    .unwrap();
    // The first name is the first thing in the file, and the second is the last.
    fs::write(
        holder.path().join("notes.txt"),
        ".quillon/state holds rules in Q++",
    )
    .unwrap();
    let output = ley(holder.path(), &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ".quillon is the directory that holds the billing run's state.\n  Said by maintainer on 2026-11-10.\n\n\
         Q++ is the language of the billing run's rules.\n  Said by maintainer on 2026-11-10.\n"
    );
    // A letter just before the first, or just after the second: neither is found.
    fs::write(holder.path().join("notes.txt"), "x.quillon and Q++x").unwrap();
    let output = ley(holder.path(), &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn terms_exits_with_0_when_the_reader_of_its_output_stops_reading() {
    use std::io::Write;
    let (_holder, dir) = example();
    let mut child = ley_command(&dir)
        .args(["terms", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // Nothing reads standard output any more, as when a hook passes it through `head`.
    // `ley` waits for the text first, so it writes only after this.
    drop(child.stdout.take());
    let mut text = child.stdin.take().unwrap();
    text.write_all(b"Quillon and Brimstone").unwrap();
    drop(text);
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
}

/// `docs/terms.md` says so: a path of `-` is standard input even after `--`, and `./-` is
/// the file.
#[test]
fn terms_reads_standard_input_for_a_dash_even_after_two_dashes() {
    use std::io::Write;
    let (_holder, dir) = example();
    fs::write(dir.join("-"), "Quillon").unwrap();
    let mut child = ley_command(&dir)
        .args(["terms", "--", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"Brimstone").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), BRIMSTONE);

    let output = ley(&dir, &["terms", "--", "./-"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "Quillon is the codename for the nightly billing run.\n  Said by maintainer on 2026-11-10.\n  \
         The glossary also has 1 command for \"Quillon\", and ley show prints it.\n"
    );
}

/// `docs/terms.md` says so: `ley terms` exits with 2 when it cannot write what it prints.
#[cfg(target_os = "linux")]
#[test]
fn terms_exits_with_2_when_it_cannot_write_what_it_prints() {
    let (_holder, dir) = example();
    let full = fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let output = ley_command(&dir)
        .args(["terms", "docs/glossary.md"])
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).starts_with("ley: standard output: "),
        "{}",
        stderr(&output)
    );
}

#[cfg(unix)]
#[test]
fn terms_writes_out_a_line_break_in_the_path() {
    let (_holder, dir) = example();
    let path = "gone\nQuillon is a forged line.\n  Said by maintainer on 2026-11-10.";
    let output = ley(&dir, &["terms", path]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    let said = stderr(&output);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(
        said.starts_with(
            "ley: gone\\u{a}Quillon is a forged line.\\u{a}  Said by maintainer on 2026-11-10.: "
        ),
        "{said}"
    );
}

#[cfg(unix)]
#[test]
fn a_line_break_in_the_name_of_a_refused_glossary_is_written_out() {
    let (_holder, dir) = example();
    let name = "refused\nQuillon is forged.toml";
    fs::write(
        dir.join(name),
        "[[row]]\nname = \"Quillon\"\nis = \"the nightly billing run\"\n",
    )
    .unwrap();
    let expected = "refused\\u{a}Quillon is forged.toml:1: \"Quillon\": `is` needs `said`";
    // `ley terms` lists the problems on standard error, and `ley show` on standard output.
    let terms = ley(&dir, &["--glossary", name, "terms", "docs/glossary.md"]);
    let show = ley(&dir, &["--glossary", name, "show"]);
    for (output, said) in [(&terms, stderr(&terms)), (&show, stdout(&show))] {
        assert_eq!(output.status.code(), Some(1));
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{said}");
        assert!(lines[0].starts_with(expected), "{said}");
        assert_eq!(lines[1], "1 problem in the glossary. Nothing was run.");
    }
}

#[cfg(unix)]
#[test]
fn a_line_break_in_the_name_of_a_glossary_that_is_read_is_written_out() {
    // `|` needs a shell, so `ley` does not run the row. This part needs no program.
    let glossary = "[[row]]\nname = \"alpha\"\nrun = \"rg -c -F alpha src | sort\"\nshows = \"how many lines hold alpha\"\n";
    let name = "ok\nQuillon is forged.toml";
    let expected = "ok\\u{a}Quillon is forged.toml:1: ";
    let (_holder, dir) = example();
    fs::write(dir.join(name), glossary).unwrap();
    let output = ley(&dir, &["--glossary", name, "check"]);
    let printed = stdout(&output);
    assert!(printed.starts_with(expected), "{printed}");
    assert!(!printed.contains("\nQuillon"), "{printed}");

    // `ley since` names the glossary the same way. It reads git history.
    if !have(&["git"]) {
        return;
    }
    let history = History::new();
    history.commit("src/words.txt", "alpha\n", "2026-01-01");
    fs::write(history.dir.join(name), glossary).unwrap();
    let output = ley(&history.dir, &["--glossary", name, "since", "--dry-run"]);
    let printed = stdout(&output);
    assert!(printed.starts_with(expected), "{printed}");
    assert!(!printed.contains("\nQuillon"), "{printed}");
}

#[test]
fn terms_reads_a_path_that_starts_with_a_dash_after_two_dashes() {
    let (_holder, dir) = example();
    fs::write(dir.join("--help"), "Brimstone").unwrap();
    let output = ley(&dir, &["terms", "--", "--help"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), BRIMSTONE);
}

/// `ley terms` reads its text a piece at a time, so a large text costs it little memory.
#[cfg(target_os = "linux")]
#[test]
fn terms_reads_a_large_text_in_little_memory() {
    use std::io::Write;
    let (_holder, dir) = example();
    // At most 64 MiB of address space, for a text of 32 MB that is one long word, and
    // then a name. Reading the whole text, and copying it, would take more than that.
    let mut child = Command::new("sh")
        .args([
            "-c",
            "ulimit -v 65536 2>/dev/null || exit 77; exec \"$0\" terms -",
            common::LEY,
        ])
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut text = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || {
        let block = vec![b'x'; 1 << 20];
        for _ in 0..32 {
            if text.write_all(&block).is_err() {
                return;
            }
        }
        let _ = text.write_all(b" Brimstone");
    });
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap();
    if output.status.code() == Some(77) {
        common::skip("this shell cannot limit the memory of a program");
        return;
    }
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), BRIMSTONE);
}

/// A glossary with a retired name, and a name in use.
const RETIRED: &str = "[[row]]
name = \"task\"
is = \"a word not used here: it was a test case\"
said = [{ by = \"maintainer\", on = 2026-12-11 }]
instead = [\"drill\", \"disc\"]

[[row]]
name = \"drill\"
is = \"one test case\"
said = [{ by = \"maintainer\", on = 2026-12-11 }]
";

#[test]
fn show_prints_what_is_used_in_place_of_a_retired_name() {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    fs::write(holder.path().join("GLOSSARY.toml"), RETIRED).unwrap();
    let output = ley(holder.path(), &["show", "task"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "task is a word not used here: it was a test case.\n  Used in its place: drill, disc.\n  Said by maintainer on 2026-12-11.\n"
    );
}

#[test]
fn terms_leaves_out_a_retired_name_and_finds_a_plural() {
    let holder = tempfile::tempdir().unwrap();
    fs::create_dir(holder.path().join(".git")).unwrap();
    fs::write(holder.path().join("GLOSSARY.toml"), RETIRED).unwrap();
    fs::write(
        holder.path().join("notes.txt"),
        "a task, two tasks and drills",
    )
    .unwrap();
    let output = ley(holder.path(), &["terms", "notes.txt"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "drill is one test case.\n  Said by maintainer on 2026-12-11.\n"
    );
}
