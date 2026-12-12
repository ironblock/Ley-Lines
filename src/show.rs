//! `ley show`: print what the glossary says about a name.
//!
//! The author of a row supplies the parts. `ley` supplies the sentence, and the
//! sentence is always a statement of fact: "If you run X, it will show you Y." Or,
//! for a row with `rejects`: "If you run X, P will reject it. It rejects Y."
//! It never tells the reader to run anything.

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
        if let Some(since) = &pointer.since {
            match &since.sha {
                Some(sha) => out.push_str(&format!(
                    "  True since at least {} (commit {sha}).\n",
                    since.date
                )),
                None => out.push_str(&format!("  True since at least {}.\n", since.date)),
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
