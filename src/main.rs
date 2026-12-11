use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use ley_lines::glossary::{self, Glossary, LoadError, Missing, Row, Stop};
use ley_lines::since::{Change, Found, Stopped};
use ley_lines::text::{count, shown};
use ley_lines::{check, rules, run, shape, show, since, terms};

const THE_FILE: &str = "\
A row is a block of GLOSSARY.toml, or of ley.toml, with one field on each line:

  [[row]]
  name = \"…\"
  is = \"…\"
  said = [{ by = \"…\", on = 2026-11-10 }]

  [[row]]
  name = \"…\"
  run = \"…\"
  shows = \"…\"
  count = 3

  name    the term a reader would look up
  is      what the thing is; it needs `said`
  said    who said so, and when
  run     a command; `ley shapes` lists the commands `ley check` will run
  shows   what kind of thing the command shows, not the thing itself;
          it completes the sentence \"it will show you …\"
  rejects in place of `shows`, when the command's program rejects it:
          what kind of command it rejects, in your words, not the program's;
          it completes the sentence \"It rejects …\"
  count   how many results the command shows: 1 when left out, 0 when the
          command shows nothing
  since, sha    written by `ley since`

A row has `is`, or `run`, or both. `ley rules` prints the rules a glossary follows.";

/// A glossary of facts about one place, each from a named source or a command that shows it.
///
/// The glossary is a file named GLOSSARY.toml, or ley.toml, made of rows. A row says
/// what a thing is and who said so, or it gives a command: "If you run X, it
/// will show you Y." The row stores the command and never its output, so a
/// reader sees the place as it is now. `ley check` runs the commands and
/// reports every row that no longer shows what it says.
#[derive(Parser)]
#[command(name = "ley", version, max_term_width = 100, after_long_help = THE_FILE)]
struct Cli {
    /// The glossary to read. Without this, `ley` looks for GLOSSARY.toml, and for its
    /// older name ley.toml, in the current directory, then in each directory above it
    /// up to the root of the git repository: the nearest directory with an entry named
    /// `.git`, of any kind. It never looks above the root. Where no directory at or above
    /// the current one holds `.git`, it looks in the current directory only. The nearest
    /// directory that holds either name stops the search. If it holds both, `ley` does
    /// not choose between them, and reads no glossary. If the one it holds is neither
    /// a file nor a link to a file, `ley` says what it is and reads no glossary. `ley`
    /// reads at most 1 MiB of a glossary, and reads no glossary that holds more.
    // In 0.1.0 this flag was `--ledger`. That name still works, and the help does not show it.
    #[arg(long, global = true, value_name = "FILE", alias = "ledger")]
    glossary: Option<PathBuf>,

    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print what the glossary says about a name
    ///
    /// With no name, lists every name in the glossary. With a name, prints each
    /// row that has that name. If no row has exactly that name, prints each row
    /// whose name contains it; when those rows carry more than one name, each
    /// name's rows come together under `Rows named "<name>":`, in the order the
    /// names first appear in the glossary. Letter case is ignored. Nothing is run.
    ///
    /// A name of several words needs no quotes: `ley show no stored output`.
    /// The words are always read as one name. To look up two names, run
    /// `ley show` twice.
    Show {
        /// The name to look up
        name: Vec<String>,
    },
    /// Print the definitions whose names appear in a text
    ///
    /// Reads the file at PATH, or standard input when PATH is `-`. For each row with
    /// `is` whose name appears in the text, in the order of the glossary, prints what
    /// `ley show` prints for it: "<name> is <is>.", then one line for each source. A
    /// blank line comes between two definitions. A row with only a command is left out,
    /// and so is the command of a row that has both. Nothing is run, and no word of the
    /// text is printed.
    ///
    /// A name is found as a whole word: with no character of a word just before it or
    /// just after it. A character of a word is a letter, also most Latin letters drawn
    /// in a circle or a square, such as "Ⓐ"; a digit or other number, such as "²"; a
    /// mark, such as an accent written as a character of its own; `_` or another
    /// connector, such as "‿"; or the zero-width joiner or non-joiner. No other
    /// character is: the middle dots "·" and "・" are not. So "task" is not found in
    /// `task_id`, and "stage" is found in `stage.ts`. In a script that does not put
    /// spaces between words, such as Chinese, Japanese or Thai, a run of letters is one
    /// word. So there a name is found only with no character of a word on either side,
    /// as between punctuation or white space.
    ///
    /// A character that Unicode lists as default-ignorable, such as a soft hyphen, a
    /// word joiner or a byte order mark, is passed over, as if the text did not hold it.
    /// So "Quillon" is found where a soft hyphen splits it in two. The joiners above are
    /// not passed over, and nor is the zero-width space: it ends a word, as Thai writes
    /// it between words, and it is not white space.
    ///
    /// A name with a capital letter is found only as written: "API" is not found in
    /// "api". A name in lower case is found in any case, one letter for one letter:
    /// "λόγος" is found in "ΛΌΓΟΣ", and "straße" is not found in "STRASSE". The letters
    /// "i" and the dotless "ı" count as one, so "kil" is found in "kıl". A name that
    /// writes a letter and its accent as one character is not found where the text
    /// writes them as two, and the other way round. Each run of white space counts as
    /// one space, so a name of two words is found across a line break. There is no rule
    /// for plurals: "stage" is not found in "stages", and "API" is not found in "APIs".
    /// A byte that is not UTF-8 is read as U+FFFD, which is not part of a word, and the
    /// bytes of a character cut short are read as one U+FFFD.
    ///
    /// It is meant for a hook: a command that an agent's harness runs at a set step,
    /// such as each read of a file, and whose output it passes to the agent. It is not
    /// a check: a name is found in its plain sense too, and in code. A hook should run
    /// `ley --glossary FILE terms -- PATH`, with the full path of each. Without `--glossary`,
    /// the glossary is found as for every command, from the current directory, not from
    /// PATH. Without `--`, a PATH that starts with `-` is read as an option. A PATH of
    /// `-` means standard input even after `--`, so to read a file named `-`, give `./-`
    /// or its full path. `ley terms` reads all of PATH, so a pipe or a device can make it
    /// wait or read without end. What it prints has no limit, and the glossary itself
    /// names every definition.
    ///
    /// `ley terms` exits with 0, also when no name appears in the text, and when
    /// whatever reads its output stops reading. When `ley` refuses the glossary, it lists
    /// each problem on standard error, prints nothing on standard output, and exits
    /// with 1. It exits with 2 when it finds no glossary or cannot read it, or finds both
    /// GLOSSARY.toml and ley.toml in one directory. It exits with 2 too when it cannot
    /// read PATH: when PATH is not there, is a directory, or may not be read. And it
    /// exits with 2 when it cannot write what it prints, as to a full disk, or when the
    /// command line is wrong. The glossary is read first, so with no glossary, `ley terms -`
    /// does not wait for standard input.
    /// On any code but 0, a hook should pass on nothing, and say so in one line of its
    /// own. It should not pass on standard error, which is written for a person.
    Terms {
        /// The file to read, or `-` for standard input
        #[arg(value_name = "PATH")]
        path: PathBuf,
    },
    /// Run each row's command and compare what it shows with what the row says
    ///
    /// Each row with a command ends in one of five states.
    ///
    /// "holds": the command showed as many results as the row says.
    ///
    /// "differs": it showed a different number.
    ///
    /// "restates": it showed the right number, and the row's `shows` repeats
    /// part of what the command printed. A row says what kind of thing its
    /// command shows. It does not say the thing.
    ///
    /// "could not run": the program is missing or could not start, is too old,
    /// or said it failed. Or it was stopped by a signal, or did not finish
    /// within 60 seconds and was stopped, or printed what `ley` cannot count.
    /// Or it printed more than 16 MiB on standard output or on standard error, and
    /// was stopped. Or its output stayed open for 2 seconds after the program ended.
    /// Or a path the row names is not there, or a link leads it out of the
    /// glossary's directory or into `.git`. Then no program is started.
    ///
    /// "not checked": the command fits no shape, so `ley` did not run it. See
    /// `ley shapes`.
    ///
    /// A row with `rejects` holds when its program rejects the command as
    /// `ley shapes` says a rejection looks: an exit status, nothing printed but
    /// white space, and the start of the first line on standard error. It differs
    /// when the command runs. Any other failure, a program too old for the command
    /// for one, could not run.
    /// `ley` does not check the program's reason.
    ///
    /// A row with no command has nothing to run. It is counted, and it never
    /// fails. A row with `shows` is judged by what its command shows, never by
    /// the command's exit status.
    ///
    /// Commands run in the glossary's directory, with no shell. `ley check` exits
    /// with 0 when every command that ran holds. It exits with 1 when a row
    /// differs, restates or could not run, so a path that is not there gives 1.
    /// It exits with 1 too when `ley` refuses the glossary, and then runs
    /// nothing. It exits with 2 when it finds no glossary, or cannot read it. It
    /// exits with 2 too when it finds both GLOSSARY.toml and ley.toml in one
    /// directory.
    Check {
        /// Also fail when a row is not checked
        #[arg(long)]
        strict: bool,
        /// Also list the rows that hold
        #[arg(short, long)]
        verbose: bool,
    },
    /// Record, for each row, a commit at which it held, and a date
    ///
    /// Walks back through git history from the current commit, along first
    /// parents only, running each row's command as it is written now. For each
    /// row, the walk stops at the newest commit at which the row did not hold,
    /// or at which its program could not start, did not run to its end, or
    /// printed what `ley` cannot count. The walk stops too where the program
    /// printed more than 16 MiB, or where its output stayed open after the program
    /// ended. At an older commit, a program that said it failed counts as a commit
    /// at which the row did not hold. So does a
    /// path that is not there, or that leads out of the glossary's directory or
    /// into `.git`, and so does a glossary's directory that is not there. The
    /// oldest commit the walk reached at which the row held is the one it
    /// found. A row with no date gets that commit and its day, as `sha` and
    /// `since`. The date is the day of the commit's committer date, in UTC, not
    /// of its author date.
    ///
    /// The walk does not enter a branch that a merge commit brought in. So a
    /// row that held on such a branch, and not on the main line just before
    /// the merge, is dated by the merge commit. A row that already records a
    /// commit on that branch then keeps it.
    ///
    /// Each commit's files are put into a temporary directory. No working tree
    /// is registered, none of the repository's hooks run, and your own files
    /// are not touched, apart from the glossary. Git checks the files out as it
    /// would for you: its checkout filters run, and it fetches files that the
    /// clone does not have.
    ///
    /// A row that `ley` does not check keeps what it records. A row that does
    /// not hold at the current commit loses its date and its commit. So does
    /// every checked row when the glossary's directory is not in that commit.
    /// So does a row that names a path that is not in that commit, or a path
    /// that leads, through a link, out of the glossary's directory or into
    /// `.git`. A program that fails there in any other way leaves the row as it
    /// is. For a row that already records a date, what is written turns on
    /// where its commit sits next to the found one, on their days, and on
    /// whether the clone is shallow. Rule 10 in the README gives each case. A
    /// date kept from before can be older than a break that the history shows.
    Since {
        /// Print what would be recorded, and write nothing
        #[arg(long)]
        dry_run: bool,
    },
    /// List the commands `check` will run
    Shapes,
    /// Print the rules a glossary follows
    Rules,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(message) => {
            // A message may quote a file name. None of it is printed raw.
            let lines: Vec<String> = message.lines().map(shown).collect();
            eprintln!("ley: {}", lines.join("\n     "));
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Cmd::Shapes => {
            print!("{}", shape::describe());
            return Ok(ExitCode::SUCCESS);
        }
        Cmd::Rules => {
            print!("{}", rules::describe());
            return Ok(ExitCode::SUCCESS);
        }
        _ => {}
    }

    // When a glossary that the search found cannot be read, no glossary above it is read in
    // its place. The message says so. `ley` reads a glossary it found only if it is still a
    // file once open.
    let found = cli.glossary.is_none();
    let path = locate(cli.glossary)?;
    let loaded = match found {
        true => glossary::load_found(&path),
        false => glossary::load(&path),
    };
    let glossary = match loaded {
        Ok(glossary) => glossary,
        Err(LoadError::Unreadable(why)) if found => {
            return Err(format!("{why}. {}", nearest()));
        }
        Err(LoadError::Unreadable(why)) => return Err(why),
        Err(LoadError::Problems(problems)) => {
            // The path may come from the command line. A line break in it is written out, so
            // it cannot start a line of `ley`'s own.
            let file = shown(&path.display().to_string());
            let mut lines: Vec<String> = problems
                .iter()
                .map(|problem| format!("{file}:{}: {}", problem.line, problem.message))
                .collect();
            lines.push(format!(
                "{} in the glossary. Nothing was run.",
                count(problems.len() as u64, "problem", "problems")
            ));
            // A hook passes on what `ley terms` prints on standard output. From a glossary
            // that `ley` refuses, it must pass nothing. So the problems go to standard error.
            let to_stderr = matches!(cli.command, Cmd::Terms { .. });
            for line in lines {
                match to_stderr {
                    true => eprintln!("{line}"),
                    false => println!("{line}"),
                }
            }
            return Ok(ExitCode::FAILURE);
        }
    };

    match cli.command {
        Cmd::Shapes | Cmd::Rules => unreachable!("handled above"),
        Cmd::Show { name } => Ok(show_rows(&glossary, &name)),
        Cmd::Terms { path } => {
            let rows = named_in(&glossary, &path)?;
            let mut out = std::io::stdout().lock();
            match out
                .write_all(terms::render(&rows).as_bytes())
                .and_then(|()| out.flush())
            {
                Ok(()) => Ok(ExitCode::SUCCESS),
                // Whatever reads the output stopped reading, as `head` does. It has all it
                // wanted.
                Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(ExitCode::SUCCESS),
                Err(e) => Err(format!("standard output: {e}")),
            }
        }
        Cmd::Check { strict, verbose } => {
            let (lines, tally) = check::check(&glossary, verbose, run::LIMIT);
            for line in lines {
                println!("{line}");
            }
            println!("{}", tally.sentence());
            Ok(if tally.ok(strict) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Cmd::Since { dry_run } => record_since(&glossary, dry_run),
    }
}

/// The glossary named on the command line, or the nearest GLOSSARY.toml or ley.toml.
fn locate(named: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(path) = named {
        return Ok(path);
    }
    let here = std::env::current_dir().map_err(|e| format!("no current directory: {e}"))?;
    let found = glossary::find(&here).map_err(|missing| not_found(&here, missing))?;
    Ok(as_seen(&here, &found).to_path_buf())
}

/// A path named the way the reader would name it: relative to where they are, when it is
/// below there. When it is where they are, it is named in full, since a relative name for
/// it would be empty.
fn as_seen<'a>(here: &Path, path: &'a Path) -> &'a Path {
    match path.strip_prefix(here) {
        Ok(below) if !below.as_os_str().is_empty() => below,
        _ => path,
    }
}

/// Where `ley` looked for a glossary and found none, and why it looked no higher.
fn not_found(here: &Path, missing: Missing) -> String {
    let names = either();
    let shown_here = here.display();
    // The file system could not say whether `dir` holds `entry`. `so` says what `ley` did.
    let unsure = |dir: &Path, entry: &str, so: &str, e: std::io::Error| {
        format!(
            "could not say whether {} holds {entry}, so {so}. The file system said: {e}",
            dir.display()
        )
    };
    // `dir` was searched, and holds no glossary.
    let above = "no directory above it was searched";
    // `dir` may hold a glossary under the other name, and that one is not read either.
    let there = "ley reads no glossary in that directory or above it";
    match missing {
        Missing::Nowhere(Stop::Root(root)) if root == here => {
            format!("no {names} in {shown_here}, the repository root")
        }
        Missing::Nowhere(Stop::Root(root)) => format!(
            "no {names} in {shown_here}, in the repository root {}, or in any directory between them",
            root.display()
        ),
        Missing::Nowhere(Stop::Unsure(dir, e)) if dir == here => format!(
            "no {names} in {shown_here}. The file system {}",
            unsure(dir, ".git", above, e)
        ),
        Missing::Nowhere(Stop::Unsure(dir, e)) => format!(
            "no {names} in {shown_here}, in {}, or in any directory between them. The file system {}",
            dir.display(),
            unsure(dir, ".git", above, e)
        ),
        Missing::Nowhere(Stop::Outside) => format!(
            "no {names} in {shown_here}, and no directory at or above it holds .git, so no other directory was searched"
        ),
        Missing::Unsure(dir, name, e) if dir == here => {
            format!("the file system {}", unsure(dir, name, there, e))
        }
        Missing::Unsure(dir, name, e) => format!(
            "no {names} in {shown_here}, or in any directory between it and {}. The file system {}",
            dir.display(),
            unsure(dir, name, there, e)
        ),
        Missing::Both(dir, links) => {
            let both = format!(
                "{} holds both {} and {}",
                dir.display(),
                glossary::NAME,
                glossary::OLDER_NAME
            );
            let links = match links.as_slice() {
                [] => None,
                [link] => Some(format!("{link} is a link")),
                _ => Some("each is a link".to_string()),
            };
            match links {
                None => format!(
                    "{both}. ley does not choose between them, so it reads no glossary. Keep one of them."
                ),
                // A link may lead to the other entry. Neither is read all the same.
                Some(links) => format!(
                    "{both}, and {links}. ley does not choose between them, so it reads no glossary, even when both lead to one file. Keep one of them."
                ),
            }
        }
        Missing::NotAFile { path, link, kind } => {
            let not_a_file = match kind {
                Some(kind) => format!("{kind}, not a file"),
                None => "not a file".to_string(),
            };
            let what = match link {
                None => format!("{} is {not_a_file}", as_seen(here, &path).display()),
                Some(link) => format!(
                    "{} is a link to {}, which is {not_a_file}",
                    as_seen(here, &path).display(),
                    link_text(&link)
                ),
            };
            format!("{what}. {}", nearest())
        }
        Missing::Broken { path, link, error } => {
            let link = format!(
                "{} is a link to {}",
                as_seen(here, &path).display(),
                link_text(&link)
            );
            if error.kind() == std::io::ErrorKind::NotFound {
                // The link may lead to another link, which is there and leads nowhere.
                format!("{link}, and the link leads nowhere. {}", nearest())
            } else {
                format!(
                    "{link}, and the file system could not say what that is. {} The file system said: {error}",
                    nearest()
                )
            }
        }
    }
}

/// The two names `ley` looks for, as a message names them.
fn either() -> String {
    format!("{} or {}", glossary::NAME, glossary::OLDER_NAME)
}

/// Why an entry that the search found and `ley` does not read still stops the search.
fn nearest() -> String {
    format!(
        "It is the nearest {}, so ley reads no glossary above it.",
        either()
    )
}

/// Where a link leads, as one line. The repository holds that text, so a line break in it
/// is written out, and cannot start a line of `ley`'s own.
fn link_text(link: &Path) -> String {
    shown(&link.display().to_string())
}

/// The definitions whose names appear in the file at `path`, or in standard input when
/// `path` is `-`. The glossary is read first, so with no glossary `ley` does not wait on
/// standard input.
fn named_in<'a>(glossary: &'a Glossary, path: &Path) -> Result<Vec<&'a Row>, String> {
    if path.as_os_str() == "-" {
        return terms::read(glossary, std::io::stdin().lock())
            .map_err(|e| format!("standard input: {e}"));
    }
    // A hook passes whatever path it is given. A line break in it is written out, so it
    // cannot start a line of `ley`'s own.
    let name = shown(&path.display().to_string());
    let file = std::fs::File::open(path).map_err(|e| format!("{name}: {e}"))?;
    terms::read(glossary, file).map_err(|e| format!("{name}: {e}"))
}

