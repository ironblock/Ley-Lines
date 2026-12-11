//! Shapes: the commands `ley check` is willing to run.
//!
//! A shape names a program and the flags a row may pass to it. The shapes are data,
//! in `shapes.toml`, compiled into the binary. A command that fits no shape is
//! shown to readers but never run.

use std::sync::OnceLock;

use serde::Deserialize;

use crate::text::wrap;

const SHAPES: &str = include_str!("shapes.toml");

/// How the results of a command are counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Counts {
    /// Run the command as written. Each line it prints is one result.
    Lines,
    /// Add `--json=stream`. Each line it prints is one result.
    JsonLines,
    /// Add `--json=stream`. Each line is one file; each entry of its `items` is one result.
    JsonItems,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub program: String,
    #[serde(default)]
    pub sub: Option<String>,
    pub about: String,
    pub counts: Counts,
    #[serde(default)]
    pub needs_path: bool,
    /// Flags `ley` adds each time it runs the program. A row never carries them.
    #[serde(default)]
    pub adds: Vec<String>,
    /// Options that take a glob. Here a glob may only leave files out: `!*.md`.
    #[serde(default)]
    pub only_excluding: Vec<String>,
    #[serde(default)]
    pub needs_one_of: Vec<String>,
    #[serde(default)]
    pub no_pattern_with: Vec<String>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub path_options: Vec<String>,
    /// What the program does when it rejects a command, for a row with `rejects`.
    #[serde(default)]
    pub rejection: Option<Rejection>,
}

/// How a program rejects a command: the status it exits with, and how the first
/// line it says on standard error starts. It prints nothing on standard output
/// but white space.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rejection {
    pub status: i32,
    pub opens: Vec<String>,
}

impl Shape {
    /// The shape's name as a reader would type it: `rg`, or `ast-grep outline`.
    pub fn title(&self) -> String {
        match &self.sub {
            Some(sub) => format!("{} {sub}", self.program),
            None => self.program.clone(),
        }
    }
}

#[derive(Deserialize)]
struct File {
    shape: Vec<Shape>,
}

/// Every shape, in the order of `shapes.toml`.
pub fn shapes() -> &'static [Shape] {
    static PARSED: OnceLock<Vec<Shape>> = OnceLock::new();
    PARSED.get_or_init(|| {
        toml::from_str::<File>(SHAPES)
            .expect("shapes.toml is compiled in and must parse")
            .shape
    })
}

/// A command that fits a shape, ready to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// What `ley` runs to count results: the row's command, and the flags `ley` adds.
    pub argv: Vec<String>,
    /// What `ley` runs to see the text a reader would see, when `argv` prints
    /// something else. `None` when `argv` already prints that text.
    pub plain: Option<Vec<String>>,
    pub counts: Counts,
    /// The paths the row names: where to search, and any file an option reads.
    pub paths: Vec<String>,
    /// The shape's name, as `ley shapes` prints it.
    pub title: String,
    /// How the program rejects a command, when the shape says.
    pub rejection: Option<Rejection>,
}

