//! `ley show`: print what the glossary says about a name.
//!
//! The author of a row supplies the parts. `ley` supplies the sentence, and the
//! sentence is always a statement of fact: "If you run X, it will show you Y." Or,
//! for a row with `rejects`: "If you run X, P will reject it. It rejects Y."
//! It never tells the reader to run anything. A command that `ley check` does not
//! run gets a line that says so, and why, so that it does not read as checked.
//! Neither does its `since`.

use crate::check;
use crate::command;
use crate::glossary::{Glossary, Row, Says};
use crate::text;

/// The rows a query selects: every row with that name, or, if there is none,
/// every row whose name contains it. Letter case is ignored.
pub fn select<'a>(glossary: &'a Glossary, query: &str) -> Vec<&'a Row> {
    let query = query.to_lowercase();
    let exact: Vec<&Row> = glossary
        .rows
        .iter()
        .filter(|row| row.name.to_lowercase() == query)
        .collect();
    if !exact.is_empty() {
        return exact;
    }
    glossary
        .rows
        .iter()
        .filter(|row| row.name.to_lowercase().contains(&query))
        .collect()
}

/// What a row says the thing is, and who said so, as sentences: "<name> is <is>.", then
/// one line for each source. None for a row with only a command. `ley show` and
/// `ley terms` both print a definition this way.
pub fn defined(row: &Row) -> Option<String> {
    let definition = row.definition()?;
    let mut out = format!("{} is {}.\n", row.name, definition.is);
    if !definition.instead.is_empty() {
        out.push_str(&format!(
            "  Used in its place: {}.\n",
            definition.instead.join(", ")
        ));
    }
    // One source, one line. A name is still free text, and can be worded to read
    // as two people. What stops that is a reader of the glossary itself, where
    // the name sits between its own quotes.
    for source in &definition.said {
        out.push_str(&format!("  Said by {} on {}.\n", source.by, source.on));
    }
    Some(out)
}

/// One row, as sentences.
pub fn sentences(row: &Row) -> String {
    let mut out = defined(row).unwrap_or_default();
    if let Some(pointer) = row.pointer() {
        if !out.is_empty() {
            out.push('\n');
        }
        match &pointer.says {
            Says::Shows { shows, count } => {
                let results = text::count(*count, "result", "results");
                out.push_str(&format!(
                    "If you run\n    {}\nit will show you {shows}: {results}.\n",
                    pointer.run
                ));
            }
            Says::Rejects(rejects) => {
                let program = command::split(&pointer.run)
                    .ok()
                    .and_then(|words| words.into_iter().next())
                    .unwrap_or_else(|| "the program".into());
                out.push_str(&format!(
                    "If you run\n    {}\n{program} will reject it. It rejects {rejects}.\n",
                    pointer.run
                ));
            }
        }
        // The same rule, and the same reason, as `ley check` uses for "not checked".
        // `fit` reads only the row, never the disk, so `ley show` still runs nothing.
        let unchecked = check::fit(pointer).err();
        if let Some(why) = &unchecked {
            let field = match pointer.says {
                Says::Shows { .. } => "shows",
                Says::Rejects(_) => "rejects",
            };
            out.push_str(&format!(
                "  `ley check` does not run this command, so it never checks `{field}`. \
                 The reason: {why}.\n"
            ));
        }
        // Who saw the command show this. One source, one line, as for a definition.
        for source in &pointer.said {
            out.push_str(&format!("  Said by {} on {}.\n", source.by, source.on));
        }
        if let Some(since) = &pointer.since {
            let commit = match &since.sha {
                Some(sha) => format!(" (commit {sha})"),
                None => String::new(),
            };
            // A date on a row that `ley check` does not run was not checked either, as
            // `ley since` says. It must not read as checked.
            match unchecked {
                Some(_) => out.push_str(&format!(
                    "  `since` says {}{commit}, and `ley check` did not check that date either.\n",
                    since.date
                )),
                None => out.push_str(&format!("  True since at least {}{commit}.\n", since.date)),
            }
        }
    }
    out
}

