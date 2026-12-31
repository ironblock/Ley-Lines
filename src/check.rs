//! `ley check`: run each row's command and compare what it shows with what the row says.

use std::path::Path;
use std::time::Duration;

use crate::command;
use crate::glossary::{Glossary, Pointer, Row, Says};
use crate::run::{self, Fault, Outcome};
use crate::shape::{self, Plan};
use crate::text;

/// What became of one row's command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// The command showed as many results as the row says: none, one, or some. For a row with
    /// `rejects`, its program rejected the command as its shape says.
    Holds,
    /// The command ran and showed more results than the row says, or fewer. For a row with
    /// `rejects`, the command ran at all.
    Differs { got: u64, note: Option<String> },
    /// The row holds, and its `shows` repeats this text, which the command
    /// printed, or its `rejects` repeats this text, which the program said.
    Restates(String),
    /// The command fits a shape, and gave nothing that can be counted.
    CouldNotRun { why: String, fault: Fault },
    /// The command fits no shape, or the row has `rejects` and its shape does not
    /// say what a rejection looks like, so it was not run.
    NotChecked(String),
}

/// Fit a row's command to a shape, or say why it fits none. A row with `rejects`
/// fits only a shape that says what a rejection looks like.
pub fn fit(pointer: &Pointer) -> Result<Plan, String> {
    let plan = command::split(&pointer.run).and_then(|words| shape::plan(&words))?;
    if matches!(pointer.says, Says::Rejects(_)) && plan.rejection.is_none() {
        return Err(format!(
            "the shape for `{}` does not say what a rejection looks like, \
             so `ley` cannot tell one from another failure",
            plan.title
        ));
    }
    Ok(plan)
}

/// What `ley check` compares a row's words with, once its command holds.
enum Seen {
    /// The command ran: the plan, and what the counting run printed.
    Printed(Plan, String),
    /// The program rejected the command, and said this.
    Said(String),
}

/// Run one pointer's command in `dir` and compare the count. Never returns `Restates`.
pub fn status(pointer: &Pointer, dir: &Path, limit: Duration) -> Status {
    counted(pointer, dir, limit).0
}

/// The status of the count. When the row holds, also what its words are compared with.
fn counted(pointer: &Pointer, dir: &Path, limit: Duration) -> (Status, Option<Seen>) {
    let plan = match fit(pointer) {
        Ok(plan) => plan,
        Err(why) => return (Status::NotChecked(why), None),
    };
    let outcome = run::run(&plan, dir, limit);
    match (&pointer.says, outcome) {
        (
            Says::Shows { count, .. },
            Outcome::Count {
                results, printed, ..
            },
        ) if count.fits(results) => (Status::Holds, Some(Seen::Printed(plan, printed))),
        // A row with `rejects` holds only when the program rejects the command.
        (Says::Rejects(_), Outcome::Rejected { said, .. }) => {
            (Status::Holds, Some(Seen::Said(said)))
        }
        (_, Outcome::Count { results, note, .. }) => (Status::Differs { got: results, note }, None),
        // For a row with `shows`, a rejection is what it always was: the program said it failed.
        (Says::Shows { .. }, Outcome::Rejected { why, .. }) => (
            Status::CouldNotRun {
                why,
                fault: Fault::SaidSo,
            },
            None,
        ),
        (
            Says::Rejects(_),
            Outcome::Failed {
                why,
                fault: Fault::SaidSo,
            },
        ) => (
            Status::CouldNotRun {
                why: format!(
                    "{why}. That is not a rejection as the shape for `{}` describes one: see `ley shapes`",
                    plan.title
                ),
                fault: Fault::SaidSo,
            },
            None,
        ),
        (_, Outcome::Failed { why, fault }) => (Status::CouldNotRun { why, fault }, None),
    }
}