/// Fit `words` to a shape, or say why they fit none.
pub fn plan(words: &[String]) -> Result<Plan, String> {
    let program = words.first().ok_or("the command is empty")?;
    let candidates: Vec<&Shape> = shapes().iter().filter(|s| &s.program == program).collect();
    if candidates.is_empty() {
        return Err(format!("no shape for `{program}`"));
    }
    let shape = match candidates.iter().find(|s| s.sub.is_none()) {
        Some(shape) => shape,
        None => {
            let known: Vec<&str> = candidates.iter().filter_map(|s| s.sub.as_deref()).collect();
            let known = known.join(", ");
            let Some(sub) = words.get(1) else {
                return Err(format!("`{program}` needs a subcommand: {known}"));
            };
            candidates
                .iter()
                .find(|s| s.sub.as_deref() == Some(sub.as_str()))
                .ok_or_else(|| {
                    format!("no shape for `{program} {sub}` (there is one for: {known})")
                })?
        }
    };
    let title = shape.title();
    // Where the row's own flags and paths start: after the program and its subcommand.
    let at = if shape.sub.is_some() { 2 } else { 1 };
    let rest = &words[at..];

    let mut seen: Vec<&str> = Vec::new();
    let mut named_paths: Vec<String> = Vec::new();
    let mut positional: Vec<&str> = Vec::new();
    let mut only_positional = false;
    let mut i = 0;
    while i < rest.len() {
        let word = rest[i].as_str();
        i += 1;
        if only_positional || !word.starts_with('-') || word == "-" {
            positional.push(word);
            continue;
        }
        if word == "--" {
            only_positional = true;
            continue;
        }
        let (name, inline) = match word.split_once('=') {
            Some((name, value)) if word.starts_with("--") => (name, Some(value)),
            _ => (word, None),
        };
        if shape.flags.iter().any(|f| f == name) {
            if inline.is_some() {
                return Err(format!("`{name}` takes no value"));
            }
        } else if shape.options.iter().any(|o| o == name) {
            let value = match inline {
                Some(value) => value,
                None => {
                    let value = rest
                        .get(i)
                        .ok_or_else(|| format!("`{name}` needs a value"))?;
                    i += 1;
                    value.as_str()
                }
            };
            if shape.path_options.iter().any(|o| o == name) {
                inside(value)?;
                named_paths.push(value.to_string());
            }
            if shape.only_excluding.iter().any(|o| o == name) {
                leaves_out(name, value, program)?;
            }
        } else {
            return Err(format!("`{name}` is not in the shape for `{title}`"));
        }
        seen.push(name);
    }

    let has = |names: &[String]| names.iter().any(|n| seen.contains(&n.as_str()));
    if !shape.needs_one_of.is_empty() && !has(&shape.needs_one_of) {
        return Err(format!(
            "`{title}` needs one of: {}",
            shape.needs_one_of.join(", ")
        ));
    }
    let takes_pattern = !shape.no_pattern_with.is_empty() && !has(&shape.no_pattern_with);
    let paths = if takes_pattern {
        if positional.is_empty() {
            return Err(format!("`{title}` needs a pattern"));
        }
        &positional[1..]
    } else {
        &positional[..]
    };
    for path in paths {
        inside(path)?;
    }
    if shape.needs_path && paths.is_empty() {
        return Err(format!(
            "`{title}` needs a path: with none, it reads standard input when that is a pipe"
        ));
    }

    // Added flags go right after the program and its subcommand, before any `--`.
    let mut plain = words.to_vec();
    plain.splice(at..at, shape.adds.iter().cloned());
    let (argv, plain) = match shape.counts {
        Counts::Lines => (plain, None),
        Counts::JsonLines | Counts::JsonItems => {
            let mut argv = plain.clone();
            argv.insert(at, "--json=stream".into());
            (argv, Some(plain))
        }
    };
    named_paths.extend(paths.iter().map(|path| path.to_string()));
    Ok(Plan {
        argv,
        plain,
        counts: shape.counts,
        paths: named_paths,
        title,
        rejection: shape.rejection.clone(),
    })
}

/// A row's glob may only leave files out. A glob that includes files also makes the
/// program search what git ignores and what is hidden, `.git` among it.
///
/// A glob can leave out every file, as `!*` does. That fits: no list of
/// spellings would be complete. See issue 25,
/// "a count of zero that cannot fail".
fn leaves_out(name: &str, glob: &str, program: &str) -> Result<(), String> {
    if glob.starts_with('!') {
        return Ok(());
    }
    if glob.is_empty() {
        return Err(format!(
            "`{name} ''` is an empty glob. It names no files: leave it out"
        ));
    }
    Err(format!(
        "`{name} {glob}` includes files. A glob that includes files also makes \
         `{program}` search what git ignores and what is hidden, `.git` among it, \
         and those are not the same on every machine. Name a path. \
         `{name}` may only leave files out, as in `{name} '!*.md'`"
    ))
}

/// A path in a row is relative and stays inside the glossary's directory.
fn inside(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("a path is empty".into());
    }
    if path == "-" {
        return Err("`-` means standard input, which is not the same for every reader".into());
    }
    if path.starts_with('/') || path.starts_with('\\') || path.contains(':') {
        return Err(format!(
            "`{path}` is not relative: a row's paths start at the glossary's directory"
        ));
    }
    if path.split(['/', '\\']).any(|part| part == "..") {
        return Err(format!("`{path}` leaves the glossary's directory"));
    }
    // In any mix of capitals. On many machines `.GIT` is `.git`, and git itself
    // tracks no path spelled either way. So the answer is the same for every reader.
    if path
        .split(['/', '\\'])
        .any(|part| part.eq_ignore_ascii_case(".git"))
    {
        return Err(format!(
            "`{path}` is inside `.git`, which is not the same in every clone"
        ));
    }
    Ok(())
}