/// Whether two names are one name. `ley show` ignores letter case, so "Stage" and
/// "stage" are one name in `select`, `render` and `index` alike.
fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Several rows, a blank line between them.
///
/// A partial match can select rows of several names, and a row with only a command
/// never says its name. So when the rows carry more than one name, each name's rows
/// are kept together, under a sentence `ley` writes: `Rows named "<name>":`. The
/// name stays inside quotes, as `ley check` prints it, so that a name cannot read as
/// a line of its own. The names come in the order each first appears in the glossary.
/// Rows of one name print as they always have.
pub fn render(rows: &[&Row]) -> String {
    let mut groups: Vec<(&str, Vec<&Row>)> = Vec::new();
    for &row in rows {
        match groups
            .iter_mut()
            .find(|(name, _)| same_name(name, &row.name))
        {
            Some((_, group)) => group.push(row),
            None => groups.push((&row.name, vec![row])),
        }
    }
    let block = |group: &[&Row]| {
        group
            .iter()
            .map(|row| sentences(row))
            .collect::<Vec<_>>()
            .join("\n")
    };
    if groups.len() < 2 {
        return block(rows);
    }
    groups
        .iter()
        .map(|(name, group)| format!("Rows named \"{name}\":\n{}", block(group)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Every name in the glossary, once each, with what the glossary holds for it.
pub fn index(glossary: &Glossary) -> String {
    let mut names: Vec<(&str, bool, bool)> = Vec::new();
    for row in &glossary.rows {
        let what = row.definition().is_some();
        let how = row.pointer().is_some();
        match names
            .iter_mut()
            .find(|(name, _, _)| same_name(name, &row.name))
        {
            Some(entry) => {
                entry.1 |= what;
                entry.2 |= how;
            }
            None => names.push((&row.name, what, how)),
        }
    }
    let width = names
        .iter()
        .map(|(name, _, _)| name.chars().count())
        .max()
        .unwrap_or(0);
    let mut out = String::new();
    for (name, what, how) in names {
        let holds = match (what, how) {
            (true, true) => "what it is, how to see it",
            (true, false) => "what it is",
            (false, _) => "how to see it",
        };
        let pad = " ".repeat(width - name.chars().count());
        out.push_str(&format!("{name}{pad}  {holds}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::parse;

    fn shown(text: &str) -> String {
        sentences(&parse(text).unwrap()[0])
    }

    #[test]
    fn a_checked_date_reads_as_it_always_has() {
        let text = "[[row]]\nname = \"a\"\nrun = \"rg -n -F x src\"\nshows = \"the x\"\nsince = 2026-12-01\nsha = \"abc1234\"\n";
        assert!(shown(text).ends_with("  True since at least 2026-12-01 (commit abc1234).\n"));
    }

    #[test]
    fn a_command_that_ley_check_runs_has_no_mark() {
        let text = "[[row]]\nname = \"a\"\nrun = \"rg -n -F x src\"\nshows = \"the x\"\n";
        assert_eq!(
            shown(text),
            "If you run\n    rg -n -F x src\nit will show you the x: 1 result.\n"
        );
    }

    #[test]
    fn a_command_that_fits_no_shape_says_why_and_its_date_reads_as_unchecked() {
        let text = "[[row]]\nname = \"a\"\nrun = \"cargo test\"\nshows = \"the tests\"\ncount = 3\nsince = 2026-12-01\nsha = \"abc1234\"\n";
        assert_eq!(
            shown(text),
            "If you run\n    cargo test\nit will show you the tests: 3 results.\n  \
             `ley check` does not run this command, so it never checks `shows`. \
             The reason: no shape for `cargo`.\n  \
             `since` says 2026-12-01 (commit abc1234), and `ley check` did not check \
             that date either.\n"
        );
    }

    #[test]
    fn a_command_row_names_who_saw_it_work() {
        let text = "[[row]]\nname = \"a\"\nrun = \"cargo test\"\nshows = \"the tests\"\nsaid = [\n  { by = \"m\", on = 2026-12-14 },\n  { by = \"n\", on = 2026-12-15 },\n]\n";
        assert_eq!(
            shown(text),
            "If you run\n    cargo test\nit will show you the tests: 1 result.\n  \
             `ley check` does not run this command, so it never checks `shows`. \
             The reason: no shape for `cargo`.\n  \
             Said by m on 2026-12-14.\n  \
             Said by n on 2026-12-15.\n"
        );
    }

    #[test]
    fn a_row_with_rejects_names_who_saw_it_rejected() {
        let text = "[[row]]\nname = \"a\"\nrun = \"ast-grep run -p 'x(' src\"\nrejects = \"a pattern that does not parse\"\nsaid = [{ by = \"m\", on = 2026-12-14 }]\n";
        assert!(shown(text).ends_with("looks like, so `ley` cannot tell one from another failure.\n  Said by m on 2026-12-14.\n"));
    }

    #[test]
    fn on_a_row_with_is_said_stays_with_the_definition() {
        let text = "[[row]]\nname = \"a\"\nis = \"a thing\"\nsaid = [{ by = \"m\", on = 2026-12-14 }]\nrun = \"rg -n -F x src\"\nshows = \"the x\"\n";
        assert_eq!(
            shown(text),
            "a is a thing.\n  Said by m on 2026-12-14.\n\n\
             If you run\n    rg -n -F x src\nit will show you the x: 1 result.\n"
        );
    }

    #[test]
    fn a_rejection_its_shape_cannot_tell_is_marked_too() {
        let text = "[[row]]\nname = \"a\"\nrun = \"ast-grep run -p 'x(' src\"\nrejects = \"a pattern that does not parse\"\n";
        let out = shown(text);
        assert!(
            out.contains(
                "  `ley check` does not run this command, so it never checks `rejects`. \
                 The reason: the shape for `ast-grep run` does not say what a rejection \
                 looks like"
            ),
            "{out}"
        );
    }
}
