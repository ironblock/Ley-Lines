//! `ley terms`: the definitions whose names appear in a text.
//!
//! A hook, a command that an agent's harness runs at a set step, can run `ley terms` on
//! each file the agent reads and pass on what it prints. So `ley terms` prints what
//! `ley show` prints for a definition, and nothing else: the ledger's own text, which
//! passed the ledger's text checks, in sentences that `ley` writes. It never prints a
//! word of the text it reads, so that text cannot forge a line. It runs nothing.
//!
//! A name is found as a whole word: with no letter, digit or `_` just before it or just
//! after it. A name with a capital letter is found only as written. A name in lower case
//! is found in any case. Each run of white space counts as one space, in the text and in
//! the name. There is no rule for plurals.
//!
//! The ledger may hold thousands of names, and the text may be megabytes long. So both
//! are read as tokens: a run of letters, digits and `_`, or one other character, with a
//! run of white space as one space. A name is found where its tokens come one after
//! another in the text. A token never splits a run of letters, digits and `_`, so a name
//! found this way has none of them just before it or just after it. Only a name that
//! starts or ends with another character needs a look at the token beside it.
//!
//! The names are kept as a tree of tokens. From each token of the text, `ley` follows the
//! tree for as long as the tokens that come next agree with it. So the work at each token
//! grows with the longest name that agrees there, not with the number of names.

use std::collections::HashMap;

use crate::ledger::{Ledger, Row};
use crate::show;

/// The definition rows whose names appear in `text`, in the order of the ledger. A row
/// with only a command is left out.
pub fn named<'a>(ledger: &'a Ledger, text: &str) -> Vec<&'a Row> {
    // Each name once, though several rows may share it.
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut names = Names::new();
    for row in ledger.rows.iter().filter(|row| row.definition().is_some()) {
        if !index.contains_key(row.name.as_str()) {
            index.insert(&row.name, names.add(&row.name));
        }
    }
    let found = names.find(text);
    ledger
        .rows
        .iter()
        .filter(|row| row.definition().is_some() && found[index[row.name.as_str()]])
        .collect()
}

/// What `ley terms` prints for the rows: each one's definition as `ley show` prints it,
/// with a blank line between two definitions. A row with only a command adds nothing.
pub fn render(rows: &[&Row]) -> String {
    rows.iter()
        .filter_map(|row| show::defined(row))
        .collect::<Vec<_>>()
        .join("\n")
}

/// True for a character that is part of a word: a letter, a digit or `_`. A name is
/// found only where the text has none of these just before it and just after it.
fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `c` in lower case, as one character. Only "İ" has a lower case of two characters, "i"
/// and a dot above. It becomes "i".
fn lower(c: char) -> char {
    if c.is_ascii() {
        c.to_ascii_lowercase()
    } else {
        c.to_lowercase().next().unwrap_or(c)
    }
}

/// Call `each` with every token of `text` in turn, and whether the token is a word. A
/// token is a run of letters, digits and `_`, or one other character. A run of white
/// space is one token, a single space.
fn tokenize(text: &str, mut each: impl FnMut(&str, bool)) {
    let mut token = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        token.clear();
        if c.is_whitespace() {
            while chars.next_if(|c| c.is_whitespace()).is_some() {}
            token.push(' ');
        } else {
            token.push(c);
            if in_word(c) {
                while let Some(c) = chars.next_if(|&c| in_word(c)) {
                    token.push(c);
                }
            }
        }
        each(&token, in_word(c));
    }
}

/// Where the names found only as written start, in the tree of `Names`.
const AS_WRITTEN: u32 = 0;
/// Where the names in lower case start. They are found in any case.
const ANY_CASE: u32 = 1;

/// The names `ley terms` looks for, as a tree of tokens.
struct Names {
    /// Each token that some name has, as a number.
    tokens: HashMap<String, u32>,
    /// From a node of the tree, by a token, to the next node.
    next: HashMap<(u32, u32), u32>,
    /// The names that end at each node, by the order they were added.
    ends: Vec<Vec<usize>>,
    count: usize,
}

/// One token of a text: whether it is a word, and its number as written and in lower
/// case, when some name has it.
struct Token {
    word: bool,
    as_written: Option<u32>,
    lowered: Option<u32>,
}

impl Names {
    fn new() -> Names {
        Names {
            tokens: HashMap::new(),
            next: HashMap::new(),
            ends: vec![Vec::new(), Vec::new()],
            count: 0,
        }
    }