/// A plain-text list of the shapes, for `ley shapes`.
pub fn describe() -> String {
    let mut out = String::new();
    for shape in shapes() {
        out.push_str(&format!("{}\n    {}\n", shape.title(), shape.about));
        if shape.needs_path {
            out.push_str("    needs a path\n");
        }
        let mut adds = shape.adds.clone();
        if matches!(shape.counts, Counts::JsonLines | Counts::JsonItems) {
            adds.push("--json=stream".into());
        }
        if !adds.is_empty() {
            out.push_str(&listed("`ley` adds:", &adds));
        }
        if !shape.needs_one_of.is_empty() {
            out.push_str(&listed("needs one of:", &shape.needs_one_of));
        }
        if !shape.flags.is_empty() {
            out.push_str(&listed("flags:", &shape.flags));
        }
        if !shape.options.is_empty() {
            out.push_str(&listed("options, each with a value:", &shape.options));
        }
        if !shape.only_excluding.is_empty() {
            out.push_str(&listed(
                "a glob may only leave files out, as '!*.md':",
                &shape.only_excluding,
            ));
        }
        if let Some(rejection) = &shape.rejection {
            let opens: Vec<String> = rejection.opens.iter().map(|o| format!("\"{o}\"")).collect();
            out.push_str(&format!(
                "    a rejection: exit status {}, nothing printed but white space, and a first\n        line on standard error that starts {}\n",
                rejection.status,
                opens.join(" or ")
            ));
        }
        out.push('\n');
    }
    out.push_str(
        "Paths are relative and stay inside the glossary's directory, and out of `.git`.\n\
         A command that fits no shape is shown to readers but never run.\n",
    );
    out
}