fn show_rows(glossary: &Glossary, words: &[String]) -> ExitCode {
    if words.is_empty() {
        print!("{}", show::index(glossary));
        return ExitCode::SUCCESS;
    }
    // Most names are several words, and a reader types them without quotes. So the
    // words are one name, always: `ley` does not guess where one name ends.
    let name = words.join(" ");
    let rows = show::select(glossary, &name);
    if rows.is_empty() {
        eprintln!("ley: no row has a name containing \"{}\"", shown(&name));
        return ExitCode::FAILURE;
    }
    print!("{}", show::render(&rows));
    ExitCode::SUCCESS
}

fn record_since(glossary: &Glossary, dry_run: bool) -> Result<ExitCode, String> {
    let walk = since::since(glossary, run::LIMIT)?;
    // The path may come from the command line. A line break in it is written out, so it
    // cannot start a line of `ley`'s own.
    let file = shown(&glossary.path.display().to_string());
    let mut updates = Vec::new();
    let mut could_not_run = 0;
    for entry in &walk.entries {
        let at = format!("{file}:{}: \"{}\"", entry.line, entry.name);
        let recorded = glossary.rows[entry.index]
            .pointer()
            .and_then(|pointer| pointer.since.as_ref());
        let change = since::decide(recorded, &entry.found, walk.shallow);
        match &entry.found {
            Found::NotChecked(why) => match recorded {
                // `ley` cannot run this command, so it cannot say whether the date
                // is right. Another version of `ley` may have recorded it.
                Some(_) => println!(
                    "{at}: not checked: {why}. The date this row carries was not checked either"
                ),
                None => println!("{at}: not checked: {why}"),
            },
            Found::CouldNotRun(why) => {
                could_not_run += 1;
                println!("{at}: could not run: {why}");
            }
            Found::NotNow(why) => {
                let then = match change {
                    Change::Removed => "the recorded date is removed",
                    _ => "nothing recorded",
                };
                println!("{at}: does not hold at the current commit ({why}): {then}");
            }
            Found::Since {
                since,
                commits,
                stopped,
                ..
            } => {
                let sha = since.sha.as_deref().unwrap_or("");
                let reach = match stopped {
                    Stopped::NoOlderCommit => "the oldest commit here".to_string(),
                    _ => format!("held at {}", count(*commits as u64, "commit", "commits")),
                };
                let found = format!("true since at least {} (commit {sha}, {reach})", since.date);
                match &change {
                    Change::New(_) => println!("{at}: {found}: new"),
                    Change::Earlier(_) => println!("{at}: {found}: moved earlier"),
                    Change::Later { broke, .. } => println!(
                        "{at}: {found}: moved later, because the row did not hold at commit {}",
                        broke.sha
                    ),
                    // The date a row keeps may be older than the commit beside it.
                    Change::Unchanged => println!(
                        "{at}: true since at least {} (commit {sha}, {reach}): unchanged",
                        recorded.map_or(since.date, |recorded| recorded.date)
                    ),
                    Change::Commit(kept) => println!(
                        "{at}: true since at least {}: the date is kept, and the commit is now {sha}, the oldest at which the walk found the row to hold",
                        kept.date
                    ),
                    Change::Kept => println!(
                        "{at}: the recorded date is kept: {}",
                        match stopped {
                            Stopped::NoOlderCommit => "this clone holds only part of the history",
                            Stopped::Broke(_) =>
                                "the row is not seen to break at or after the commit it records",
                            Stopped::CouldNotRun { .. } => "the walk could not go further back",
                        }
                    ),
                    Change::Removed | Change::Nothing => {}
                }
                if let Stopped::CouldNotRun { at: commit, why } = stopped {
                    could_not_run += 1;
                    println!(
                        "    the walk stopped at commit {}, where the command could not run: {why}",
                        commit.sha
                    );
                }
            }
        }
        if let Some(update) = change.update() {
            updates.push((entry.index, update));
        }
    }
    if updates.is_empty() {
        println!("Nothing to record.");
    } else if dry_run {
        println!(
            "{} would change.",
            count(updates.len() as u64, "row", "rows")
        );
    } else {
        write(glossary, &updates)?;
        println!(
            "Recorded {} in {file}.",
            count(updates.len() as u64, "row", "rows")
        );
    }
    Ok(if could_not_run == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn write(glossary: &Glossary, updates: &[(usize, Option<glossary::Since>)]) -> Result<(), String> {
    let path = &glossary.path;
    // The updates name rows by their position in the glossary as it was when the walk began.
    // One byte more than that text is enough to see whether the file changed, so `ley`
    // reads no more than that.
    let mut now = Vec::new();
    std::fs::File::open(path)
        .and_then(|file| {
            file.take(glossary.text.len() as u64 + 1)
                .read_to_end(&mut now)
        })
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if now != glossary.text.as_bytes() {
        return Err(format!(
            "{} changed while `ley since` was reading history; nothing was written. Run it again",
            path.display()
        ));
    }
    let text = glossary::record_since(&glossary.text, updates)?;
    // Never write a glossary that `ley` itself would refuse.
    if let Err(problems) = glossary::parse(&text) {
        return Err(format!(
            "recording would break the glossary ({}); nothing was written",
            problems[0].message
        ));
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn since_reads_no_more_of_the_glossary_than_it_needs_before_it_writes() {
        use std::sync::mpsc;
        use std::time::Duration;
        // As if the glossary changed while `ley since` read history. The glossary is now
        // a pipe that gives the same text and one line more, and then waits for ever.
        let holder = tempfile::tempdir().unwrap();
        let path = holder.path().join("ley.toml");
        std::fs::write(
            &path,
            "[[row]]\nname = \"Quillon\"\nis = \"the codename for the nightly billing run\"\nsaid = [{ by = \"maintainer\", on = 2026-11-10 }]\n",
        )
        .unwrap();
        let glossary = glossary::load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .expect("mkfifo runs");
        assert!(made.success());

        // The writer keeps the pipe open until the test ends.
        let (end, ended) = mpsc::channel::<()>();
        let (to, text) = (path.clone(), format!("{}\n", glossary.text));
        std::thread::spawn(move || {
            let mut pipe = std::fs::OpenOptions::new().write(true).open(to).unwrap();
            pipe.write_all(text.as_bytes()).unwrap();
            let _ = ended.recv();
        });
        let (send, answer) = mpsc::channel();
        std::thread::spawn(move || send.send(write(&glossary, &[])).unwrap());
        let said = answer
            .recv_timeout(Duration::from_secs(60))
            .expect("`ley since` read the glossary for over a minute before it wrote");
        assert_eq!(
            said,
            Err(format!(
                "{} changed while `ley since` was reading history; nothing was written. Run it again",
                path.display()
            ))
        );
        drop(end);
    }

    #[test]
    fn when_the_file_system_cannot_say_the_message_says_why() {
        let here = Path::new("/far/down/here");
        let far = Path::new("/far");
        let error = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let said = format!("The file system said: {}", error());
        // Unsure whether a directory holds `.git`: it was searched, and has no glossary.
        assert_eq!(
            not_found(here, Missing::Nowhere(Stop::Unsure(here, error()))),
            format!(
                "no GLOSSARY.toml or ley.toml in /far/down/here. The file system could not say whether /far/down/here holds .git, so no directory above it was searched. {said}"
            )
        );
        assert_eq!(
            not_found(here, Missing::Nowhere(Stop::Unsure(far, error()))),
            format!(
                "no GLOSSARY.toml or ley.toml in /far/down/here, in /far, or in any directory between them. The file system could not say whether /far holds .git, so no directory above it was searched. {said}"
            )
        );
        // Unsure whether a directory holds a glossary: the message names the one it could
        // not look for, and does not say there is none. It says that no glossary in that
        // directory is read, as one may be there under the other name.
        assert_eq!(
            not_found(here, Missing::Unsure(here, glossary::NAME, error())),
            format!(
                "the file system could not say whether /far/down/here holds GLOSSARY.toml, so ley reads no glossary in that directory or above it. {said}"
            )
        );
        assert_eq!(
            not_found(here, Missing::Unsure(far, glossary::OLDER_NAME, error())),
            format!(
                "no GLOSSARY.toml or ley.toml in /far/down/here, or in any directory between it and /far. The file system could not say whether /far holds ley.toml, so ley reads no glossary in that directory or above it. {said}"
            )
        );
    }

    #[test]
    fn a_directory_that_holds_both_names_is_named_with_both() {
        let both = |links| {
            not_found(
                Path::new("/far/down/here"),
                Missing::Both(Path::new("/far"), links),
            )
        };
        assert_eq!(
            both(vec![]),
            "/far holds both GLOSSARY.toml and ley.toml. ley does not choose between them, so it reads no glossary. Keep one of them."
        );
        // A link may lead to the other entry. The message then says which names are links.
        assert_eq!(
            both(vec![glossary::OLDER_NAME]),
            "/far holds both GLOSSARY.toml and ley.toml, and ley.toml is a link. ley does not choose between them, so it reads no glossary, even when both lead to one file. Keep one of them."
        );
        assert_eq!(
            both(vec![glossary::NAME, glossary::OLDER_NAME]),
            "/far holds both GLOSSARY.toml and ley.toml, and each is a link. ley does not choose between them, so it reads no glossary, even when both lead to one file. Keep one of them."
        );
    }
}
