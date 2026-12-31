# Writing a glossary

A glossary is a file named `GLOSSARY.toml`. To start one, write a row that defines a name and a row that gives a command for it. Both rows have the same `name`:

```toml
[[row]]
name = "Quillon"
is = "the codename for the nightly billing run"
said = [{ by = "maintainer", on = 2026-11-10 }]

[[row]]
name = "Quillon"
run = "rg -n -F Quillon docs/glossary.md"
shows = "the line of the glossary page that defines Quillon"
```

The first row needs `said`: who said it, and when. The second row needs `shows`: what kind of thing the command shows. Then run `ley check` in the repository. The command runs in the directory that holds the file.

```text
$ ley check
2 rows: 1 holds, 1 has no command.
```

Fix each row that `ley check` lists. Details says what each key holds, how to choose a name, and how to write a row for a name that lives in code.

## Details

### The file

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
| `said` | Who said so, and when. On a row with `is`, the sources of `is`. On a row with `run` and no `is`, who saw the command show what the row says. See [Who said a command works](#who-saw-a-command-work). |
| `instead` | The names used in its place, as a list: `instead = ["drill", "disc"]`. A row with `instead` is a retired name that keeps its meaning, and it needs `is`. `ley show` adds "Used in its place: *names*." `ley terms` leaves the row out. |
| `run` | A command. |
| `shows` | What kind of thing the command shows, not the thing itself. `ley` prints "If you run *run*, it will show you *shows*." |
| `rejects` | In place of `shows`, when the program rejects the command: what kind of command it rejects, in your words, not the program's. `ley` prints "If you run *run*, *program* will reject it. It rejects *rejects*." |
| `count` | How many results the command shows: 0, 1 or `"some"`. `count` goes with `shows`. The value is 1 when `count` is left out. See [How many results](#how-many-results). |
| `since`, `sha` | `ley since` may fill in `since` and `sha`: a date, and a commit where the row held, as [rule 10](since.md#rule-10-what-a-row-records) says. A row needs `run` to carry them, and a row with `sha` needs `since`. A date that `ley since` finds is the day of the commit's committer date, in UTC, not of its author date. A date that [rule 10](since.md#rule-10-what-a-row-records) keeps can be older than the commit beside it. |

A row has `is`, or `run`, or both. A row with `run` has `shows` or `rejects`, not both. What kind of row it is follows from the keys it carries.

A row is a `[[row]]` block, and every field of the row sits inside it, on a line of its own. TOML has other ways to write the same rows: all the fields on one line, or the sources in a `[[row.said]]` block of their own. `ley` refuses both, so a row is written one way only. The `=` signs may be lined up or not: `ley` does not mind, and `ley since` writes its two lines to match the block.

Text is one line. Text holds no control character, no space but the plain one, and no character that a reader cannot see. Some of those a person does not see and a model reads as letters. So a row cannot print as two rows, and a command cannot read as another command.

The refusal has no exception, and it turns away some honest text. A few scripts need a joiner that cannot be seen on its own. And many emoji are typed with a mark that asks for their coloured form. A glossary can hold neither yet.

`ley` does not find letters that look alike across scripts.

A result is one line for `rg`, one match for `ast-grep run` and `ast-grep scan`, and one symbol for `ast-grep outline`.

#### How many results

| `count` | the row holds when its command shows | for |
|---|---|---|
| left out, or 1 | one result | one thing, such as a declaration |
| `"some"` | one result or more | a set, such as the stages of a pipeline |
| 0 | no result | a thing that is not there: see [A count of 0](#a-count-of-0) |

There is no larger number. "3 stages" is wrong as soon as someone rightly adds a fourth, though nothing that a reader relies on has changed. What matters is whether a certain thing was removed or renamed, and whether the command still finds the set.

So a set takes a row that lists it. Each thing in the set that a reader relies on also takes a row of its own:

```toml
[[row]]
name = "stage"
run = "rg -n -F '[stage.' pipeline.toml"
shows = "the name of each stage of the billing run, in the order they run"
count = "some"

[[row]]
name = "publish"
run = "rg -n -F -x '[stage.publish]' pipeline.toml"
shows = "the line that declares this stage"
```

| what happens | the list | the row for the name |
|---|---|---|
| Someone adds a stage. | holds | holds |
| Someone renames `publish`. | holds | differs |
| The stages are written in another form. | differs | differs |

The command of a list should match only the set. `rg -n '^\[' pipeline.toml` lists every table of the file, so that row could hold after the last stage was gone.

A list does not report one thing that went missing. If a set has a name that must stay, and no row for that name, nothing reports its loss.

A command that names two things, such as `rg -n -F packageManager shell/package.json extensions/package.json`, shows two results. Write two rows, one for each.

Some rows show what a program finds in a sample file. There `"some"` would hide a program that comes to find more. Make the sample hold one such thing, and leave `count` out.

#### A count of 0

A row with `count = 0` holds whenever its command runs and shows no result. The row holds when the thing is truly not there. The row also holds when the command searched no file. A glob, a file type or a language can leave every file out, and a directory can hold no file that the program searches.

The row holds too when the pattern or the rule is written wrong. `ley` does not tell these three cases apart, and the command's output does not either. A program can sometimes say what it searched, but what it says depends on the program and its flags. [#25](https://github.com/ironblock/Ley-Lines/issues/25) records what was tried.

#### Who saw a command work

`ley check` does not run every command. A row with `run` and no `is` may carry `said`: who saw the command show what the row says, and when. `ley show` prints "Said by *by* on *on*." under the command.

On a row with both `is` and `run`, `said` names the sources of `is` only. To name who saw such a command work, put the command in a row of its own, with the same name.

So adding `is` to a row, or taking `is` away, changes what its `said` names. Each person in `said` then stands behind a different thing. Check with each of them before you make that change.

### Which facts are worth a row

[What belongs in a glossary](../README.md#what-belongs-in-a-glossary) says what kind of fact fits. This part says when such a fact is worth a row.

Skip a row when one text search for the name already shows the answer, in a few lines that a reader can tell apart. Write the row when the search shows too much, or when the name in the code is another one. In this repository, a search for "status" finds dozens of lines, and the row shows the one that declares it. A search for "glossary" finds hundreds of lines, and the function that reads one is called `parse`.

Two kinds of row stay, even when one search would do. One is for a name that a definition relies on: see [Names that live in code](#names-that-live-in-code). The other is a row that a program reads, as `ley rules` reads the rules of this repository.

Point at the declaration of a thing, and not at its uses. With `count` left out, a row on the only use differs when somebody rightly adds another. With `count = "some"`, the row holds until the last use is gone. A row that says nothing uses a thing any more is different: see [A count of 0](#a-count-of-0).

A row can also record what a thing does. Name it with the words that a reader of the code or the docs would meet. Say one thing in `is`, name who says so, and add a row that finds the test that shows it:

```toml
[[row]]
name = "stage failure"
is = "what ends the night's run: no later stage starts after it"
said = [{ by = "maintainer", on = 2026-11-10 }]

[[row]]
name = "stage failure"
run = "ast-grep outline --items structure --type function --match '^test_no_stage_starts_after_a_failed_stage$' tests"
shows = "the test that shows what follows a stage failure"
```

`ley check` reports the second row when the test is removed or renamed. It does not run the test. The row also holds when the test comes to show something else, so a reader must still judge the `is`.

Some test tools name a test with a sentence. Then match the call with the whole sentence, as `ast-grep run -l ts -p 'it("starts no stage after a failed stage", $$$)' tests` does. The row differs when somebody rewords the sentence. Read the test again, and change the row.

The glossary in [`examples/pipeline`](../examples/pipeline/GLOSSARY.toml) shows the form of the common kinds of row. The place is so small that one search would answer most of them.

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

A text search, such as `rg -F -w cutoff_hour services`, is the wrong command. The text search also counts every other line that holds the key, such as a use written as a string, a comment or a test. `ast-grep outline --match` suits a symbol's own name, written with `^` and `$`, as in the row of [the example](../README.md#an-example) for `interface Stage`: `--match '^Stage$'`.

`ast-grep outline --match` does not suit a key written as a string. With `^` and `$`, it finds nothing. Without them, it can also find a function whose first line uses the key.

`ley` knows a name only when it has a row. `ley show batch_size` finds no row, though the code of [the example](../README.md#an-example) declares that key. So a key added to the code stays unknown, and a key removed from it is caught only if it had a row. No pattern finds a name that the code builds as it runs.

For those names, the project can commit a list of them. The project can also have its CI write the list again, and fail when that changes the list. A row then searches the list, as `rg -n -F -x retry_ingest keys.txt` does for a list with one name on each line. If that CI did not run, the row holds on a list that is out of date.

A row can also hold when the fact is false. The row for `cutoff_hour` holds when no code reads the key any more, and when the only declaration left is in a test file. Its command shows a declaration, not a use.