fn listed(label: &str, words: &[String]) -> String {
    wrap(
        &format!("    {label}"),
        "       ",
        words.iter().map(String::as_str),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fit(command: &str) -> Result<Plan, String> {
        plan(&crate::command::split(command).unwrap())
    }

    #[test]
    fn only_ast_grep_scan_says_what_a_rejection_looks_like() {
        let with: Vec<String> = shapes()
            .iter()
            .filter(|shape| shape.rejection.is_some())
            .map(|shape| shape.title())
            .collect();
        assert_eq!(with, ["ast-grep scan"]);
    }

    #[test]
    fn the_compiled_shapes_parse() {
        assert!(shapes().len() >= 4);
    }

    #[test]
    fn a_flag_is_either_a_flag_or_an_option_never_both() {
        for shape in shapes() {
            for flag in &shape.flags {
                assert!(!shape.options.contains(flag), "{}: {flag}", shape.title());
            }
            for option in shape.path_options.iter().chain(&shape.only_excluding) {
                assert!(
                    shape.options.contains(option),
                    "{}: {option}",
                    shape.title()
                );
            }
        }
    }

    #[test]
    fn an_option_named_for_a_glob_may_only_leave_files_out() {
        // This knows a glob option by its name only. One with another name has to
        // be put in `only_excluding` by whoever adds it.
        for shape in shapes() {
            for option in &shape.options {
                if option == "-g" || option.contains("glob") {
                    assert!(
                        shape.only_excluding.contains(option),
                        "{}: `{option}` takes a glob, and is not in `only_excluding`",
                        shape.title()
                    );
                }
            }
        }
    }

    #[test]
    fn rg_runs_as_written() {
        let plan = fit("rg -n 'interface Stage' src").unwrap();
        // The row's own words, after the flags `ley` adds.
        assert_eq!(
            plan.argv[..5],
            [
                "rg",
                "--no-config",
                "--no-ignore-global",
                "--no-ignore-exclude",
                "--glob=![.][gG][iI][tT]"
            ]
        );
        assert_eq!(plan.argv[5..], ["-n", "interface Stage", "src"]);
        assert_eq!(plan.plain, None);
        assert_eq!(plan.counts, Counts::Lines);
        assert_eq!(plan.paths, ["src"]);
        // A file that an option reads is one of the row's paths too.
        let plan = fit("ast-grep scan -r rules/stage.yml services docs").unwrap();
        assert_eq!(plan.paths, ["rules/stage.yml", "services", "docs"]);
    }

    #[test]
    fn ast_grep_gets_a_json_flag() {
        let plan = fit("ast-grep outline --type interface --match '^Stage$' src").unwrap();
        assert_eq!(plan.argv[..3], ["ast-grep", "outline", "--json=stream"]);
        // The run that shows what a reader would see has no JSON flag.
        let plain = plan.plain.as_ref().unwrap();
        assert!(!plain.iter().any(|word| word.starts_with("--json")));
        assert_eq!(
            plain[plain.len() - 5..],
            ["--type", "interface", "--match", "^Stage$", "src"]
        );
        assert_eq!(plan.counts, Counts::JsonItems);
        // Added flags go before a `--`, so they are read as flags.
        let plan = fit("ast-grep run -p 'foo($A)' -- src").unwrap();
        assert_eq!(plan.argv[..3], ["ast-grep", "run", "--json=stream"]);
        assert_eq!(
            plan.argv[plan.argv.len() - 4..],
            ["-p", "foo($A)", "--", "src"]
        );
    }

    #[test]
    fn a_glob_may_only_leave_files_out() {
        // A glob that leaves files out cannot reach what git ignores or what is hidden.
        let plan = fit("rg -n Stage -g '!*.md' '--glob=!docs' src").unwrap();
        assert_eq!(
            plan.argv[5..],
            ["-n", "Stage", "-g", "!*.md", "--glob=!docs", "src"]
        );
        assert!(fit("ast-grep run -p x --globs '!*.test.js' src").is_ok());
        // `ley` adds one glob of its own, and it leaves out `.git` and nothing else.
        // An ignore file can name `.git` as a path to search. A glob outranks it.
        // The glob matches `.git` in any mix of capitals.
        for shape in shapes() {
            let globs = ["-g", "--glob", "--globs", "--iglob"].map(String::from);
            let added: Vec<&String> = shape
                .adds
                .iter()
                .filter(|word| {
                    globs
                        .iter()
                        .chain(&shape.only_excluding)
                        .any(|name| *word == name || word.starts_with(&format!("{name}=")))
                })
                .collect();
            let leaves_out_git =
                format!("{}=![.][gG][iI][tT]", shape.only_excluding.last().unwrap());
            assert_eq!(added, [&leaves_out_git], "{}", shape.title());
        }
    }

    #[test]
    fn a_command_that_does_not_fit_says_why() {
        for (command, why) in [
            ("cargo test", "no shape for `cargo`"),
            ("ast-grep new rule", "no shape for `ast-grep new`"),
            (
                "ast-grep",
                "`ast-grep` needs a subcommand: run, scan, outline",
            ),
            ("rg --pre cat x src", "`--pre` is not in the shape"),
            ("rg --hidden x src", "`--hidden` is not in the shape"),
            ("rg --no-ignore x src", "`--no-ignore` is not in the shape"),
            ("rg Stage", "needs a path"),
            ("rg --files", "needs a path"),
            ("rg -e Stage", "needs a path"),
            ("rg", "needs a pattern"),
            ("rg Stage /etc", "is not relative"),
            ("rg Stage -", "`-` means standard input"),
            ("rg Stage ../other", "leaves the glossary's directory"),
            ("rg Stage src/../../x", "leaves the glossary's directory"),
            ("rg -n main .git/HEAD", "is inside `.git`"),
            ("rg -n main .GIT/HEAD", "is inside `.git`"),
            ("rg -n main sub/.Git/config", "is inside `.git`"),
            ("rg -l ref -g '*' src", "`-g *` includes files"),
            // `--` is the value of `-e` here, so the flags have not ended.
            ("rg -e -- -g '*' src", "`-g *` includes files"),
            ("rg -l ref -g '' src", "is an empty glob"),
            (
                "rg --files --glob=ley.toml src",
                "`--glob ley.toml` includes files",
            ),
            (
                "ast-grep run -p x --globs '*.js' src",
                "`--globs *.js` includes files",
            ),
            ("rg -g", "`-g` needs a value"),
            ("rg --files=yes src", "takes no value"),
            ("ast-grep run src", "needs one of"),
            ("ast-grep run -p x -U src", "`-U` is not in the shape"),
            ("ast-grep scan src", "needs one of"),
            ("ast-grep scan --rule /tmp/r.yml src", "is not relative"),
        ] {
            let said = fit(command).unwrap_err();
            assert!(said.contains(why), "{command:?} gave {said:?}");
        }
    }
}