/// Text in `shows` that the command printed, and that is not in the command or the name.
///
/// A row says what kind of thing its command shows. It does not say the thing.
/// "the package manager the directory declares" stays true when the version
/// changes. "the package manager the directory declares: npm@10.8.0" does not,
/// and the row would go on holding. Two kinds of repeat are found:
///
/// - a word that looks like a value or a name: four characters or more, with a
///   digit, a capital letter, or one of `@ = / _` among them;
/// - two plain words in a row, each of four letters or more.
///
/// A shorter value, such as a port number, is let through. So is a single plain
/// word. Each would be found in too much honest text: a short number is in every
/// list of line numbers that `rg -n` prints.
pub fn restated(pointer: &Pointer, name: &str, printed: &str) -> Option<String> {
    let allowed = format!("{} {name}", pointer.run).to_lowercase();
    let says = pointer.words();
    // The printed words, one space between each two. The words are joined in one string,
    // with no list of words in between: a list would take 16 bytes for each word.
    let mut joined = String::with_capacity(printed.len());
    for word in printed.split_whitespace() {
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(word);
    }
    let printed_lower = joined.to_lowercase();
    drop(joined);
    let words: Vec<&str> = says
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();

    for word in &words {
        let looks_like_a_value = word.chars().count() >= 4
            && word.chars().any(|c| {
                c.is_ascii_digit() || c.is_uppercase() || matches!(c, '@' | '=' | '/' | '_')
            });
        if looks_like_a_value && !allowed.contains(&word.to_lowercase()) && has_word(printed, word)
        {
            return Some((*word).to_string());
        }
    }
    for pair in words.windows(2) {
        let plain = |word: &str| word.chars().count() >= 4 && word.chars().all(char::is_alphabetic);
        if !plain(pair[0]) || !plain(pair[1]) {
            continue;
        }
        // Words that are on the command line, or in the name, may be used freely.
        let on_the_command_line = pair
            .iter()
            .all(|word| allowed.contains(&word.to_lowercase()));
        let phrase = format!("{} {}", pair[0], pair[1]).to_lowercase();
        if !on_the_command_line && has_word(&printed_lower, &phrase) {
            return Some(format!("{} {}", pair[0], pair[1]));
        }
    }
    None
}