    /// Add a name, and return its number: 0 for the first name added, 1 for the next.
    fn add(&mut self, name: &str) -> usize {
        // A name with no capital letter is all in lower case already.
        let mut node = match name.chars().all(|c| lower(c) == c) {
            true => ANY_CASE,
            false => AS_WRITTEN,
        };
        tokenize(name, |token, _| {
            let id = match self.tokens.get(token) {
                Some(&id) => id,
                None => {
                    let id = self.tokens.len() as u32;
                    self.tokens.insert(token.to_string(), id);
                    id
                }
            };
            let fresh = self.ends.len() as u32;
            node = *self.next.entry((node, id)).or_insert(fresh);
            if node == fresh {
                self.ends.push(Vec::new());
            }
        });
        self.ends[node as usize].push(self.count);
        self.count += 1;
        self.count - 1
    }

    /// Which names appear in `text`, by the order they were added.
    fn find(&self, text: &str) -> Vec<bool> {
        let mut tokens: Vec<Token> = Vec::new();
        let mut lowered = String::new();
        tokenize(text, |token, word| {
            let as_written = self.tokens.get(token).copied();
            lowered.clear();
            lowered.extend(token.chars().map(lower));
            tokens.push(Token {
                word,
                as_written,
                lowered: match lowered == token {
                    true => as_written,
                    false => self.tokens.get(lowered.as_str()).copied(),
                },
            });
        });

        let mut found = vec![false; self.count];
        for start in 0..tokens.len() {
            // Here a name would start with a character that is not part of a word, just
            // after one that is.
            if start > 0 && !tokens[start].word && tokens[start - 1].word {
                continue;
            }
            for root in [AS_WRITTEN, ANY_CASE] {
                let mut node = root;
                for at in start..tokens.len() {
                    let id = match root {
                        AS_WRITTEN => tokens[at].as_written,
                        _ => tokens[at].lowered,
                    };
                    let Some(&next) = id.and_then(|id| self.next.get(&(node, id))) else {
                        break;
                    };
                    node = next;
                    let ends = &self.ends[node as usize];
                    // A name that ends with a character that is not part of a word may
                    // not have a letter, digit or `_` just after it.
                    if !ends.is_empty()
                        && (tokens[at].word || tokens.get(at + 1).is_none_or(|after| !after.word))
                    {
                        for &name in ends {
                            found[name] = true;
                        }
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::{self, Ledger};
    use std::path::PathBuf;

    /// A definition row with this name.
    fn definition(name: &str) -> String {
        format!(
            "[[row]]\nname = \"{name}\"\nis = \"what {name} is\"\nsaid = [{{ by = \"a tester\", on = 2026-12-08 }}]\n"
        )
    }

    fn ledger_of(blocks: &[String]) -> Ledger {
        let text = blocks.join("\n");
        let rows = ledger::parse(&text).expect("the test's ledger is valid");
        Ledger {
            path: PathBuf::from("GLOSSARY.toml"),
            text,
            rows,
        }
    }

    /// The names of the rows `ley terms` finds in `text`, in the order it prints them.
    fn found(names: &[&str], text: &str) -> Vec<String> {
        let blocks: Vec<String> = names.iter().map(|name| definition(name)).collect();
        let ledger = ledger_of(&blocks);
        named(&ledger, text)
            .into_iter()
            .map(|row| row.name.clone())
            .collect()
    }

    fn finds(name: &str, text: &str) -> bool {
        found(&[name], text) == [name]
    }

    #[test]
    fn a_name_with_a_capital_letter_is_found_only_as_written() {
        assert!(finds("Quillon", "the Quillon run"));
        assert!(!finds("Quillon", "the quillon run"));
        assert!(!finds("Quillon", "the QUILLON run"));
        assert!(finds("QUILLON-409", "raises QUILLON-409."));
        assert!(!finds("QUILLON-409", "raises quillon-409."));
        // One capital anywhere is enough.
        assert!(!finds("package Manager", "package manager"));
    }

    #[test]
    fn a_name_in_lower_case_is_found_in_any_case() {
        for text in ["stage", "Stage", "STAGE", "sTaGe", "a Stage."] {
            assert!(finds("stage", text), "{text}");
        }
        assert!(finds("naïve", "NAÏVE"));
        assert!(finds("stage-1", "STAGE-1"));
    }

    #[test]
    fn a_name_is_found_only_as_a_whole_word() {
        // A letter, a digit or `_` on either side: not found.
        for text in [
            "task_id", "_task", "tasks", "subtask", "task2", "2task", "taské", "étask", "taskя",
            "中task",
        ] {
            assert!(!finds("task", text), "{text}");
        }
        // Anything else on either side, or the start or end of the text: found.
        for text in [
            "task",
            "task.",
            "(task)",
            "task-id",
            "a/task/b",
            "«task»",
            "`task`",
            "task's",
            "\u{fffd}task\u{fffd}",
            "—task—",
        ] {
            assert!(finds("task", text), "{text}");
        }
        // Digits are part of a word too.
        assert!(!finds("v2", "v20"));
        assert!(!finds("v2", "2v2"));
        assert!(finds("v2", "v2."));
    }

    #[test]
    fn a_name_that_starts_or_ends_with_a_mark_is_a_whole_word_too() {
        assert!(finds("C++", "in C++ and C"));
        assert!(!finds("C++", "C++x"));
        assert!(!finds("C++", "XC++"));
        assert!(finds("--strict", "ley check --strict"));
        assert!(!finds("--strict", "a--strict"));
        assert!(!finds("--strict", "--strictly"));
        assert!(finds(".git", "a/.git/b"));
        assert!(!finds(".git", "a.git"));
        assert!(!finds("QUILLON-409", "QUILLON-4090"));
        assert!(!finds("QUILLON-409", "XQUILLON-409"));
    }

    #[test]
    fn a_name_of_two_words_is_found_across_a_line_break() {
        for text in [
            "the package manager",
            "the package\nmanager",
            "the package \n\t  manager",
            "the PACKAGE\r\nMANAGER",
            "the package\u{a0}manager",
        ] {
            assert!(finds("package manager", text), "{text:?}");
        }
        for text in ["packagemanager", "package_manager", "package-manager"] {
            assert!(!finds("package manager", text), "{text}");
        }
        // A run of spaces in a name counts as one space too.
        assert!(finds("package  manager", "package\nmanager"));
    }

    #[test]
    fn names_that_share_a_first_word_are_each_compared_in_full() {
        let names = [
            "package",
            "package manager",
            "package manager lock",
            "Package",
        ];
        assert_eq!(
            found(&names, "a package manager, and a lock"),
            ["package", "package manager"]
        );
        assert_eq!(
            found(&names, "Package manager lock"),
            [
                "package",
                "package manager",
                "package manager lock",
                "Package"
            ]
        );
    }

    #[test]
    fn a_letter_whose_lower_case_is_two_characters_moves_nothing() {
        // "İ" in lower case is "i" and a dot above. A name after it is still found where it is.
        assert!(finds("Quillon", "İİİ Quillon"));
        assert!(finds("stage", "İİİ STAGE"));
        assert!(!finds("Quillon", "İİİQuillon"));
        assert!(finds("istanbul", "İSTANBUL"));
    }

    #[test]
    fn rows_come_in_the_order_of_the_ledger_each_once() {
        assert_eq!(
            found(
                &["Brimstone", "stage", "Quillon"],
                "Quillon, then Brimstone, then Quillon"
            ),
            ["Brimstone", "Quillon"]
        );
        assert!(found(&["Brimstone", "Quillon"], "nothing here").is_empty());
    }

    #[test]
    fn a_row_with_only_a_command_is_left_out() {
        let ledger = ledger_of(&[
            "[[row]]\nname = \"stage\"\nrun = \"rg -n -F stage src\"\nshows = \"each line with stage\"\n".into(),
            "[[row]]\nname = \"Quillon\"\nis = \"the nightly billing run\"\nsaid = [{ by = \"a tester\", on = 2026-12-08 }]\nrun = \"rg -n -F Quillon docs\"\nshows = \"the line that defines Quillon\"\n".into(),
            definition("Quillon"),
        ]);
        let rows = named(&ledger, "the Quillon stage");
        assert_eq!(rows.len(), 2);
        // The row with both prints its definition, and not its command.
        assert_eq!(
            render(&rows),
            "Quillon is the nightly billing run.\n  Said by a tester on 2026-12-08.\n\n\
             Quillon is what Quillon is.\n  Said by a tester on 2026-12-08.\n"
        );
    }

    #[test]
    fn a_definition_prints_as_ley_show_prints_it() {
        let ledger = ledger_of(&[
            "[[row]]\nname = \"Brimstone\"\nis = \"the batch platform\"\nsaid = [\n  { by = \"maintainer\", on = 2026-11-10 },\n  { by = \"the platform team\", on = 2026-11-11 },\n]\n".into(),
        ]);
        let rows = named(&ledger, "Brimstone");
        assert_eq!(render(&rows), show::render(&rows));
        assert_eq!(
            render(&rows),
            "Brimstone is the batch platform.\n  Said by maintainer on 2026-11-10.\n  Said by the platform team on 2026-11-11.\n"
        );
        assert_eq!(render(&[]), "");
    }
}
