# `ley terms`

`ley terms` is for a hook: a command that a program runs at a set step. A harness, the program that runs an agent's session, can run a hook on each file the agent reads. The harness can then pass what `ley terms` prints to the agent. Then a definition reaches the agent when its name appears in what the agent reads.

`ley` comes with no hook. The harness's owner writes one.

For each row with `is` whose name appears in the text, in the order of the glossary, `ley terms` prints what `ley show` prints for that definition. A blank line comes between two definitions. `ley terms` prints no command. When the glossary has commands for the name, one more line says how many, and that `ley show` prints them:

```console
$ cd examples/pipeline
$ ley terms docs/glossary.md
Quillon is the codename for the nightly billing run.
  Said by maintainer on 2026-11-10.
  The glossary also has 1 command for "Quillon", and ley show prints it.

Brimstone is the batch platform, where long jobs run.
  Said by maintainer on 2026-11-10.
  Said by the platform team on 2026-11-10.
```

The page names Larkspur too, which has no row.

Give `ley terms` the path of a file. A path of `-` means standard input. `ley terms` runs nothing.

## Details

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

A row with only a command is left out, and so is the command of a row that has both.

Each definition of a name gets the line "The glossary also has 2 commands for "*name*", and ley show prints them." The number is of the rows with a command that `ley show <name>` prints. So the count ignores letter case, as `ley show` does. A name with no command gets no such line.

The line gives no command to type. A name can hold a quote, a `$` or a leading `-`, which a shell would read in its own way. And `ley show` finds the glossary as every command does, which may not be the glossary that the hook named with `--glossary`.

`ley terms` runs nothing, and never prints a word of the file it reads. `ley terms` prints only the glossary's own text, in sentences that `ley` writes.

And `ley` has checked that text for characters a reader cannot see. No program checks that an `is` states a fact and gives no instruction ([rule 5](rules.md)). A hook puts each definition in front of the agent unasked.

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

Two definitions may have the same "Said by" line, or the same line about commands. So a hook that passes only what it has not passed before should compare whole definitions, not lines.

Each definition ends with a line break, and a blank line comes between two. So to split the output into definitions, drop its last line break, then split it at each blank line. Split without dropping it, the last definition keeps its line break, so it differs from the same definition printed anywhere else.
