# The rules

A glossary follows ten rules. `ley` keeps some of them by refusing a glossary that breaks them. And [`ley check`](check.md) reports a row that breaks others: a row that restates, is not checked, or could not run. No program can keep some of them.

Each reason `ley` refuses a glossary, a *refusal*, has a fixture in [`fixtures`](../fixtures): a small file that earns that refusal and says why.

As an example, rule 1 says that a row shows and does not state. This row states the package manager and its version, and it would go on holding after the version changed:

```text
name = "package manager"
run = "rg -n packageManager package.json"
shows = "yarn@4.1.0"
```

The `shows` text repeats a value, `yarn@4.1.0`. If the command printed that value, `ley check` would report the row as "restates".

1. **show, do not state.** A row gives a command that shows the thing, and says only what kind of thing the command shows. "The package manager this directory declares" stays true when the version changes. A sentence that names the version does not, and the row would go on holding.

    `ley check` reports a row whose `shows` or `rejects` repeats a value or a phrase that its command printed or its program said. [Rule 1: how a value and a phrase are found](#rule-1-how-a-value-and-a-phrase-are-found) gives the details.

2. **no stored output.** Nothing a command printed is kept in a row: no value, no file position, no line number, no matched text. Those are the first things to go out of date.
3. **a command or a source.** Every sentence in a glossary is either what a command shows, or what a named source said on a date. Some facts have no command: what a codename means, why a choice was made. Those rows say who said so, and when.

    `ley check` does not run every command. So a row with `run` and no `is` may name a source too. Its `said` names who saw the command show what the row says, and when. [`ley show`](show.md#who-saw-a-command-work) prints that source under the command.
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
10. **earliest known.** `ley since` may fill in the `since` and `sha` of a row with a command: a date, and a commit where the row held. [The table of keys](writing.md#the-file) says which keys each needs. `ley since` walks back through history from the current commit, along first parents.

    [The page on `ley since`](since.md#rule-10-what-a-row-records) says where the walk stops, and what a row then records.

## Details

### Rule 1: how a value and a phrase are found

`ley check` reads a word as a run of characters between white space. `ley check` leaves out any character at either end that is not a letter or a digit. So it reads `@angular` as `angular`.

A value is such a word with a digit from 0 to 9, a capital letter, or one of `@ = / _` in it, such as `yarn@4.1.0`. A value is found only in the letter case it is written in. A phrase is two words in a row, each made only of letters and at least four long, and it is found in any case. A value or a phrase is found only where no letter or digit touches either end, so `Retry` is not found in `RetryPolicy`.

A value that is part of a word of the command or the name, in any letter case, does not count. Nor does a phrase count when each of its two words is part of a word of the command or the name. Here too, letter case does not matter. So `ley check` does not find one plain word, such as `yarn`, and it cannot find a paraphrase.

`ley check` does not look for a value of fewer than four characters, such as `30` or `v2`. A short number is in every list of line numbers that a search prints.
