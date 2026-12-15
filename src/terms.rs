//! `ley terms`: the definitions whose names appear in a text.
//!
//! A hook, a command that an agent's harness runs at a set step, can run `ley terms` on
//! each file the agent reads and pass on what it prints. So `ley terms` prints what
//! `ley show` prints for a definition, and a line that says how to see the name's
//! commands, when it has any. It prints nothing else: the glossary's own text, which
//! passed the glossary's text checks, in sentences that `ley` writes. It never prints a
//! word of the text it reads, so that text cannot forge a line. It runs nothing.
//!
//! A name is found as a whole word: with no character of a word just before it or just
//! after it. A character of a word is a letter, a digit or other number, a mark, `_` or
//! another connector, or a joiner (see `in_word`). So in a script that puts no spaces
//! between words, a run of letters is one word. A default-ignorable character,
//! such as a soft hyphen, is passed over, but for three (see `passed_over`). A name
//! with a capital letter is found only as written. A name with none is found in any
//! case, one letter for one letter (see `fold`). Each run of white space counts as one
//! space, in the text and in the name. A name is also found in its plural, as the last
//! word of the name takes it: "s", "es" after "s", "x", "z", "ch" or "sh", and "ies" for a
//! "y" after a letter that is not a vowel. So "stage" is found in "stages", "API" in
//! "APIs", "box" in "boxes", and "glossary" in "glossaries". Some false matches stay: "us"
//! is found in "uses", and "new" in "news".
//!
//! The glossary may hold thousands of names, and the text may be megabytes long. So both
//! are read as tokens: a run of characters of a word, or one other character, with a run
//! of white space as one space. A name is found where its tokens come one after another
//! in the text. A token never splits a run of characters of a word, so a name found this
//! way has none of them just before it or just after it. Only a name that starts or ends
//! with another character needs a look at the token beside it.
//!
//! The names are kept as a tree of tokens. The text is read once, a piece at a time, and
//! is never held whole. At each token, `ley` keeps one walk down the tree for each place
//! where a name may have started, for as long as the tokens that come next agree with
//! it. So the work at each token grows with the longest name that agrees there, not with
//! the number of names, and what `ley` holds grows with the longest name, not with the
//! text.

use std::collections::HashMap;
use std::io::{self, Read};

use crate::glossary::{Glossary, Row};
use crate::show;
use crate::text;

/// The definition rows whose names appear in `text`, in the order of the glossary. A row
/// with only a command is left out, and so is a retired name, a row with `instead`.
pub fn named<'a>(glossary: &'a Glossary, text: &str) -> Vec<&'a Row> {
    let mut finder = Finder::new(glossary);
    finder.feed(text);
    finder.finish()
}