/// True when `needle` is in `text` with no letter or digit touching either end.
fn has_word(text: &str, needle: &str) -> bool {
    text.match_indices(needle).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + needle.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tally {
    pub rows: usize,
    pub hold: usize,
    pub differ: usize,
    pub restate: usize,
    pub could_not_run: usize,
    pub not_checked: usize,
    pub no_command: usize,
}

impl Tally {
    /// True when every command that ran holds. With `strict`, also when none went unchecked.
    pub fn ok(&self, strict: bool) -> bool {
        self.differ == 0
            && self.restate == 0
            && self.could_not_run == 0
            && (!strict || self.not_checked == 0)
    }

    pub fn sentence(&self) -> String {
        let mut parts = Vec::new();
        let mut part = |n: usize, one: &str, many: &str| {
            if n > 0 {
                parts.push(text::count(n as u64, one, many));
            }
        };
        part(self.hold, "holds", "hold");
        part(self.differ, "differs", "differ");
        part(self.restate, "restates", "restate");
        part(self.could_not_run, "could not run", "could not run");
        part(self.not_checked, "not checked", "not checked");
        part(self.no_command, "has no command", "have no command");
        let rows = text::count(self.rows as u64, "row", "rows");
        if parts.is_empty() {
            format!("{rows}.")
        } else {
            format!("{rows}: {}.", parts.join(", "))
        }
    }
}

fn results(n: u64) -> String {
    text::count(n, "result", "results")
}

/// Check every row. Returns the lines to print, and the tally.
pub fn check(glossary: &Glossary, verbose: bool, limit: Duration) -> (Vec<String>, Tally) {
    let mut lines = Vec::new();
    let mut tally = Tally {
        rows: glossary.rows.len(),
        ..Tally::default()
    };
    // The path may come from the command line. A line break in it is written out, so it
    // cannot start a line of `ley`'s own.
    let file = text::shown(&glossary.path.display().to_string());
    let dir = glossary.dir();
    for row in &glossary.rows {
        let Some(pointer) = row.pointer() else {
            tally.no_command += 1;
            continue;
        };
        let at = |word: &str| format!("{file}:{}: {word}: \"{}\"", row.line, row.name);
        let mut detail = vec![format!("    {}", pointer.run)];

        let mut said = None;
        let status = match counted(pointer, dir, limit) {
            // The count holds. Compare `shows` with the text a reader would see.
            (Status::Holds, Some(Seen::Printed(plan, printed))) => {
                match run::seen(&plan, printed, dir, limit) {
                    Ok(text) => match restated(pointer, &row.name, &text) {
                        Some(text) => Status::Restates(text),
                        None => Status::Holds,
                    },
                    Err(why) => Status::CouldNotRun {
                        why,
                        fault: Fault::DidNotRun,
                    },
                }
            }
            // The program rejected the command. A reader who runs the command sees
            // what it said, so `rejects` is compared with that. Nothing is run again.
            (Status::Holds, Some(Seen::Said(text))) => {
                let found = restated(pointer, &row.name, &text);
                said = Some(text);
                match found {
                    Some(text) => Status::Restates(text),
                    None => Status::Holds,
                }
            }
            (other, _) => other,
        };
        let program = command::split(&pointer.run)
            .ok()
            .and_then(|words| words.into_iter().next())
            .unwrap_or_else(|| "the program".into());

        match status {
            Status::Holds => {
                tally.hold += 1;
                if verbose {
                    match &pointer.says {
                        Says::Shows { count, .. } => {
                            lines.push(format!("{} ({})", at("holds"), count.words()));
                        }
                        // Two faults can share a first line, so every line is shown.
                        Says::Rejects(_) => {
                            lines.push(format!("{} ({program} rejected it)", at("holds")));
                            lines.extend(said.iter().flat_map(|said| {
                                said.lines()
                                    .filter(|line| !line.trim().is_empty())
                                    .map(|line| format!("    {}", text::shown(line)))
                                    .collect::<Vec<_>>()
                            }));
                        }
                    }
                }
                continue;
            }
            Status::Differs { got, note } => {
                tally.differ += 1;
                lines.push(match &pointer.says {
                    Says::Shows { count, .. } => format!(
                        "{}: the row says {}, the command showed {got}",
                        at("differs"),
                        count.words()
                    ),
                    Says::Rejects(_) => format!(
                        "{}: the row says {program} rejects the command, and it ran: it showed {}",
                        at("differs"),
                        results(got)
                    ),
                });
                detail.extend(note.map(|note| format!("    {note}")));
            }
            Status::Restates(text) => {
                tally.restate += 1;
                lines.push(match &pointer.says {
                    Says::Shows { .. } => format!(
                        "{}: `shows` repeats `{text}`, which the command printed. \
                         Say what kind of thing the command shows, and let the command show it",
                        at("restates")
                    ),
                    Says::Rejects(_) => format!(
                        "{}: `rejects` repeats `{text}`, which {program} said. \
                         Say what kind of command it rejects, and let the command show why",
                        at("restates")
                    ),
                });
            }
            Status::CouldNotRun { why, .. } => {
                tally.could_not_run += 1;
                lines.push(format!("{}: {why}", at("could not run")));
            }
            Status::NotChecked(why) => {
                tally.not_checked += 1;
                lines.push(format!("{}: {why}", at("not checked")));
            }
        }
        lines.extend(detail);
    }
    (lines, tally)
}

/// The rows that have a command, with their position in the glossary.
pub fn pointers(glossary: &Glossary) -> impl Iterator<Item = (usize, &Row, &Pointer)> {
    glossary
        .rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| Some((index, row, row.pointer()?)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::Count;

    fn pointer(run: &str, shows: &str) -> Pointer {
        Pointer {
            run: run.into(),
            says: Says::Shows {
                shows: shows.into(),
                count: Count::One,
            },
            since: None,
            said: Vec::new(),
        }
    }

    #[test]
    fn rejects_that_repeats_what_the_program_said_is_found() {
        let said = "Error: Cannot parse rule INLINE_RULES\nHelp: The file is not a valid ast-grep rule. Please refer to doc and fix the error.\n\u{2716} Caused by\n\u{2570}\u{25bb} Rule must specify a set of AST kinds to match. Try adding `kind` rule.\n";
        let run = "ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts";
        let row = |rejects: &str| Pointer {
            run: run.into(),
            says: Says::Rejects(rejects.into()),
            since: None,
            said: Vec::new(),
        };
        assert_eq!(
            restated(
                &row("a rule that must specify a set of AST kinds"),
                "x",
                said
            )
            .as_deref(),
            Some("must specify")
        );
        assert_eq!(
            restated(&row("a rule that names no kind of node"), "x", said),
            None
        );
        assert_eq!(
            restated(&row("a rule made only of a position"), "x", said),
            None
        );
    }

    const MANIFEST: &str = "1:{ \"name\": \"extensions\", \"packageManager\": \"npm@10.8.0\" }\n";
    const GLOSSARY: &str = "5:- **Larkspur**: the streaming platform.\n";

    #[test]
    fn a_value_copied_into_shows_is_found() {
        let row = pointer(
            "rg -n -F packageManager extensions/package.json",
            "the package manager the extensions directory declares: npm@10.8.0",
        );
        assert_eq!(
            restated(&row, "extensions", MANIFEST).as_deref(),
            Some("npm@10.8.0")
        );
    }

    #[test]
    fn a_number_that_is_also_a_line_number_is_not_a_repeat() {
        // `rg -n` prints the line number of every match. A row may name a number
        // of months without storing anything the command printed.
        let row = pointer(
            "rg -n -F month cal.toml",
            "each month of the 12 that open a quarter",
        );
        assert_eq!(restated(&row, "x", "11:month = 1\n12:month = 4\n"), None);
    }

    #[test]
    fn a_phrase_copied_into_shows_is_found() {
        let row = pointer(
            "rg -n -F Larkspur docs/glossary.md",
            "the line of the glossary page that defines Larkspur as the streaming platform",
        );
        assert_eq!(
            restated(&row, "Larkspur", GLOSSARY).as_deref(),
            Some("streaming platform")
        );
    }

    #[test]
    fn saying_what_kind_of_thing_is_shown_is_fine() {
        for (run, shows, printed) in [
            (
                "rg -n -F packageManager extensions/package.json",
                "the package manager the extensions directory declares",
                MANIFEST,
            ),
            (
                "rg -n -F Larkspur docs/glossary.md",
                "the line of the glossary page that defines Larkspur",
                GLOSSARY,
            ),
            // Words that are on the command line may be used freely.
            (
                "rg -n -F QUILLON-409 services",
                "the line that raises error QUILLON-409",
                "services/quillon/errors.ts:3:    super(`QUILLON-409: ledger out of balance`);\n",
            ),
            // One plain word in common is not a repeat.
            (
                "rg -n -F '[stage.' pipeline.toml",
                "the name of each stage of the billing run, in the order they run",
                "3:[stage.ingest]\n6:[stage.reconcile]\n9:[stage.publish]\n",
            ),
            // A count of nothing printed cannot be repeated.
            (
                "rg -l -F legacy services",
                "the files that mention legacy",
                "",
            ),
        ] {
            assert_eq!(
                restated(&pointer(run, shows), "x", printed),
                None,
                "{shows}"
            );
        }
    }

    #[test]
    fn two_words_apart_in_what_was_printed_are_still_found() {
        // Any white space between two printed words counts as one space, at the start and
        // the end of the text too.
        let row = pointer(
            "rg -n -F nightly docs",
            "the line that says when the nightly billing cycle starts",
        );
        for printed in [
            "billing cycle",
            "  billing\t\tcycle  ",
            "the Billing\nCycle starts at two\n",
            "billing\r\n\u{a0}cycle",
        ] {
            assert_eq!(
                restated(&row, "x", printed).as_deref(),
                Some("billing cycle"),
                "{printed:?}"
            );
        }
        assert_eq!(restated(&row, "x", "billing-cycle"), None);
    }

    #[test]
    fn two_words_that_are_both_on_the_command_line_are_not_a_repeat() {
        let row = pointer(
            "ast-grep outline --type interface --match '^Stage$' --view expanded services",
            "the file, line and fields of interface Stage",
        );
        let printed = "services/quillon/stage.ts\n3: export interface Stage {\n4:   name: string\n";
        assert_eq!(restated(&row, "stage", printed), None);
    }

    #[test]
    fn a_word_inside_a_longer_word_is_not_a_repeat() {
        let row = pointer("rg -n retries src", "the lines that set Retry");
        assert_eq!(restated(&row, "x", "4: RetryPolicy::default()\n"), None);
        assert_eq!(
            restated(&row, "x", "4: Retry::default()\n").as_deref(),
            Some("Retry")
        );
    }
}
