# Ley Lines

[![ci](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml/badge.svg)](https://github.com/ironblock/Ley-Lines/actions/workflows/ci.yml)

Ley Lines is a glossary of facts about one place: a repository, an organization, a pipeline.

Ley Lines is written for a reader who was never in the room. That reader may be a new colleague. More often it is an agent that starts every session knowing nothing about the place.

Each fact is a row. A row says what a thing is and who said so, or it gives a command:

> If you run X, it will show you Y.

Or the program rejects the command, and the row says so with `rejects` (see [A command its program rejects](#a-command-its-program-rejects)).

The row stores the command. It never stores what the command printed. So what a reader sees is the place as it is now, not as it was when the row was written. When a command stops showing what its row says, `ley check` reports the row.

To install `ley`, see [Building](#building). To start a glossary, write rows like the ones in the section "An example" in a file named `GLOSSARY.toml`, and run `ley check` in its directory. [The file](#the-file) says what a row may hold.

## An example

[`examples/pipeline`](examples/pipeline) is a small invented place. It holds a nightly billing run with three stages and the config keys it declares, a glossary page in `docs`, and two package manifests. Three rows of [its `GLOSSARY.toml`](examples/pipeline/GLOSSARY.toml):

```toml
[[row]]
name = "Quillon"
is = "the codename for the nightly billing run"
said = [{ by = "maintainer", on = 2026-11-10 }]

[[row]]
name = "Quillon"
run = "rg -n -F Quillon docs/glossary.md"
shows = "the line of the glossary page that defines Quillon"

[[row]]
name = "stage"
run = "rg -n -F '[stage.' pipeline.toml"
shows = "the name of each stage of the billing run, in the order they run"
count = 3
```

A reader asks what the glossary holds, then asks about one name:

```console
$ cd examples/pipeline
$ ley show
Quillon          what it is, how to see it
Brimstone        what it is
stage            how to see it
platform         how to see it
QUILLON-409      how to see it
package manager  how to see it
cutoff_hour      how to see it

$ ley show quillon
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.

If you run
    rg -n -F Quillon docs/glossary.md
it will show you the line of the glossary page that defines Quillon: 1 result.
```

Nothing was run. The reader now knows what Quillon is, who said so, and where to look. Whether to look is the reader's decision.

Whoever keeps the place runs the commands:

```console
$ cd examples/pipeline
$ ley check
9 rows: 7 hold, 2 have no command.
```

Then someone removes the `publish` stage from `pipeline.toml`, and tells nobody:

```text
$ ley check
GLOSSARY.toml:20: differs: "stage": the row says 3 results, the command showed 2
    rg -n -F '[stage.' pipeline.toml
GLOSSARY.toml:31: differs: "platform": the row says 3 results, the command showed 2
    rg -n '^platform' pipeline.toml
9 rows: 5 hold, 2 differ, 2 have no command.
```

A paragraph of documentation would still say three stages. A reader who runs the row's command sees two.

Moving the file that holds `interface Stage` changes nothing, with two limits. The file must stay under `services`. Neither the file nor a directory above it may be hidden or ignored.

The row that finds the interface runs `ast-grep outline`, which lists the interfaces that the files under `services` export. The row keeps the one named `Stage`.

For a row with `shows`, `ley check` compares one number: how many results a command shows. So `ley check` catches a thing that was removed, renamed or duplicated. `ley check` does not catch a thing that changed inside.

If a field of `Stage` changes its type, the row still holds, and its command shows the new type. A row points at a thing. A row does not describe it.

A definition is different. No command stands behind "Quillon is the codename for the nightly billing run", so nothing can check it. For this reason, a definition carries its sources and their dates.

## The rules

A glossary follows ten rules. `ley` keeps some of them by refusing a glossary that breaks them. And `ley check` reports a row that breaks others: a row that restates, is not checked, or could not run. No program can keep some of them.

Each reason `ley` refuses a glossary, a *refusal*, has a fixture in [`fixtures`](fixtures): a small file that earns that refusal and says why.

1. **show, do not state.** A row gives a command that shows the thing, and says only what kind of thing the command shows. "The package manager this directory declares" stays true when the version changes. A sentence that names the version does not, and the row would go on holding.

    `ley check` reports a row whose `shows` or `rejects` repeats a value or a phrase that its command printed or its program said. `ley check` reads a word as a run of characters between white space. `ley check` leaves out any character at either end that is not a letter or a digit. So it reads `@angular` as `angular`.

    A value is such a word with a digit from 0 to 9, a capital letter, or one of `@ = / _` in it, such as `yarn@4.1.0`. A value is found only in the letter case it is written in. A phrase is two words in a row, each made only of letters and at least four long, and it is found in any case. A value or a phrase is found only where no letter or digit touches either end, so `Retry` is not found in `RetryPolicy`.

    A value that is part of a word of the command or the name, in any letter case, does not count. Nor does a phrase count when each of its two words is part of a word of the command or the name. Here too, letter case does not matter. So `ley check` does not find one plain word, such as `yarn`, and it cannot find a paraphrase.

    `ley check` does not look for a value of fewer than four characters, such as `30` or `v2`. A short number is in every list of line numbers that a search prints.
2. **no stored output.** Nothing a command printed is kept in a row: no value, no file position, no line number, no matched text. Those are the first things to go out of date.
3. **a command or a source.** Every sentence in a glossary is either what a command shows, or what a named source said on a date. Some facts have no command: what a codename means, why a choice was made. Those rows say who said so, and when.
4. **no grades.** A glossary records who said a thing and when. A glossary does not rank its sources or assign a level of trust.

    The reader can count the sources and weigh them. An agent is a source like any other, and is named as one.
5. **no instructions.** A row states a fact and leaves the reader to decide whether to run anything. The author writes the parts of a row and `ley` writes the sentence, so a row cannot become "check this first".
6. **one field per line.** Each field of a row is on a line of its own. So:
    - a change to one field is one changed line.
    - a review comment can sit on one field.
    - two people can change two fields of a row without a conflict.
7. **the same for every reader.** A command has no shell syntax and only relative paths, so it shows every reader the same thing. `rg Stage` breaks this rule: with no path, `rg` searches standard input when that is a pipe.
8. **exact name, wide search.** A command names the thing exactly and searches as much of the place as it can. Then it still finds the thing after a file moves.
9. **fail loud.** A row that could not be run is reported as such. The row is never counted as holding, and never passed over.
10. **earliest known.** A row may carry a commit at which it held, and a date. `ley since` walks back through history from the current commit, along first parents.

    For each row, the walk stops at the newest commit at which the row did not hold. The oldest commit it reached at which the row held is the found commit.

    So for a row that held, broke and held again, the found commit is from after the break. What the row then records turns on what it recorded before. This table gives each case, as `decide` in `src/since.rs` has it. The first case that fits is the one that applies.

    | Case | The row then records |
    | --- | --- |
    | The row is not checked: its command fits no shape, or it has `rejects` and its shape does not say what a rejection looks like. | what it recorded before |
    | The row does not hold at the current commit. Its command shows something else, or a path it names, or the glossary's directory, is not in that commit. Or that path, through a link, leads out of the glossary's directory or into `.git`. | no date and no commit |
    | Its program fails at the current commit in any other way. | what it recorded before |
    | It records no date. | the found commit and its day |
    | It records the found commit. | what it recorded before |
    | It records an older commit. The walk stopped at that commit, or at a newer one, because the row did not hold there. | the found commit and its day |
    | It records an older commit, in any other case. | what it recorded before |
    | It records a newer commit, and the found commit's day is not after the recorded date. | the found commit and its day |
    | It records a newer commit, and the found commit's day is after the recorded date. | the found commit, beside the recorded date |
    | Its commit cannot be placed, and the clone is shallow. | what it recorded before |
    | Its commit cannot be placed, and the found commit's day is before the recorded date. | the found commit and its day |
    | Its commit cannot be placed, in any other case. | the found commit, beside the recorded date |

    One commit is older than another when it is an ancestor of it. A recorded commit cannot be placed when the row has no `sha`, or when that commit is neither the found commit, nor older, nor newer. A squash, a shallow clone or another line of the history can do this. In a full clone, a date kept from before can be older than a break that the history shows.

    A shallow clone may not have the recorded commit. A full clone has it, and may show that the row broke after it. So a shallow clone leaves such a row as it is, and says why ([#46](https://github.com/ironblock/Ley-Lines/issues/46)).

    Days are committer days, in UTC, and they need not grow along the history. The output's "moved earlier" and "moved later" name cases of the table, not what the dates did. With days out of order, or of the same day, the date can move the other way, or stay.

    At an older commit, the walk stops where the program could not start, did not run to its end, or printed what `ley` cannot count. The walk stops too where the program printed more than 16 MiB, or where its output stayed open after the program ended.

    Nothing is then known of the row at that commit, so it is not a commit at which the row did not hold. A program that said it failed there counts as a commit at which the row did not hold. So does a path or a glossary's directory that was not there yet. So does a path that led out of the glossary's directory or into `.git`.

## The file

A glossary is a TOML file named `GLOSSARY.toml`, or `ley.toml`, its older name. Its commands run in the directory that holds it.

```toml
[[row]]
name = "…"
is = "…"
said = [{ by = "…", on = 2026-11-10 }]

[[row]]
name = "…"
run = "…"
shows = "…"
```

| key | what it holds |
|---|---|
| `name` | The term a reader would look up. Several rows may share a name. |
| `is` | What the thing is. `ley` prints "*name* is *is*." A row with `is` needs `said`. |
| `said` | Who said so, and when. |
| `instead` | The names used in its place, as a list: `instead = ["drill", "disc"]`. A row with `instead` is a retired name that keeps its meaning, and it needs `is`. `ley show` adds "Used in its place: *names*." `ley terms` leaves the row out. |
| `run` | A command. |
| `shows` | What kind of thing the command shows, not the thing itself. `ley` prints "If you run *run*, it will show you *shows*." |
| `rejects` | In place of `shows`, when the program rejects the command: what kind of command it rejects, in your words, not the program's. `ley` prints "If you run *run*, *program* will reject it. It rejects *rejects*." |
| `count` | How many results the command shows. `count` goes with `shows`. The value is 1 when `count` is left out. The value may be 0: the command then shows that something is not there. See [A count of 0](#a-count-of-0). |
| `since`, `sha` | A commit at which the row held, and a date, as rule 10 says. `ley since` writes them. A date it finds is the day of the commit's committer date, in UTC, not of its author date. A date that rule 10 keeps can be older than the commit beside it. |

A row has `is`, or `run`, or both. A row with `run` has `shows` or `rejects`, not both. What kind of row it is follows from the keys it carries.

A row is a `[[row]]` block, and every field of the row sits inside it, on a line of its own. TOML has other ways to write the same rows: all the fields on one line, or the sources in a `[[row.said]]` block of their own. `ley` refuses both, so a row is written one way only. The `=` signs may be lined up or not: `ley` does not mind, and `ley since` writes its two lines to match the block.

Text is one line. Text holds no control character, no space but the plain one, and no character that a reader cannot see. Some of those a person does not see and a model reads as letters. So a row cannot print as two rows, and a command cannot read as another command.

The refusal has no exception, and it turns away some honest text. A few scripts need a joiner that cannot be seen on its own. And many emoji are typed with a mark that asks for their coloured form. A glossary can hold neither yet.

`ley` does not find letters that look alike across scripts.

A result is one line for `rg`, one match for `ast-grep run` and `ast-grep scan`, and one symbol for `ast-grep outline`.

### A count of 0

A row with `count = 0` holds whenever its command runs and shows no result. The row holds when the thing is truly not there. The row also holds when the command searched no file. A glob, a file type or a language can leave every file out, and a directory can hold no file that the program searches.

The row holds too when the pattern or the rule is written wrong. `ley` does not tell these three cases apart, and the command's output does not either. A program can sometimes say what it searched, but what it says depends on the program and its flags. [#25](https://github.com/ironblock/Ley-Lines/issues/25) records what was tried.

### Where `ley` looks for the glossary

`ley` looks for a glossary in the current directory, then in each directory above it, up to and including the root of the git repository. The root is the nearest directory that holds an entry named `.git`. That entry is usually a directory. A linked worktree and a submodule have a `.git` file.

Any other kind of entry counts too, even a link that leads nowhere. `ley` never looks above the root. Where no directory at or above the current one holds `.git`, `ley` looks in the current directory only. `--glossary FILE` names the glossary, and then no search is made.

In each directory, `ley` looks for an entry named `GLOSSARY.toml` and one named `ley.toml`. `GLOSSARY.toml` is the name to give a glossary. `ley.toml` is its older name, and `ley` still reads it.

On a file system that ignores letter case, a file named `glossary.toml` or `Ley.toml` counts too. The reason is that `ley` asks for the name and the file system answers.

The nearest directory that holds either name stops the search. So a `ley.toml` in the current directory is read, and a `GLOSSARY.toml` above it is not. The same holds the other way round. A directory that holds both is not read, whatever kind of entry each one is.

`ley` does not choose between them. `ley` names the directory and both names, and reads no glossary. When one or both are symbolic links, it says so, and calls each a link.

Both may then lead to one file, and `ley` still reads neither. Two hard links to one file are two names as well, and neither is read.

The entry that stops the search may be of any kind. The entry is the glossary when it is a file, or a link to a file. `ley` reads no other kind of entry: a pipe or a device could make it wait, or read without end. When the entry is any other kind, `ley` says what it is and reads no glossary above it.

A directory is one such kind, and so is a link that leads nowhere. When `ley` cannot read the file, it says so, and reads no other.

Even a file can have no end. Some files under `/proc` on Linux never end, such as `/proc/self/pagemap`. So `ley` reads at most 1 MiB of a glossary. When a glossary holds more, `ley` says so, reads no other, and exits with 2.

The search looks at the entry before `ley` opens it, and the entry may change in between. So once the entry is open, `ley` reads it only if it is still a file. Otherwise `ley` says that it changed.

Some things can still make `ley` wait. Opening a pipe that was put in place of the entry waits for something to write to it. Reading some files waits too, as reading `/proc/kmsg` on Linux does when root runs `ley`. `ley` does not guard against these waits ([#41](https://github.com/ironblock/Ley-Lines/issues/41)).

`ley` reads what `--glossary` names, whatever kind of entry it is, up to the same 1 MiB. So a pipe or a device can make `ley` wait, but not read without end. When the file system cannot say whether a directory holds `.git`, `GLOSSARY.toml` or `ley.toml`, the search stops there, and `ley` says why. This happens, for example, when the user running `ley` may not look inside that directory.

`ley show` and `ley terms` print a glossary's text to whoever runs them, often an agent, and a glossary is read as the project's own words. A file above the repository is not the project's. Anyone who can write there could put words in front of every reader. Places like that include a shared directory, a parent checkout or a home directory.

So the search stops at the root. Three things can still lead it to a file that is not the project's:

- Where no directory at or above the current one holds `.git`, anyone who can write to a directory above can put a `.git` there. `ley` cannot tell that from a real repository. So that directory becomes the root, and `ley` reads a `GLOSSARY.toml` or `ley.toml` there when it finds none nearer.
- A `GLOSSARY.toml` or `ley.toml` in the repository may be a link that leads out of it. `ley` then reads the file that the link leads to. `ley since` does not write that file.
- You may reach the current directory through a link that leads out of the repository. The current directory is then where the link leads, and the search starts there.

## The commands

| command | what it does |
|---|---|
| `ley show` | Lists every name in the glossary. |
| `ley show <name>` | Prints the rows with that name. If no row has exactly that name, see the paragraph after the table that starts "When no row has exactly the name". Letter case is ignored. A name of several words needs no quotes. Runs nothing. |
| `ley terms <path>` | Prints the definitions whose names appear in a file, or in standard input when `<path>` is `-`. `ley terms` is for a hook. Runs nothing. |
| `ley check` | Runs each row's command and compares what it shows with what the row says. |
| `ley since` | Walks back through git history and records, for each row, a commit at which it held, and a date, as rule 10 says. `ley since` removes the date of a row that does not hold now. |
| `ley shapes` | Lists the commands `ley check` will run. |
| `ley rules` | Prints the rules a glossary follows. |

`ley --help` describes the file. So a reader who has only the program can still learn the format.

When no row has exactly the name asked for, `ley show` prints each row whose name contains it. A row with only a command never says its name. So when the rows carry more than one name, `ley` puts each name's rows under a sentence that names it. The names come in the order they first appear in the glossary:

```console
$ cd examples/pipeline
$ ley show quil
Rows named "Quillon":
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.

If you run
    rg -n -F Quillon docs/glossary.md
it will show you the line of the glossary page that defines Quillon: 1 result.

Rows named "QUILLON-409":
If you run
    rg -n -F QUILLON-409 services
it will show you the line that raises error QUILLON-409: 1 result.
```

`ley terms` is for a hook: a command that a program runs at a set step. A harness, the program that runs an agent's session, can run a hook on each file the agent reads. The harness can then pass what `ley terms` prints to the agent. Then a definition reaches the agent when its name appears in what the agent reads.

`ley` comes with no hook. The harness's owner writes one.

For each row with `is` whose name appears in the text, in the order of the glossary, `ley terms` prints what `ley show` prints for that definition. A blank line comes between two definitions:

```console
$ cd examples/pipeline
$ ley terms docs/glossary.md
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.

Brimstone is the batch platform, where long jobs run.
  Said by maintainer on 2026-11-10.
  Said by the platform team on 2026-11-10.
```

The page names Larkspur too, which has no row.

A name is found as a whole word: with no character of a word just before it or just after it. A character of a word is one of these:

- a letter, also most Latin letters drawn in a circle or a square, such as "Ⓐ".
- a digit or other number, such as "²".
- a mark: a character drawn on the one before it, as an accent can be.
- `_` or another connector, such as "‿".
- the zero-width joiner or non-joiner, which some scripts need inside a word.

No other character is. So "task" is not found in `task_id`. And "cafe" is not found in "café" when the accent is a mark of its own. And "stage" is found in `stage.ts`.

A middle dot is not part of a word: Greek writes "·" as its semicolon, and Japanese writes "・" between words. So in Catalan, which writes "·" inside a word, "lecció" is found in "col·lecció".

In a script that does not put spaces between words, such as Chinese, Japanese or Thai, a run of letters is one word. So there a name is found only with no character of a word on either side, as between punctuation or white space. For example, "コーヒー" is found in "「コーヒー」を飲む", and not in "コーヒーを飲む".

Each run of white space counts as one space, so a name of two words is found across a line break. A byte that is not UTF-8 is read as U+FFFD, a character that is not part of a word. So are the bytes of a character cut short: they are read as one U+FFFD.

A character that Unicode lists as Default_Ignorable_Code_Point is passed over, as if the text did not hold it. Examples are a soft hyphen, a word joiner, a direction mark and a byte order mark. Text copied from a web page or a word processor may hold one inside a word, and a reader sees the word whole. So "Quillon" is found where a soft hyphen splits it in two.

A character that Unicode lists as Default_Ignorable_Code_Point is passed over before anything else is asked of it. So a variation selector or a Hangul filler is passed over too, though Unicode counts it as a mark or a letter. A row of a glossary may not hold one, as a reader cannot see it. Three such characters are not passed over.

The zero-width space ends a word, as Thai writes it between words. The zero-width space is not white space. So a name of two words is not found where a zero-width space stands between its words, in place of a space or beside one. The zero-width joiner and non-joiner are part of a word, as above: they change how the letters beside them are drawn.

A name with a capital letter is found only as written: "Quillon" is not found in "QUILLON", and "API" is not found in "api". A name in lower case is found in any case, one letter for one letter: "stage" is found in "Stage", and "λόγος" in "ΛΌΓΟΣ". So a letter whose capital is two letters is not found in capitals: "straße" is not found in "STRASSE".

Turkish has a dotted "i" and a dotless "ı", and writes the capital of "ı" as "I". `ley` counts "i" and "ı" as one letter. So "ıstanbul" is found in "ISTANBUL", and "kil" is found in "kıl", another word.

`ley` compares characters, so a name is found only where the text writes its letters the same way. A "café" written with "é" as one character is not found where the text writes "e" and then an accent mark, which looks the same. The same holds the other way round.

`ley terms` is not a check. `ley terms` does not say whether a text uses a name in the glossary's sense. A name in lower case is found in its plain sense too, and in code. This repository's glossary defines "result", and `ley terms` finds it in each Rust file that names `Result`.

A name with a capital letter can also be a word, such as "Bridge". It is found wherever a sentence or a heading starts with that word.

A name is also found in its plural, as its last word takes it. A plural adds "s", as in "stages", and "APIs" for "API". A plural adds "es" after "s", "x", "z", "ch" or "sh", as in "boxes". A plural is "ies" for a "y" that follows a letter that is not a vowel, so "glossary" is found in "glossaries".

Another form is not found: "stage" is not found in "staged". A name that is found only as written takes only a lower-case ending, so "API" is not found in "APIS".

Some false matches stay. The name "us" is found in "uses", and "new" in "news".

A name inside a longer word, as in `QuillonStage` or `API_KEY`, is not found either.

`ley terms` leaves out a row with `instead`, a retired name. The old name is usually a plain word, and the row would print wherever that word appears. `ley show <name>` still prints it.

A row with only a command is left out, and so is the command of a row that has both. `ley show <name>` prints them. `ley terms` runs nothing, and never prints a word of the file it reads. `ley terms` prints only the glossary's own text, in sentences that `ley` writes.

And `ley` has checked that text for characters a reader cannot see. No program checks that an `is` states a fact and gives no instruction ([rule 5](#the-rules)). A hook puts each definition in front of the agent unasked.

`ley terms` reads the whole of `<path>`, even when the agent read only part of it. It reads a piece at a time and holds little of it, so a large file costs time, not memory. Each run also reads and checks the whole glossary, however small the file. So a run takes about as long as `ley show <name>` takes on that glossary.

A pipe or a device as `<path>` can make `ley terms` wait, or read without end. What it prints has no limit: a text that names many names gets each of their definitions, and the glossary file itself names them all. So a hook may want to pass over the glossary, or cap what it passes on. `ley terms` does not say which file is the glossary.

A hook can pass over a file named `GLOSSARY.toml` or `ley.toml`, or the file it names with `--glossary`. The definitions come in the order of the glossary, so a cap keeps the ones that come first in the glossary.

A hook should write `--` before the path, as in `ley terms -- <path>`. Without `--`, a path that starts with `-` is read as an option, and a file named `--help` would print the help. A path of `-` means standard input even after `--`, and a hook's standard input may hold what the harness sends it. So to read a file named `-`, pass `./-` or its full path.

The glossary is found as for every command, from the current directory, not from `<path>`. So a hook should name the glossary, as in `ley --glossary <glossary> terms -- <path>`, with the full path of each.

Without `--glossary`, what `ley` reads depends on where the hook runs it. If the hook runs `ley` in the directory of the file the agent read, `ley` reads the nearest glossary at or above that directory. The search goes up to the root of the repository that holds the file. So a file in someone else's repository brings that repository's words.

If the hook runs `ley` outside any repository, `ley` looks for a glossary in the directory where it runs, and in no other. With `--glossary`, one glossary can serve several repositories.

`ley terms` exits with 0, also when no name appears in the text and it prints nothing. `ley terms` exits with 0 too when whatever reads its output stops reading, as `head` does once it has what it wants. When `ley` refuses the glossary, `ley terms` lists each problem on standard error, prints nothing on standard output, and exits with 1. So a hook that passes on standard output passes nothing from a refused glossary.

`ley terms` exits with 2 when it reads no glossary. This happens when it finds none, finds both `GLOSSARY.toml` and `ley.toml` in one directory, or cannot read the one it finds. `ley terms` exits with 2 too when it cannot read `<path>`: when `<path>` is not there, is a directory, or may not be read.

`ley terms` also exits with 2 when it cannot write what it prints, as to a full disk. `ley terms` exits with 2 too when the command line is wrong, as with two paths. It reads the glossary first, so with no glossary, `ley terms -` does not wait for standard input.

On any code but 0, a hook should pass on nothing. The hook should say in one line of its own that it passed nothing, so that silence does not read as "no names here". The hook should not pass on standard error, which is written for a person. Standard error names files, and lists the problems of a refused glossary.

With `--glossary`, 2 means that `ley` could not read the glossary or `<path>`, could not write, or was given a wrong command line. Without `--glossary`, 2 can also mean that the search found no glossary, as it most often does outside a repository. Without `--glossary`, 2 can also mean that the search found both names in one directory. `ley` gives all of these the same code, and only the words on standard error tell them apart.

Two definitions may have the same "Said by" line. So a hook that passes only what it has not passed before should compare whole definitions, not lines.

Each definition ends with a line break, and a blank line comes between two. So to split the output into definitions, drop its last line break, then split it at each blank line. Split without dropping it, the last definition keeps its line break, so it differs from the same definition printed anywhere else.

`ley check` leaves each row with a command in one of five states:

| state | what it means |
|---|---|
| holds | The command showed as many results as the row says. For `rejects`, the program rejected the command as its shape says a rejection looks. |
| differs | The command showed a different number. For `rejects`, the command ran. |
| restates | The command showed the right number, and the row's `shows` repeats part of what it printed. Or `rejects` repeats part of what the program said. |
| could not run | The program is missing or could not start, or is too old, or said it failed. Or it was stopped by a signal, or did not finish within 60 seconds, or printed what `ley` cannot count. Or it printed more than 16 MiB, or its output stayed open after the program ended. Or a path the row names is not there, or leads out of the glossary's directory or into `.git`. For `rejects`, any failure but a rejection, such as a program too old for the command or a configuration file it cannot read or parse. |
| not checked | The command fits no shape, so `ley` did not run it. Or the row has `rejects`, and its shape does not say what a rejection looks like. |

Each command may run for 60 seconds. Then `ley` stops it, and reports that the program did not finish within 60 seconds.

`ley` keeps what a command prints in memory, to count it and to compare it with the row. So `ley` reads at most 16 MiB of what the command prints on standard output, and 16 MiB of what it prints on standard error. When the command prints more, `ley` stops it, and reports that the program printed more than 16 MiB. A person checks a row by reading what its command prints, and 16 MiB is more than 150,000 lines of 100 characters.

When the program ends and its output stays open, `ley` waits 2 seconds for the output to end. Then `ley` reports that the output did not end.

`ley check` exits with 0 when every command that ran holds. `ley check` exits with 1 when a row differs, restates or could not run, so a path that is not there gives 1. With `--strict`, a row that was not checked also counts against it. A row with no command has nothing to run, and never fails.

When `ley` refuses the glossary, `ley check` lists each problem, runs nothing, and exits with 1. When `ley check` finds no glossary, or cannot read it, it exits with 2. `ley check` exits with 2 too when it finds both `GLOSSARY.toml` and `ley.toml` in one directory.

`ley since` reads the repository and writes one file, the glossary. It puts each commit's files into a temporary directory, through an index of its own. It registers no working tree and runs none of the repository's hooks.

Your files, your index and your HEAD stay as they were. If it is stopped half way, what remains is that temporary directory.

Git checks those files out the way it would for you. So it runs the filters that your git settings name for checking files out. It also fetches what a commit needs and the clone does not have. That means large files kept by git-lfs, and files that a partial clone left out.

Those fetched files are the only things a walk adds to the repository.

The glossary may be a link, and so may a directory on the way to it. `ley since` follows a link that is in a repository only when the link leads to a place in that same repository, and not inside `.git`. The same repository means that git, asked from that place, names the same root. So a link into a submodule, or into another repository inside this one's directory, is not followed either.

A link that is in no repository, such as `/tmp` on macOS, is followed. When a link is not followed, `ley since` says why, walks no history, and writes nothing. The same holds when `--glossary` names a path through a link. The repository made the link, and you may not know where it leads.

A link is not followed either when a folder at or above it holds `.git` that git does not accept as a repository. A link from one work tree into another is not followed, even from a home directory: name the real path, or `cd` there. A `..` after a link counts from where the link leads: name the real path, or put no `..` after a link.

Before it writes, `ley since` opens the file again, and checks that its text has not changed. `ley since` reads at most one byte more than the glossary held, which is enough to see a change. Then `ley since` writes through that open file.

On Linux, macOS and other Unix systems, `ley since` also checks that the open file is the one it checked before the walk. So there, a link that takes the glossary's place during the walk is not followed. On other systems, `ley since` checks only the text, and may follow such a link.

`ley since` judges commits, and `ley check` judges the files in front of you. A row can be about a file that is in no commit, such as a file a build writes or a file inside a submodule. Such a row can hold for `ley check` and still cannot be dated. `ley since` says that such a row does not hold at the current commit.

`ley since` walks back along first parents only. `ley since` does not enter a branch that a merge commit brought in. A row may hold on such a branch and not on the main line just before the merge. Then `ley since` dates the row by the merge commit, not by the commit on the branch.

A row that already records a commit on that branch then keeps it.

At an older commit, the walk stops where the program could not start, did not run to its end, or printed what `ley` cannot count. The walk stops too where the program printed more than 16 MiB, or where its output stayed open after the program ended. `ley since` then says so for that row, and does not move its date later. [Rule 10](#the-rules) says which other failures count as a commit at which the row did not hold, and what each does at the current commit.

## What `ley check` will run

`ley check` runs commands that it reads from a file. So it runs only the commands that fit a *shape*: a program, and the flags a row may pass to it. The shapes are data, in [`src/shapes.toml`](src/shapes.toml).

```console
$ ley shapes
rg
    search text; each line printed is one result
    needs a path
    `ley` adds: --no-config --no-ignore-global --no-ignore-exclude
        --glob=![.][gG][iI][tT]
    flags: -n --line-number -N --no-line-number -i --ignore-case -s
        --case-sensitive -S --smart-case -w --word-regexp -x --line-regexp -F
        --fixed-strings -o --only-matching -l --files-with-matches --files
    options, each with a value: -e --regexp -g --glob -t --type -T --type-not
    a glob may only leave files out, as '!*.md': -g --glob

ast-grep run
    match a code pattern; each match is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    needs one of: -p --pattern -k --kind
    options, each with a value: -p --pattern -k --kind -l --lang --selector
        --strictness --globs
    a glob may only leave files out, as '!*.md': --globs

ast-grep scan
    match a rule; each match is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    needs one of: --inline-rules -r --rule
    options, each with a value: --inline-rules -r --rule --globs
    a glob may only leave files out, as '!*.md': --globs
    a rejection: exit status 8, nothing printed but white space, and a first
        line on standard error that starts "Error: Cannot parse rule "

ast-grep outline
    list the symbols in files; each top-level symbol is one result
    `ley` adds: --no-ignore global --no-ignore exclude --globs=![.][gG][iI][tT]
        --json=stream
    options, each with a value: -l --lang --items --type --match --view --globs
    a glob may only leave files out, as '!*.md': --globs

Paths are relative and stay inside the glossary's directory, and out of `.git`.
A command that fits no shape is shown to readers but never run.
```

A list of allowed programs would not be enough. `rg --pre` makes `rg` run another program on every file. So a shape lists flags, and a command with a flag its shape does not list is not checked. `--hidden` and `--no-ignore` are left out for a different reason: they search `.git` and build output, which differ from one clone to the next.

A command that fits no shape is still a valid row. `ley show` prints it with no mark, as it prints a command that `ley check` runs. `ley check` reports it as "not checked".

[`fixtures/commands.toml`](fixtures/commands.toml) lists commands that run and commands that are not checked, each with its reason. A command that is not checked is not a refusal: the glossary is still read, and the other rows are checked.

`ley` starts each program directly, with no shell, in the glossary's directory, with nothing on standard input. `ley` adds flags to each program so that a count depends on the repository and not on the machine. That means no personal ripgrep configuration file, no personal list of ignored files, and no search inside `.git`. The row itself never carries those flags.

One gap is known: a personal `.ignore` file in a directory above the repository still applies. A test compares how `ley` and a real `sh` split each fixture command into words. The two splits must agree.

Before it starts a program, `ley` looks at each path the row names. A path that is not there is reported. So is a path that a link leads out of the glossary's directory: what is there is not the same for every reader.

`ley` keeps a row out of `.git` for the same reason. A row may not name a path inside it, and a link may not lead into it. The same holds in any mix of capitals: on many machines `.GIT` is `.git`.

A search does not enter `.git` either, at any depth. An ignore file, such as `.ignore`, can name `.git` as a path to search. `ley` adds a glob that leaves out each entry named `.git`, in any mix of capitals. That glob outranks every ignore file.

The glob leaves out nothing else. Where an ignore file names `.git`, the row's command, run by hand, may find more than `ley` counts.

A row's glob may only leave files out, as in `-g '!*.md'`. A glob that includes files, even one as plain as `*`, makes both programs search what git ignores and what is hidden, `.git` among it. `ley` does not run such a row.

`ley` does not mend such a row with a glob of its own. `ley` would then be checking another search than the one the row shows.

A type or a language names a kind of file, as `-t toml` and `-l js` do. Each also reads hidden files of that kind. Neither enters a hidden directory, `.git` among them, and neither reads what git ignores.

Running `ley check` in a repository trusts that repository as much as running `rg` or `ast-grep` there yourself does. `ley check` does not trust the repository more. Without `--glossary`, `ley` looks for a glossary only from the current directory up to the repository root. A link can still lead the search out of the repository: [Where `ley` looks for the glossary](#where-ley-looks-for-the-glossary) says how.

## A command its program rejects

Some facts are that a program rejects a command. ast-grep, for one, rejects the rule `{nthChild: 2}`, which gives only a position. A row says so with `rejects` in place of `shows`. [`fixtures/rejection`](fixtures/rejection) is a small place with such a row, and one file for its commands to run on:

```toml
[[row]]
name = "a rule needs a kind"
run = "ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts"
rejects = "a rule made only of a position"

[[row]]
name = "a rule needs a kind"
run = "ast-grep scan --inline-rules '{id: r, language: js, rule: {kind: number, nthChild: 2}}' facts"
shows = "each number that is the second of its list"
count = 2
```

```console
$ cd fixtures/rejection
$ ley show a rule needs a kind
If you run
    ast-grep scan --inline-rules '{id: r, language: js, rule: {nthChild: 2}}' facts
ast-grep will reject it. It rejects a rule made only of a position.

If you run
    ast-grep scan --inline-rules '{id: r, language: js, rule: {kind: number, nthChild: 2}}' facts
it will show you each number that is the second of its list: 2 results.
$ ley check
2 rows: 2 hold.
```

`rejects` says what kind of command the program rejects, in your words, not the program's. A rule written in the command is part of it, so `rejects` may name a kind of rule, as here. `rejects` is one line with no full stop, as `shows` is. And `ley check` reports `rejects` when it repeats a value or a phrase that the program said ([rule 1](#the-rules)).

What a rejection looks like is not in the row. The rejection is in the command's shape, and `ley shapes` prints it. For `ast-grep scan` it is:

- exit status 8.
- nothing printed but white space.
- a first line on standard error that starts "Error: Cannot parse rule" and a space, and goes on.

Blank lines and spaces before it do not count. Any other line does. The row holds when the program does exactly that, and differs when the command runs.

Any other failure could not run. Some examples of such a failure:

- a program too old for the command.
- a flag it does not know.
- a configuration file it cannot read or parse.

Only `ast-grep scan` has a rejection in its shape so far, so a row with `rejects` on another command is not checked. Paths are checked before the program starts, as for any row.

So a warning before the rejection makes the row could not run. An `sgconfig.yml` or `sgconfig.yaml` in the place or above it can declare custom languages. The program ast-grep prints such a warning when the user running it has not trusted those languages at that place.

A rule in such a language is rejected for that user, and may run for one who trusts the place. So `ley` does not pass the warning. `ley` does not read the configuration, so it cannot tell which languages it declares. And `ley` does not pass the warning for a rule in any other language either.

The message then quotes the rejection's line, not the warning, and says it is not a rejection as the shape describes one. Run the command to see the warning.

`ley since` works in a fresh copy of the repository, at a path nobody has trusted. So `ley since` sees the warning from a configuration file in the repository even where `ley check` does not. `ley since` does not see a configuration file above the repository, and may date a row that `ley check` reports as could not run.

`ley` does not check the program's reason. The program ast-grep starts every rule it rejects with the same line, whatever is wrong with it. So a rule with a misspelled language holds as well as one made only of a position. That is why the example has a second row: the nearest command that runs.

The two rows together show the program's reason. `ley` does not check that the second row is there. For a row that holds, `ley check -v` prints every line the program said that is not blank.

`ley since` dates a row with `rejects` as rule 10 says for any row. The walk goes back, commit by commit, while the program rejects the command. The walk ends at the first commit that it reaches where that is not so. For example, the walk ends at a commit where:

- a path the row names was not there yet, so the program was not started.
- a rule file given with `-r` had another form.
- a file in the place or above it in the repository made the program run the command or say something else first. Such a file is, for example, a configuration file or a utility rule it names.

`ley since` runs the program installed now. So the date says nothing about which versions of the program reject the command.

A program rejecting a command is not a refusal: a refusal is `ley` turning a glossary away.

The example's rejection is a fact about ast-grep, not about this place, so by [What belongs in a glossary](#what-belongs-in-a-glossary) it belongs with [Kung Fu](https://github.com/ironblock/Kung-Fu). For now Kung Fu keeps its facts about what ast-grep rejects in a file of facts with its own check, not in a glossary. A rejection can also be a fact about one place, as when the rule is a file in that place, given with `-r`.

## What belongs in a glossary

A fact belongs in a glossary if it is about one particular place and would be false, or mean nothing, anywhere else. Examples are what a codename refers to, where an interface is defined, which stages a pipeline has, and which line raises an error.

How to use a tool is a different kind of fact. Such a fact is true wherever the tool is installed. Such facts are the subject of a sibling project, [Kung Fu](https://github.com/ironblock/Kung-Fu).

### Names

A row defines a name. A name is a word that the project made up. Or it is a word that the project took for one meaning, which a reader could not guess from plain English or common technical use.

A word used in its ordinary sense gets no row. Names that live in code are covered by the rows in the next part.

Before you pick a new name, look for it, and for its plurals. For "stage", run `git grep -l -i -w -e stage -e stages`.

The search should find no file, or almost none. For a word that ends in "y", add the form with "ies": `-e glossary -e glossaries`. For a word that ends in "s", "x", "z", "ch" or "sh", add the form with "es": `-e box -e boxes`. The word should not already be a command, a flag or a key of the project's own tools.

When you rename, the front pages use the new name, and old notes keep the old one. The glossary keeps a row for the old name, with `instead`:

```toml
[[row]]
name = "task"
is = "a word not used here: it was a test case"
said = [{ by = "maintainer", on = 2026-12-11 }]
instead = ["drill", "disc"]
```

### Names that live in code

A definition may rely on a name that the code declares, such as a config key. For each such name, write one row whose command matches the structure of the declaration:

```toml
[[row]]
name = "cutoff_hour"
run = "ast-grep run -l ts -p 'export const $NAME = \"cutoff_hour\"' services"
shows = "the constant that declares this config key"
```

With no `count`, the row says 1 result. So it checks one name: that the code declares it, once. If the key in the command is misspelled, the command finds nothing, and the row differs.

A text search, such as `rg -F -w cutoff_hour services`, is the wrong command. The text search also counts every other line that holds the key, such as a use written as a string, a comment or a test. `ast-grep outline --match` suits a symbol's own name, written with `^` and `$`, as in the example's row for `interface Stage`: `--match '^Stage$'`.

`ast-grep outline --match` does not suit a key written as a string. With `^` and `$`, it finds nothing. Without them, it can also find a function whose first line uses the key.

`ley` knows a name only when it has a row. `ley show batch_size` finds no row, though the example's code declares that key. So a key added to the code stays unknown, and a key removed from it is caught only if it had a row. No pattern finds a name that the code builds as it runs.

For those names, the project can commit a list of them. The project can also have its CI write the list again, and fail when that changes the list. A row then searches the list, as `rg -n -F -x retry_ingest keys.txt` does for a list with one name on each line. If that CI did not run, the row holds on a list that is out of date.

A row can also hold when the fact is false. The row for `cutoff_hour` holds when no code reads the key any more, and when the only declaration left is in a test file. Its command shows a declaration, not a use.

## Status

This is an early version. The version has the file format, the rules, and six commands.

`ley` itself delivers no row into an agent's session. `ley terms` prints the definitions whose names appear in a text, and a hook that a harness runs must pass them on. `ley` does not choose which rows a reader needs, beyond the names that appear in a text. And `ley` does not follow one fact across several repositories.

What is parked is in the issues with the label [`parked`](https://github.com/ironblock/Ley-Lines/issues?q=is%3Aissue+is%3Aopen+label%3Aparked). Each issue says what would bring its item back.

[`design`](design) holds proposals that are not built yet. The first is [rows for a working tree](design/working-tree.md), which waits on the maintainer's read. Its numbers measure how large such rows would be, not whether they help.

The second is [layers](design/layers.md): how to write facts about several versions of another project, without writing each fact again at every version. The maintainer replied to its three choices on 2026-12-06: yes to the first, with questions, and the other two are open. The note holds an account of the replies. The maintainer expects Kung Fu to build it first, and it adds nothing to `ley`.

[Kung Fu](https://github.com/ironblock/Kung-Fu) had six sessions write [glossaries for one directory of a real library](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-14-map-camera): `ley check` passed all 204 of their rows, and "46 sentences of 204 hold something the code shows is not so". For [one reader with that library's code in hand](https://github.com/ironblock/Kung-Fu/tree/main/runs/babylon-lite/camera/2026-11-15-reader), a glossary of that directory, read first, "did not help it pass and did not save reading", and in [a study of one tool](https://github.com/ironblock/Kung-Fu/blob/main/runs/ast-grep/outline/2026-11-13-fourth-a/STUDY.md) "The rows were not shown to save". Whether a glossary makes a reader faster, or right more often, is an open question.

`ley since` is the part that has been tried least. `ley since` has walked a made-up history of 401 commits, with one row. Until it has met longer ones, run it in a clone that you can throw away.

## Building

```sh
cargo install --locked --path .
```

This command needs Rust 1.85 or later, and installs one program, `ley`. `ley` is not on crates.io yet. `--locked` builds with the versions in `Cargo.lock`, as CI does.

`ley check` and `ley since` start the programs that the rows name. So they need [ripgrep](https://github.com/BurntSushi/ripgrep) and [ast-grep](https://ast-grep.github.io).

A row that uses `ast-grep outline` needs ast-grep 0.44 or later. With an older one, the row is reported as "could not run". The tests here ran with ripgrep 14.1 and ast-grep 0.51.

## License

Apache-2.0. See [LICENSE](LICENSE).
