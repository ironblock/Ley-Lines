//! Run a command that fits a shape, and count what it shows.
//!
//! The program is started directly, with no shell, in the glossary's directory, with
//! nothing on standard input.
//!
//! A row is judged by what its command shows, never by its exit status alone. The
//! status does not say enough: given a path that does not exist, `ast-grep` shows
//! no result and exits with 0 or 1, as it does when it finds no match. A row that
//! says `count = 0` would then hold for a path nobody can search. So a failure is
//! read from what the program says on standard error. If a program words a count
//! of matches in a way `ley` does not know, the row is reported as "could not
//! run". It is never passed.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::shape::{Counts, Plan, Rejection};
use crate::text::shown;

/// How long one command may take.
pub const LIMIT: Duration = Duration::from_secs(60);

/// The most bytes `ley` reads of what a program prints on standard output, and again
/// on standard error: 16 MiB. `ley` keeps what it reads in memory, to count it and to
/// compare a row's words with it. A person checks a row's count by reading what its
/// command prints, and 16 MiB is more than 150,000 lines of 100 characters. A program
/// that prints more is stopped, and its row could not run.
pub const MOST_PRINTED: u64 = 16 << 20;

/// How long `ley` waits for a program's output to end, once the program has ended.
/// What is still in a pipe then takes far less time to read.
const GRACE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The command ran. It showed this many results.
    Count {
        results: u64,
        /// The first thing the program said on standard error, if anything.
        note: Option<String>,
        /// What the counting run printed.
        printed: String,
    },
    /// The command showed nothing that can be counted.
    Failed { why: String, fault: Fault },
    /// The program rejected the command, as its shape says a rejection looks.
    /// `said` is everything it said on standard error.
    Rejected { why: String, said: String },
}

/// What kind of thing kept a command from showing anything that can be counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// A path the command names is not in the place, or a link leads it out of
    /// the place or into `.git`. `ley` did not start the program.
    Path,
    /// The program ran to its end and said it failed.
    SaidSo,
    /// The program did not start, did not finish, or printed something `ley`
    /// cannot count. Or it printed more than `MOST_PRINTED` bytes, or its output
    /// stayed open after it ended. Nothing was learned about the place.
    DidNotRun,
}

/// Why a program gave nothing to count.
struct Failure {
    why: String,
    fault: Fault,
    /// Everything it said, when it rejected the command as its shape says.
    rejected: Option<String>,
}

impl Failure {
    /// The program did not start, or did not run to its end.
    fn did_not_run(why: String) -> Failure {
        Failure {
            why,
            fault: Fault::DidNotRun,
            rejected: None,
        }
    }

    /// The program ran to its end and said it failed.
    fn said_so(why: String) -> Failure {
        Failure {
            why,
            fault: Fault::SaidSo,
            rejected: None,
        }
    }
}

/// What a program did.
struct Ran {
    out: String,
    /// The first thing it said on standard error, if anything.
    note: Option<String>,
}

/// Start a program, wait for it, and say what it printed, or why that failed.
fn start(
    argv: &[String],
    dir: &Path,
    limit: Duration,
    rejection: Option<&Rejection>,
) -> Result<Ran, Failure> {
    let program = &argv[0];
    if !dir.is_dir() {
        return Err(Failure::did_not_run(format!(
            "the directory {} does not exist",
            shown(&dir.display().to_string())
        )));
    }
    let mut child = match Command::new(program)
        .args(&argv[1..])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(Failure::did_not_run(format!(
                "`{program}` was not found on PATH"
            )));
        }
        Err(e) => {
            return Err(Failure::did_not_run(format!(
                "`{program}` could not start: {e}"
            )));
        }
    };

    // Read both streams while the program runs, so a full pipe cannot stall it.
    let too_much = Arc::new(AtomicBool::new(false));
    let stdout = drain(child.stdout.take(), Arc::clone(&too_much));
    let stderr = drain(child.stderr.take(), Arc::clone(&too_much));
    let printed_too_much = || {
        Failure::did_not_run(format!(
            "`{program}` printed more than {} MiB, so ley stopped it",
            MOST_PRINTED >> 20
        ))
    };

    let started = Instant::now();
    let status = loop {
        if too_much.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(printed_too_much());
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Failure::did_not_run(format!(
                    "`{program}` did not finish within {} seconds",
                    limit.as_secs()
                )));
            }
            Ok(None) => thread::sleep(Duration::from_millis(2)),
            Err(e) => {
                return Err(Failure::did_not_run(format!(
                    "waiting for `{program}` failed: {e}"
                )));
            }
        }
    };

    // `ley` stops only the program it started, never a program that one starts. rg and
    // ast-grep start none, with the flags their shapes allow. But a program that left
    // one running could keep its output open long after it ended. So `ley` waits for
    // the output to end for `GRACE` only. Then `ley` leaves the two threads to end when
    // the output does.
    let ended = Instant::now();
    while !(stdout.is_finished() && stderr.is_finished()) {
        // The program may have ended before the wait loop saw `too_much`.
        if too_much.load(Ordering::Relaxed) {
            return Err(printed_too_much());
        }
        if ended.elapsed() > GRACE {
            return Err(Failure::did_not_run(format!(
                "`{program}` ended, and its output did not end within {} seconds",
                GRACE.as_secs()
            )));
        }
        thread::sleep(Duration::from_millis(2));
    }
    let out = stdout.join().unwrap_or_default();
    let err = stderr.join().unwrap_or_default();
    if too_much.load(Ordering::Relaxed) {
        return Err(printed_too_much());
    }

    // What the program said may quote a file name. None of it is printed raw.
    let said = |line: &str| format!("{program} said: {}", shown(line.trim()));
    let note = err
        .lines()
        .find(|line| !line.trim().is_empty() && !is_a_tally_of_findings(line));
    let Some(code) = status.code() else {
        return Err(Failure::did_not_run(format!(
            "`{program}` was stopped by a signal"
        )));
    };
    if let Some(line) = rejection.and_then(|r| rejected(r, code, &out, &err)) {
        return Err(Failure {
            why: said(line),
            fault: Fault::SaidSo,
            rejected: Some(err.clone()),
        });
    }
    if let Some(line) = err.lines().find(|line| reports_an_error(line)) {
        return Err(Failure::said_so(said(line)));
    }
    match code {
        0 | 1 => Ok(Ran {
            out,
            note: note.map(said),
        }),
        code => Err(Failure::said_so(match note {
            Some(line) => said(line),
            None => format!("`{program}` exited with status {code}"),
        })),
    }
}