/// The definition rows whose names appear in what `text` gives, in the order of the
/// glossary. The bytes are read as UTF-8, and bytes that are not UTF-8 are read as U+FFFD,
/// as `String::from_utf8_lossy` reads them. The text is read a piece at a time,
/// and is never held whole.
pub fn read(glossary: &Glossary, mut text: impl Read) -> io::Result<Vec<&Row>> {
    let mut finder = Finder::new(glossary);
    let mut buffer = vec![0; 1 << 16];
    // Bytes at the start of `buffer` that begin a character the last read cut off.
    let mut kept = 0;
    loop {
        let read = match text.read(&mut buffer[kept..]) {
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        let end = kept + read;
        let mut rest = &buffer[..end];
        loop {
            match std::str::from_utf8(rest) {
                Ok(valid) => {
                    finder.feed(valid);
                    rest = &[];
                    break;
                }
                Err(e) => {
                    let (valid, after) = rest.split_at(e.valid_up_to());
                    finder.feed(std::str::from_utf8(valid).expect("valid up to here"));
                    match e.error_len() {
                        Some(bad) => {
                            finder.feed("\u{FFFD}");
                            rest = &after[bad..];
                        }
                        // The text ends part way through a character.
                        None if read == 0 => {
                            finder.feed("\u{FFFD}");
                            rest = &[];
                            break;
                        }
                        // The next read may finish the character.
                        None => {
                            rest = after;
                            break;
                        }
                    }
                }
            }
        }
        if read == 0 {
            return Ok(finder.finish());
        }
        kept = rest.len();
        buffer.copy_within(end - kept..end, 0);
    }
}

/// True for a definition of a name in use. A retired name, a row with `instead`, is left
/// out: its name is usually a plain word, and the row would print wherever the word is.
fn live(row: &Row) -> bool {
    row.definition().is_some_and(|d| d.instead.is_empty())
}

/// What `ley terms` prints for the rows: each one's definition as `ley show` prints it,
/// with a blank line between two definitions. A row with only a command adds nothing.
///
/// `ley terms` prints no command. So when the glossary has commands for a name, each
/// definition of that name gets one more line, which says how many: `The glossary also
/// has 2 commands for "<name>", and ley show prints them.` The count is of the rows with a
/// command that `ley show <name>` prints, so letter case is ignored, as `ley show`
/// ignores it. Each definition gets the line, so a definition prints the same in every
/// run, whichever other names the text holds.
///
/// The name sits between quotes, as `ley show` prints it in "Rows named", and the line
/// gives no command to type: a name may hold a quote, a `$` or a leading `-`.
pub fn render(glossary: &Glossary, rows: &[&Row]) -> String {
    let commands = commands(glossary);
    rows.iter()
        .filter_map(|row| {
            let mut out = show::defined(row)?;
            let n = commands
                .get(row.name.to_lowercase().as_str())
                .copied()
                .unwrap_or(0);
            if n > 0 {
                let them = if n == 1 { "it" } else { "them" };
                out.push_str(&format!(
                    "  The glossary also has {} for \"{}\", and ley show prints {them}.\n",
                    text::count(n, "command", "commands"),
                    row.name
                ));
            }
            Some(out)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// How many rows with a command each name has, by its name in lower case. `ley show`
/// ignores letter case in the same way (see `show::select`). One pass over the
/// glossary, so a text that names thousands of names costs no more than one that
/// names one.
fn commands(glossary: &Glossary) -> HashMap<String, u64> {
    let mut commands = HashMap::new();
    for row in &glossary.rows {
        if row.pointer().is_some() {
            *commands.entry(row.name.to_lowercase()).or_insert(0) += 1;
        }
    }
    commands
}

/// True for a character that is part of a word: a letter, a digit or other number, a
/// mark, `_` or another connector, or a joiner. A mark is drawn on the character before
/// it, as an accent written as a character of its own is, or a virama. A name is found
/// only where the text has none of these just before it and just after it.
///
/// In full, a character is part of a word when Rust calls it alphanumeric (Unicode's
/// Alphabetic, and the numbers Nd, Nl and No), when it is a mark (Mn, Mc or Me), when it
/// is a connector (Pc), or when it is the zero-width joiner or non-joiner. Unicode's
/// XID_Continue, the characters that may go on a name in code, holds the marks but Me,
/// the connectors and the joiners. It holds six more characters, which are left out
/// here. Four are middle dots: U+00B7 "·"; U+0387, the Greek semicolon, which NFC
/// writes as U+00B7; and U+30FB "・" and U+FF65 "･", which Japanese writes between
/// words. Two are the symbols "℘" and "℮".
fn in_word(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    c.is_alphanumeric()
        || (unicode_ident::is_xid_continue(c)
            && !matches!(
                c,
                '\u{00B7}' | '\u{0387}' | '\u{30FB}' | '\u{FF65}' | '\u{2118}' | '\u{212E}'
            ))
        // The enclosing marks, which XID_Continue leaves out.
        || matches!(
            c,
            '\u{0488}'..='\u{0489}'
                | '\u{1ABE}'
                | '\u{20DD}'..='\u{20E0}'
                | '\u{20E2}'..='\u{20E4}'
                | '\u{A670}'..='\u{A672}'
        )
}

/// True for a default-ignorable character, such as a soft hyphen, a word joiner,
/// a direction mark or a byte order mark, other than the zero-width space, which ends a
/// word, and the joiners, which are part of one. `ley terms` passes over it, as if the
/// text did not hold it. Text copied from a web page or a word processor may hold one
/// inside a word, and a reader sees the word whole.
///
/// These are the characters of Unicode's Default_Ignorable_Code_Point, but for three. A
/// row of a glossary may hold none of the list. The zero-width space ends a word, as Thai
/// writes it between words. The zero-width joiner and non-joiner are part of a word (see
/// `in_word`): they change how the letters beside them are drawn. This is asked before
/// `in_word`, so a variation selector or a Hangul filler, which `in_word` counts as part
/// of a word, is passed over too.
fn passed_over(c: char) -> bool {
    !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}') && text::not_shown(c)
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

/// True for a capital letter: a letter in upper case, or one that has a lower case of its
/// own, as the title-case "ǅ" has. A name with one is found only as written.
fn capital(c: char) -> bool {
    c.is_uppercase() || lower(c) != c
}

/// `c` with its case folded, as one character: the lower case of its capital. So "Σ", "σ"
/// and the final "ς" are all "σ", and a lower-case name is found in capitals wherever it
/// ends. A letter whose capital is two letters, as the capital of "ß" is "SS", is kept as
/// it is, so "straße" is not found in "STRASSE". One character stays one character, in
/// the name and in the text alike.
///
/// It puts together the letters that Unicode's simple case folding puts together, but for
/// a few sets. Here "I", "i", the dotted "İ" and the dotless "ı" all fold to "i", as
/// Turkish writes the capital of "ı" as "I". So "ıstanbul" is found in "ISTANBUL", and
/// in "istanbul" too, and "kil" is found in "kıl", another word. Simple case folding
/// also puts together three pairs that are kept apart here, as the capital of each
/// letter in them is more than one letter: U+0390 and U+1FD3, two codes for "ΐ";
/// U+03B0 and U+1FE3, two codes for "ΰ"; and the ligatures U+FB05 "ﬅ" and
/// U+FB06 "ﬆ". They are rare.
fn fold(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let mut upper = c.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(capital), None) => lower(capital),
        _ => lower(c),
    }
}

/// Splits a text into tokens, one character at a time. A token is a run of characters of
/// a word, or one other character. A run of white space is one token, a single space. A
/// character that `passed_over` names is in no token.
struct Tokenizer {
    /// The token so far.
    token: String,
    kind: Kind,
    /// How many characters the word so far has.
    length: usize,
    /// The most characters a word may have and still be kept. A longer word is no name's
    /// token, so `ley` does not hold it.
    longest: usize,
}

/// What the token so far is.
#[derive(PartialEq)]
enum Kind {
    Nothing,
    Word,
    Space,
}

impl Tokenizer {
    fn new(longest: usize) -> Tokenizer {
        Tokenizer {
            token: String::new(),
            kind: Kind::Nothing,
            length: 0,
            longest,
        }
    }

    /// Take the next character. `each` is called with each token that it ends: the
    /// token's text, or None for a word longer than `longest`, and whether it is a word.
    fn push(&mut self, c: char, each: &mut impl FnMut(Option<&str>, bool)) {
        if !c.is_ascii() && passed_over(c) {
            return;
        }
        if c.is_whitespace() {
            if self.kind != Kind::Space {
                self.end(each);
                self.kind = Kind::Space;
            }
        } else if in_word(c) {
            if self.kind != Kind::Word {
                self.end(each);
                self.kind = Kind::Word;
            }
            self.length += 1;
            if self.length <= self.longest {
                self.token.push(c);
            }
        } else {
            self.end(each);
            each(Some(c.encode_utf8(&mut [0; 4])), false);
        }
    }

    /// End the token so far, if there is one.
    fn end(&mut self, each: &mut impl FnMut(Option<&str>, bool)) {
        match self.kind {
            Kind::Nothing => return,
            Kind::Space => each(Some(" "), false),
            Kind::Word => each(
                (self.length <= self.longest).then_some(self.token.as_str()),
                true,
            ),
        }
        self.kind = Kind::Nothing;
        self.token.clear();
        self.length = 0;
    }
}

/// The names that `word` is a plural of, as numbers of tokens of `names`. A plural adds
/// "s" ("stages"), or "es" after "s", "x", "z", "ch" or "sh" ("boxes"), or is "ies" where
/// a name ends in "y" after a letter that is not a vowel ("glossaries"). `stem` is room
/// to build a name.
fn plural_stems(names: &Names, word: &str, found: &mut [Option<u32>; 3], stem: &mut String) {
    let id = |stem: &str| match stem.is_empty() {
        true => None,
        false => names.tokens.get(stem).copied(),
    };
    if let Some(base) = word.strip_suffix('s') {
        found[0] = id(base);
    }
    if let Some(base) = word.strip_suffix("es") {
        // The name's own ending may be in capitals, as in "OSes".
        let lower = base.to_lowercase();
        if ["s", "x", "z", "ch", "sh"]
            .iter()
            .any(|end| lower.ends_with(end))
        {
            found[1] = id(base);
        }
    }
    if let Some(base) = word.strip_suffix("ies") {
        if base
            .chars()
            .next_back()
            .map(|c| c.to_ascii_lowercase())
            .is_some_and(|c| c.is_alphabetic() && !matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
        {
            stem.clear();
            stem.push_str(base);
            stem.push('y');
            found[2] = id(stem);
        }
    }
}

/// Where the names found only as written start, in the tree of `Names`.
const AS_WRITTEN: u32 = 0;
/// Where the names with no capital letter start. They are found in any case.
const ANY_CASE: u32 = 1;

/// The names `ley terms` looks for, as a tree of tokens. A name found in any case is
/// kept with its case folded.
struct Names {
    /// Each token that some name has, as a number.
    tokens: HashMap<String, u32>,
    /// From a node of the tree, by a token, to the next node.
    next: HashMap<(u32, u32), u32>,
    /// The names that end at each node, by the order they were added.
    ends: Vec<Vec<usize>>,
    count: usize,
    /// The most characters in a word of any name.
    longest: usize,
}

impl Names {
    fn new() -> Names {
        Names {
            tokens: HashMap::new(),
            next: HashMap::new(),
            ends: vec![Vec::new(), Vec::new()],
            count: 0,
            longest: 0,
        }
    }

    /// Add a name, and return its number: 0 for the first name added, 1 for the next.
    fn add(&mut self, name: &str) -> usize {
        let any_case = !name.chars().any(capital);
        let mut node = match any_case {
            true => ANY_CASE,
            false => AS_WRITTEN,
        };
        let mut folded = String::new();
        let mut each = |token: Option<&str>, word: bool| {
            let token = token.expect("a name's words are all kept");
            let token = match any_case {
                true => {
                    folded.clear();
                    folded.extend(token.chars().map(fold));
                    folded.as_str()
                }
                false => token,
            };
            if word {
                self.longest = self.longest.max(token.chars().count());
            }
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
        };
        let mut tokens = Tokenizer::new(usize::MAX);
        for c in name.chars() {
            tokens.push(c, &mut each);
        }
        tokens.end(&mut each);
        self.ends[node as usize].push(self.count);
        self.count += 1;
        self.count - 1
    }
}

/// What `ley terms` knows part way through a text.
struct Walks {
    /// The nodes that the walks have reached, each with whether it is in the tree of
    /// names found in any case.
    live: Vec<(u32, bool)>,
    /// Where `live` goes at the next token. It is kept to save its memory.
    next: Vec<(u32, bool)>,
    /// The names that ended at the token before with a character that is not part of a
    /// word. Each is found unless this token is part of a word.
    waiting: Vec<usize>,
    /// Whether the token before was part of a word.
    after_word: bool,
    /// Which names were found, by number.
    found: Vec<bool>,
    /// The token with its case folded.
    folded: String,
    /// Room to build a name from a plural.
    stem: String,
}

impl Walks {
    fn new(names: &Names) -> Walks {
        Walks {
            live: Vec::new(),
            next: Vec::new(),
            waiting: Vec::new(),
            after_word: false,
            found: vec![false; names.count],
            folded: String::new(),
            stem: String::new(),
        }
    }

    /// Take the next token of the text: its text, or None for a word that no name has,
    /// and whether it is a word.
    fn step(&mut self, names: &Names, token: Option<&str>, word: bool) {
        if !word {
            for &name in &self.waiting {
                self.found[name] = true;
            }
        }
        self.waiting.clear();
        // Here a name may start, unless it would start with a character that is not part
        // of a word, just after one that is.
        let start = word || !self.after_word;
        self.after_word = word;

        let (as_written, folded) = match token {
            None => (None, None),
            Some(token) => {
                let as_written = names.tokens.get(token).copied();
                self.folded.clear();
                self.folded.extend(token.chars().map(fold));
                let folded = match self.folded == token {
                    true => as_written,
                    false => names.tokens.get(self.folded.as_str()).copied(),
                };
                (as_written, folded)
            }
        };
        // For a word, the stems of its plural forms: a name that ends here is found in its
        // plural. A stem only ever ends a name, so no walk goes on from it.
        let mut plural_as_written = [None; 3];
        let mut plural_folded = [None; 3];
        if let (true, Some(token)) = (word, token) {
            plural_stems(names, token, &mut plural_as_written, &mut self.stem);
            plural_stems(names, &self.folded, &mut plural_folded, &mut self.stem);
        }
        self.next.clear();
        if as_written.is_none()
            && folded.is_none()
            && plural_as_written.iter().all(Option::is_none)
            && plural_folded.iter().all(Option::is_none)
        {
            // No name has this token, so every walk ends here.
            self.live.clear();
            return;
        }
        let roots = [(AS_WRITTEN, false), (ANY_CASE, true)];
        let walks = self
            .live
            .iter()
            .copied()
            .chain(roots.into_iter().filter(|_| start));
        for (node, any_case) in walks {
            let id = match any_case {
                true => folded,
                false => as_written,
            };
            let plurals = match any_case {
                true => plural_folded,
                false => plural_as_written,
            };
            for id in plurals.into_iter().flatten() {
                if let Some(&next) = names.next.get(&(node, id)) {
                    for &name in &names.ends[next as usize] {
                        self.found[name] = true;
                    }
                }
            }
            let Some(&next) = id.and_then(|id| names.next.get(&(node, id))) else {
                continue;
            };
            self.next.push((next, any_case));
            let ends = &names.ends[next as usize];
            match word {
                true => {
                    for &name in ends {
                        self.found[name] = true;
                    }
                }
                // A name that ends with a character that is not part of a word may not
                // have a character of a word just after it.
                false => self.waiting.extend(ends),
            }
        }
        std::mem::swap(&mut self.live, &mut self.next);
    }

    /// The text has ended. A name that was waiting on the next token is found.
    fn end(&mut self) {
        for &name in &self.waiting {
            self.found[name] = true;
        }
        self.waiting.clear();
    }
}

/// Finds the definitions whose names appear in a text, given a piece at a time.
struct Finder<'a> {
    glossary: &'a Glossary,
    names: Names,
    /// Each name with a definition, and its number in `names`. Several rows may share it.
    index: HashMap<&'a str, usize>,
    tokens: Tokenizer,
    walks: Walks,
}

impl<'a> Finder<'a> {
    fn new(glossary: &'a Glossary) -> Finder<'a> {
        let mut index = HashMap::new();
        let mut names = Names::new();
        for row in glossary.rows.iter().filter(|row| live(row)) {
            if !index.contains_key(row.name.as_str()) {
                index.insert(row.name.as_str(), names.add(&row.name));
            }
        }
        Finder {
            glossary,
            // A word may be a name's last word and a plural suffix, so keep three more characters.
            tokens: Tokenizer::new(names.longest + 3),
            walks: Walks::new(&names),
            names,
            index,
        }
    }

    /// Read the next piece of the text.
    fn feed(&mut self, text: &str) {
        let mut each = |token: Option<&str>, word| self.walks.step(&self.names, token, word);
        for c in text.chars() {
            self.tokens.push(c, &mut each);
        }
    }

    /// The text has ended: the rows whose names it holds, in the order of the glossary.
    fn finish(mut self) -> Vec<&'a Row> {
        self.tokens
            .end(&mut |token, word| self.walks.step(&self.names, token, word));
        self.walks.end();
        self.glossary
            .rows
            .iter()
            .filter(|row| live(row) && self.walks.found[self.index[row.name.as_str()]])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glossary::{self, Glossary};
    use std::path::PathBuf;

    /// A definition row with this name.
    fn definition(name: &str) -> String {
        format!(
            "[[row]]\nname = \"{name}\"\nis = \"what {name} is\"\nsaid = [{{ by = \"a tester\", on = 2026-12-08 }}]\n"
        )
    }

    fn glossary_of(blocks: &[String]) -> Glossary {
        let text = blocks.join("\n");
        let rows = glossary::parse(&text).expect("the test's glossary is valid");
        Glossary {
            path: PathBuf::from("GLOSSARY.toml"),
            text,
            rows,
        }
    }

    /// The names of the rows `ley terms` finds in `text`, in the order it prints them.
    fn found(names: &[&str], text: &str) -> Vec<String> {
        let blocks: Vec<String> = names.iter().map(|name| definition(name)).collect();
        let glossary = glossary_of(&blocks);
        named(&glossary, text)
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
    fn a_name_in_lower_case_is_found_in_capitals_wherever_it_ends() {
        // Greek writes a final sigma, "ς", at the end of a word. Its capital is "Σ", as for
        // "σ" anywhere else.
        for text in ["λόγος", "Λόγος", "ΛΌΓΟΣ", "the ΛΌΓΟΣ ΛΌΓΟΙ"] {
            assert!(finds("λόγος", text), "{text}");
        }
        assert!(finds("σοφός", "ΣΟΦΌΣ"));
        // The micro sign's capital is the Greek capital mu.
        assert!(finds("µs", "ΜS"));
        // The capital of the dotless "ı" is "I".
        assert!(finds("ıstanbul", "ISTANBUL"));
        // So "i" and "ı" count as one letter, though they are two in Turkish.
        // `docs/terms.md` says so.
        assert!(finds("kil", "kıl"));
        assert!(finds("kıl", "kil"));
        // A name in capitals is still found only as written.
        assert!(finds("ΛΌΓΟΣ", "ΛΌΓΟΣ"));
        assert!(!finds("ΛΌΓΟΣ", "λόγος"));
    }

    #[test]
    fn a_letter_whose_capital_is_two_letters_is_not_found_in_capitals() {
        // One letter is compared with one letter. `docs/terms.md` says so.
        assert!(!finds("straße", "STRASSE"));
        assert!(finds("straße", "Straße"));
        assert!(!finds("ﬁle", "FILE"));
    }

    #[test]
    fn any_capital_letter_makes_a_name_found_only_as_written() {
        // A capital with no lower case of its own counts too.
        assert!(finds("𝐀pi", "the 𝐀pi"));
        assert!(!finds("𝐀pi", "the 𝐀PI"));
        // So does a letter in title case.
        assert!(finds("ǅemal", "ǅemal"));
        assert!(!finds("ǅemal", "ǆemal"));
    }

    #[test]
    fn a_name_is_found_with_s_or_es_added() {
        assert!(finds("stage", "two stages"));
        assert!(finds("stage", "STAGES"));
        assert!(finds("box", "three boxes."));
        assert!(finds("API", "the APIs"));
        // A name with a capital is found only as written, so only a lower-case "s" counts.
        assert!(!finds("API", "the APIS"));
        // "es" follows only "s", "x", "z", "ch" and "sh".
        assert!(!finds("stag", "stages"));
        assert!(!finds("mod", "modes"));
        assert!(!finds("pip", "pipes"));
        assert!(!finds("do", "does"));
        assert!(finds("class", "classes"));
        assert!(finds("buzz", "buzzes"));
        assert!(finds("batch", "batches"));
        assert!(finds("dish", "dishes"));
        assert!(finds("OS", "two OSes"));
        assert!(finds("SSH", "the SSHes"));
        // "ies" follows a "y" after a letter that is not a vowel.
        assert!(finds("glossary", "all glossaries"));
        assert!(finds("query", "QUERIES"));
        assert!(finds("package registry", "two package registries"));
        assert!(finds("Registry", "the Registries"));
        assert!(!finds("key", "keies"));
        assert!(!finds("toy", "toies"));
        assert!(!finds("glossar", "glossaries"));
        assert!(!finds("2y", "2ies"));
        // Some false matches stay.
        assert!(finds("us", "uses"));
        assert!(finds("new", "news"));
        assert!(!finds("API", "the apis"));
        assert!(finds("Quillon", "the Quillons"));
        // A name of two words takes the plural on its last word.
        assert!(finds("package manager", "all package managers"));
        assert!(finds("package manager", "all Package\nManagers"));
        assert!(!finds("package manager", "all packages manager"));
        assert!(finds("Package Manager", "the Package Managers"));
        // Nothing else is added, and a plural is still not part of a longer word.
        assert!(!finds("stage", "stagely"));
        assert!(!finds("stage", "stages_id"));
        assert!(!finds("stage", "substages"));
        assert!(!finds("stage", "stageses"));
        // A name that ends with a character that is not part of a word takes no plural.
        assert!(!finds("c++", "c++s"));
        assert!(finds("stage", "stage-s"));
    }

    #[test]
    fn a_retired_name_is_left_out() {
        let text = "[[row]]\nname = \"task\"\nis = \"not used\"\nsaid = [{ by = \"a\", on = 2026-12-11 }]\ninstead = [\"drill\"]\n\n[[row]]\nname = \"drill\"\nis = \"a test case\"\nsaid = [{ by = \"a\", on = 2026-12-11 }]\n";
        let glossary = glossary_of(&[text.to_string()]);
        let names: Vec<_> = named(&glossary, "a task and a drill")
            .into_iter()
            .map(|row| row.name.clone())
            .collect();
        assert_eq!(names, ["drill"]);
    }

    #[test]
    fn a_name_is_found_only_as_a_whole_word() {
        // A letter, a digit or `_` on either side: not found.
        for text in [
            "task_id", "_task", "tasked", "subtask", "task2", "2task", "taské", "étask", "taskя",
            "中task",
        ] {
            assert!(!finds("task", text), "{text}");
        }
        // A combining mark is part of the word it is drawn on: an accent written as a
        // character of its own, a virama, a mark that encloses a letter.
        assert!(!finds("cafe", "the cafe\u{301} opens"));
        assert!(!finds("tude", "e\u{301}tude"));
        assert!(!finds("hin", "hin\u{94d}di"));
        assert!(!finds("task", "task\u{20dd}"));
        assert!(!finds("task", "\u{301}task"));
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
        assert!(!finds("task", "task²"));
        // A plural is a whole word too: see `a_name_is_found_with_s_or_es_added`.
        // So are `_` and the other connectors, and the joiners that some scripts need.
        for text in ["task‿x", "task＿", "task\u{200d}", "\u{200c}task"] {
            assert!(!finds("task", text), "{text:?}");
        }
    }

    #[test]
    fn a_middle_dot_is_not_part_of_a_word() {
        // Japanese writes "・" between words, and half-width text writes "･".
        assert!(finds("コーヒー", "コーヒー・ブレイク"));
        assert!(finds("ﾌﾞﾚｲｸ", "ｺｰﾋｰ･ﾌﾞﾚｲｸ"));
        // Greek writes "·" as its semicolon. U+0387 is its own code for it, and NFC
        // writes U+0387 as U+00B7.
        assert!(finds("λόγος", "ὁ λόγος· ἀλλά"));
        assert!(finds("λόγος", "ὁ λόγος\u{387} ἀλλά"));
        // So Catalan, which writes "·" inside a word, has two words there.
        // `docs/terms.md` says so.
        assert!(finds("lecció", "col·lecció"));
        assert!(finds("col·lecció", "la col·lecció"));
        // Unicode lets a name in code hold "℘" and "℮" too. They are not part of a word.
        assert!(finds("task", "℘task℮"));
    }

    #[test]
    fn a_default_ignorable_character_is_passed_over() {
        // A soft hyphen, a word joiner, a byte order mark, a direction mark, a variation
        // selector, a Hangul filler. Text copied from a web page or a word processor may
        // hold them inside a word, and a reader sees the word whole. The last two are
        // marks and letters to Unicode, and are passed over all the same.
        for c in [
            '\u{ad}', '\u{2060}', '\u{feff}', '\u{200e}', '\u{fe0f}', '\u{3164}',
        ] {
            let text = format!("the Quil{c}lon run");
            assert_eq!(found(&["Quil", "Quillon"], &text), ["Quillon"], "{text:?}");
        }
        assert!(finds("Quillon", "Qu\u{ad}il\u{ad}\u{2060}lon"));
        // A byte order mark at the start of a file does not touch the first name.
        assert!(finds("Quillon", "\u{feff}Quillon run"));
        // A character that is passed over does not end a word either.
        assert!(!finds("task", "task\u{ad}id"));
        // The zero-width space ends a word, as Thai writes it between words.
        assert_eq!(
            found(&["Quil", "Quillon"], "the Quil\u{200b}lon run"),
            ["Quil"]
        );
        // The joiners are part of a word, as above.
        assert!(found(&["Quil", "Quillon"], "the Quil\u{200d}lon run").is_empty());
        assert!(found(&["Quil", "Quillon"], "the Quil\u{200c}lon run").is_empty());
    }

    #[test]
    fn a_run_of_letters_in_a_script_with_no_spaces_is_one_word() {
        // Japanese puts no space between words. `docs/terms.md` says so.
        assert!(!finds("コーヒー", "コーヒーを飲む"));
        assert!(finds("コーヒー", "「コーヒー」を飲む"));
        assert!(!finds("task", "用task做"));
        assert!(finds("task", "用「task」做"));
    }

    #[test]
    fn a_name_is_found_only_as_its_letters_are_written() {
        // "é" as one character, or as "e" and a combining accent. The two look alike, and
        // `ley` compares characters. `docs/terms.md` says so.
        assert!(finds("café", "the café opens"));
        assert!(!finds("café", "the cafe\u{301} opens"));
        assert!(finds("cafe\u{301}", "the cafe\u{301} opens"));
        assert!(!finds("cafe\u{301}", "the café opens"));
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
        // At the very start of the text, and at its very end.
        assert!(finds(".git", ".git/b"));
        assert!(finds(".git", ".git"));
        assert!(!finds(".git", "x.git"));
        assert!(finds("C++", "in C++"));
        assert!(finds("C++", "C++"));
        assert!(!finds("C++", "in C++x"));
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
    fn a_word_longer_than_any_name_is_not_kept_and_not_cut() {
        // `ley` keeps no more of a word than the longest word of a name. A longer word is
        // not found by what it starts with.
        assert!(finds("Quil", "the Quil run"));
        assert!(!finds("Quil", "the Quillon run"));
        assert!(!finds("Quil", "Quillon"));
        let long = "x".repeat(10_000);
        assert!(finds("Quil", &format!("{long} Quil {long}")));
        assert!(!finds("Quil", &format!("Quil{long}")));
    }

    /// Gives `bytes` one at a time, and says it was interrupted before each one.
    struct Trickle<'a> {
        bytes: &'a [u8],
        interrupted: bool,
    }

    impl Read for Trickle<'_> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.interrupted = !self.interrupted;
            if self.interrupted {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let Some((&first, rest)) = self.bytes.split_first() else {
                return Ok(0);
            };
            buffer[0] = first;
            self.bytes = rest;
            Ok(1)
        }
    }

    #[test]
    fn a_text_read_in_pieces_is_read_as_one() {
        let glossary = glossary_of(&[
            definition("Quillon"),
            definition("Brimstone"),
            definition("λόγος"),
            definition("package manager"),
            definition("C++"),
        ]);
        let texts: [&[u8]; 8] = [
            b"Quillon and Brimstone",
            // A soft hyphen is two bytes, which a read may cut in two.
            "Quil\u{ad}lon".as_bytes(),
            "the ΛΌΓΟΣ, the package\n manager".as_bytes(),
            b"Quil\xfflon \xffBrimstone\xc3",
            // A character that the last bytes cut off counts as one that is not a letter.
            b"in C++ and Brimstone\xe2\x82",
            // Cut in two by a read, "\xc3\xa9" is still "e" with an accent, a letter.
            b"Brimstone\xc3\xa9",
            b"",
            b"\xff\xfe\xc3",
        ];
        for bytes in texts {
            let whole = named(&glossary, &String::from_utf8_lossy(bytes));
            let trickled = read(
                &glossary,
                Trickle {
                    bytes,
                    interrupted: false,
                },
            )
            .expect("a trickle gives every byte");
            assert_eq!(
                render(&glossary, &trickled),
                render(&glossary, &whole),
                "{bytes:?}"
            );
            assert_eq!(
                render(&glossary, &read(&glossary, bytes).unwrap()),
                render(&glossary, &whole),
                "{bytes:?}"
            );
        }
        let rows = |bytes: &[u8]| -> Vec<String> {
            read(
                &glossary,
                Trickle {
                    bytes,
                    interrupted: false,
                },
            )
            .unwrap()
            .into_iter()
            .map(|row| row.name.clone())
            .collect()
        };
        assert_eq!(rows(b"in C++ and Brimstone\xe2\x82"), ["Brimstone", "C++"]);
        assert!(rows(b"Brimstone\xc3\xa9").is_empty());
        assert_eq!(rows(b"Quil\xfflon \xffBrimstone\xc3"), ["Brimstone"]);
        assert_eq!(rows("Quil\u{ad}lon".as_bytes()), ["Quillon"]);
    }

    #[test]
    fn rows_come_in_the_order_of_the_glossary_each_once() {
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
        let glossary = glossary_of(&[
            "[[row]]\nname = \"stage\"\nrun = \"rg -n -F stage src\"\nshows = \"each line with stage\"\n".into(),
            "[[row]]\nname = \"Quillon\"\nis = \"the nightly billing run\"\nsaid = [{ by = \"a tester\", on = 2026-12-08 }]\nrun = \"rg -n -F Quillon docs\"\nshows = \"the line that defines Quillon\"\n".into(),
            definition("Quillon"),
        ]);
        let rows = named(&glossary, "the Quillon stage");
        assert_eq!(rows.len(), 2);
        // The row with both prints its definition, and not its command. Each definition
        // of the name says that the command is there.
        assert_eq!(
            render(&glossary, &rows),
            "Quillon is the nightly billing run.\n  Said by a tester on 2026-12-08.\n  \
             The glossary also has 1 command for \"Quillon\", and ley show prints it.\n\n\
             Quillon is what Quillon is.\n  Said by a tester on 2026-12-08.\n  \
             The glossary also has 1 command for \"Quillon\", and ley show prints it.\n"
        );
    }

    #[test]
    fn the_commands_are_counted_as_ley_show_finds_them() {
        // `ley show` ignores letter case, and does not count a name that only contains
        // this one.
        let glossary = glossary_of(&[
            "[[row]]\nname = \"stage\"\nrun = \"rg -n -F stage src\"\nshows = \"each line with stage\"\n".into(),
            "[[row]]\nname = \"Stage\"\nrun = \"rg -n -F Stage src\"\nshows = \"each line with Stage\"\n".into(),
            "[[row]]\nname = \"stage count\"\nrun = \"rg -c -F stage src\"\nshows = \"how many\"\n".into(),
            definition("stage"),
        ]);
        let rows = named(&glossary, "a stage");
        assert_eq!(
            render(&glossary, &rows),
            "stage is what stage is.\n  Said by a tester on 2026-12-08.\n  \
             The glossary also has 2 commands for \"stage\", and ley show prints them.\n"
        );
    }

    #[test]
    fn a_definition_prints_the_same_whichever_names_the_text_holds() {
        // "API" is found only as written, and "api" in any case. So the text "api" finds
        // only the second row, and the text "API" finds both.
        let glossary = glossary_of(&[
            definition("API"),
            definition("api"),
            "[[row]]\nname = \"api\"\nrun = \"rg -n -F api src\"\nshows = \"each line with api\"\n"
                .into(),
        ]);
        let line = "  The glossary also has 1 command for";
        let alone = render(&glossary, &named(&glossary, "api"));
        let both = render(&glossary, &named(&glossary, "API"));
        assert_eq!(alone.matches(line).count(), 1);
        assert_eq!(both.matches(line).count(), 2);
        assert!(both.ends_with(&alone), "{both}");
    }

    #[test]
    fn the_count_is_what_ley_show_prints_for_each_name_here() {
        let text = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("GLOSSARY.toml"),
        )
        .unwrap();
        let glossary = glossary_of(&[text]);
        let commands = commands(&glossary);
        for row in &glossary.rows {
            let shown = show::select(&glossary, &row.name)
                .iter()
                .filter(|row| row.pointer().is_some())
                .count() as u64;
            let counted = commands.get(&row.name.to_lowercase()).copied().unwrap_or(0);
            assert_eq!(counted, shown, "{}", row.name);
        }
    }

    #[test]
    fn a_definition_prints_as_ley_show_prints_it() {
        let glossary = glossary_of(&[
            "[[row]]\nname = \"Brimstone\"\nis = \"the batch platform\"\nsaid = [\n  { by = \"maintainer\", on = 2026-11-10 },\n  { by = \"the platform team\", on = 2026-11-11 },\n]\n".into(),
        ]);
        let rows = named(&glossary, "Brimstone");
        assert_eq!(render(&glossary, &rows), show::render(&rows));
        assert_eq!(
            render(&glossary, &rows),
            "Brimstone is the batch platform.\n  Said by maintainer on 2026-11-10.\n  Said by the platform team on 2026-11-11.\n"
        );
        assert_eq!(render(&glossary, &[]), "");
    }
}
