//! `ley rules`: the rules a glossary follows.
//!
//! The rules are rows of this project's own glossary, compiled in. So the program,
//! the glossary and `docs/rules.md` name the same rules: a test compares their names. A
//! test does not compare the wording of a rule in the glossary with its wording on the page.

use crate::text::wrap;

const OWN_GLOSSARY: &str = include_str!("../GLOSSARY.toml");

/// A row whose definition opens with these words is a rule.
pub const OPENING: &str = "the rule that ";

/// Each rule's name, and what it says.
pub fn rules() -> Vec<(String, String)> {
    rules_of(
        crate::glossary::parse(OWN_GLOSSARY)
            .expect("this project's own glossary is compiled in and must parse"),
    )
}

/// A row as a rule: its name, and what it says. None for a row that is not a rule.
fn rule(row: crate::glossary::Row) -> Option<(String, String)> {
    let definition = row.definition()?;
    // A retired name is not a rule that the glossary follows.
    if !definition.instead.is_empty() {
        return None;
    }
    let text = definition.is.strip_prefix(OPENING)?;
    Some((row.name.clone(), text.to_string()))
}

fn rules_of(rows: Vec<crate::glossary::Row>) -> Vec<(String, String)> {
    rows.into_iter().filter_map(rule).collect()
}

/// The rules as plain text: each name, then its sentence, indented and wrapped.
pub fn describe() -> String {
    let mut out = String::new();
    for (name, text) in rules() {
        let mut sentence: String = text.chars().take(1).flat_map(char::to_uppercase).collect();
        sentence.extend(text.chars().skip(1));
        sentence.push('.');
        out.push_str(&name);
        out.push('\n');
        out.push_str(&wrap("   ", "   ", sentence.split_whitespace()));
        out.push('\n');
    }
    out.push_str("`ley` refuses a glossary that breaks some of them.\n");
    out.push_str("`ley check` reports a row that breaks others.\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_compiled_glossary_has_rules() {
        let rules = rules();
        assert!(rules.len() >= 5);
        assert!(rules.iter().any(|(name, _)| name == "no stored output"));
        let retired = "[[row]]\nname = \"old rule\"\nis = \"the rule that a thing holds\"\nsaid = [{ by = \"a\", on = 2026-12-11 }]\ninstead = [\"new rule\"]\n";
        let rows = crate::glossary::parse(retired).unwrap();
        assert!(rows[0].definition().unwrap().is.starts_with(OPENING));
        assert!(rules_of(rows).is_empty());
        for line in describe().lines() {
            assert!(line.chars().count() <= 80, "{line}");
        }
    }
}