/// The first line a program said, when it rejected the command as its shape says
/// a rejection looks: it exited with the shape's status, printed nothing but white
/// space, and the first line it said on standard error starts as the shape lists.
/// Blank lines are passed over, and nothing else is: with any other line first,
/// the row could not run. A warning there means the reader's ast-grep ignored the
/// place's custom languages, which one that trusts the place would not (see
/// `docs/rejects.md`); any other line is output `ley` does not know. Any other failure is not
/// a rejection either: an unknown flag, a program too old for the command, or a
/// broken configuration file in the place or above it.
pub fn rejected<'a>(rejection: &Rejection, code: i32, out: &str, err: &'a str) -> Option<&'a str> {
    if code != rejection.status || !out.trim().is_empty() {
        return None;
    }
    let first = err.lines().map(str::trim).find(|line| !line.is_empty())?;
    rejection
        .opens
        .iter()
        .any(|opening| first.starts_with(opening.as_str()))
        .then_some(first)
}

/// True for a line on standard error that says the program failed.
fn reports_an_error(line: &str) -> bool {
    line.trim_start().to_ascii_lowercase().starts_with("error") && !is_a_tally_of_findings(line)
}

/// `ast-grep scan` ends with "Error: 1 error(s) found in code." when a rule whose
/// severity is `error` matched. That is a count of matches, not a failed run.
///
/// `ley` could make the line go away by passing `--hint`, which gives every rule
/// that severity. It does not: `--hint` also switches on a rule that is switched
/// off, and the row would then count matches its reader never sees.
fn is_a_tally_of_findings(line: &str) -> bool {
    line.trim()
        .strip_prefix("Error: ")
        .and_then(|rest| rest.strip_suffix(" error(s) found in code."))
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// A path the row names that is not in `dir`, or that leads out of it or into `.git`.
///
/// A row's paths are checked by their spelling when the row is read. Here they are
/// checked against the place itself: a link in the repository can lead anywhere,
/// and what a command finds there is not the same for every reader.
fn path_fault(plan: &Plan, dir: &Path) -> Option<String> {
    // When `dir` itself is not there, starting the program says so.
    let home = dir.canonicalize().ok()?;
    for path in &plan.paths {
        match dir.join(path).canonicalize() {
            Err(_) => return Some(format!("`{}` is not there", shown(path))),
            Ok(real) => {
                let Ok(below) = real.strip_prefix(&home) else {
                    return Some(format!(
                        "`{}` leads out of the glossary's directory",
                        shown(path)
                    ));
                };
                // A link can lead into `.git` under another name.
                let into_git = below
                    .components()
                    .any(|part| part.as_os_str().eq_ignore_ascii_case(".git"));
                if into_git {
                    return Some(format!(
                        "`{}` leads into `.git`, which is not the same in every clone",
                        shown(path)
                    ));
                }
            }
        }
    }
    None
}

/// Run a command and count what it shows.
pub fn run(plan: &Plan, dir: &Path, limit: Duration) -> Outcome {
    if let Some(why) = path_fault(plan, dir) {
        return Outcome::Failed {
            why,
            fault: Fault::Path,
        };
    }
    let ran = match start(&plan.argv, dir, limit, plan.rejection.as_ref()) {
        Ok(ran) => ran,
        Err(Failure {
            why,
            rejected: Some(said),
            ..
        }) => return Outcome::Rejected { why, said },
        Err(Failure { why, fault, .. }) => return Outcome::Failed { why, fault },
    };
    let results = match plan.counts {
        // Every line is a result, an empty one too: `rg -x ''` prints empty lines.
        Counts::Lines => ran.out.lines().count() as u64,
        Counts::JsonLines => ran.out.lines().filter(|l| !l.trim().is_empty()).count() as u64,
        Counts::JsonItems => {
            let mut items = 0;
            for line in ran.out.lines().filter(|l| !l.trim().is_empty()) {
                let listed = serde_json::from_str::<serde_json::Value>(line)
                    .ok()
                    .and_then(|file| file.get("items")?.as_array().map(Vec::len));
                match listed {
                    Some(n) => items += n as u64,
                    None => {
                        return Outcome::Failed {
                            why: format!(
                                "`{}` printed something other than a list of items",
                                plan.argv[0]
                            ),
                            fault: Fault::DidNotRun,
                        };
                    }
                }
            }
            items
        }
    };
    Outcome::Count {
        results,
        note: ran.note,
        printed: ran.out,
    }
}

/// The text a reader of the row would see. For `rg` that is `printed`, what the
/// counting run printed. For `ast-grep`, `ley` counted JSON, so the command runs
/// once more without it. `Err` says why that second run gave nothing.
pub fn seen(plan: &Plan, printed: String, dir: &Path, limit: Duration) -> Result<String, String> {
    match &plan.plain {
        None => Ok(printed),
        Some(argv) => match start(argv, dir, limit, None) {
            Ok(ran) => Ok(ran.out),
            Err(failure) => Err(failure.why),
        },
    }
}

/// Read a stream to its end, in a thread of its own. When it holds more than
/// `MOST_PRINTED` bytes, stop reading, set `too_much`, and give nothing. The stream is
/// then closed, so a program that goes on printing to it is told that nobody reads.
fn drain(
    stream: Option<impl Read + Send + 'static>,
    too_much: Arc<AtomicBool>,
) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(stream) = stream {
            // One byte more than the most tells a stream that holds more from one that
            // holds just that.
            let _ = stream.take(MOST_PRINTED + 1).read_to_end(&mut bytes);
        }
        if bytes.len() as u64 > MOST_PRINTED {
            too_much.store(true, Ordering::Relaxed);
            return String::new();
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tally_of_findings_is_not_an_error() {
        assert!(is_a_tally_of_findings("Error: 1 error(s) found in code."));
        assert!(is_a_tally_of_findings("Error: 12 error(s) found in code."));
        assert!(!reports_an_error("Error: 1 error(s) found in code."));
        assert!(reports_an_error("Error: Cannot parse rule INLINE_RULES"));
        assert!(reports_an_error(
            "ERROR: nowhere: No such file or directory (os error 2)"
        ));
        assert!(reports_an_error("error: unrecognized subcommand 'outline'"));
        assert!(!reports_an_error("Warning: Pattern contains an ERROR node"));
    }

    #[test]
    fn a_rejection_is_only_what_the_shape_says() {
        let scan = Rejection {
            status: 8,
            opens: vec!["Error: Cannot parse rule ".into()],
        };
        let rule =
            "Error: Cannot parse rule INLINE_RULES\nHelp: The file is not a valid ast-grep rule.\n";
        assert_eq!(
            rejected(&scan, 8, "", rule),
            Some("Error: Cannot parse rule INLINE_RULES")
        );
        // A blank first line, and line ends of two characters.
        assert!(rejected(&scan, 8, "\n", "\r\n  Error: Cannot parse rule r.yml\r\n").is_some());
        // A warning before the line, as ast-grep prints when an sgconfig.yml declares
        // custom languages that this machine has not trusted. A rule in such a
        // language is rejected here and may run for a reader who trusts the place.
        let warned =
            "Warning: custom languages are ignored\nError: Cannot parse rule INLINE_RULES\n";
        assert_eq!(rejected(&scan, 8, "", warned), None);
        // Nor any other line before it.
        assert_eq!(
            rejected(&scan, 8, "", "fatal: x\nError: Cannot parse rule r.yml\n"),
            None
        );
        assert_eq!(
            rejected(
                &scan,
                8,
                "",
                "Error: Cannot parse configuration\nError: Cannot parse rule r.yml\n"
            ),
            None
        );
        // The right line with any other status.
        assert_eq!(rejected(&scan, 0, "", rule), None);
        assert_eq!(rejected(&scan, 1, "", rule), None);
        // An error line that holds the opening but does not start with it.
        assert_eq!(
            rejected(&scan, 8, "", "error: Error: Cannot parse rule r.yml\n"),
            None
        );
        // A configuration file that cannot be parsed, in the place or above it.
        assert_eq!(
            rejected(&scan, 8, "", "Error: Cannot parse configuration\n"),
            None
        );
        assert_eq!(
            rejected(
                &scan,
                8,
                "",
                "Warning: custom languages are ignored\nError: Cannot parse configuration\n"
            ),
            None
        );
        // A program too old for the command, or a flag it does not know.
        assert_eq!(
            rejected(&scan, 2, "", "error: unrecognized subcommand 'scan'\n"),
            None
        );
        // A crash.
        assert_eq!(rejected(&scan, 101, "", "thread 'main' panicked\n"), None);
        // It printed something.
        assert_eq!(rejected(&scan, 8, "{}\n", rule), None);
    }
}
